//! The pause menu (Esc) and the seed prompt. They are stone panels over the dimmed world, or liquid glass. The pages share one morph (see `morph`): each is a layer that fades and scales in and
//! out, so a change between them flows instead of cutting.
use super::credits;
use super::icons::{self, Icon};
use super::liquid;
use super::look::{self, alpha, color};
use super::morph::Layer;
use super::options;
use super::sky_rows;
use super::title;
use super::versions;
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::emath::TSTransform;
use egui::{Align2, Area, Context, Id, Order, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use orvale_core::settings::Settings;
use orvale_core::theme;
use terrane_ui::motion;
use terrane_ui::reveal::{self, Cascade, RISE};

/// Wide enough that the tagline sits on one line at caption size.
const PANEL_WIDTH: f32 = 420.0;
/// The pause page is wider: its sky picker has a name and six icons to a row.
const PAUSE_WIDTH: f32 = 500.0;
/// How much of the dim and blur lifts off the world while the sky picker is in use.
const PEEK: f32 = 0.88;

/// The backdrop behind the morph. While a title layer is showing (or leaving), the title's panorama is drawn and
/// the dim fades in as it goes; otherwise the world is dimmed, as the pause menu always has.
fn backdrop(ctx: &Context, layers: &[Layer], peek: f32) {
    let title = layers
        .iter()
        .filter(|l| l.page == Page::Title)
        .map(Layer::opacity)
        .fold(0.0_f32, f32::max);
    if title > 0.002 {
        title::backdrop(ctx, title);
    }
    let dim = (1.0 - title) * (1.0 - PEEK * peek);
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
    lockup(ui);
    ui.add_space(theme::SPACE_XS);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(theme::TAGLINE)
                .size(theme::SIZE_CAPTION)
                .color(color(theme::FAINT)),
        );
    });
}

/// The horizontal lockup over the ember ornament rule.
fn lockup(ui: &mut Ui) {
    let (row, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), egui::Sense::hover());
    look::lockup_horizontal(ui.painter(), row, 48.0, 32.0, true);
    ui.add_space(theme::SPACE_XS);
    ui.vertical_centered(|ui| {
        let (ornament, _) =
            ui.allocate_exact_size(Vec2::new(theme::ORNAMENT_RULE_W, 2.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(ornament, 0.0, alpha(theme::EMBER, 1.0));
    });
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
    // The peek eases both ways, and lets go as soon as another page comes up.
    let to = if menu.page == Page::Pause {
        menu.sky_peek_to
    } else {
        0.0
    };
    let dt = ctx.input(|i| i.stable_dt).min(0.05);
    menu.sky_peek += (to - menu.sky_peek) * (1.0 - (-dt * 9.0).exp());
    if (menu.sky_peek - to).abs() < 0.004 {
        menu.sky_peek = to;
    } else {
        ctx.request_repaint();
    }
    backdrop(ctx, &layers, motion::smooth(menu.sky_peek));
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
            Page::Worlds => super::worlds::list_page(ctx, menu, opacity, active, acts),
            Page::NewWorld => super::worlds::new_page(ctx, menu, opacity, active, acts),
            Page::Seed => seed_page(ctx, menu, opacity, active, acts),
            _ => pause_page(ctx, menu, seed, opacity, active, acts),
        }
    }
    liquid::clear_layer(ctx);
    // Ask for frames only while something here is still moving: the morph, or an options tab's rows coming in.
    if !menu.morph.settled() || menu.tab_reveal.moving() {
        ctx.request_repaint();
    }
}

/// A line that names the part below it: small caps, then a hairline to the panel's edge.
fn section(ui: &mut Ui, text: &str) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    let p = ui.painter();
    let word = p.text(
        r.left_center() + Vec2::new(2.0, 0.0),
        Align2::LEFT_CENTER,
        text.to_uppercase(),
        look::display_font(theme::SIZE_CAPTION),
        color(theme::EMBER),
    );
    p.line_segment(
        [
            Pos2::new(word.right() + 12.0, r.center().y),
            Pos2::new(r.right(), r.center().y),
        ],
        Stroke::new(1.0_f32, alpha(theme::STROKE, 0.45)),
    );
}

/// The pause page, in the order it is used: back to the game, the two places a player goes from here, the sky, then the
/// ways out. The seed, the updates and the credits are icons at the foot: rare, and one of them replaces the world.
fn pause_page(
    ctx: &Context,
    menu: &mut Menu,
    seed: u64,
    opacity: f32,
    active: bool,
    acts: &mut Vec<Act>,
) {
    // The lockup (0), Resume (1), the pair under it (2), the sky's heading (3) and rows (4 to 6), the ways out (7), the
    // icons (8). Each comes in on its own beat of the page's opening.
    let cas = Cascade::new(menu.page_reveal, 9, RISE);
    panel(ctx, "pause_panel", PAUSE_WIDTH, opacity, active, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        reveal::element(ui, cas.at(0), lockup);
        ui.add_space(theme::SPACE_M);
        let w = ui.available_width();
        if reveal::element(ui, cas.at(1), |ui| {
            widgets::button(ui, "Resume", Tone::Primary, w, true, None).clicked()
        }) {
            acts.push(Act::Resume);
        }
        ui.add_space(theme::SPACE_S);
        let (options, book) =
            reveal::element(ui, cas.at(2), |ui| pair(ui, "Options", "Hearthbook"));
        if options {
            menu.options(Page::Pause);
        }
        if book {
            acts.push(Act::OpenBook);
        }
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(3), |ui| section(ui, "Sky"));
        ui.add_space(theme::SPACE_S);
        sky_rows::show(ui, menu, acts, &cas, 4);
        ui.add_space(theme::SPACE_L);
        // Both save first: Back to Title saves and goes to the title screen through the morph, and Quit saves on the
        // way out (the world thread flushes on shutdown).
        let (title, quit) = reveal::element(ui, cas.at(7), |ui| pair(ui, "Back to Title", "Quit"));
        if title {
            acts.push(Act::Save);
            menu.go(Page::Title);
        }
        if quit {
            acts.push(Act::Quit);
        }
        // Icon buttons at the foot. Each grows on hover to show its label inside the face and pushes the ones to its
        // right over, as in the launcher. The row is centred as it rests, so the left button never moves.
        ui.add_space(theme::SPACE_S);
        reveal::element(ui, cas.at(8), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = theme::SPACE_S;
                let row_w = 3.0 * icons::ICON_SIDE + 2.0 * theme::SPACE_S;
                ui.add_space((ui.available_width() - row_w).max(0.0) * 0.5);
                let seed_label = format!("Seed {}", short_seed(seed));
                if icons::icon_button_label(ui, Icon::World, Some(&seed_label), false).clicked() {
                    menu.go(Page::Seed);
                }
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
    });
}

/// Two stone buttons side by side across the panel. Returns which were clicked.
fn pair(ui: &mut Ui, left: &str, right: &str) -> (bool, bool) {
    let half = (ui.available_width() - theme::SPACE_S) * 0.5;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::SPACE_S;
        let a = widgets::button(ui, left, Tone::Stone, half, true, None).clicked();
        let b = widgets::button(ui, right, Tone::Stone, half, true, None).clicked();
        (a, b)
    })
    .inner
}

/// A seed cut to its first ten digits when it is longer than a label has room for.
fn short_seed(seed: u64) -> String {
    let s = seed.to_string();
    if s.len() > 11 {
        format!("{}…", &s[..10])
    } else {
        s
    }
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
                    let id = egui::Id::unique("seed_field");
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
                            .align(egui::Align2::CENTER_CENTER)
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
