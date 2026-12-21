//! The Credits screen: who made Orvale, what it is built with, and the licences of the fonts it ships. Opened from the
//! title's credits icon or the pause menu. It is a plain page in the pause family, so it fades and slides like the rest.
use super::look::{self, color, display};
use super::pause;
use super::widgets::{self, Tone};
use super::Menu;
use egui::{Context, RichText};
use orvale_core::theme;
use terrane_ui::reveal::{self, Cascade, RISE};

/// The width of the Credits panel.
const PANEL_WIDTH: f32 = 520.0;

/// One credit: a small caps heading, then the line of names or facts under it.
const LINES: &[(&str, &str)] = &[
    ("Game design and art", "Nathan"),
    (
        "Engine",
        "Terrane, the Rust voxel engine that runs Orvale, built on wgpu and egui.",
    ),
    (
        "Fonts",
        "Marcellus, Spectral, Chakra Petch and Jersey 10, all under the SIL Open Font License. The licence texts ship with the game.",
    ),
];

/// The Credits screen over the title or pause menu.
pub fn page(ctx: &Context, menu: &mut Menu, opacity: f32, active: bool) {
    let cas = Cascade::new(menu.page_reveal, 3, RISE);
    pause::panel(ctx, "credits_panel", PANEL_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(display("Orvale", theme::SIZE_TITLE * 0.5, theme::CREAM));
                ui.label(display("Credits", theme::SIZE_HEADING, theme::EMBER));
            });
        });
        look::rule(ui, theme::RULE);
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(1), |ui| {
            for (heading, body) in LINES {
                ui.label(
                    RichText::new(heading.to_uppercase())
                        .size(theme::SIZE_LABEL)
                        .color(color(theme::EMBER)),
                );
                ui.label(
                    RichText::new(*body)
                        .size(theme::SIZE_BODY)
                        .color(color(theme::CREAM)),
                );
                ui.add_space(theme::SPACE_M);
            }
        });
        let w = ui.available_width();
        if reveal::element(ui, cas.at(2), |ui| {
            widgets::button(ui, "Back", Tone::Stone, w, true, None).clicked()
        }) {
            menu.escape();
        }
    });
}
