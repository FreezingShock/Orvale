//! The pause menu (Esc), the seed prompt, and the time and season pickers. They are stone panels over the dimmed
//! world, or liquid glass. The four pages share one morph (see `morph`): each is a layer that fades and scales in and
//! out, so a change between them flows instead of cutting.
use super::credits;
use super::icons::{self, Icon};
use super::liquid;
use super::look::{self, alpha, body_font, color, mix};
use super::morph::Layer;
use super::options;
use super::title;
use super::versions;
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::emath::TSTransform;
use egui::{
    Align2, Area, Context, Id, Margin, Order, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2,
};
use orvale_core::settings::Settings;
use orvale_core::theme::{self, Rgb};
use terrane_ui::reveal::{self, Cascade, RISE};

/// Wide enough that the tagline sits on one line at caption size.
const PANEL_WIDTH: f32 = 420.0;

/// The time of day and the season on the chips. The sky does not expose its clock yet, so these are fixed until it
/// does; the sky thread's `seasons` module is where the real values will come from.
/// The choices the pickers offer, in order.
const PERIODS: [&str; 6] = [
    "Morning",
    "Noon",
    "Afternoon",
    "Evening",
    "Night",
    "Midnight",
];
const SEASONS: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];

/// Every chip's text is white, so the names read the same on each colour family. The shadow under the text is what
/// keeps it clear against the lighter plates.
const CHIP_INK: Rgb = [0xFF, 0xFF, 0xFF];

/// A chip's colour family. Its fill, border and text are all drawn from one hue, so a chip reads as one colour.
#[derive(Clone, Copy)]
struct Family {
    base: Rgb,
    ink: Rgb,
}

/// The season's colour, from the calendar's table (`seasons::COLOURS`), shared with the season pill.
fn season_family(name: &str) -> Family {
    let i = orvale_core::seasons::NAMES
        .iter()
        .position(|n| *n == name)
        .unwrap_or(3);
    Family {
        base: orvale_core::seasons::COLOURS[i],
        ink: CHIP_INK,
    }
}

/// The time of day's colour, from the sunrise palette through the night to the midnight blue.
fn period_family(name: &str) -> Family {
    match name {
        "Morning" => Family {
            base: [0xF2, 0xA8, 0x8A],
            ink: CHIP_INK,
        },
        "Noon" => Family {
            base: [0xF5, 0xD8, 0x6A],
            ink: CHIP_INK,
        },
        "Afternoon" => Family {
            base: [0xE0, 0x96, 0x46],
            ink: CHIP_INK,
        },
        "Evening" => Family {
            base: [0x9C, 0x5E, 0x8E],
            ink: CHIP_INK,
        },
        "Night" => Family {
            base: [0x3F, 0x4E, 0x80],
            ink: CHIP_INK,
        },
        _ => Family {
            base: [0x1C, 0x21, 0x3E],
            ink: CHIP_INK,
        },
    }
}

/// The height of a chip, its side padding, and the cut of its bevelled corners.
const CHIP_H: f32 = 48.0;
const CHIP_PAD: f32 = 28.0;
const CHIP_CHAMFER: f32 = 5.0;

/// The backdrop behind the morph. While a title layer is showing (or leaving), the title's panorama is drawn and
/// the dim fades in as it goes; otherwise the world is dimmed, as the pause menu always has.
fn backdrop(ctx: &Context, layers: &[Layer]) {
    let title = layers
        .iter()
        .filter(|l| l.page == Page::Title)
        .map(Layer::opacity)
        .fold(0.0_f32, f32::max);
    if title > 0.002 {
        title::backdrop(ctx, title);
    }
    let dim = 1.0 - title;
    if dim <= 0.002 {
        return;
    }
    if liquid::on(ctx) {
        liquid::set_layer(ctx, dim, 1.0);
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
    } else {
        let screen = ctx.content_rect();
        egui::Area::new(Id::unique("dim_backdrop"))
            .fixed_pos(screen.min)
            .order(Order::Middle)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_min_size(screen.size());
                look::dim(ui.painter(), screen, 0.86 * dim);
            });
    }
}

/// A panel of `PANEL_WIDTH`, centred on the screen, drawn at `opacity` and scaled by the layer's scale. Only the
/// current page (`active`) takes input. In glass the panel's sheet fades and shrinks with the layer (see `liquid`).
pub(super) fn panel(
    ctx: &Context,
    id: &str,
    width: f32,
    opacity: f32,
    active: bool,
    add: impl FnOnce(&mut Ui),
) {
    let (_, scale) = liquid::layer(ctx);
    let shown = Area::new(Id::unique(id))
        // The page rises into place as it comes in (and sinks as it leaves), a few points, with the grow of the layer.
        .anchor(
            Align2::CENTER_CENTER,
            Vec2::new(0.0, ((1.0 - scale) / 0.04).clamp(0.0, 1.5) * 14.0),
        )
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.multiply_opacity(opacity);
            if !active {
                ui.disable();
            }
            // The shadow, face and double frame go behind the content (see `look::panel_frame`).
            look::panel_frame(ui, width, 24.0, add);
        });
    // The panel is centred, so it scales about the screen's centre.
    let centre = ctx.content_rect().center();
    ctx.set_transform_layer(
        shown.response.layer_id,
        TSTransform::new(centre.to_vec2() * (1.0 - scale), scale),
    );
    // Pages are drawn in the order of the morph, so the newest one is on top.
    ctx.move_to_top(shown.response.layer_id);
}

/// The mark, the name over an ember ornament rule, and the tagline. It sits at the top of the panel.
pub(super) fn header(ui: &mut Ui) {
    // The horizontal lockup, then the ember ornament rule and the tagline.
    let (row, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), egui::Sense::hover());
    look::lockup_horizontal(ui.painter(), row, 48.0, 32.0, true);
    ui.add_space(theme::SPACE_XS);
    ui.vertical_centered(|ui| {
        let (ornament, _) =
            ui.allocate_exact_size(Vec2::new(theme::ORNAMENT_RULE_W, 2.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(ornament, 0.0, alpha(theme::EMBER, 1.0));
        ui.add_space(theme::SPACE_XS);
        ui.label(
            RichText::new(theme::TAGLINE)
                .size(theme::SIZE_CAPTION)
                .color(color(theme::FAINT)),
        );
    });
}

/// One chip in the sharp style: a chamfered plate, a muted fill in the family's hue, a lined border a few pixels in,
/// a bevel (a lit top line and a shaded foot) and an accent along the foot. The name is set in the serif with a
/// hard shadow. `selected` shows the current choice as a rule above the foot; hover brightens the plate.
fn chip(ui: &mut Ui, text: &str, fam: Family, selected: bool) -> egui::Response {
    chip_w(ui, text, fam, selected, None)
}

/// A chip of a given width (its text centred), or as wide as its text and padding when `width` is None.
fn chip_w(
    ui: &mut Ui,
    text: &str,
    fam: Family,
    selected: bool,
    width: Option<f32>,
) -> egui::Response {
    let font = body_font(theme::SIZE_BODY);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), color(fam.ink))
        .size()
        .x;
    let size = Vec2::new(width.unwrap_or(text_w + 2.0 * CHIP_PAD), CHIP_H);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hot =
        ui.ctx()
            .animate_bool_with_time(resp.id.with("hot"), resp.hovered() || selected, 0.12);
    let p = ui.painter();
    let c = CHIP_CHAMFER;
    // The muted fill: the family's hue dimmed into the shade, a little brighter on hover.
    look::chamfer_fill(p, rect, c, mix(theme::SHADE, fam.base, 0.34 + 0.14 * hot));
    // The lined border, inset so it reads as a second frame inside the bevel.
    look::chamfer_line(
        p,
        rect.shrink(3.0),
        (c - 2.0).max(1.0),
        Stroke::new(1.0_f32, alpha(fam.base, 0.45 + 0.25 * hot)),
    );
    // The bevel: a lit top line and a shaded foot, outlined in the family colour.
    look::bevel(p, rect, c, alpha(fam.base, 0.9), 0.28 + 0.22 * hot);
    // The accent along the foot, in the family's full colour.
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(rect.left() + c, rect.bottom() - 2.0),
            Pos2::new(rect.right() - c, rect.bottom()),
        ),
        0.0,
        color(fam.base),
    );
    if selected {
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left() + CHIP_PAD, rect.bottom() - 6.0),
                Pos2::new(rect.right() - CHIP_PAD, rect.bottom() - 4.0),
            ),
            0.0,
            color(fam.ink),
        );
    }
    look::shadowed_text(
        p,
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font,
        fam.ink,
        1.0,
    );
    if resp.hovered() {
        look::chamfer_line(
            p,
            rect.shrink(1.0),
            c,
            Stroke::new(1.0_f32, alpha(theme::CREAM, 0.6)),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The seed, the time of day and the season: three equal columns across the panel, each a small caption over a chip
/// that holds the value. The seed opens the seed page; the other two open their pickers. They are items 1 to 3 of
/// the page's cascade.
fn chips(ui: &mut Ui, menu: &mut Menu, seed: u64, cas: &Cascade) {
    let seed_fam = Family {
        base: theme::DUSK,
        ink: CHIP_INK,
    };
    let gap = theme::SPACE_S;
    let col = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
    let (time, season) = menu.clock;
    let seed_text = seed.to_string();
    let seed_text = if seed_text.len() > 11 {
        format!("{}…", &seed_text[..10])
    } else {
        seed_text
    };
    let items: [(&str, String, Family, Page); 3] = [
        ("SEED", seed_text, seed_fam, Page::Seed),
        (
            "TIME OF DAY",
            time.to_string(),
            period_family(time),
            Page::Time,
        ),
        (
            "SEASON",
            season.to_string(),
            season_family(season),
            Page::Season,
        ),
    ];
    let mut go = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (k, (cap, text, fam, page)) in items.into_iter().enumerate() {
            ui.allocate_ui_with_layout(
                Vec2::new(col, CHIP_H + 22.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    if reveal::element(ui, cas.at(k + 1), |ui| {
                        ui.label(
                            RichText::new(cap)
                                .font(look::display_font(theme::SIZE_CAPTION - 1.0))
                                .color(color(theme::MUTED)),
                        );
                        ui.add_space(2.0);
                        chip_w(ui, &text, fam, false, Some(col)).clicked()
                    }) {
                        go = Some(page);
                    }
                },
            );
        }
    });
    if let Some(page) = go {
        menu.go(page);
    }
}

/// Draw the pause family: the dimmed world, then each page of the morph bottom to top. Pages fade and grow in and
/// out, and a page that is leaving keeps drawing while it fades, so a change between them flows.
pub fn show(
    ctx: &Context,
    menu: &mut Menu,
    settings: &mut Settings,
    seed: u64,
    acts: &mut Vec<Act>,
) {
    liquid::clear_layer(ctx);
    let layers: Vec<Layer> = menu.morph.layers().to_vec();
    backdrop(ctx, &layers);
    // While one page replaces another, the morph runs from 0 (the old page) to 1 (the new one), by the two pages'
    // weights. One sheet moves between their rects. The old page's content fades in the first half, the new page's
    // content and its buttons come in after that, so the two never show at once.
    let leaving: f32 = layers
        .iter()
        .filter(|l| l.target < 1.0)
        .map(|l| l.value.clamp(0.0, 1.0))
        .sum();
    let morph = layers
        .iter()
        .find(|l| l.target >= 1.0)
        .map(|l| l.value.clamp(0.0, 1.0))
        .filter(|_| leaving > 0.002)
        .map(|w| (w / (w + leaving)).clamp(0.0, 1.0));
    for layer in layers {
        // The content's opacity, the layer's tint, and which glass it may draw (sheets, small pieces).
        let (opacity, tint, sheets, small) = match morph {
            None => (layer.opacity(), layer.opacity(), true, true),
            Some(p) if layer.target >= 1.0 => (
                layer.opacity() * terrane_core::noise::smoothstep(0.6, 1.0, p),
                1.0,
                true,
                p >= 0.6,
            ),
            Some(p) => (
                layer.opacity() * (1.0 - terrane_core::noise::smoothstep(0.0, 0.5, p)),
                layer.opacity(),
                false,
                false,
            ),
        };
        if opacity <= 0.002 {
            continue;
        }
        liquid::set_layer(ctx, tint, layer.scale());
        liquid::set_gate(ctx, sheets, small);
        liquid::set_morph(ctx, morph);
        let active = layer.active();
        // The page's own reveal: its items come in on the layer's progress (not its faded content opacity, which
        // already fades the whole panel).
        menu.page_reveal = layer.opacity();
        match layer.page {
            Page::Title => title::page(ctx, menu, acts, opacity, active),
            Page::Updates => versions::page(ctx, menu, opacity, active),
            Page::Credits => credits::page(ctx, menu, opacity, active),
            Page::Options => options::page(ctx, menu, settings, opacity, active),
            Page::Seed => seed_page(ctx, menu, opacity, active, acts),
            Page::Time => picker(ctx, menu, Picker::Time, opacity, active, acts),
            Page::Season => picker(ctx, menu, Picker::Season, opacity, active, acts),
            _ => pause_page(ctx, menu, seed, opacity, active, acts),
        }
    }
    liquid::clear_layer(ctx);
    // Ask for frames only while something here is still moving: the morph, or an options tab's rows coming in.
    if !menu.morph.settled() || menu.tab_reveal.moving() {
        ctx.request_repaint();
    }
}

fn pause_page(
    ctx: &Context,
    menu: &mut Menu,
    seed: u64,
    opacity: f32,
    active: bool,
    acts: &mut Vec<Act>,
) {
    // Items in order: the header (0), the three chips (1 to 3), then the buttons (4 to 8). Each comes in on its own beat
    // of the page's opening, so the page reads as a sequence rather than one flat fade.
    let cas = Cascade::new(menu.page_reveal, 9, RISE);
    panel(ctx, "pause_panel", PANEL_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), header);
        ui.add_space(theme::SPACE_M);
        chips(ui, menu, seed, &cas);
        ui.add_space(theme::SPACE_L);
        let w = ui.available_width();
        if reveal::element(ui, cas.at(4), |ui| {
            widgets::button(ui, "Resume", Tone::Primary, w, true, None).clicked()
        }) {
            acts.push(Act::Resume);
        }
        ui.add_space(theme::SPACE_GROUP);
        if reveal::element(ui, cas.at(5), |ui| {
            widgets::button(ui, "Options", Tone::Stone, w, true, None).clicked()
        }) {
            menu.options(Page::Pause);
        }
        ui.add_space(theme::SPACE_GROUP);
        if reveal::element(ui, cas.at(6), |ui| {
            widgets::button(ui, "Change seed", Tone::Stone, w, true, None).clicked()
        }) {
            menu.go(Page::Seed);
        }
        ui.add_space(theme::SPACE_GROUP);
        // Two buttons side by side. Both save first: Back to Title saves and goes to the title screen through the
        // morph, and Quit saves on the way out (the world thread flushes on shutdown).
        let half = (w - theme::SPACE_S) * 0.5;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::SPACE_S;
            if reveal::element(ui, cas.at(7), |ui| {
                widgets::button(ui, "Back to Title", Tone::Stone, half, true, None).clicked()
            }) {
                acts.push(Act::Save);
                menu.go(Page::Title);
            }
            if reveal::element(ui, cas.at(8), |ui| {
                widgets::button(ui, "Quit", Tone::Stone, half, true, None).clicked()
            }) {
                acts.push(Act::Quit);
            }
        });
        // Icon buttons under the buttons. Each grows on hover to show its label inside the face and pushes the one to
        // its right over, as in the launcher. The row is centred as it rests, so the left button never moves.
        ui.add_space(theme::SPACE_M);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::SPACE_S;
            let row_w = 2.0 * icons::ICON_SIDE + theme::SPACE_S;
            ui.add_space((ui.available_width() - row_w).max(0.0) * 0.5);
            if icons::icon_button_label(
                ui,
                Icon::Update,
                Some("Updates"),
                menu.hover_button == Some("Updates"),
            )
            .clicked()
            {
                menu.open_updates(Page::Pause);
            }
            if icons::icon_button_label(ui, Icon::Scroll, Some("Credits"), false).clicked() {
                menu.open_credits(Page::Pause);
            }
        });
    });
}

/// Which picker a page is.
#[derive(Clone, Copy)]
enum Picker {
    Time,
    Season,
}

/// A small picker: its choices as chips in their colours, two to a row, the current one underlined. A choice sets the
/// sky clock or the season at once, and returns to the pause page.
fn picker(
    ctx: &Context,
    menu: &mut Menu,
    which: Picker,
    opacity: f32,
    active: bool,
    acts: &mut Vec<Act>,
) {
    let (id, title, options, current, fam): (&str, &str, &[&str], &str, fn(&str) -> Family) =
        match which {
            Picker::Time => (
                "time_panel",
                "Time of day",
                &PERIODS,
                menu.clock.0,
                period_family,
            ),
            Picker::Season => (
                "season_panel",
                "Season",
                &SEASONS,
                menu.clock.1,
                season_family,
            ),
        };
    // Items: the header (0), the title (1), each choice in order (2 on), the caption, then Back.
    let cas = Cascade::new(menu.page_reveal, options.len() + 4, RISE);
    panel(ctx, id, PANEL_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), header);
        ui.add_space(theme::SPACE_M);
        ui.vertical_centered(|ui| {
            reveal::element(ui, cas.at(1), |ui| {
                ui.label(
                    RichText::new(title.to_uppercase())
                        .font(look::display_font(theme::SIZE_BODY))
                        .color(color(theme::EMBER)),
                );
                ui.label(
                    RichText::new(format!("Now: {current}"))
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::MUTED)),
                );
            });
            ui.add_space(theme::SPACE_S);
            let col = ((ui.available_width() - theme::SPACE_S) / 2.0).floor();
            for row in options.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = theme::SPACE_S;
                    for o in row {
                        let k = options.iter().position(|x| x == o).unwrap_or(0) + 2;
                        if reveal::element(ui, cas.at(k), |ui| {
                            chip_w(ui, o, fam(o), *o == current, Some(col)).clicked()
                        }) {
                            match which {
                                Picker::Time => {
                                    if let Some((_, hour)) =
                                        orvale_core::seasons::CHOICES.iter().find(|c| c.0 == *o)
                                    {
                                        acts.push(Act::SetTime(*hour));
                                    }
                                }
                                Picker::Season => {
                                    if let Some(i) = SEASONS.iter().position(|s| s == o) {
                                        acts.push(Act::SetSeason(i as u32));
                                    }
                                }
                            }
                            menu.go(Page::Pause);
                        }
                    }
                });
                ui.add_space(theme::SPACE_S);
            }
        });
        ui.add_space(theme::SPACE_S);
        ui.vertical_centered(|ui| {
            reveal::element(ui, cas.at(options.len() + 2), |ui| {
                ui.label(
                    RichText::new("Changes the sky at once.")
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::FAINT)),
                );
            });
        });
        ui.add_space(theme::SPACE_GROUP);
        let w = ui.available_width();
        if reveal::element(ui, cas.at(options.len() + 3), |ui| {
            widgets::button(ui, "Back", Tone::Stone, w, true, None).clicked()
        }) {
            menu.go(Page::Pause);
        }
    });
}

fn seed_page(ctx: &Context, menu: &mut Menu, opacity: f32, active: bool, acts: &mut Vec<Act>) {
    // Items: the header (0), the title (1), the field and dice (2), the hint (3), then Use and Back (4, 5).
    let cas = Cascade::new(menu.page_reveal, 6, RISE);
    panel(ctx, "seed_panel", PANEL_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), header);
        ui.add_space(theme::SPACE_SECTION);
        ui.vertical_centered(|ui| {
            reveal::element(ui, cas.at(1), |ui| {
                ui.label(
                    RichText::new("WORLD SEED")
                        .font(look::display_font(theme::SIZE_BODY))
                        .color(color(theme::EMBER)),
                );
                ui.label(
                    RichText::new(
                        "A number, or a few words. The same seed always makes the same world.",
                    )
                    .size(theme::SIZE_CAPTION)
                    .color(color(theme::MUTED)),
                );
            });
        });
        ui.add_space(theme::SPACE_GROUP);
        // The field and the dice side by side. The field is a carved well that lights its edge while it has the
        // keyboard; the dice picks a random seed straight away.
        let mut field_resp = None;
        let full = ui.available_width();
        reveal::element(ui, cas.at(2), |ui| {
            let row_h = theme::LIFT + icons::ICON_SIDE + theme::SHADOW_STEP;
            ui.allocate_ui_with_layout(
                Vec2::new(full, row_h),
                egui::Layout::left_to_right(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = theme::SPACE_S;
                    let dice_w = icons::ICON_SIDE;
                    let field_w = full - dice_w - theme::SPACE_S;
                    let id = egui::Id::new("seed_field");
                    let focused = ui.ctx().memory(|m| m.has_focus(id));
                    // A sunk, bevelled well the height of the dice button beside it, with the text centred in it.
                    let slot =
                        Vec2::new(field_w, theme::LIFT + icons::ICON_SIDE + theme::SHADOW_STEP);
                    let (slot_rect, _) = ui.allocate_exact_size(slot, egui::Sense::hover());
                    let well = Rect::from_min_size(
                        slot_rect.min + Vec2::new(0.0, theme::LIFT),
                        Vec2::new(field_w, icons::ICON_SIDE),
                    );
                    let p = ui.painter();
                    look::chamfer_fill(
                        p,
                        well,
                        theme::BUTTON_CHAMFER,
                        alpha(theme::SHADE, if liquid::on(ui.ctx()) { 0.7 } else { 1.0 }),
                    );
                    // The bevel is reversed for a well: a shaded top edge and a lit lower lip.
                    look::bevel(
                        p,
                        well,
                        theme::BUTTON_CHAMFER,
                        if focused {
                            color(theme::EMBER)
                        } else {
                            color(theme::STROKE)
                        },
                        if focused { 0.5 } else { 0.22 },
                    );
                    if focused {
                        look::chamfer_line(
                            p,
                            well.shrink(1.0),
                            theme::BUTTON_CHAMFER,
                            Stroke::new(1.0_f32, alpha(theme::EMBER, 0.8)),
                        );
                    }
                    let out = ui.put(
                        well.shrink2(Vec2::new(14.0, 0.0)),
                        egui::TextEdit::singleline(&mut menu.seed_text)
                            .id(id)
                            .hint_text(RichText::new("Random").color(color(theme::FAINT)))
                            .font(egui::FontId::proportional(theme::SIZE_BODY + 3.0))
                            .text_color(color(theme::CREAM))
                            .horizontal_align(egui::Align::Center)
                            .vertical_align(egui::Align::Center)
                            .frame(egui::Frame::NONE),
                    );
                    field_resp = Some(out);
                    // The dice sits flush with the panel's right edge, the same edge as the buttons below.
                    let at = egui::Rect::from_min_size(
                        egui::pos2(ui.max_rect().right() - dice_w, slot_rect.top()),
                        Vec2::new(dice_w, row_h),
                    );
                    let dice = ui
                        .scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                            icons::icon_button(ui, Icon::Dice).on_hover_text("A random seed")
                        })
                        .inner;
                    if dice.clicked() {
                        acts.push(Act::RandomSeed);
                    }
                },
            );
        });
        let field = field_resp.unwrap_or_else(|| ui.label(""));
        if menu.focus_seed {
            field.request_focus();
            menu.focus_seed = false;
        }
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        // What the text will make, so nothing is a surprise.
        ui.add_space(theme::SPACE_XS);
        ui.vertical_centered(|ui| {
            reveal::element(ui, cas.at(3), |ui| {
                let text = menu.seed_text.trim();
                let hint = if text.is_empty() {
                    "Empty makes a random world.".to_string()
                } else if text.parse::<i64>().is_ok() {
                    format!("Seed {text}.")
                } else {
                    "Words are turned into a number seed.".to_string()
                };
                ui.label(
                    RichText::new(hint)
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::FAINT)),
                );
            });
        });
        ui.add_space(theme::SPACE_GROUP);
        let w = ui.available_width();
        let use_seed = reveal::element(ui, cas.at(4), |ui| {
            widgets::button(ui, "Use this seed", Tone::Primary, w, true, None).clicked()
        });
        if use_seed || entered {
            acts.push(Act::UseSeed(menu.seed_text.clone()));
        }
        ui.add_space(theme::SPACE_GROUP);
        if reveal::element(ui, cas.at(5), |ui| {
            widgets::button(ui, "Back", Tone::Stone, w, true, None).clicked()
        }) {
            menu.escape();
        }
    });
}
