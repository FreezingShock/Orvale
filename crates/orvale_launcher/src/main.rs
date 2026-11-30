//! Orvale launcher: a small themed window with the version, a few settings, and Play.
//! Play starts the game (`terrane_app`, which sits next to this file) and closes this window.
//! On Windows it is built without a console, so double-clicking it shows only this window.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui::{self, Color32, FontData, FontFamily, RichText, Vec2};
use orvale::settings::Settings;
use orvale::{theme, version};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

/// The game's program name without its extension.
const GAME: &str = "terrane_app";

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Orvale")
            .with_inner_size([440.0, 640.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Orvale",
        options,
        Box::new(|cc| {
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(Launcher::new()))
        }),
    )
}

struct Launcher {
    settings: Settings,
    /// Shown under the settings: a save error, or why the game did not start.
    status: String,
}

impl Launcher {
    fn new() -> Self {
        Launcher {
            settings: Settings::load(),
            status: String::new(),
        }
    }

    /// Write the settings file now, so a change is kept even if the window is closed without Play.
    fn save(&mut self) {
        self.status = match self.settings.save() {
            Ok(()) => String::new(),
            Err(e) => format!("Could not save settings: {e}"),
        };
    }

    /// Start the game beside this program, then close the launcher.
    fn play(&mut self, ctx: &egui::Context) {
        self.save();
        let Some(exe) = game_path() else {
            self.status = "Could not find the game folder.".into();
            return;
        };
        if !exe.exists() {
            self.status = format!("Could not find {} next to the launcher.", exe.display());
            return;
        }
        match Command::new(&exe).spawn() {
            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => self.status = format!("Could not start the game: {e}"),
        }
    }
}

fn game_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(
        exe.parent()?
            .join(format!("{GAME}{}", std::env::consts::EXE_SUFFIX)),
    )
}

fn color(c: theme::Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Fonts and colours from the Farcairn look. Called once, when the window is created.
fn apply_theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "marcellus".into(),
        Arc::new(FontData::from_static(theme::FONT_DISPLAY)),
    );
    fonts.font_data.insert(
        "spectral".into(),
        Arc::new(FontData::from_static(theme::FONT_TEXT)),
    );
    fonts.font_data.insert(
        "spectral-bold".into(),
        Arc::new(FontData::from_static(theme::FONT_TEXT_BOLD)),
    );
    fonts
        .families
        .insert(FontFamily::Name("display".into()), vec!["marcellus".into()]);
    let text = fonts.families.entry(FontFamily::Proportional).or_default();
    text.insert(0, "spectral".into());
    text.insert(1, "spectral-bold".into());
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = color(theme::NIGHT);
    visuals.window_fill = color(theme::PANEL);
    visuals.override_text_color = Some(color(theme::CREAM));
    visuals.selection.bg_fill = color(theme::EMBER);
    visuals.selection.stroke.color = color(theme::NIGHT);
    visuals.widgets.noninteractive.bg_stroke.color = color(theme::RULE);
    visuals.widgets.inactive.bg_fill = color(theme::DUSK);
    visuals.widgets.inactive.weak_bg_fill = color(theme::DUSK);
    visuals.widgets.hovered.bg_fill = color(theme::HAZE);
    visuals.widgets.hovered.weak_bg_fill = color(theme::HAZE);
    visuals.widgets.active.bg_fill = color(theme::EMBER_SOFT);
    visuals.widgets.active.weak_bg_fill = color(theme::EMBER_SOFT);
    visuals.widgets.inactive.fg_stroke.color = color(theme::MUTED);
    ctx.set_visuals(visuals);
}

/// Paint the cairn mark into a square.
fn draw_cairn(painter: &egui::Painter, rect: egui::Rect) {
    let unit = rect.width() / 8.0;
    for (x, y, w, h, c) in theme::CAIRN {
        let min = rect.min + Vec2::new(x as f32 * unit, y as f32 * unit);
        let block = egui::Rect::from_min_size(min, Vec2::new(w as f32 * unit, h as f32 * unit));
        painter.rect_filled(block.shrink(unit * 0.06), 0.0, color(c));
    }
}

/// A titled panel with the settings inside.
fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> bool) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(color(theme::PANEL))
        .stroke(egui::Stroke::new(1.0, color(theme::RULE)))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().slider_width = (ui.available_width() - 190.0).max(120.0);
            ui.label(
                RichText::new(title)
                    .family(FontFamily::Name("display".into()))
                    .size(18.0)
                    .color(color(theme::EMBER)),
            );
            ui.add_space(6.0);
            changed = add(ui);
        });
    ui.add_space(10.0);
    changed
}

impl eframe::App for Launcher {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(color(theme::NIGHT))
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), egui::Sense::hover());
                    draw_cairn(ui.painter(), rect);
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("ORVALE")
                                .family(FontFamily::Name("display".into()))
                                .size(38.0)
                                .color(color(theme::CREAM)),
                        );
                        ui.label(
                            RichText::new(theme::TAGLINE)
                                .size(13.0)
                                .color(color(theme::FAINT)),
                        );
                        ui.label(
                            RichText::new(version::label())
                                .size(13.0)
                                .color(color(theme::EMBER)),
                        );
                    });
                });
                ui.add_space(16.0);

                let s = &mut self.settings;
                let mut changed = false;
                changed |= card(ui, "Display", |ui| {
                    let mut c = ui.checkbox(&mut s.fullscreen, "Fullscreen").changed();
                    c |= ui.checkbox(&mut s.vsync, "V-sync").changed();
                    ui.label(
                        RichText::new(
                            "Saved now. The game uses V-sync once its renderer reads it.",
                        )
                        .size(12.0)
                        .color(color(theme::FAINT)),
                    );
                    c |= ui
                        .add(
                            egui::Slider::new(&mut s.fov_deg, 40.0..=90.0)
                                .text("Field of view")
                                .suffix("°")
                                .fixed_decimals(0),
                        )
                        .changed();
                    c
                });
                changed |= card(ui, "World", |ui| {
                    let mut c = ui
                        .add(
                            egui::Slider::new(&mut s.view_distance, 2..=12)
                                .step_by(2.0)
                                .text("View distance")
                                .suffix(" chunks"),
                        )
                        .changed();
                    c |= ui
                        .add(egui::Slider::new(&mut s.detail_levels, 3..=6).text("Detail levels"))
                        .changed();
                    c
                });
                changed |= card(ui, "Controls", |ui| {
                    let c = ui
                        .add(
                            egui::Slider::new(&mut s.mouse_sensitivity, 0.25..=3.0)
                                .text("Mouse sensitivity")
                                .fixed_decimals(2),
                        )
                        .changed();
                    ui.label(
                        RichText::new(
                            "Click to look around. WASD to walk, Space up, C down, Shift to run, \
                             left click to dig, Esc to free the mouse.",
                        )
                        .size(12.0)
                        .color(color(theme::FAINT)),
                    );
                    c
                });
                if changed {
                    self.save();
                }

                if !self.status.is_empty() {
                    ui.label(RichText::new(&self.status).color(color(theme::ROSE)));
                }
                ui.add_space(4.0);
                let play = egui::Button::new(
                    RichText::new("Play")
                        .family(FontFamily::Name("display".into()))
                        .size(22.0)
                        .color(color(theme::NIGHT)),
                )
                .fill(color(theme::EMBER))
                .min_size(Vec2::new(ui.available_width(), 46.0));
                let clicked = ui.centered_and_justified(|ui| ui.add(play).clicked()).inner;
                if clicked {
                    self.play(&ctx);
                }
            });
    }
}
