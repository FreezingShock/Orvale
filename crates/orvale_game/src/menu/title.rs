//! The title screen: the sunset over the spawn plaza, the logo mark, the wordmark with a stepped shadow, and
//! three stone buttons on a raised panel.
use super::icons::{self, Icon};
use super::liquid;
use super::look::{self, alpha, body_font, color, sunset};
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::{Align2, Color32, Context, Pos2, Rect, Sense, Stroke, Vec2};
use orvale_core::{theme, version};
use terrane_ui::motion;
use terrane_ui::reveal::{self, Cascade};

/// Where the horizon sits on the screen, as a fraction of the height.
const HORIZON: f32 = 0.60;
/// The tint over the panorama on the title screen in glass. It is light and not blurred, so the spawn view
/// stays sharp and reads through it.
const PANORAMA_TOP: liquid::Tint = ([0x1E, 0x22, 0x33], 0.10);
const PANORAMA_BOTTOM: liquid::Tint = (theme::EMBER_SOFT, 0.18);
/// The intro: when each part of the opening starts, in seconds from the title coming up. The wordmark, the
/// subtitle and the buttons all start at once, so the whole opening lands in well under a second. Each group
/// keeps a short stagger inside it: the letters, the three buttons.
const TYPE_START: f32 = 0.0;
/// Seconds between two letters of the wordmark.
const TYPE_STEP: f32 = 0.05;
/// The rule grows out from the middle of the wordmark as its last letters land.
const RULE_START: f32 = 0.15;
const RULE_TIME: f32 = 0.35;
/// The subtitle rises in with the buttons.
const TAG_START: f32 = 0.0;
const TAG_TIME: f32 = 0.4;
/// The three buttons come in together, each a beat after the one before (see `reveal::Cascade`).
const BUTTONS_START: f32 = 0.0;
const BUTTONS_TIME: f32 = 0.45;
const WORD: &str = "ORVALE";
/// The version plate's colours, the same as the launcher's: gold number, gray dot, lifted gray commit id.
const VERSION_NUMBER: theme::Rgb = theme::EMBER;
const VERSION_ID: theme::Rgb = [0x9A, 0xA0, 0xB6];
const VERSION_DOT: theme::Rgb = [0x80, 0x84, 0x9A];
const PLATE_H: f32 = 30.0;
const PLATE_PAD: f32 = 12.0;
/// How much of the sunset covers the panorama in stone (0 is none, 1 is all).
const PANORAMA_STONE: f32 = 0.38;
/// The width of the stacked buttons.
const BUTTON_WIDTH: f32 = 300.0;
/// The padding between the button panel's frame and its buttons.
const PANEL_PAD: f32 = 24.0;

/// The title as a layer of the menu morph (see `pause::show`): its content sits over the panorama and fades and
/// grows with the layer. Clicking the version plate opens the Versions cards.
pub fn page(ctx: &Context, menu: &mut Menu, acts: &mut Vec<Act>, opacity: f32, active: bool) {
    let screen = ctx.content_rect();
    let shown = egui::Area::new(egui::Id::unique("title_page"))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_clip_rect(screen);
            ui.multiply_opacity(opacity);
            if !active {
                ui.disable();
            }
            ui.scope_builder(egui::UiBuilder::new().max_rect(screen), |ui| {
                content(ui, menu, acts, screen);
            });
        });
    // The title scales about the screen's centre, as the pause panels do.
    let (_, scale) = liquid::layer(ctx);
    ctx.set_transform_layer(
        shown.response.layer_id,
        egui::emath::TSTransform::new(screen.center().to_vec2() * (1.0 - scale), scale),
    );
    ctx.move_to_top(shown.response.layer_id);
}

/// The panorama over the whole screen, at `opacity`. It sits behind the morph's pages.
pub fn backdrop(ctx: &Context, opacity: f32) {
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("title_panorama"))
        .fixed_pos(screen.min)
        .order(egui::Order::Background)
        .interactable(false)
        .show(ctx, |ui| {
            ui.multiply_opacity(opacity);
            ui.set_min_size(screen.size());
            panorama(ui, screen);
        });
}

/// The title's content over `rect`: the mark, the wordmark, the tagline, the buttons and the version plate.
fn content(ui: &mut egui::Ui, menu: &mut Menu, acts: &mut Vec<Act>, rect: Rect) {
    let intro = menu.intro;
    let h = rect.height();
    ui.vertical_centered(|ui| {
        ui.add_space(h * 0.06);
        let (mark, _) = ui.allocate_exact_size(Vec2::splat(132.0), Sense::hover());
        look::logo_mark(ui.painter(), mark);
        ui.add_space(12.0);
        // The wordmark types in one letter at a time, then the short ember rule grows out from its middle.
        let (word, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.0), Sense::hover());
        typed_word(ui, word, intro);
        let (ornament, _) =
            ui.allocate_exact_size(Vec2::new(theme::ORNAMENT_RULE_W * 2.0, 4.0), Sense::hover());
        let grow = motion::out_cubic((intro - RULE_START) / RULE_TIME);
        let rule = Rect::from_center_size(
            ornament.center(),
            Vec2::new(ornament.width() * grow, ornament.height()),
        );
        if rule.width() >= 0.5 {
            let p = ui.painter();
            p.rect_filled(
                rule.translate(Vec2::new(0.0, 3.0)),
                0.0,
                color(theme::SHADE),
            );
            p.rect_filled(rule, 0.0, color(theme::EMBER));
        }
        ui.add_space(10.0);
        // The subtitle rises into place and fades in once the rule has grown.
        let (tag, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), theme::SIZE_BODY * 1.6),
            Sense::hover(),
        );
        let slide = motion::out_cubic((intro - TAG_START) / TAG_TIME);
        let at = tag.center() + Vec2::new(0.0, (1.0 - slide) * 12.0);
        let font = body_font(theme::SIZE_BODY);
        // A dark halo around the words, so the pale text reads against the bright sky.
        let p = ui.painter();
        // A soft glass plate behind the line as well, so it reads over the trees and not only over the sky.
        let words = p.layout_no_wrap(
            theme::TAGLINE.to_string(),
            font.clone(),
            alpha(theme::CREAM, 1.0),
        );
        let plate_rect = Rect::from_center_size(at, words.size() + Vec2::new(28.0, 10.0));
        p.rect_filled(plate_rect, 9.0, alpha(theme::SHADE, 0.5 * slide));
        let halo = alpha(theme::SHADE, 0.9 * slide);
        for d in [
            Vec2::new(-1.5, 0.0),
            Vec2::new(1.5, 0.0),
            Vec2::new(0.0, -1.5),
            Vec2::new(0.0, 1.5),
            Vec2::new(1.0, 1.0),
        ] {
            p.text(
                at + d,
                Align2::CENTER_CENTER,
                theme::TAGLINE,
                font.clone(),
                halo,
            );
        }
        p.text(
            at,
            Align2::CENTER_CENTER,
            theme::TAGLINE,
            font,
            alpha(theme::CREAM, slide),
        );
        if intro < BUTTONS_START + BUTTONS_TIME {
            ui.ctx().request_repaint();
        }
        ui.add_space(h * 0.14);
        // Three buttons, each with its lift and shadow, then the gaps and the panel padding.
        let slot = theme::LIFT + theme::BUTTON_HEIGHT + theme::SHADOW_STEP;
        let panel = Vec2::new(
            BUTTON_WIDTH + 2.0 * PANEL_PAD,
            4.0 * slot + 3.0 * theme::SPACE_S + 2.0 * PANEL_PAD,
        );
        // The four buttons come in one after another, each with its icon, once the subtitle has arrived.
        let cas = Cascade::new(
            ((intro - BUTTONS_START) / BUTTONS_TIME).clamp(0.0, 1.0),
            4,
            reveal::RISE,
        );
        look::panel_box(ui, panel, PANEL_PAD, |ui| {
            let play = reveal::element(ui, cas.at(0), |ui| {
                let play = widgets::button_lead(
                    ui,
                    "Play",
                    Tone::Primary,
                    BUTTON_WIDTH,
                    true,
                    None,
                    widgets::ICON_LEAD,
                );
                button_icon(
                    ui.painter(),
                    widgets::face_rect(&play),
                    Icon::Play,
                    theme::SHADE,
                );
                play
            });
            if play.clicked() {
                // Scripted runs keep the old straight-in Play (the GPU check scripts click it to start a world);
                // TERRANE_PLAY_WORLDS=1 brings the world list back for a script that tests it.
                let scripted = std::env::var_os("TERRANE_INPUT").is_some()
                    && std::env::var_os("TERRANE_PLAY_WORLDS").is_none();
                if scripted {
                    acts.push(Act::Resume);
                } else {
                    menu.open_worlds();
                }
            }
            ui.add_space(theme::SPACE_S);
            let force = (menu.hover_button == Some("Options")).then_some(widgets::State::Hover);
            let options = reveal::element(ui, cas.at(1), |ui| {
                let options = widgets::button_lead(
                    ui,
                    "Options",
                    Tone::Stone,
                    BUTTON_WIDTH,
                    true,
                    force,
                    widgets::ICON_LEAD,
                );
                button_icon(
                    ui.painter(),
                    widgets::face_rect(&options).translate(Vec2::splat(1.5)),
                    Icon::Sliders,
                    theme::SHADE,
                );
                button_icon(
                    ui.painter(),
                    widgets::face_rect(&options),
                    Icon::Sliders,
                    theme::EMBER,
                );
                options
            });
            if options.clicked() {
                menu.options(Page::Title);
            }
            ui.add_space(theme::SPACE_S);
            let force = (menu.hover_button == Some("Updates")).then_some(widgets::State::Hover);
            let updates = reveal::element(ui, cas.at(2), |ui| {
                let updates = widgets::button_lead(
                    ui,
                    "Updates",
                    Tone::Stone,
                    BUTTON_WIDTH,
                    true,
                    force,
                    widgets::ICON_LEAD,
                );
                button_icon(
                    ui.painter(),
                    widgets::face_rect(&updates).translate(Vec2::splat(1.5)),
                    Icon::Update,
                    theme::SHADE,
                );
                button_icon(
                    ui.painter(),
                    widgets::face_rect(&updates),
                    Icon::Update,
                    theme::EMBER,
                );
                updates
            });
            if updates.clicked() {
                menu.open_versions();
            }
            ui.add_space(theme::SPACE_S);
            let quit = reveal::element(ui, cas.at(3), |ui| {
                let quit = widgets::button_lead(
                    ui,
                    "Quit",
                    Tone::Stone,
                    BUTTON_WIDTH,
                    true,
                    None,
                    widgets::ICON_LEAD,
                );
                button_icon(
                    ui.painter(),
                    widgets::face_rect(&quit).translate(Vec2::splat(1.5)),
                    Icon::Cross,
                    theme::SHADE,
                );
                button_icon(
                    ui.painter(),
                    widgets::face_rect(&quit),
                    Icon::Cross,
                    theme::EMBER,
                );
                quit
            });
            if quit.clicked() {
                acts.push(Act::Quit);
            }
        });
    });
    version_plate(ui, rect, menu);
    icon_column(ui, rect, menu);
}

/// The icon-only buttons, stacked in the bottom right corner. Each one opens its own screen, so they stay out of the
/// button panel and clear of the version plate.
fn icon_column(ui: &mut egui::Ui, rect: Rect, menu: &mut Menu) {
    const SIDE: f32 = 44.0;
    const MARGIN: f32 = 24.0;
    let slot_h = theme::LIFT + SIDE + theme::SHADOW_STEP;
    let column = Rect::from_min_size(
        Pos2::new(
            rect.right() - MARGIN - SIDE,
            rect.bottom() - MARGIN - slot_h,
        ),
        Vec2::new(SIDE, slot_h),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
        if icons::icon_button(ui, Icon::Scroll).clicked() {
            menu.open_credits(Page::Title);
        }
    });
}

/// The panorama behind the title. In liquid glass it is a light tint with no blur, so the spawn view stays
/// sharp; only the button panel blurs what is behind it. In stone it is the sunset.
fn panorama(ui: &egui::Ui, rect: Rect) {
    if liquid::on(ui.ctx()) {
        tint(ui.painter(), rect, PANORAMA_TOP, PANORAMA_BOTTOM);
    } else {
        sunset(ui.painter(), rect, HORIZON, PANORAMA_STONE);
    }
}

/// A vertical gradient of two tints over `rect`, drawn as one mesh. Nothing is blurred.
fn tint(painter: &egui::Painter, rect: Rect, top: liquid::Tint, bottom: liquid::Tint) {
    let rgba = |(c, a): liquid::Tint| {
        Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * 255.0).round() as u8)
    };
    let (t, b) = (rgba(top), rgba(bottom));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), t);
    mesh.colored_vertex(rect.right_top(), t);
    mesh.colored_vertex(rect.right_bottom(), b);
    mesh.colored_vertex(rect.left_bottom(), b);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// The wordmark as far as the intro has typed it. The whole word is measured first, so the letters that are
/// there keep their places while the rest arrive, and a caret blinks after the last one.
fn typed_word(ui: &egui::Ui, word: Rect, intro: f32) {
    let font = look::display_font(theme::SIZE_TITLE);
    let count = WORD.chars().count();
    let typed = ((intro - TYPE_START) / TYPE_STEP)
        .floor()
        .clamp(0.0, count as f32) as usize;
    let shown: String = WORD.chars().take(typed).collect();
    let width = |text: &str| {
        ui.fonts_mut(|f| {
            f.layout_no_wrap(text.to_owned(), font.clone(), color(theme::CREAM))
                .size()
                .x
        })
    };
    let left = word.center().x - width(WORD) / 2.0;
    let painter = ui.painter();
    if typed > 0 {
        look::shadowed_text(
            painter,
            Pos2::new(left, word.center().y),
            Align2::LEFT_CENTER,
            &shown,
            font.clone(),
            theme::CREAM,
            5.0,
        );
    }
    if typed < count {
        // The caret blinks twice a second while the word is still typing.
        if ((intro * 2.0).floor() as i32) % 2 == 0 {
            let cap = theme::SIZE_TITLE * 0.72;
            let x = left + width(&shown) + 4.0;
            let caret = Rect::from_center_size(Pos2::new(x, word.center().y), Vec2::new(4.0, cap));
            painter.rect_filled(caret, 0.0, color(theme::EMBER));
        }
    }
}

/// The version in the bottom-left corner, in the launcher's colours: the number in gold, a gray dot, and the
/// commit id in lifted gray. It sits on a glass sheet in glass, and on a stone plate in stone.
/// The version plate in the bottom left. Clicking it opens the Versions cards.
fn version_plate(ui: &mut egui::Ui, rect: Rect, menu: &mut Menu) {
    let ctx = ui.ctx().clone();
    let font = body_font(theme::SIZE_CAPTION);
    let version = version::label();
    let mut pieces = Vec::new();
    for (i, part) in version.split('·').enumerate() {
        if i > 0 {
            pieces.push(layout(ui, "·", &font, VERSION_DOT));
        }
        let ink = if i == 0 { VERSION_NUMBER } else { VERSION_ID };
        pieces.push(layout(ui, part, &font, ink));
    }
    let width: f32 = pieces.iter().map(|g| g.size().x).sum();
    let plate = Rect::from_min_size(
        Pos2::new(rect.left() + 18.0, rect.bottom() - 14.0 - PLATE_H),
        Vec2::new(width + 2.0 * PLATE_PAD, PLATE_H),
    );
    let hit = ui.interact(plate, egui::Id::unique("version_plate"), Sense::click());
    if hit.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if hit.clicked() {
        menu.open_versions();
    }
    if liquid::on(&ctx) {
        liquid::sheet(&ctx, plate);
    } else {
        let painter = ui.painter();
        painter.rect_filled(
            plate.translate(Vec2::new(0.0, 2.0)),
            3.0,
            color(theme::SHADE),
        );
        painter.rect_filled(plate, 3.0, color(theme::PANEL));
        painter.rect_stroke(
            plate,
            3.0,
            Stroke::new(1.0_f32, color(theme::STROKE)),
            egui::StrokeKind::Inside,
        );
    }
    let painter = ui.painter();
    let mut x = plate.left() + PLATE_PAD;
    for galley in pieces {
        let size = galley.size();
        painter.galley(
            Pos2::new(x, plate.center().y - size.y / 2.0),
            galley,
            color(VERSION_ID),
        );
        x += size.x;
    }
}

/// One piece of the version text, laid out in `ink`.
fn layout(
    ui: &egui::Ui,
    text: &str,
    font: &egui::FontId,
    ink: theme::Rgb,
) -> std::sync::Arc<egui::Galley> {
    ui.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font.clone(), color(ink)))
}

/// Draw `icon` at the left of a title button's face, centred on its height, so it reads before the label.
fn button_icon(painter: &egui::Painter, button: Rect, icon: Icon, ink: theme::Rgb) {
    let at = Pos2::new(button.left() + icons::ICON_X, button.center().y);
    icons::draw_icon(painter, at, icon, ink, 1.0);
}
