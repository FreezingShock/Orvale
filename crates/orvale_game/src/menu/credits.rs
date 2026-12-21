//! The Credits screen: who made Orvale, what it is built with, and the licences of the fonts it ships. Opened from the
//! title's credits icon or the pause menu. It is a plain page in the pause family, so it fades and slides like the rest.
use super::icons::{self, Icon};
use super::look::{self, color, display};
use super::pause;
use super::widgets::Tone;
use super::Menu;
use egui::{Align2, Context, FontFamily, FontId, RichText, Sense, Ui, Vec2};
use orvale_core::theme;
use terrane_ui::reveal::{self, Cascade, RISE};

/// The width of the Credits panel.
const PANEL_WIDTH: f32 = 520.0;

/// The faces the game ships and what each is for, each shown in its own letters.
fn faces() -> [(&'static str, &'static str, FontId); 4] {
    [
        ("Marcellus", "Names and headings", look::display_font(21.0)),
        ("Spectral", "Reading text", look::body_font(20.0)),
        (
            "Chakra Petch",
            "Tooltips",
            FontId::new(19.0, FontFamily::Name("tip".into())),
        ),
        ("Jersey 10", "Numbers", look::number_font(24.0)),
    ]
}

/// A name in cream with what it did under it.
fn credit(ui: &mut Ui, name: &str, what: &str) {
    ui.label(display(name, theme::SIZE_BUTTON, theme::CREAM));
    ui.label(
        RichText::new(what)
            .size(theme::SIZE_CAPTION)
            .color(color(theme::MUTED)),
    );
}

/// One font: its name in its own letters on the left, its use on the right.
fn face_row(ui: &mut Ui, name: &str, role: &str, font: FontId) {
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    let p = ui.painter();
    p.text(
        row.left_center() + Vec2::new(2.0, 0.0),
        Align2::LEFT_CENTER,
        name,
        font,
        color(theme::CREAM),
    );
    p.text(
        row.right_center() - Vec2::new(2.0, 0.0),
        Align2::RIGHT_CENTER,
        role,
        look::body_font(theme::SIZE_CAPTION),
        color(theme::MUTED),
    );
}

/// The Credits screen over the title or pause menu.
pub fn page(ctx: &Context, menu: &mut Menu, opacity: f32, active: bool) {
    // The heading (0), the three groups (1 to 3), Back (4).
    let cas = Cascade::new(menu.page_reveal, 5, RISE);
    pause::panel(ctx, "credits_panel", PANEL_WIDTH, opacity, active, |ui| {
        reveal::element(ui, cas.at(0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(display("Credits", theme::SIZE_HEADING + 4.0, theme::CREAM));
                ui.label(
                    RichText::new("Who made Orvale, and what it is made with.")
                        .size(theme::SIZE_CAPTION)
                        .color(color(theme::MUTED)),
                );
            });
        });
        ui.add_space(theme::SPACE_S);
        look::divider_row(ui);
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(1), |ui| {
            look::section(ui, "Made by");
            ui.add_space(theme::SPACE_XS);
            credit(ui, "Nathan", "Game design and art");
        });
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(2), |ui| {
            look::section(ui, "Runs on");
            ui.add_space(theme::SPACE_XS);
            credit(
                ui,
                "Terrane",
                "The Rust voxel engine, built on wgpu and egui",
            );
        });
        ui.add_space(theme::SPACE_M);
        reveal::element(ui, cas.at(3), |ui| {
            look::section(ui, "Set in");
            ui.add_space(theme::SPACE_XS);
            for (name, role, font) in faces() {
                face_row(ui, name, role, font);
            }
            ui.add_space(theme::SPACE_XS);
            ui.label(
                RichText::new(
                    "All four under the SIL Open Font License, which ships with the game.",
                )
                .size(theme::SIZE_CAPTION)
                .color(color(theme::FAINT)),
            );
        });
        ui.add_space(theme::SPACE_M);
        let w = ui.available_width();
        if reveal::element(ui, cas.at(4), |ui| {
            icons::lead_button(ui, "Back", Tone::Stone, w, Icon::Back, None).clicked()
        }) {
            menu.escape();
        }
    });
}
