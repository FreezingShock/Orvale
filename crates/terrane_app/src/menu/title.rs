//! The title screen: the sunset over the spawn plaza, the logo mark, the wordmark with a stepped shadow, and
//! three stone buttons on a raised panel.
use super::liquid;
use super::look::{self, body_font, color, shadowed_text, sunset};
use super::widgets::{self, Tone};
use super::{Act, Menu, Page};
use egui::{Align2, Context, Pos2, RichText, Sense, Vec2};
use orvale::{theme, version};

/// Where the horizon sits on the screen, as a fraction of the height.
const HORIZON: f32 = 0.60;
/// The width of the stacked buttons.
const BUTTON_WIDTH: f32 = 300.0;
/// The padding between the button panel's frame and its buttons.
const PANEL_PAD: f32 = 24.0;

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
                ui.add_space(h * 0.06);
                let (mark, _) = ui.allocate_exact_size(Vec2::splat(104.0), Sense::hover());
                look::logo_mark(ui.painter(), mark);
                ui.add_space(12.0);
                // The wordmark: display type with a hard shadow, then a short ember rule with its own step.
                let (word, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.0), Sense::hover());
                shadowed_text(
                    ui.painter(),
                    word.center(),
                    Align2::CENTER_CENTER,
                    "ORVALE",
                    look::display_font(theme::SIZE_TITLE),
                    theme::CREAM,
                    5.0,
                );
                let (ornament, _) = ui.allocate_exact_size(
                    Vec2::new(theme::ORNAMENT_RULE_W * 2.0, 4.0),
                    Sense::hover(),
                );
                let p = ui.painter();
                p.rect_filled(
                    ornament.translate(Vec2::new(0.0, 3.0)),
                    0.0,
                    color(theme::SHADE),
                );
                p.rect_filled(ornament, 0.0, color(theme::EMBER));
                ui.add_space(10.0);
                ui.label(
                    RichText::new(theme::TAGLINE)
                        .size(theme::SIZE_BODY)
                        .color(color(theme::CREAM)),
                );
                ui.add_space(h * 0.14);
                // Three buttons, each with its lift and shadow, then the gaps and the panel padding.
                let slot = theme::LIFT + theme::BUTTON_HEIGHT + theme::SHADOW_STEP;
                let panel = Vec2::new(
                    BUTTON_WIDTH + 2.0 * PANEL_PAD,
                    3.0 * slot + 2.0 * theme::SPACE_S + 2.0 * PANEL_PAD,
                );
                look::panel_box(ui, panel, PANEL_PAD, |ui| {
                    if widgets::button(ui, "Play", Tone::Primary, BUTTON_WIDTH, true, None)
                        .clicked()
                    {
                        acts.push(Act::Resume);
                    }
                    ui.add_space(theme::SPACE_S);
                    if widgets::button(ui, "Options", Tone::Stone, BUTTON_WIDTH, true, None)
                        .clicked()
                    {
                        menu.options(Page::Title);
                    }
                    ui.add_space(theme::SPACE_S);
                    if widgets::button(ui, "Quit", Tone::Stone, BUTTON_WIDTH, true, None).clicked()
                    {
                        acts.push(Act::Quit);
                    }
                });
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
