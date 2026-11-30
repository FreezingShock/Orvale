//! The title screen: the sunset over the spawn plaza, the cairn, the wordmark, and three stone buttons.
use super::liquid;
use super::look::{body_font, color, display, sunset};
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::{Align2, Context, Pos2, RichText, Sense, Vec2};
use orvale::{theme, version};

/// Where the horizon sits on the screen, as a fraction of the height.
const HORIZON: f32 = 0.60;
/// The width of the stacked buttons.
const BUTTON_WIDTH: f32 = 300.0;

pub fn show(ctx: &Context, menu: &mut Menu, acts: &mut Vec<Act>) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            if liquid::on(ui.ctx()) {
                liquid::scrim(ui.ctx(), liquid::SUNSET_TOP, liquid::SUNSET_BOTTOM);
            } else {
                sunset(ui.painter(), rect, HORIZON, 0.94);
            }
            let h = rect.height();
            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.08);
                let (mark, _) = ui.allocate_exact_size(Vec2::splat(104.0), Sense::hover());
                super::look::cairn(ui.painter(), mark);
                ui.add_space(10.0);
                ui.label(display("ORVALE", theme::SIZE_TITLE, theme::CREAM));
                ui.label(
                    RichText::new(theme::TAGLINE)
                        .size(theme::SIZE_BODY)
                        .color(color(theme::CREAM)),
                );
                ui.add_space(h * 0.24);
                if widgets::button(ui, "Play", Tone::Primary, BUTTON_WIDTH, true, None).clicked() {
                    acts.push(Act::Resume);
                }
                ui.add_space(10.0);
                if widgets::button(ui, "Options", Tone::Stone, BUTTON_WIDTH, true, None).clicked() {
                    menu.options(Page::Title);
                }
                ui.add_space(10.0);
                if widgets::button(ui, "Quit", Tone::Stone, BUTTON_WIDTH, true, None).clicked() {
                    acts.push(Act::Quit);
                }
            });
            ui.painter().text(
                Pos2::new(rect.left() + 22.0, rect.bottom() - 18.0),
                Align2::LEFT_BOTTOM,
                version::label(),
                body_font(theme::SIZE_CAPTION),
                color(theme::FAINT),
            );
        });
}
