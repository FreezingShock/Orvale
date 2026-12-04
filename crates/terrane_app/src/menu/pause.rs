//! The pause menu (Esc) and the seed prompt: a stone panel over the dimmed world.
use super::liquid;
use super::look::{self, alpha, body_font, color};
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::{Align2, Context, Id, Margin, Order, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use orvale::theme;

/// Wide enough that the tagline sits on one line at caption size.
const PANEL_WIDTH: f32 = 420.0;

/// The dimmed world behind the panel.
fn backdrop(ctx: &Context) {
    if liquid::on(ctx) {
        liquid::scrim(ctx, liquid::DIM_TOP, liquid::DIM_BOTTOM);
        return;
    }
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| look::dim(ui.painter(), ui.max_rect(), 0.82));
}

/// A stone panel of `PANEL_WIDTH`, centred on the screen. The panel is a flat `PANEL` fill with its
/// corners cut at 45 degrees. An outer 1 px `STROKE` line runs round it, and an inner 1 px `RULE`
/// line sits `PANEL_FRAME_INSET` in.
fn panel(ctx: &Context, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::Area::new(Id::new(id))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            // The shadow, face and double frame go behind the content (see `look::panel_frame`).
            look::panel_frame(ui, PANEL_WIDTH, 24.0, add);
        });
}

/// The mark, the name over an ember ornament rule, and the tagline. It sits at the top of the panel.
fn header(ui: &mut Ui) {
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

/// A 1 px `RULE` line across the panel, with `SPACE_SECTION` on each side.
fn section_break(ui: &mut Ui) {
    ui.add_space(theme::SPACE_SECTION);
    look::rule(ui, theme::RULE);
    ui.add_space(theme::SPACE_SECTION);
}

/// The time of day and the season on the pause chips. The sky does not expose its clock yet, so these are fixed
/// until it does: the village is always in autumn, and the sunset palette is always on.
const STUB_TIME: &str = "Dusk";
const STUB_SEASON: &str = "Autumn";
/// The height of a chip, and its side padding.
const CHIP_H: f32 = 26.0;
const CHIP_PAD: f32 = 14.0;

/// The seed, the time and the season as chips in one row, centred. In glass each is a glass sheet; in stone each
/// is a chamfered stone tile.
fn chips(ui: &mut Ui, labels: &[String]) {
    let font = body_font(theme::SIZE_CAPTION);
    let galleys: Vec<_> = labels
        .iter()
        .map(|text| ui.fonts(|f| f.layout_no_wrap(text.clone(), font.clone(), color(theme::CREAM))))
        .collect();
    let widths: Vec<f32> = galleys
        .iter()
        .map(|g| g.size().x + 2.0 * CHIP_PAD)
        .collect();
    let gap = theme::SPACE_S;
    let total: f32 = widths.iter().sum::<f32>() + gap * (widths.len().max(1) - 1) as f32;
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), CHIP_H), Sense::hover());
    let ctx = ui.ctx().clone();
    let mut x = row.center().x - total / 2.0;
    for (galley, w) in galleys.into_iter().zip(widths) {
        let chip = Rect::from_min_size(Pos2::new(x, row.top()), Vec2::new(w, CHIP_H));
        if liquid::on(&ctx) {
            liquid::sheet(&ctx, chip);
        } else {
            let painter = ui.painter();
            look::chamfer_fill(painter, chip, 4.0, color(theme::SHADE));
            look::chamfer_line(
                painter,
                chip,
                4.0,
                Stroke::new(1.0_f32, color(theme::STROKE)),
            );
        }
        let size = galley.size();
        ui.painter().galley(
            Pos2::new(
                chip.center().x - size.x / 2.0,
                chip.center().y - size.y / 2.0,
            ),
            galley,
            color(theme::CREAM),
        );
        x += w + gap;
    }
}

/// The divider under the chips: a glass edge catching the light, with a warm ember bar under it. It sits close to
/// the chips, with `SPACE_SECTION` below it, so there is no empty band above the buttons.
fn divider(ui: &mut Ui) {
    ui.add_space(theme::SPACE_S);
    let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(
        Rect::from_min_size(line.left_top(), Vec2::new(line.width(), 1.0)),
        0.0,
        alpha(theme::CREAM, 0.45),
    );
    p.rect_filled(
        Rect::from_min_size(
            line.left_top() + Vec2::new(0.0, 1.0),
            Vec2::new(line.width(), 2.0),
        ),
        0.0,
        alpha(theme::EMBER, 0.7),
    );
    ui.add_space(theme::SPACE_SECTION);
}

pub fn show(ctx: &Context, menu: &mut Menu, seed: u64, acts: &mut Vec<Act>) {
    backdrop(ctx);
    panel(ctx, "pause_panel", |ui| {
        header(ui);
        ui.add_space(theme::SPACE_M);
        chips(
            ui,
            &[
                format!("Seed {seed}"),
                STUB_TIME.to_owned(),
                STUB_SEASON.to_owned(),
            ],
        );
        divider(ui);
        let w = ui.available_width();
        if widgets::button(ui, "Resume", Tone::Primary, w, true, None).clicked() {
            acts.push(Act::Resume);
        }
        ui.add_space(theme::SPACE_GROUP);
        if widgets::button(ui, "Options", Tone::Stone, w, true, None).clicked() {
            menu.options(Page::Pause);
        }
        ui.add_space(theme::SPACE_GROUP);
        if widgets::button(ui, "Change seed", Tone::Stone, w, true, None).clicked() {
            menu.go(Page::Seed);
        }
        ui.add_space(theme::SPACE_GROUP);
        if widgets::button(ui, "Save and quit", Tone::Stone, w, true, None).clicked() {
            acts.push(Act::Quit);
        }
    });
}

pub fn seed(ctx: &Context, menu: &mut Menu, acts: &mut Vec<Act>) {
    backdrop(ctx);
    panel(ctx, "seed_panel", |ui| {
        header(ui);
        section_break(ui);
        ui.label(
            RichText::new("Type a number or some words. Leave it empty for a random world.")
                .size(theme::SIZE_CAPTION)
                .color(color(theme::MUTED)),
        );
        ui.add_space(theme::SPACE_GROUP);
        // A carved field: the shade colour sunk into the panel, so it reads as a hole to type in.
        let field = egui::Frame::NONE
            .fill(if liquid::on(ui.ctx()) {
                alpha(theme::DUSK, 0.35)
            } else {
                color(theme::SHADE)
            })
            .stroke(Stroke::new(1.0_f32, color(theme::STROKE)))
            .corner_radius(theme::CONTROL_RADIUS)
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut menu.seed_text)
                        .hint_text(RichText::new("Seed").color(color(theme::FAINT)))
                        .font(body_font(theme::SIZE_BODY))
                        .text_color(color(theme::CREAM))
                        .frame(false)
                        .desired_width(ui.available_width()),
                )
            })
            .inner;
        if menu.focus_seed {
            field.request_focus();
            menu.focus_seed = false;
        }
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(theme::SPACE_GROUP);
        let w = ui.available_width();
        if widgets::button(ui, "Use this seed", Tone::Primary, w, true, None).clicked() || entered {
            acts.push(Act::UseSeed(menu.seed_text.clone()));
        }
        ui.add_space(theme::SPACE_GROUP);
        if widgets::button(ui, "Random seed", Tone::Stone, w, true, None).clicked() {
            acts.push(Act::RandomSeed);
        }
        ui.add_space(theme::SPACE_GROUP);
        if widgets::button(ui, "Back", Tone::Stone, w, true, None).clicked() {
            menu.escape();
        }
    });
}
