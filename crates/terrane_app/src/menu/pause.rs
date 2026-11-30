//! The pause menu (Esc) and the seed prompt: a stone panel over the dimmed world.
use super::look::{self, alpha, body_font, color, display};
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::{Align2, Context, Id, Margin, Order, RichText, Stroke, Ui, Vec2};
use orvale::theme;

const PANEL_WIDTH: f32 = 380.0;

/// The dimmed world behind the panel.
fn backdrop(ctx: &Context) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| look::dim(ui.painter(), ui.max_rect(), 0.82));
}

/// A stone panel of `PANEL_WIDTH`, centred on the screen.
fn panel(ctx: &Context, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::Area::new(Id::new(id))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let framed = egui::Frame::NONE
                .fill(color(theme::PANEL))
                .stroke(Stroke::new(1.0_f32, color(theme::RULE)))
                .corner_radius(6.0)
                .inner_margin(Margin::same(24))
                .show(ui, |ui| {
                    ui.set_width(PANEL_WIDTH - 48.0);
                    add(ui);
                });
            // A second, fainter rule outside the first, with an ember dot at each corner.
            let outer = framed.response.rect.expand(5.0);
            let painter = ui.painter();
            painter.rect_stroke(
                outer,
                8.0,
                Stroke::new(1.0_f32, alpha(theme::STROKE, 0.35)),
                egui::StrokeKind::Inside,
            );
            for corner in [
                outer.left_top(),
                outer.right_top(),
                outer.left_bottom(),
                outer.right_bottom(),
            ] {
                painter.circle_filled(corner, 2.5, alpha(theme::EMBER, 0.8));
            }
        });
}

/// The mark and name at the top of the panel.
fn header(ui: &mut Ui) {
    ui.vertical_centered(|ui| {
        let (mark, _) = ui.allocate_exact_size(Vec2::splat(52.0), egui::Sense::hover());
        look::cairn(ui.painter(), mark);
        ui.label(display("ORVALE", theme::SIZE_HEADING, theme::EMBER));
        ui.label(
            RichText::new(theme::TAGLINE)
                .size(theme::SIZE_CAPTION)
                .color(color(theme::FAINT)),
        );
        ui.add_space(12.0);
    });
}

pub fn show(ctx: &Context, menu: &mut Menu, seed: u64, acts: &mut Vec<Act>) {
    backdrop(ctx);
    panel(ctx, "pause_panel", |ui| {
        header(ui);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(format!("Seed {seed}"))
                    .size(theme::SIZE_CAPTION)
                    .color(color(theme::FAINT)),
            );
        });
        ui.add_space(12.0);
        let w = ui.available_width();
        if widgets::button(ui, "Resume", Tone::Primary, w, true, None).clicked() {
            acts.push(Act::Resume);
        }
        ui.add_space(8.0);
        if widgets::button(ui, "Options", Tone::Stone, w, true, None).clicked() {
            menu.options(Page::Pause);
        }
        ui.add_space(8.0);
        if widgets::button(ui, "Change seed", Tone::Stone, w, true, None).clicked() {
            menu.go(Page::Seed);
        }
        ui.add_space(8.0);
        if widgets::button(ui, "Save and quit", Tone::Stone, w, true, None).clicked() {
            acts.push(Act::Quit);
        }
    });
}

pub fn seed(ctx: &Context, menu: &mut Menu, acts: &mut Vec<Act>) {
    backdrop(ctx);
    panel(ctx, "seed_panel", |ui| {
        header(ui);
        ui.label(
            RichText::new("Type a number or some words. Leave it empty for a random world.")
                .size(theme::SIZE_CAPTION)
                .color(color(theme::MUTED)),
        );
        ui.add_space(10.0);
        let field = egui::Frame::NONE
            .fill(color(theme::DUSK))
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
        ui.add_space(12.0);
        let w = ui.available_width();
        if widgets::button(ui, "Use this seed", Tone::Primary, w, true, None).clicked() || entered {
            acts.push(Act::UseSeed(menu.seed_text.clone()));
        }
        ui.add_space(8.0);
        if widgets::button(ui, "Random seed", Tone::Stone, w, true, None).clicked() {
            acts.push(Act::RandomSeed);
        }
        ui.add_space(8.0);
        if widgets::button(ui, "Back", Tone::Stone, w, true, None).clicked() {
            menu.escape();
        }
    });
}
