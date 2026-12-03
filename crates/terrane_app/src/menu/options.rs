//! The options page: a column of tabs (Graphics, Sound, Controls, Interface) down the left, and the settings
//! of the chosen tab on the right. Opened from the title screen or the pause menu; Back or Esc returns to
//! where it was opened from.
use super::liquid;
use super::look::{self, color, display};
use super::widgets::{self, Tone};
use super::{Menu, Tab};
use crate::keys::{self, Action};
use egui::{Align, Context, Layout, RichText, Ui};
use orvale::settings::Settings;
use orvale::theme;

/// Width of the tab column.
const RAIL: f32 = 200.0;
/// The page is at most this wide, centred.
const PAGE_WIDTH: f32 = 820.0;
/// The space between the page frame and its content.
const PAGE_PAD: f32 = 28.0;
/// Width of the key buttons on the Controls tab.
const KEY_WIDTH: f32 = 170.0;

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
                            let tab = menu.tab;
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| match tab {
                                    Tab::Graphics => graphics(ui, s),
                                    Tab::Sound => sound(ui, s),
                                    Tab::Controls => controls(ui, s, menu),
                                    Tab::Interface => interface(ui, s),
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

/// The tabs, stacked one under another down the left, with Back at the bottom.
fn rail(ui: &mut Ui, menu: &mut Menu) {
    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
        ui.set_width(RAIL);
        for (label, tab) in [
            ("Graphics", Tab::Graphics),
            ("Sound", Tab::Sound),
            ("Controls", Tab::Controls),
            ("Interface", Tab::Interface),
        ] {
            if widgets::tab(ui, label, menu.tab == tab, None) {
                menu.tab = tab;
            }
            ui.add_space(4.0);
        }
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            if widgets::button(ui, "Back", Tone::Stone, RAIL, true, None).clicked() {
                menu.escape();
            }
        });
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

fn sound(ui: &mut Ui, s: &mut Settings) {
    widgets::heading(ui, "Sound");
    // The game has no sound yet. The levels save now, so they apply the day sound arrives.
    ui.label(
        RichText::new(
            "Sound is not in the game yet. These levels are saved and apply once it is added.",
        )
        .size(theme::SIZE_CAPTION)
        .color(color(theme::FAINT)),
    );
    ui.add_space(14.0);
    for (label, value) in [
        ("Master volume", &mut s.master_volume),
        ("Music volume", &mut s.music_volume),
        ("Effects volume", &mut s.effects_volume),
    ] {
        if let Some(v) = widgets::slider(
            ui,
            label,
            *value as f64,
            (0.0, 100.0),
            Some(5.0),
            &format!("{}%", *value),
            None,
        ) {
            *value = v.round() as u8;
        }
        ui.add_space(10.0);
    }
}

fn controls(ui: &mut Ui, s: &mut Settings, menu: &mut Menu) {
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
    ui.add_space(10.0);
    widgets::toggle(ui, "Invert vertical look", &mut s.invert_y, None);
    ui.add_space(18.0);
    widgets::heading(ui, "Keys");
    ui.label(
        RichText::new("Press a key button, then the key you want. Esc cancels.")
            .size(theme::SIZE_CAPTION)
            .color(color(theme::FAINT)),
    );
    ui.add_space(10.0);
    for action in Action::ALL {
        let i = action.index();
        let listening = menu.listening == Some(i);
        let text = if listening {
            "Press a key…".to_string()
        } else {
            keys::label(&s.keys[i])
        };
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), theme::BUTTON_HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(
                    RichText::new(action.label())
                        .size(theme::SIZE_BODY)
                        .color(color(theme::MUTED)),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let tone = if listening {
                        Tone::Primary
                    } else {
                        Tone::Stone
                    };
                    if widgets::button(ui, &text, tone, KEY_WIDTH, true, None).clicked() {
                        menu.listening = Some(i);
                    }
                });
            },
        );
        ui.add_space(6.0);
    }
    ui.add_space(12.0);
    if widgets::button(ui, "Reset keys", Tone::Stone, KEY_WIDTH, true, None).clicked() {
        s.keys = Settings::default().keys;
        menu.listening = None;
    }
}

fn interface(ui: &mut Ui, s: &mut Settings) {
    widgets::heading(ui, "Interface");
    if let Some(v) = widgets::slider(
        ui,
        "Menu and HUD size",
        s.gui_scale as f64,
        (0.75, 1.5),
        Some(0.25),
        &format!("{:.0}%", s.gui_scale * 100.0),
        None,
    ) {
        s.gui_scale = v as f32;
    }
}
