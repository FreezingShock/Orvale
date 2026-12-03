//! The pause menu (Esc) and the seed prompt: a stone panel over the dimmed world.
use super::liquid;
use super::look::{self, alpha, body_font, color};
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::{Align2, Context, Id, Margin, Order, RichText, Stroke, Ui, Vec2};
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

pub fn show(ctx: &Context, menu: &mut Menu, seed: u64, acts: &mut Vec<Act>) {
    backdrop(ctx);
    panel(ctx, "pause_panel", |ui| {
        header(ui);
        ui.add_space(theme::SPACE_M);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(format!("Seed {seed}"))
                    .size(theme::SIZE_CAPTION)
                    .color(color(theme::FAINT)),
            );
        });
        section_break(ui);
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
