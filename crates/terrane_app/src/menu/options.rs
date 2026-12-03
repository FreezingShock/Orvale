//! The options page: a rail of tabs (Graphics, Controls) and the settings on the right. Opened from the
//! title screen or the pause menu; Back or Esc returns to where it was opened from.
use super::liquid;
use super::look::{self, color, display};
use super::widgets::{self, Tone};
use super::{Menu, Tab};
use egui::{Align, Context, Layout, RichText, Ui};
use orvale::settings::Settings;
use orvale::theme;

/// Width of the tab rail.
const RAIL: f32 = 200.0;
/// The page is at most this wide, centred.
const PAGE_WIDTH: f32 = 820.0;
/// The space between the page frame and its content.
const PAGE_PAD: f32 = 28.0;

pub fn show(ctx: &Context, menu: &mut Menu, s: &mut Settings) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            if liquid::on(ui.ctx()) {
                liquid::scrim(ui.ctx(), liquid::DIM_TOP, liquid::DIM_BOTTOM);
            } else {
                look::dim(ui.painter(), rect, 0.90);
            }
            let width = PAGE_WIDTH.min(rect.width() - 64.0);
            let page = egui::Rect::from_center_size(
                rect.center(),
                egui::vec2(width, rect.height() - 64.0),
            );
            if liquid::on(ui.ctx()) {
                // The settings sit on one glass sheet, so the text stays readable over the blur.
                liquid::sheet(ui.ctx(), page);
            } else {
                // A raised stone page: stepped shadow, face and double frame, under the content.
                ui.painter().extend(look::panel_shapes(page));
            }
            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(page.shrink(PAGE_PAD)),
                |ui| {
                    header(ui);
                    ui.add_space(16.0);
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui(egui::vec2(RAIL, page.height() - 90.0), |ui| {
                            rail(ui, menu);
                        });
                        ui.add_space(28.0);
                        ui.vertical(|ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| match menu.tab {
                                    Tab::Graphics => graphics(ui, s),
                                    Tab::Controls => controls(ui, s),
                                });
                        });
                    });
                },
            );
        });
}

fn header(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (mark, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
        look::logo_mark(ui.painter(), mark);
        ui.add_space(8.0);
        ui.label(display("OPTIONS", theme::SIZE_HEADING, theme::CREAM));
    });
    look::rule(ui, theme::RULE);
}

fn rail(ui: &mut Ui, menu: &mut Menu) {
    if widgets::tab(ui, "Graphics", menu.tab == Tab::Graphics, None) {
        menu.tab = Tab::Graphics;
    }
    ui.add_space(4.0);
    if widgets::tab(ui, "Controls", menu.tab == Tab::Controls, None) {
        menu.tab = Tab::Controls;
    }
    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
        if widgets::button(ui, "Back", Tone::Stone, RAIL, true, None).clicked() {
            menu.escape();
        }
    });
}

fn graphics(ui: &mut Ui, s: &mut Settings) {
    widgets::heading(ui, "Graphics");
    if let Some(v) = widgets::slider(
        ui,
        "Render distance",
        s.view_distance as f64,
        (2.0, 12.0),
        Some(2.0),
        &format!("{} chunks", s.view_distance),
        None,
    ) {
        s.view_distance = v.round() as i32;
    }
    ui.add_space(10.0);
    if let Some(v) = widgets::slider(
        ui,
        "Detail levels",
        s.detail_levels as f64,
        (3.0, 6.0),
        Some(1.0),
        &format!("{}", s.detail_levels),
        None,
    ) {
        s.detail_levels = v.round() as u8;
    }
    ui.add_space(10.0);
    if let Some(v) = widgets::slider(
        ui,
        "Field of view",
        s.fov_deg as f64,
        (40.0, 90.0),
        Some(1.0),
        &format!("{:.0}°", s.fov_deg),
        None,
    ) {
        s.fov_deg = v as f32;
    }
    ui.add_space(10.0);
    if let Some(v) = widgets::slider(
        ui,
        "Leaf quality",
        s.leaf_quality as f64,
        (0.0, 3.0),
        Some(1.0),
        ["Solid", "Fast", "Balanced", "Fancy"][s.leaf_quality.min(3) as usize],
        None,
    ) {
        s.leaf_quality = v.round() as u8;
    }
    ui.add_space(18.0);
    widgets::toggle(ui, "V-sync", &mut s.vsync, None);
    widgets::toggle(ui, "Fullscreen", &mut s.fullscreen, None);
}

fn controls(ui: &mut Ui, s: &mut Settings) {
    widgets::heading(ui, "Controls");
    if let Some(v) = widgets::slider(
        ui,
        "Mouse sensitivity",
        s.mouse_sensitivity as f64,
        (0.25, 3.0),
        None,
        &format!("{:.2}×", s.mouse_sensitivity),
        None,
    ) {
        s.mouse_sensitivity = v as f32;
    }
    ui.add_space(18.0);
    widgets::heading(ui, "Keys");
    for (action, keys) in [
        ("Walk", "W A S D"),
        ("Fly up", "Space"),
        ("Fly down", "C"),
        ("Run", "Shift"),
        ("Dig", "Left click"),
        ("Look around", "Mouse, after a click"),
        ("Free the mouse, open the menu", "Esc"),
    ] {
        key_row(ui, action, keys);
    }
}

fn key_row(ui: &mut Ui, action: &str, keys: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(action)
                .size(theme::SIZE_BODY)
                .color(color(theme::MUTED)),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(display(keys, theme::SIZE_BODY, theme::CREAM));
        });
    });
    ui.add_space(6.0);
}
