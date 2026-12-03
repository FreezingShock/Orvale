//! Orvale launcher: the first thing the player sees. A borderless themed window with the cairn mark, one round
//! button (Play, or Update when origin/main is ahead), the latest update, and two side sheets: Settings and the
//! update feed. Play starts the game (`terrane_app`, next to this file) and closes the window. Update pulls
//! origin/main and rebuilds the game; then the window rebuilds itself and opens again.
//! On Windows it is built without a console, so double-clicking it shows only this window.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod process;
mod ui;

use eframe::egui::{
    self, Color32, FontData, FontFamily, Id, Order, Pos2, Rect, RichText, Sense, Stroke, Vec2,
    ViewportCommand,
};
use orvale::history::{self, Commit};
use orvale::settings::Settings;
use orvale::update::{self, Status};
use orvale::{theme, version};
use process::Event;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The game's program name without its extension.
const GAME: &str = "terrane_app";
const WIDTH: f32 = 440.0;
const HEIGHT: f32 = 680.0;
/// Commits added to the update feed each time the user scrolls near its end.
const PAGE: usize = 20;
const SHEET_WIDTH: f32 = 380.0;
const SHEET_TIME: f32 = 0.28;
/// Diameter of the round Play / Update button.
const HERO: f32 = 170.0;
/// The height of the sunset behind the top of the main screen.
const SUNSET_H: f32 = 300.0;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Orvale")
            .with_inner_size([WIDTH, HEIGHT])
            .with_resizable(false)
            .with_decorations(false)
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: orvale::icon::RGBA.to_vec(),
                width: orvale::icon::SIZE,
                height: orvale::icon::SIZE,
            })),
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

/// Which side sheet is open. Both slide in from the right over the main screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sheet {
    Settings,
    Updates,
}

/// An update in progress: the stage label, the ring, and the last few lines of output.
struct Running {
    label: &'static str,
    progress: f32,
    lines: Vec<String>,
    started: Instant,
}

struct Launcher {
    settings: Settings,
    /// A settings save error, shown in the Settings sheet.
    status: String,
    /// What origin/main looks like from this checkout.
    update: Status,
    /// The checkout this program was built from, if any.
    root: Option<PathBuf>,
    running: Option<Running>,
    /// Set when an update succeeded: the confirmation animation runs from here, then the window restarts.
    confirmed_at: Option<Instant>,
    /// Failure text from the last update, shown under the button.
    update_error: Option<String>,
    /// Update feed, newest first: the cache at start, replaced when origin answers.
    feed: Vec<Commit>,
    /// How many feed entries are shown. Grows by `PAGE` as the user scrolls down.
    feed_shown: usize,
    sheet: Option<Sheet>,
    tx: Sender<Event>,
    rx: Receiver<Event>,
}

impl Launcher {
    fn new() -> Self {
        let settings = Settings::load();
        let root = std::env::current_exe()
            .ok()
            .and_then(|exe| update::repo_root(&exe));
        let (tx, rx) = mpsc::channel();
        let mut launcher = Launcher {
            settings,
            status: String::new(),
            update: Status::Checking,
            root,
            running: None,
            confirmed_at: None,
            update_error: None,
            feed: history::load_cache(),
            feed_shown: PAGE,
            sheet: None,
            tx,
            rx,
        };
        launcher.start_check();
        launcher
    }

    /// Ask origin about updates (and refresh the feed), if the setting is on and there is a checkout.
    fn start_check(&mut self) {
        self.update = match (&self.root, self.settings.check_updates) {
            (None, _) => Status::NoRepo,
            (Some(_), false) => Status::Skipped,
            (Some(root), true) => {
                process::check(root.clone(), self.tx.clone());
                Status::Checking
            }
        };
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
        let Some(exe) = game_path() else {
            self.update_error = Some("Could not find the game folder.".into());
            return;
        };
        if !exe.exists() {
            self.update_error = Some(format!(
                "Could not find {} next to the launcher.",
                exe.display()
            ));
            return;
        }
        match process::quiet(&mut Command::new(&exe)).spawn() {
            Ok(_) => ctx.send_viewport_cmd(ViewportCommand::Close),
            Err(e) => self.update_error = Some(format!("Could not start the game: {e}")),
        }
    }

    fn begin_update(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        self.update_error = None;
        self.running = Some(Running {
            label: "Starting",
            progress: 0.0,
            lines: Vec::new(),
            started: Instant::now(),
        });
        process::update(root, self.tx.clone());
    }

    /// Apply background events. Called once per frame.
    fn drain_events(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Checked(status) => self.update = status,
                Event::History(commits) => self.feed = commits,
                Event::Stage { label, progress } => {
                    if let Some(run) = self.running.as_mut() {
                        run.label = label;
                        run.progress = progress.max(run.progress);
                    }
                }
                Event::Progress(p) => {
                    if let Some(run) = self.running.as_mut() {
                        run.progress = p.max(run.progress);
                    }
                }
                Event::Line(line) => {
                    if let Some(run) = self.running.as_mut() {
                        run.lines.push(line);
                        if run.lines.len() > 6 {
                            run.lines.remove(0);
                        }
                    }
                }
                Event::Updated => {
                    self.running = None;
                    self.update = Status::UpToDate;
                    self.confirmed_at = Some(Instant::now());
                }
                Event::Failed(message) => {
                    self.running = None;
                    self.update_error = Some(message);
                    // Still behind, so Play stays locked; ask origin again.
                    self.start_check();
                }
            }
        }
    }

    /// After the confirmation animation: rebuild and reopen the launcher, then close this window.
    fn finish_confirmation(&mut self, ctx: &egui::Context) {
        let Some(at) = self.confirmed_at else { return };
        if at.elapsed() < Duration::from_millis(1400) {
            return;
        }
        self.confirmed_at = None;
        match self.root.clone().map(|root| process::relaunch(&root)) {
            Some(Ok(())) => ctx.send_viewport_cmd(ViewportCommand::Close),
            Some(Err(e)) => self.update_error = Some(e),
            None => {}
        }
    }

    /// The whole main screen: title strip, header, the round button, and the latest update.
    fn main_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(color(theme::NIGHT)))
            .show(ui, |ui| {
                let top = ui.max_rect();
                let sky = Rect::from_min_size(top.min, Vec2::new(top.width(), SUNSET_H));
                ui::sunset(ui.painter(), sky, 0.74);
                self.title_strip(ui, ctx);
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 22,
                        right: 22,
                        top: 0,
                        bottom: 18,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        header(ui);
                        ui.add_space(14.0);
                        self.hero(ui, ctx);
                        ui.add_space(14.0);
                        self.latest(ui);
                    });
            });
    }

    /// A thin strip with the window controls. Dragging it moves the borderless window.
    fn title_strip(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (rect, drag) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        let y = rect.center().y;
        let button =
            |x: f32| Rect::from_center_size(Pos2::new(rect.right() - x, y), Vec2::splat(26.0));
        // Added after the strip, so these clicks win over the drag.
        if ui::icon_button(ui, button(22.0), Id::unique("win_close"), ui::cross).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if ui::icon_button(ui, button(56.0), Id::unique("win_min"), ui::bar).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        if ui::icon_button(ui, button(90.0), Id::unique("win_gear"), ui::gear).clicked() {
            self.sheet = match self.sheet {
                Some(Sheet::Settings) => None,
                _ => Some(Sheet::Settings),
            };
        }
    }

    /// The round button and the line under it. What it does depends on the state.
    fn hero(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if let Some(at) = self.confirmed_at {
            let (rect, _) = ui
                .allocate_exact_size(Vec2::new(ui.available_width(), HERO + 30.0), Sense::hover());
            ui::confirmation(
                ui.painter(),
                rect.center(),
                62.0,
                at.elapsed().as_secs_f32(),
            );
            centered(ui, label("Updated. Reopening...", 20.0, theme::CREAM));
        } else if let Some(run) = &self.running {
            let (rect, _) = ui
                .allocate_exact_size(Vec2::new(ui.available_width(), HERO + 30.0), Sense::hover());
            ui::progress_ring(ui.painter(), rect.center(), 84.0, run.progress);
            centered(ui, label(run.label, 20.0, theme::EMBER));
            for line in run.lines.iter().rev().take(2).rev() {
                let text = RichText::new(line).size(14.0).color(color(theme::MUTED));
                ui.vertical_centered(|ui| ui.label(text));
            }
            let elapsed = format!("{}s elapsed", run.started.elapsed().as_secs());
            centered(
                ui,
                RichText::new(elapsed).size(14.0).color(color(theme::FAINT)),
            );
        } else if let Status::Behind(n) = self.update {
            let clicked = ui
                .vertical_centered(|ui| {
                    ui::round_button(
                        ui,
                        Id::unique("hero"),
                        "UPDATE",
                        HERO,
                        true,
                        theme::EMBER,
                        true,
                    )
                    .clicked()
                })
                .inner;
            if clicked {
                self.begin_update();
            }
            let text = format!(
                "origin/main has {n} new commit{}. Update to play.",
                if n == 1 { "" } else { "s" }
            );
            centered(
                ui,
                RichText::new(text).size(14.0).color(color(theme::EMBER)),
            );
        } else {
            let clicked = ui
                .vertical_centered(|ui| {
                    ui::round_button(
                        ui,
                        Id::unique("hero"),
                        "PLAY",
                        HERO,
                        true,
                        theme::EMBER,
                        false,
                    )
                    .clicked()
                })
                .inner;
            if clicked {
                self.play(ctx);
            }
            let (text, tone) = status_line(&self.update);
            centered(ui, RichText::new(text).size(14.0).color(color(tone)));
        }

        if let Some(error) = &self.update_error {
            let short: Vec<&str> = error.lines().take(3).collect();
            let text = RichText::new(short.join("\n"))
                .size(14.0)
                .color(color(theme::ROSE));
            ui.vertical_centered(|ui| ui.label(text));
        }
    }

    /// The most recent update, with a button to the full feed.
    fn latest(&mut self, ui: &mut egui::Ui) {
        let latest = self.feed.first().cloned();
        let framed = ui::raised_frame(5, 16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("LATEST UPDATE")
                    .size(14.0)
                    .color(color(theme::FAINT)),
            );
            match &latest {
                Some(commit) => {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&commit.title)
                            .family(FontFamily::Name("text-bold".into()))
                            .size(15.0)
                            .color(color(theme::CREAM)),
                    );
                    ui.label(
                        RichText::new(meta_line(commit))
                            .size(14.0)
                            .color(color(theme::FAINT)),
                    );
                }
                None => {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "No update history yet. It appears once origin has been reached.",
                        )
                        .size(14.0)
                        .color(color(theme::FAINT)),
                    );
                }
            }
            ui.add_space(10.0);
            let button = egui::Button::new(
                RichText::new("All updates")
                    .family(FontFamily::Name("display".into()))
                    .size(16.0)
                    .color(color(theme::EMBER)),
            )
            .fill(color(theme::DUSK))
            .stroke(Stroke::new(1.0, color(theme::STROKE)))
            .min_size(Vec2::new(ui.available_width(), 34.0));
            if ui.add(button).clicked() {
                self.sheet = Some(Sheet::Updates);
            }
        });
        ui::inner_frame(ui.painter(), framed.response.rect);
    }

    /// The side sheets: a dimmed backdrop, then whichever sheet is open sliding in from the right.
    fn sheets(&mut self, ctx: &egui::Context, screen: Rect) {
        let t_settings = ctx.animate_bool_with_time(
            Id::unique("sheet_settings"),
            self.sheet == Some(Sheet::Settings),
            SHEET_TIME,
        );
        let t_updates = ctx.animate_bool_with_time(
            Id::unique("sheet_updates"),
            self.sheet == Some(Sheet::Updates),
            SHEET_TIME,
        );
        let t = t_settings.max(t_updates);
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.sheet = None;
        }
        if t <= 0.0 {
            return;
        }
        let width = SHEET_WIDTH.min(screen.width() - 24.0);
        let mut close = false;

        egui::Area::new(Id::unique("sheet_dim"))
            .fixed_pos(screen.min)
            .order(Order::Foreground)
            .show(ctx, |ui| {
                let resp = ui.interact(screen, Id::unique("sheet_dim_hit"), Sense::click());
                ui.painter()
                    .rect_filled(screen, 0.0, ui::with_alpha(theme::NIGHT, 0.6 * t));
                if resp.clicked() {
                    close = true;
                }
            });

        if t_settings > 0.0 {
            let mut changed = false;
            if sheet_panel(
                ctx,
                Id::unique("settings_sheet"),
                screen,
                width,
                t_settings,
                "Settings",
                |ui, h| {
                    changed = settings_body(ui, &mut self.settings, h);
                },
            ) {
                close = true;
            }
            if changed {
                self.save();
            }
        }
        if t_updates > 0.0 {
            let feed = &self.feed;
            let shown = &mut self.feed_shown;
            if sheet_panel(
                ctx,
                Id::unique("updates_sheet"),
                screen,
                width,
                t_updates,
                "Updates",
                |ui, h| {
                    updates_body(ui, feed, shown, h);
                },
            ) {
                close = true;
            }
        }
        if close {
            self.sheet = None;
        }
    }
}

impl eframe::App for Launcher {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();
        let ctx = ui.ctx().clone();
        self.finish_confirmation(&ctx);
        // Background results arrive on a channel, so keep polling while something is in flight.
        let waiting = self.running.is_some()
            || self.confirmed_at.is_some()
            || matches!(self.update, Status::Checking);
        if waiting {
            ctx.request_repaint_after(Duration::from_millis(150));
        }
        let screen = ui.max_rect();
        self.main_screen(ui, &ctx);
        self.sheets(&ctx, screen);
    }
}

fn header(ui: &mut egui::Ui) {
    // The horizontal lockup on the left, then the tagline and the version under it.
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.0), Sense::hover());
    ui::lockup_horizontal(ui.painter(), row, 60.0, 36.0, false);
    ui.label(
        RichText::new(theme::TAGLINE)
            .size(14.0)
            .color(color(theme::FAINT)),
    );
    ui.label(
        RichText::new(version::label())
            .size(14.0)
            .color(color(theme::EMBER)),
    );
}

fn label(text: &str, size: f32, c: theme::Rgb) -> RichText {
    RichText::new(text)
        .family(FontFamily::Name("display".into()))
        .size(size)
        .color(color(c))
}

fn centered(ui: &mut egui::Ui, text: RichText) {
    ui.vertical_centered(|ui| {
        ui.label(text);
    });
}

fn meta_line(commit: &Commit) -> String {
    match commit.pr {
        Some(pr) => format!("{}  ·  PR #{pr}  ·  {}", commit.date, commit.hash),
        None => format!("{}  ·  {}", commit.date, commit.hash),
    }
}

/// The text under the button when Play is available, and its tone.
fn status_line(status: &Status) -> (String, theme::Rgb) {
    match status {
        Status::Checking => ("Checking origin for updates...".into(), theme::FAINT),
        Status::UpToDate => ("Up to date with origin/main.".into(), theme::FAINT),
        Status::Behind(n) => (format!("origin/main has {n} new commits."), theme::EMBER),
        Status::Offline(reason) => (
            format!("Can't reach origin ({reason}). Playing this build."),
            theme::FAINT,
        ),
        Status::Skipped => (
            "Update checks are off. Playing this build.".into(),
            theme::FAINT,
        ),
        Status::NoRepo => (
            "Not a git checkout, so updates are off here.".into(),
            theme::FAINT,
        ),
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

/// Fonts and colours from the Orvale look. Called once, when the window is created.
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
    fonts.families.insert(
        FontFamily::Name("text-bold".into()),
        vec!["spectral-bold".into()],
    );
    let text = fonts.families.entry(FontFamily::Proportional).or_default();
    text.insert(0, "spectral".into());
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
    // Controls are outlined in STROKE (3:1 on the panel), not the divider RULE.
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, color(theme::STROKE));
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, color(theme::FAINT));
    ctx.set_visuals(visuals);
}

/// A slide-in panel from the right edge. `body` gets the height it may scroll to. Returns true when its
/// close button was pressed.
fn sheet_panel(
    ctx: &egui::Context,
    id: Id,
    screen: Rect,
    width: f32,
    t: f32,
    title: &str,
    body: impl FnOnce(&mut egui::Ui, f32),
) -> bool {
    let mut close = false;
    let pos = Pos2::new(screen.right() - width * t, screen.top());
    let inner_h = screen.height() - 36.0;
    egui::Area::new(id)
        .fixed_pos(pos)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let framed = ui::raised_frame(8, 0)
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 18,
                    bottom: 18,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.set_min_height(inner_h);
                    ui.horizontal(|ui| {
                        ui.label(label(title, 24.0, theme::CREAM));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                            if ui::icon_button(ui, rect, id.with("close"), ui::cross).clicked() {
                                close = true;
                            }
                        });
                    });
                    ui.add_space(10.0);
                    body(ui, inner_h - 60.0);
                });
            ui::inner_frame(ui.painter(), framed.response.rect);
        });
    close
}

/// A titled panel with the settings inside.
fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> bool) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(color(theme::SHADE))
        .stroke(Stroke::new(1.0, color(theme::STROKE)))
        .corner_radius(theme::CONTROL_RADIUS)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().slider_width = (ui.available_width() - 190.0).max(120.0);
            ui.label(label(title, 18.0, theme::EMBER));
            ui.add_space(6.0);
            changed = add(ui);
        });
    ui.add_space(10.0);
    changed
}

/// The Settings sheet. Returns true when a setting changed, so it can be saved.
fn settings_body(ui: &mut egui::Ui, s: &mut Settings, height: f32) -> bool {
    let mut changed = false;
    egui::ScrollArea::vertical()
        .max_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            changed |= card(ui, "Display", |ui| {
                let mut c = ui::stone_toggle(ui, "Fullscreen", &mut s.fullscreen);
                c |= ui::stone_toggle(ui, "V-sync", &mut s.vsync);
                if let Some(v) = ui::stone_slider(
                    ui,
                    "Field of view",
                    s.fov_deg as f64,
                    (40.0, 90.0),
                    Some(1.0),
                    &format!("{:.0}°", s.fov_deg),
                ) {
                    s.fov_deg = v as f32;
                    c = true;
                }
                c
            });
            changed |= card(ui, "World", |ui| {
                let mut c = false;
                if let Some(v) = ui::stone_slider(
                    ui,
                    "View distance",
                    s.view_distance as f64,
                    (2.0, 12.0),
                    Some(2.0),
                    &format!("{} chunks", s.view_distance),
                ) {
                    s.view_distance = v.round() as i32;
                    c = true;
                }
                if let Some(v) = ui::stone_slider(
                    ui,
                    "Detail levels",
                    s.detail_levels as f64,
                    (3.0, 6.0),
                    Some(1.0),
                    &format!("{}", s.detail_levels),
                ) {
                    s.detail_levels = v.round() as u8;
                    c = true;
                }
                c
            });
            changed |= card(ui, "Controls", |ui| {
                let mut c = false;
                if let Some(v) = ui::stone_slider(
                    ui,
                    "Mouse sensitivity",
                    s.mouse_sensitivity as f64,
                    (0.25, 3.0),
                    None,
                    &format!("{:.2}", s.mouse_sensitivity),
                ) {
                    s.mouse_sensitivity = v as f32;
                    c = true;
                }
                ui.label(
                    RichText::new(
                        "Click to look around. WASD to walk, Space up, C down, Shift to run, \
                         left click to dig, Esc to free the mouse.",
                    )
                    .size(14.0)
                    .color(color(theme::FAINT)),
                );
                c
            });
            changed |= card(ui, "Updates", |ui| {
                ui::stone_toggle(ui, "Check origin/main on open", &mut s.check_updates)
            });
            ui.label(
                RichText::new("Changes save as you make them.")
                    .size(14.0)
                    .color(color(theme::FAINT)),
            );
        });
    changed
}

/// The Updates sheet: the cached feed, newest first. More entries load as the user nears the bottom.
fn updates_body(ui: &mut egui::Ui, feed: &[Commit], shown: &mut usize, height: f32) {
    let total = feed.len();
    let visible = (*shown).min(total);
    ui.label(
        RichText::new(
            "Newest first, from origin/main. Kept on this PC, so it still shows offline.",
        )
        .size(14.0)
        .color(color(theme::FAINT)),
    );
    ui.add_space(8.0);
    let out = egui::ScrollArea::vertical()
        .max_height(height - 24.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Keep the text clear of the scrollbar.
            ui.set_max_width(ui.available_width() - 12.0);
            for commit in feed.iter().take(visible) {
                ui.label(
                    RichText::new(format!("{}  ·  {}", commit.date, commit.hash))
                        .size(14.0)
                        .color(color(theme::FAINT)),
                );
                ui.label(
                    RichText::new(&commit.title)
                        .family(FontFamily::Name("text-bold".into()))
                        .size(15.0)
                        .color(color(theme::CREAM)),
                );
                if let Some(pr) = commit.pr {
                    ui.label(
                        RichText::new(format!("Pull request #{pr}"))
                            .size(14.0)
                            .color(color(theme::EMBER)),
                    );
                }
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
            if total == 0 {
                ui.label(
                    RichText::new(
                        "No update history yet. Open the launcher while online to load it.",
                    )
                    .size(14.0)
                    .color(color(theme::FAINT)),
                );
            } else if visible < total {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Loading older updates...")
                            .size(14.0)
                            .color(color(theme::FAINT)),
                    );
                });
            } else {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(format!("All {total} updates in the cache."))
                            .size(14.0)
                            .color(color(theme::FAINT)),
                    );
                });
            }
        });
    // Lazy loading: when the view is within a screen of the end, show another page.
    let bottom = out.state.clamped_offset().y + out.inner_rect.height();
    if visible < total && bottom >= out.content_size.y - 120.0 {
        *shown = (visible + PAGE).min(total);
        ui.ctx().request_repaint();
    }
}
