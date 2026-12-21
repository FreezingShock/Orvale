//! The Graphics sheet: three preset cards, an apply step that shows exactly what changes, and "Test this PC".
//!
//! The test runs the game itself, hidden, in its capture mode (`TERRANE_CAPTURE`) on the fixed poses in
//! `graphics_preset::BENCH_POSES`, with the frame log on. It runs Medium first, then High or Low, never more than two
//! runs (`graphics_preset::next_step`). Each run gets its own settings file in `<config>/bench/` through
//! `ORVALE_CONFIG_DIR`, so the player's real settings file is never read or written by the test. The result is a
//! suggestion: nothing is applied until the player presses Apply.
//!
//! Logic lives in `orvale_shell::graphics_preset` (tested there). This file is the sheet, the process and the state.

use crate::{card, color, label, process, sizing, ui, worlds, Launcher};
use eframe::egui::{self, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use orvale_shell::graphics_preset::{
    self as gp, BenchReport, Preset, Sample, Step, BENCH_HOLD_SECS, BENCH_POSES, BENCH_SIZE,
    PRESETS,
};
use orvale_shell::settings::{self, Settings};
use orvale_shell::theme;
use orvale_shell::update::Status;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The longest one run may take (load, three poses, exit) before the test gives up on it.
const RUN_TIMEOUT: Duration = Duration::from_secs(300);
/// The height of every preset card, so the three line up.
const CARD_HEIGHT: f32 = 278.0;
/// The most runs a test makes (see `graphics_preset::next_step`).
const MAX_RUNS: usize = 2;

/// What the worker thread tells the sheet.
enum Msg {
    /// A run started: the line to show.
    Stage(String),
    Done(BenchReport),
    Failed(String),
    Cancelled,
}

struct Run {
    cancel: Arc<AtomicBool>,
    stage: String,
    started: Instant,
}

/// A line under the cards: a result of the last action, in good or error colour.
struct Note {
    text: String,
    error: bool,
}

/// The Graphics sheet's state: which card is picked, the last test and the one running.
pub struct State {
    selected: Option<Preset>,
    report: Option<BenchReport>,
    run: Option<Run>,
    note: Option<Note>,
    /// Set when a test finishes: the sheet scrolls to the Apply card once, so the recommendation is in view.
    scroll_to_apply: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl State {
    pub fn new() -> State {
        let (tx, rx) = mpsc::channel();
        State {
            selected: None,
            report: BenchReport::load(),
            run: None,
            note: None,
            scroll_to_apply: false,
            tx,
            rx,
        }
    }

    /// Whether a test is running.
    pub fn busy(&self) -> bool {
        self.run.is_some()
    }

    /// Take what the worker sent. Called every frame.
    pub fn poll(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Stage(line) => {
                    if let Some(run) = &mut self.run {
                        run.stage = line;
                    }
                }
                Msg::Done(report) => {
                    self.run = None;
                    // Pick the recommendation, so the apply step shows what it would change. Nothing is applied.
                    self.selected = Some(report.recommended);
                    self.scroll_to_apply = true;
                    self.note = None;
                    self.report = Some(report);
                }
                Msg::Failed(text) => {
                    self.run = None;
                    self.note = Some(Note { text, error: true });
                }
                Msg::Cancelled => {
                    self.run = None;
                    self.note = Some(Note {
                        text: "Test cancelled. Nothing was changed.".into(),
                        error: false,
                    });
                }
            }
        }
    }

    fn cancel(&self) {
        if let Some(run) = &self.run {
            run.cancel.store(true, Ordering::Relaxed);
        }
    }
}

impl Launcher {
    /// Why a test cannot start right now, or None when it can.
    fn graphics_blocked(&self) -> Option<&'static str> {
        if self.graphics.busy() {
            return Some("A test is already running.");
        }
        if self.game_started || self.game_child.is_some() {
            return Some(
                "Close the game first, so it does not share the graphics card with the test.",
            );
        }
        if crate::panorama::BAKING.load(Ordering::Relaxed) {
            return Some("The launcher is still making its title pictures with the game. Try again in a minute.");
        }
        if self.running.is_some() {
            return Some("An update is running. Test after it finishes.");
        }
        if self.update.locks_play() || matches!(self.update, Status::Checking) {
            return Some("Update the game first, so the test measures the build you will play.");
        }
        let found = crate::game_path(&self.settings.game_folder).is_some_and(|p| p.exists());
        if !found {
            return Some("Could not find the game next to the launcher.");
        }
        None
    }

    /// Start the test on a worker thread.
    fn start_bench(&mut self) {
        if self.graphics_blocked().is_some() {
            return;
        }
        let Some(exe) = crate::game_path(&self.settings.game_folder) else {
            return;
        };
        let Some(dir) = settings::config_dir().map(|d| d.join("bench")) else {
            self.graphics.note = Some(Note {
                text: "Could not find a settings folder to run the test in.".into(),
                error: true,
            });
            return;
        };
        let memory_mb = sizing::setting_for(
            self.settings.memory_mb,
            self.ram
                .map_or(u64::from(sizing::SETTING_MAX_MB), |r| r.total_mb),
        );
        let job = Job {
            exe,
            dir,
            base: self.settings.clone(),
            memory_mb,
            threads: self.settings.worker_threads,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let tx = self.graphics.tx.clone();
        let flag = cancel.clone();
        std::thread::spawn(move || worker(job, tx, flag));
        self.graphics.note = None;
        self.graphics.run = Some(Run {
            cancel,
            stage: "Starting".into(),
            started: Instant::now(),
        });
    }

    /// The Graphics sheet's body. Returns true when settings changed and must be saved.
    pub fn graphics_body(&mut self, ui: &mut egui::Ui, height: f32) -> bool {
        let blocked = self.graphics_blocked();
        let mut start = false;
        let changed = body(
            ui,
            height,
            &mut self.graphics,
            &mut self.settings,
            blocked,
            &mut start,
        );
        if start {
            self.start_bench();
        }
        changed
    }
}

/// What the worker needs, copied out of the launcher so the thread owns it.
struct Job {
    exe: PathBuf,
    dir: PathBuf,
    base: Settings,
    memory_mb: u32,
    threads: u8,
}

enum Fail {
    Cancelled,
    Text(String),
}

fn worker(job: Job, tx: Sender<Msg>, cancel: Arc<AtomicBool>) {
    let mut runs: Vec<(Preset, Sample)> = Vec::new();
    loop {
        match gp::next_step(&runs) {
            Step::Test(preset) => {
                let _ = tx.send(Msg::Stage(format!(
                    "Testing {} ({} of up to {MAX_RUNS})",
                    preset.name(),
                    runs.len() + 1
                )));
                match run_one(&job, preset, &cancel) {
                    Ok(sample) => runs.push((preset, sample)),
                    Err(Fail::Cancelled) => {
                        let _ = tx.send(Msg::Cancelled);
                        return;
                    }
                    Err(Fail::Text(text)) => {
                        let _ = tx.send(Msg::Failed(text));
                        return;
                    }
                }
            }
            Step::Done(_) => {
                let when = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                match BenchReport::from_runs(when, runs) {
                    Some(report) => {
                        // A report that cannot be saved is still shown; it is just gone next time.
                        let _ = report.save();
                        let _ = tx.send(Msg::Done(report));
                    }
                    None => {
                        let _ = tx.send(Msg::Failed("The test ended without a result.".into()));
                    }
                }
                return;
            }
        }
    }
}

/// One run: the game in capture mode on the benchmark poses with `preset`'s settings, then its frame log read back.
fn run_one(job: &Job, preset: Preset, cancel: &AtomicBool) -> Result<Sample, Fail> {
    let io = |what: &str, e: std::io::Error| Fail::Text(format!("Could not {what}: {e}"));
    fs::create_dir_all(&job.dir).map_err(|e| io("prepare the test folder", e))?;
    let settings = gp::bench_settings(&job.base, preset);
    fs::write(job.dir.join("settings.txt"), settings.to_text())
        .map_err(|e| io("write the test settings", e))?;
    let log = job.dir.join(format!("frames_{}.log", preset.key()));
    let _ = fs::remove_file(&log);
    let errors = job.dir.join(format!("stderr_{}.txt", preset.key()));
    let stderr = File::create(&errors).map_err(|e| io("open the test log", e))?;

    let mut cmd = Command::new(&job.exe);
    cmd.env("ORVALE_CONFIG_DIR", &job.dir)
        .env("TERRANE_CAPTURE", BENCH_POSES)
        .env("TERRANE_CAPTURE_NOIMAGE", "1")
        .env("TERRANE_CAPTURE_HOLD", BENCH_HOLD_SECS.to_string())
        .env("TERRANE_CAPTURE_SIZE", BENCH_SIZE)
        .env("TERRANE_FRAME_LOG", &log)
        .env("TERRANE_FRAME_LOG_SETTLED", "1")
        .env("TERRANE_MEMORY_MB", job.memory_mb.to_string())
        .env("ORVALE_CHEATS", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr));
    if job.threads > 0 {
        cmd.env("TERRANE_MESH_THREADS", job.threads.to_string());
    }
    let mut child = process::quiet(&mut cmd)
        .spawn()
        .map_err(|e| io("start the game", e))?;
    let started = Instant::now();
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Fail::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > RUN_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Fail::Text(format!(
                    "The {} test took longer than {} minutes and was stopped.",
                    preset.name(),
                    RUN_TIMEOUT.as_secs() / 60
                )));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(150)),
            Err(e) => return Err(io("watch the game", e)),
        }
    };
    if !status.success() {
        return Err(Fail::Text(format!(
            "The game stopped ({status}) during the {} test. Its messages are in {}.",
            preset.name(),
            errors.display()
        )));
    }
    let text = fs::read_to_string(&log).unwrap_or_default();
    gp::summarize(&text).ok_or_else(|| {
        Fail::Text(format!(
            "The {} test finished without enough steady frames to measure. The frame log is {}.",
            preset.name(),
            log.display()
        ))
    })
}

/// The sheet. `blocked` is why a test cannot start, if it cannot; `start` is set when the player presses the button.
fn body(
    ui: &mut egui::Ui,
    height: f32,
    st: &mut State,
    s: &mut Settings,
    blocked: Option<&'static str>,
    start: &mut bool,
) -> bool {
    let mut changed = false;
    ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
    egui::ScrollArea::vertical()
        .max_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let current = gp::detect(s);
            let now = match current {
                Some(p) => format!("Your game is set to {}.", p.name()),
                None => "Your graphics are set by hand, so no preset is active.".to_owned(),
            };
            ui.label(RichText::new(now).size(theme::SIZE_BODY).color(color(theme::CREAM)));
            ui.label(
                RichText::new("A preset sets render distance, detail levels, leaves, clouds and smooth lighting. Nothing else.")
                    .size(14.0)
                    .color(color(theme::FAINT)),
            );
            ui.add_space(10.0);

            // The three cards, side by side.
            let gap = 10.0;
            let width = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
            let recommended = st.report.as_ref().map(|r| r.recommended);
            let mut picked = None;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for preset in PRESETS {
                    let clicked = preset_card(
                        ui,
                        width,
                        preset,
                        Marks {
                            current: current == Some(preset),
                            recommended: recommended == Some(preset),
                            selected: st.selected == Some(preset),
                        },
                    );
                    if clicked {
                        picked = Some(preset);
                    }
                }
            });
            if let Some(p) = picked {
                st.selected = Some(p);
                st.note = None;
            }
            ui.add_space(10.0);

            changed |= card(ui, "Apply a preset", |ui| {
                let mut c = false;
                if std::mem::take(&mut st.scroll_to_apply) {
                    ui.scroll_to_cursor(Some(egui::Align::TOP));
                }
                match st.selected {
                    None => {
                        ui.label(hint("Pick a card above to see what it would change."));
                    }
                    Some(p) if p.matches(s) => {
                        ui.label(hint(&format!("Your game already uses {}.", p.name())));
                    }
                    Some(p) => {
                        ui.label(
                            RichText::new(format!("Applying {} changes:", p.name()))
                                .size(theme::SIZE_BODY)
                                .color(color(theme::CREAM)),
                        );
                        ui.add_space(2.0);
                        for ch in p.changes(s) {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{}:", ch.label))
                                        .size(14.0)
                                        .color(color(theme::MUTED)),
                                );
                                ui.label(
                                    RichText::new(format!("{} to {}", ch.from, ch.to))
                                        .size(14.0)
                                        .color(color(theme::GLOW)),
                                );
                            });
                        }
                        ui.add_space(4.0);
                        ui.label(hint(
                            "Field of view, controls, sound and the rest stay as they are. It takes effect the next time the game starts.",
                        ));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let apply = ui::bevel_button(
                                ui,
                                "gfx_apply",
                                &format!("Apply {}", p.name()),
                                Vec2::new(170.0, 40.0),
                                ui::Style::Primary,
                                true,
                            );
                            if apply.clicked() {
                                p.apply(s);
                                st.note = Some(Note {
                                    text: format!("Applied {}. It takes effect the next time the game starts.", p.name()),
                                    error: false,
                                });
                                c = true;
                            }
                            let keep = ui::bevel_button(
                                ui,
                                "gfx_keep",
                                "Keep mine",
                                Vec2::new(140.0, 40.0),
                                ui::Style::Secondary,
                                true,
                            );
                            if keep.clicked() {
                                st.selected = None;
                            }
                        });
                    }
                }
                if let Some(note) = st.note.as_ref().filter(|n| !n.error) {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&note.text)
                            .size(14.0)
                            .color(color(theme::RARITY_UNCOMMON)),
                    );
                }
                c
            });

            card(ui, "Test this PC", |ui| {
                if st.run.is_none() {
                    ui.label(hint(
                        "Runs the game out of sight on three fixed views and measures how smoothly it draws, then suggests a preset. It takes one to two minutes and changes nothing until you press Apply.",
                    ));
                    ui.add_space(8.0);
                }
                if let Some(run) = &st.run {
                    let t = run.started.elapsed().as_secs();
                    ui.label(
                        RichText::new(format!("{}... {}:{:02}", run.stage, t / 60, t % 60))
                            .size(theme::SIZE_BODY)
                            .color(color(theme::EMBER)),
                    );
                    ui.label(hint("Leave other programs alone until it finishes."));
                    ui.add_space(6.0);
                    let cancel = ui::bevel_button(
                        ui,
                        "gfx_cancel",
                        "Cancel",
                        Vec2::new(140.0, 40.0),
                        ui::Style::Secondary,
                        true,
                    );
                    if cancel.clicked() {
                        st.cancel();
                    }
                } else {
                    let go = ui::bevel_button(
                        ui,
                        "gfx_test",
                        if st.report.is_some() { "Test again" } else { "Test this PC" },
                        Vec2::new(170.0, 40.0),
                        ui::Style::Secondary,
                        blocked.is_none(),
                    );
                    if go.clicked() {
                        *start = true;
                    }
                    if let Some(why) = blocked {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(why).size(14.0).color(color(theme::EMBER)),
                        );
                    }
                }
                if let Some(note) = st.note.as_ref().filter(|n| n.error) {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&note.text)
                            .size(14.0)
                            .color(color(theme::EMBER)),
                    );
                }
                if let (Some(report), None) = (&st.report, &st.run) {
                    ui.add_space(10.0);
                    let when = UNIX_EPOCH + Duration::from_secs(report.when);
                    ui.label(
                        RichText::new(format!(
                            "Last test, {}: {} suits this PC.",
                            worlds::ago(Some(when)),
                            report.recommended.name()
                        ))
                        .size(theme::SIZE_BODY)
                        .color(color(theme::CREAM)),
                    );
                    ui.label(hint(&report.reason()));
                    ui.add_space(2.0);
                    for (p, sample) in &report.runs {
                        ui.label(
                            RichText::new(format!(
                                "{}: {:.0} fps on average, {:.0} in the slowest view",
                                p.name(),
                                sample.fps,
                                sample.fps_min
                            ))
                            .size(14.0)
                            .color(color(theme::MUTED)),
                        );
                    }
                    ui.add_space(2.0);
                    ui.label(hint(
                        "Measured at 1920 by 1080 with vsync off, so it shows what the card can do, not your monitor's limit.",
                    ));
                }
                false
            });
        });
    changed
}

/// A line of small faint text.
fn hint(text: &str) -> RichText {
    RichText::new(text).size(14.0).color(color(theme::FAINT))
}

/// What to say about a card besides its name.
struct Marks {
    current: bool,
    recommended: bool,
    selected: bool,
}

/// One preset card. Returns true when it was clicked.
fn preset_card(ui: &mut egui::Ui, width: f32, preset: Preset, marks: Marks) -> bool {
    let id = egui::Id::unique(("graphics_card", preset.key()));
    let rect = ui.available_rect_before_wrap();
    let hover = ui
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|p| Rect::from_min_size(rect.min, Vec2::new(width, CARD_HEIGHT)).contains(p));
    let fill = if marks.selected || hover {
        color(theme::PANEL_HI)
    } else {
        color(theme::SHADE)
    };
    let stroke = if marks.selected {
        Stroke::new(2.0, color(theme::EMBER))
    } else {
        Stroke::new(1.0, color(theme::STROKE))
    };
    let framed = egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(theme::CONTROL_RADIUS)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(width - 24.0 - 2.0);
            ui.set_min_height(CARD_HEIGHT - 26.0);
            // The cards sit in a horizontal row, so each one sets its own top-down layout.
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(label(preset.name(), 24.0, theme::CREAM));
                // Always one line tall, so the cards line up whether or not they carry a badge.
                let badge = match (marks.current, marks.recommended) {
                    (true, true) => Some(("IN USE, RECOMMENDED", theme::EMBER)),
                    (true, false) => Some(("IN USE", theme::RARITY_UNCOMMON)),
                    (false, true) => Some(("RECOMMENDED", theme::EMBER)),
                    (false, false) => None,
                };
                ui.label(
                    RichText::new(badge.map_or(" ", |b| b.0))
                        .size(13.0)
                        .color(color(badge.map_or(theme::FAINT, |b| b.1))),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(preset.blurb())
                        .size(14.0)
                        .color(color(theme::MUTED)),
                );
                ui.add_space(8.0);
                for line in preset.values().lines() {
                    ui.label(RichText::new(line).size(14.0).color(color(theme::CREAM)));
                }
            });
        });
    let response = ui
        .interact(framed.response.rect, id, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.clicked()
}

/// The icon-row glyph: a monitor with three rising bars.
pub fn icon(painter: &egui::Painter, center: Pos2, radius: f32, c: theme::Rgb) {
    let stroke = Stroke::new(1.8, color(c));
    let p = |x: f32, y: f32| center + Vec2::new(x * radius, y * radius);
    let screen = Rect::from_min_max(p(-1.0, -0.85), p(1.0, 0.45));
    painter.rect_stroke(screen, 1.0, stroke, egui::StrokeKind::Middle);
    painter.line_segment([p(0.0, 0.45), p(0.0, 0.85)], stroke);
    painter.line_segment([p(-0.5, 0.9), p(0.5, 0.9)], stroke);
    for (i, top) in [0.05_f32, -0.2, -0.45].into_iter().enumerate() {
        let x = -0.5 + 0.5 * i as f32;
        painter.line_segment([p(x, 0.25), p(x, top)], stroke);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A stand-in for the game: checks the environment the launcher sets, then writes a frame log with the given
    /// speed (`fps_by_view` is shell lines that set `fps` and `p95`).
    fn fake_game(dir: &std::path::Path, fps_by_view: &str) -> PathBuf {
        let path = dir.join("fake_game.sh");
        let script = format!(
            r#"#!/bin/sh
set -e
test "$TERRANE_CAPTURE" = "{BENCH_POSES}"
test -n "$ORVALE_CONFIG_DIR"
{fps_by_view}
for i in 1 2 3; do
  echo "t=${{i}}.0s frames=300 fps=$fps p50=5.00ms p95=${{p95}}ms p99=20.00ms quiet=1" >> "$TERRANE_FRAME_LOG"
done
"#
        );
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn job(root: &std::path::Path, exe: PathBuf) -> Job {
        let mut base = Settings::default();
        base.fov_deg = 77.0;
        Job {
            exe,
            dir: root.join("bench"),
            base,
            memory_mb: 4096,
            threads: 0,
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("orvale-gfx-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_strong_pc_runs_medium_then_high_and_gets_high() {
        let root = temp("strong");
        // Fast at every preset: Medium has headroom, so High is tried, and holds.
        let exe = fake_game(&root, "fps=130; p95=8.00");
        let (tx, rx) = mpsc::channel();
        worker(job(&root, exe), tx, Arc::new(AtomicBool::new(false)));
        let mut done = None;
        let mut stages = Vec::new();
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Stage(s) => stages.push(s),
                Msg::Done(r) => done = Some(r),
                Msg::Failed(e) => panic!("failed: {e}"),
                Msg::Cancelled => panic!("cancelled"),
            }
        }
        let report = done.expect("a report");
        assert_eq!(report.recommended, Preset::High);
        assert_eq!(report.runs.len(), 2);
        assert_eq!(stages.len(), 2);
        assert!(
            stages[0].contains("Medium") && stages[1].contains("High"),
            "{stages:?}"
        );
        // Each run wrote its own settings, with the player's field of view kept, in the test folder only.
        let last = fs::read_to_string(root.join("bench/settings.txt")).unwrap();
        assert!(last.contains("fov_deg = 77"), "{last}");
        let high_view = Preset::High.values().view_distance;
        assert!(
            last.contains(&format!("view_distance = {high_view}")),
            "last run was High: {last}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_weak_pc_runs_medium_then_low_and_gets_low() {
        let root = temp("weak");
        // Slow whatever the view: Medium misses the target, Low is recommended anyway.
        let exe = fake_game(&root, "fps=30; p95=40.00");
        let (tx, rx) = mpsc::channel();
        worker(job(&root, exe), tx, Arc::new(AtomicBool::new(false)));
        let mut report = None;
        while let Ok(m) = rx.try_recv() {
            if let Msg::Done(r) = m {
                report = Some(r);
            }
        }
        let report = report.expect("a report");
        assert_eq!(report.recommended, Preset::Low);
        assert_eq!(report.runs.len(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_game_that_fails_or_logs_nothing_is_reported_not_guessed() {
        let root = temp("broken");
        let crash = root.join("crash.sh");
        fs::write(&crash, "#!/bin/sh\nexit 3\n").unwrap();
        fs::set_permissions(&crash, fs::Permissions::from_mode(0o755)).unwrap();
        let (tx, rx) = mpsc::channel();
        worker(job(&root, crash), tx, Arc::new(AtomicBool::new(false)));
        let failed = rx
            .try_iter()
            .find_map(|m| {
                if let Msg::Failed(e) = m {
                    Some(e)
                } else {
                    None
                }
            })
            .expect("a failure");
        assert!(failed.contains("The game stopped"), "{failed}");

        let silent = root.join("silent.sh");
        fs::write(&silent, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&silent, fs::Permissions::from_mode(0o755)).unwrap();
        let (tx, rx) = mpsc::channel();
        worker(job(&root, silent), tx, Arc::new(AtomicBool::new(false)));
        let failed = rx
            .try_iter()
            .find_map(|m| {
                if let Msg::Failed(e) = m {
                    Some(e)
                } else {
                    None
                }
            })
            .expect("a failure");
        assert!(failed.contains("without enough steady frames"), "{failed}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cancel_stops_the_game_and_reports_it() {
        let root = temp("cancel");
        let slow = root.join("slow.sh");
        fs::write(&slow, "#!/bin/sh\nsleep 30\n").unwrap();
        fs::set_permissions(&slow, fs::Permissions::from_mode(0o755)).unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let flag = cancel.clone();
        let started = Instant::now();
        let handle = std::thread::spawn(move || worker(job(&root, slow), tx, flag));
        std::thread::sleep(Duration::from_millis(400));
        cancel.store(true, Ordering::Relaxed);
        handle.join().unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the child was not killed"
        );
        assert!(rx.try_iter().any(|m| matches!(m, Msg::Cancelled)));
    }
}
