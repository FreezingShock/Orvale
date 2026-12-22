//! Orvale launcher: the first thing the player sees. A borderless themed window: a slideshow of real screenshots
//! fills it, a column on the left holds an icon row, the latest update and the controls, and the round
//! Play (or Update) button sits bottom right. Settings and the update feed open as side sheets. Play starts the game
//! (`terrane_app`, next to this file) and closes the window. Update pulls origin/main and rebuilds the game; then the
//! window rebuilds itself and opens again.
//! On Windows it is built without a console, so double-clicking it shows only this window.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod crash;
mod eta;
mod graphics;
mod installed;
mod panorama;
mod process;
mod single;
mod ui;
mod worlds;

use eframe::egui::{
    self, Color32, FontData, FontFamily, Id, Order, Pos2, Rect, RichText, Sense, Stroke, Vec2,
    ViewportCommand,
};
use orvale_shell::history::{self, Commit};
use orvale_shell::install;
use orvale_shell::memory as sizing;
use orvale_shell::patch_notes::{self, Notes};
use orvale_shell::settings::Settings;
use orvale_shell::update::{self, Status};
use orvale_shell::updates;
use orvale_shell::{theme, version};
use process::Event;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The game's program name without its extension.
const GAME: &str = "terrane_app";
/// The window: wide enough for a screenshot and a column beside it. It opens at WIDTH by HEIGHT and can be
/// dragged no smaller than MIN_WIDTH by MIN_HEIGHT. Below TIGHT_BELOW tall, the left column tightens its spacing
/// so the how-to card still fits; at and above it the column keeps its full spacing.
const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 700.0;
const MIN_WIDTH: f32 = 960.0;
const MIN_HEIGHT: f32 = 640.0;
const TIGHT_BELOW: f32 = 700.0;
/// The resize grips along the edges and corners. The window has no frame, so these stand in for the system's
/// border: a grip of EDGE points along each side, and CORNER points square at each corner.
const GRIP_EDGE: f32 = 6.0;
const GRIP_CORNER: f32 = 14.0;
/// The "Your worlds" card. The column's height besides the world rows (the top block, the card's heading and
/// Continue button, and the How to play button), tight and full spacing; and the height of one saved world. Rows
/// past what the column has room for are counted in the card's heading as "N more".
const WORLDS_ROOM_TIGHT: f32 = 408.0;
const WORLDS_ROOM_FULL: f32 = 448.0;
const WORLD_ROW: f32 = 62.0;
const WORLDS_MAX: usize = 8;
const WORLDS_REFRESH: Duration = Duration::from_secs(10);
/// How long an update's restart may take before the old window gives up. A rebuild can take several minutes.
const HANDOVER_TIMEOUT: Duration = Duration::from_secs(20 * 60);
/// Once the restart script has ended, how long the new launcher has to show up. A script that opened the previous
/// version (exit code 3) has already started one, so this only covers the moment it takes to start.
const HANDOVER_GRACE: Duration = Duration::from_secs(15);
/// The GitHub link in the icon row.
const REPO: &str = "https://github.com/FreezingShock/Orvale";
/// Commits added to the update feed each time the user scrolls near its end.
const PAGE: usize = 20;
const SHEET_TIME: f32 = 0.28;
/// The buttons in the icon row under the worlds: Settings, Graphics, Update history, GitHub, Check origin.
const ICONS: usize = 5;
/// Modal dialogs: the width, and the most height they take on a tall window.
const MODAL_WIDTH: f32 = 680.0;
const MODAL_MAX_HEIGHT: f32 = 720.0;
/// The left column: where it starts and how wide it is. It sits below the top strip.
const COLUMN_X: f32 = 26.0;
const COLUMN_W: f32 = 320.0;
/// The top strip with the brand title and the window buttons.
const TOP: f32 = 64.0;
/// How tall the brand title is in the top strip.
const TITLE_H: f32 = 58.0;
/// The Play / Update button, bottom right: a stone rectangle this size.
const PLAY_SIZE: Vec2 = Vec2::new(220.0, 90.0);
/// Seconds each screenshot stays up, and how long its crossfade takes.
const SLIDE_SECS: f32 = 6.0;
const FADE_SECS: f32 = 1.0;
/// How far the current screenshot zooms in while it is up: 5 per cent over the slide.
const ZOOM: f32 = 0.05;
/// The shape of the screenshots in `assets/shots`: the asset step cropped them to 880 by 600.
const SHOT_W: f32 = 880.0;
const SHOT_H: f32 = 600.0;

/// One carousel slide: the PNG built into the program, and its caption.
struct Shot {
    bytes: &'static [u8],
    caption: &'static str,
}

/// The carousel, in order. The frames are captures of the game's own capture presets.
const SHOTS: [Shot; 5] = [
    Shot {
        bytes: include_bytes!("../assets/shots/plaza.png"),
        caption: "Village plaza",
    },
    Shot {
        bytes: include_bytes!("../assets/shots/far_view.png"),
        caption: "Far view over the coast",
    },
    Shot {
        bytes: include_bytes!("../assets/shots/ring_water.png"),
        caption: "The bay at dusk",
    },
    Shot {
        bytes: include_bytes!("../assets/shots/leaves_close.png"),
        caption: "Leaves up close",
    },
    Shot {
        bytes: include_bytes!("../assets/shots/shore_band.png"),
        caption: "The shore",
    },
];

/// The how-to-play card: each key, then what it does.
/// The How to play sheet in three groups, each line an action and what it does. The keys come from the player's
/// own settings (`Settings::keys`), so a rebind shows here. Several actions on one line share one chip.
const HELP: [(&str, &[(&[&str], &str)]); 3] = [
    (
        "Moving",
        &[
            (&["forward", "left", "back", "right"], "Walk"),
            (&["up"], "Jump, or rise while flying"),
            (&["down"], "Sink while flying"),
            (&["sprint"], "Run"),
            (&["fly"], "Fly"),
        ],
    ),
    (
        "Doing",
        &[
            (&["break"], "Hold to break"),
            (&["place"], "Place or use"),
            (&["pick_block"], "Pick the block you look at"),
            (&["hotbar_1", "hotbar_9"], "Choose a hotbar slot"),
            (&["drop"], "Drop the held item"),
            (&["sword_ability"], "Sword ability"),
        ],
    ),
    (
        "Menus",
        &[
            (&["pack"], "Pack"),
            (&["hub"], "Hearthbook"),
            (&["map"], "Map"),
            (&["chat"], "Chat"),
            (&["view"], "Camera view"),
            (&["debug"], "Debug plate"),
        ],
    ),
];

fn main() -> eframe::Result {
    // An installed copy: answer the installer's own calls first, then work from the player's folder. Both do nothing in
    // a build from a checkout.
    installed::startup();
    install::enter_user_folder();
    if let Some(code) = installed::command(game_path("")) {
        std::process::exit(code);
    }
    // Group this window with the pinned Orvale shortcut on the taskbar (see orvale_shell::taskbar).
    orvale_shell::taskbar::set_app_id();
    // `orvale_launcher --refresh-panoramas`: bake the carousel's pictures now, with no window, then exit.
    if std::env::args().any(|arg| arg == "--refresh-panoramas") {
        let settings = Settings::load();
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        let root = std::env::current_exe()
            .ok()
            .and_then(|exe| update::repo_root(&exe));
        let base = panorama::base(root.as_deref(), exe_dir.as_deref());
        let code = match game_path(&settings.game_folder) {
            Some(game) => panorama::refresh_cli(&base, &game),
            None => 1,
        };
        std::process::exit(code);
    }
    // A launcher started to reopen after a game has closed waits for that game first. It has no window meanwhile.
    if let Some(game) = process::reopen_after() {
        process::wait_until_exited(game);
    }
    // Only one launcher runs at a time. A second one asks the first to show its window, and exits.
    let lock = match single::claim() {
        single::Claim::Owner(lock) => lock,
        single::Claim::Taken => {
            single::ask_to_raise();
            return Ok(());
        }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Orvale")
            .with_inner_size([WIDTH, HEIGHT])
            .with_min_inner_size([MIN_WIDTH, MIN_HEIGHT])
            .with_resizable(true)
            .with_decorations(false)
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: orvale_shell::icon::RGBA.to_vec(),
                width: orvale_shell::icon::SIZE,
                height: orvale_shell::icon::SIZE,
            })),
        ..Default::default()
    };
    eframe::run_native(
        "Orvale",
        options,
        Box::new(move |cc| {
            apply_theme(&cc.egui_ctx);
            single::watch(cc.egui_ctx.clone());
            Ok(Box::new(Launcher::new(&cc.egui_ctx, lock)))
        }),
    )
}

/// Which side sheet is open. Both slide in from the right over the main screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sheet {
    Settings,
    Updates,
    Help,
    Graphics,
}

/// An update in progress: the stage label, the ring, and the last few lines of output.
struct Running {
    label: &'static str,
    progress: f32,
    lines: Vec<String>,
    started: Instant,
    /// Whether the restart step is listed; only when the launcher's own code changed.
    restart: bool,
}

/// A restart after an update. The old window stays open, showing "Updating", until the new launcher says it is up.
/// If the restart script ends and no launcher came up, the update failed and the window says so.
struct Handover {
    since: Instant,
    /// The restart script (`Orvale.vbs` or `scripts/update_and_run.sh`).
    script: std::process::Child,
    /// When the script ended, if it has.
    ended: Option<Instant>,
}

/// The slideshow behind the main screen: the decoded screenshots, the one up now, and the one fading out.
struct Carousel {
    slides: Vec<(egui::TextureHandle, &'static str)>,
    current: usize,
    previous: usize,
    /// When the current slide came up, on egui's clock in seconds.
    since: f64,
}

impl Carousel {
    /// Slides from a baked set when `set` is complete, otherwise the PNGs built into the launcher.
    fn new(ctx: &egui::Context, set: Option<&std::path::Path>) -> Self {
        let baked = set.and_then(|dir| load_set(ctx, dir));
        let slides = baked.unwrap_or_else(|| {
            SHOTS
                .iter()
                .filter_map(|shot| {
                    let image = decode_shot(shot.bytes)?;
                    let texture =
                        ctx.load_texture(shot.caption, image, egui::TextureOptions::LINEAR);
                    Some((texture, shot.caption))
                })
                .collect()
        });
        Carousel {
            slides,
            current: 0,
            previous: 0,
            since: ctx.input(|i| i.time),
        }
    }

    /// Move on to the next slide once the current one has been up for `SLIDE_SECS`.
    fn advance(&mut self, now: f64) {
        if self.slides.len() > 1 && (now - self.since) as f32 >= SLIDE_SECS {
            let next = (self.current + 1) % self.slides.len();
            self.go_to(next, now);
        }
    }

    fn go_to(&mut self, index: usize, now: f64) {
        if index < self.slides.len() && index != self.current {
            self.previous = self.current;
            self.current = index;
            self.since = now;
        }
    }

    fn caption(&self) -> &'static str {
        self.slides.get(self.current).map_or("", |slide| slide.1)
    }

    /// Paint the slides across `rect`. The current one zooms in slowly, and the last one fades out under it.
    fn paint(&self, painter: &egui::Painter, rect: Rect, now: f64) {
        let (Some(current), Some(previous)) = (
            self.slides.get(self.current),
            self.slides.get(self.previous),
        ) else {
            return;
        };
        let age = (now - self.since) as f32;
        let fade = (age / FADE_SECS).clamp(0.0, 1.0);
        if fade < 1.0 && self.previous != self.current {
            show_shot(painter, previous.0.id(), rect, 1.0 + ZOOM, 1.0);
        }
        let drift = terrane_core::noise::smoothstep(0.0, 1.0, age / SLIDE_SECS);
        show_shot(painter, current.0.id(), rect, 1.0 + ZOOM * drift, fade);
    }
}

/// Draw one screenshot over `rect`. It is cropped from the middle to fill the window without stretching, then
/// magnified by `zoom`, and `alpha` fades it in or out.
fn show_shot(painter: &egui::Painter, texture: egui::TextureId, rect: Rect, zoom: f32, alpha: f32) {
    let shot = SHOT_W / SHOT_H;
    let window = rect.width() / rect.height();
    let size = Vec2::new((window / shot).min(1.0), (shot / window).min(1.0)) / zoom;
    let uv = Rect::from_center_size(Pos2::new(0.5, 0.5), size);
    let tint = Color32::from_white_alpha((alpha.clamp(0.0, 1.0) * 255.0).round() as u8);
    painter.image(texture, rect, uv, tint);
}

/// Load a baked set's pictures in preset order. None unless every one is there and decodes.
fn load_set(
    ctx: &egui::Context,
    dir: &std::path::Path,
) -> Option<Vec<(egui::TextureHandle, &'static str)>> {
    panorama::PRESETS
        .iter()
        .map(|(preset, caption)| {
            let bytes = std::fs::read(dir.join(format!("{preset}.png"))).ok()?;
            let image = decode_shot(&bytes)?;
            let texture = ctx.load_texture(*caption, image, egui::TextureOptions::LINEAR);
            Some((texture, *caption))
        })
        .collect()
}

/// Decode one built-in PNG into an egui image. The shots are 8-bit RGB; anything else is skipped, and the
/// launcher falls back to the flat sunset.
fn decode_shot(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    if frame.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let size = [frame.width as usize, frame.height as usize];
    let count = size[0] * size[1];
    let rgba: Vec<u8> = match frame.color_type {
        png::ColorType::Rgb => buf[..count * 3]
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::Rgba => buf[..count * 4].to_vec(),
        _ => return None,
    };
    Some(egui::ColorImage::from_rgba_unmultiplied(size, &rgba))
}

/// The brand title built into the launcher. The test below proves it decodes.
fn brand_title() -> egui::ColorImage {
    decode_shot(orvale_shell::brand::TITLE_SMALL_PNG).unwrap_or_else(egui::ColorImage::example)
}

/// This machine's RAM in MiB: the total, and what is free now.
#[derive(Clone, Copy)]
struct Ram {
    total_mb: u64,
    available_mb: u64,
}

/// Read the machine's RAM with sysinfo. None when the OS does not report it.
fn read_ram() -> Option<Ram> {
    let mut sys = sysinfo::System::new().ok()?;
    sys.refresh_memory();
    let total = sys.total_memory();
    if total == 0 {
        return None;
    }
    const MIB: u64 = 1024 * 1024;
    Some(Ram {
        total_mb: total / MIB,
        available_mb: sys.available_memory() / MIB,
    })
}

struct Launcher {
    settings: Settings,
    /// The left column's content height last frame, so the column can sit centred in its band.
    column_h: f32,
    /// A settings save error, shown in the Settings sheet.
    status: String,
    /// The machine's RAM, read at start and again each time the Settings sheet opens.
    ram: Option<Ram>,
    /// What origin/main looks like from this checkout.
    update: Status,
    /// The checkout this program was built from, if any.
    root: Option<PathBuf>,
    running: Option<Running>,
    /// Set when an update succeeded: the confirmation animation runs from here, then the window restarts.
    confirmed_at: Option<Instant>,
    /// Whether the finished update changed the launcher itself. Only then does the window restart; a game-only
    /// update applies in place, because the launcher reads the version and history at run time.
    restart_needed: bool,
    /// Play was clicked while the update ran: start the game the moment the update lands.
    play_queued: bool,
    /// Failure text from the last update, shown under the status line.
    update_error: Option<String>,
    /// The crash card, shown when the game stopped with an error (see `crash.rs`).
    crash: Option<crash::Crash>,
    /// Update feed, newest first: the cache at start, replaced when origin answers.
    feed: Vec<Commit>,
    /// Player notes from PR bodies (cache plus the bundled snapshot), keyed by short hash.
    notes: Notes,
    /// How many feed entries are shown. Grows by `PAGE` as the user scrolls down.
    feed_shown: usize,
    sheet: Option<Sheet>,
    /// The Graphics sheet: preset cards and the "Test this PC" run (see `graphics.rs`).
    graphics: graphics::State,
    carousel: Carousel,
    /// A baked set that finished, to show on the next frame (see `panorama`).
    pending_set: Option<PathBuf>,
    /// How far each icon-row pill is open, 0 closed to 1 open, eased frame by frame.
    icon_open: [f32; ICONS],
    /// Set once the launcher has started an update by itself, so a failed update is not retried on a loop.
    auto_started: bool,
    /// Set after Play starts the game with the launcher left open.
    game_started: bool,
    /// The game's process, when Play started it with the launcher left open. Checked each frame for its exit code.
    game_child: Option<std::process::Child>,
    /// The brand title, drawn in the top strip.
    brand: egui::TextureHandle,
    /// The saved worlds, newest first, read from the saves folder and refreshed every `WORLDS_REFRESH`.
    worlds: worlds::Saves,
    /// The saves card shows characters instead of worlds.
    show_characters: bool,
    worlds_at: Instant,
    /// The single-instance lock (see `single.rs`). Dropped just before an update restarts the launcher, so the new
    /// one can take it at once.
    lock: Option<std::fs::File>,
    /// Set while an update's restart is under way (see `Handover`).
    handover: Option<Handover>,
    tx: Sender<Event>,
    rx: Receiver<Event>,
}

impl Launcher {
    /// When the game started by Play has closed with a non-zero exit code, show why: the reason it recorded, or the
    /// exit status. A clean exit clears the handle and shows nothing.
    fn check_game_exit(&mut self) {
        let Some(child) = self.game_child.as_mut() else {
            return;
        };
        let Ok(Some(status)) = child.try_wait() else {
            return;
        };
        self.game_child = None;
        if !status.success() {
            self.crash = Some(crash::Crash::from_exit(&status.to_string()));
        }
    }

    fn new(ctx: &egui::Context, lock: Option<std::fs::File>) -> Self {
        let settings = Settings::load();
        let root = std::env::current_exe()
            .ok()
            .and_then(|exe| update::repo_root(&exe));
        let (tx, rx) = mpsc::channel();
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from));
        let panoramas = panorama::base(root.as_deref(), exe_dir.as_deref());
        let game = game_path(&settings.game_folder);
        let mut launcher = Launcher {
            carousel: Carousel::new(ctx, panorama::newest(&panoramas).as_deref()),
            pending_set: None,
            settings,
            column_h: 0.0,
            status: String::new(),
            ram: read_ram(),
            update: Status::Checking,
            root,
            running: None,
            confirmed_at: None,
            restart_needed: false,
            play_queued: false,
            // A crash the game recorded on its last run, shown once (see `orvale_shell::start_error`).
            update_error: None,
            crash: crash::Crash::leftover(),
            // An installed copy has no git to ask, so its feed is the history it was built with.
            feed: if install::PACKAGED {
                history::parse_log(&history::bundled_text())
            } else {
                history::load_cache()
            },
            notes: patch_notes::load(),
            feed_shown: PAGE,
            sheet: None,
            graphics: graphics::State::new(),
            icon_open: [0.0; ICONS],
            auto_started: false,
            game_started: false,
            game_child: None,
            brand: ctx.load_texture(
                "brand",
                brand_title(),
                // Mipmaps keep the fine edges of the lettering smooth at a third of the picture's size.
                egui::TextureOptions {
                    mipmap_mode: Some(egui::TextureFilter::Linear),
                    ..egui::TextureOptions::LINEAR
                },
            ),
            worlds: worlds::load(),
            // Capture hook: ORVALE_LAUNCHER_TAB=characters opens the saves card on its characters tab.
            show_characters: std::env::var("ORVALE_LAUNCHER_TAB").is_ok_and(|v| v == "characters"),
            worlds_at: Instant::now(),
            lock,
            handover: None,
            tx,
            rx,
        };
        // Bake this milestone's panoramas in the background if there are none yet (see `panorama`).
        if let Some(game) = game {
            panorama::ensure(panoramas, game, launcher.tx.clone());
        }
        launcher.start_check();
        // Capture hook: ORVALE_LAUNCHER_DEMO_UPDATE=<step>,<percent>,<seconds> shows a made-up update in progress, so
        // the progress card can be screenshotted without a real pull and build. Nothing runs.
        if let Ok(demo) = std::env::var("ORVALE_LAUNCHER_DEMO_UPDATE") {
            let mut it = demo
                .split(',')
                .map(|p| p.trim().parse::<f32>().unwrap_or(0.0));
            let (step, pct, secs) = (
                it.next().unwrap_or(2.0),
                it.next().unwrap_or(50.0),
                it.next().unwrap_or(60.0),
            );
            launcher.running = Some(Running {
                label: process::steps()[(step as usize).min(process::steps().len() - 1)],
                progress: pct / 100.0,
                lines: Vec::new(),
                started: Instant::now() - Duration::from_secs_f32(secs),
                restart: step as usize >= process::steps().len() - 1,
            });
        }
        // Capture hook: ORVALE_LAUNCHER_OPEN=updates opens the Update log at start.
        if std::env::var("ORVALE_LAUNCHER_OPEN").as_deref() == Ok("updates") {
            launcher.sheet = Some(Sheet::Updates);
        }
        launcher
    }

    /// Ask origin about updates (and refresh the feed), if the setting is on and there is a checkout.
    fn start_check(&mut self) {
        if install::PACKAGED {
            self.update = if self.settings.check_updates {
                installed::check(self.tx.clone());
                Status::Checking
            } else {
                Status::Skipped
            };
            return;
        }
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

    /// Start the game, then close the launcher if the settings say so. The game gets the launcher's memory, thread
    /// and cheat settings as environment variables, and the launch arguments on its command line.
    fn play(&mut self, ctx: &egui::Context, seed: Option<u64>) {
        if self.graphics.busy() {
            self.update_error =
                Some("A graphics test is running. Wait for it, or cancel it.".into());
            return;
        }
        let Some(exe) = game_path(&self.settings.game_folder) else {
            self.update_error = Some("Could not find the game folder.".into());
            return;
        };
        if !exe.exists() {
            self.update_error = Some(format!("Could not find {}.", exe.display()));
            return;
        }
        // The game gets the setting, but never more than this machine's most (see `sizing::max_mb`).
        let memory = sizing::setting_for(
            self.settings.memory_mb,
            self.ram
                .map_or(u64::from(sizing::SETTING_MAX_MB), |r| r.total_mb),
        );
        // A background panorama bake is a second game running in the same memory and on the same card; stop it first.
        panorama::stop_for_play();
        let mut cmd = Command::new(&exe);
        if let Some(seed) = seed {
            // The game takes the world's seed as its first argument.
            cmd.arg(seed.to_string());
        }
        cmd.args(self.settings.launch_args.split_whitespace())
            .env("TERRANE_MEMORY_MB", memory.to_string())
            .env("ORVALE_THREADS", self.settings.worker_threads.to_string())
            .env(
                "ORVALE_CHEATS",
                if self.settings.cheats { "1" } else { "0" },
            );
        // The engine reads its mesh thread count from TERRANE_MESH_THREADS (a number of at least one). 0 means
        // automatic, so the variable is only set for an explicit choice and the engine keeps its own default.
        if self.settings.worker_threads > 0 {
            cmd.env(
                "TERRANE_MESH_THREADS",
                self.settings.worker_threads.to_string(),
            );
        }
        match process::quiet(&mut cmd).spawn() {
            Ok(child) if self.settings.close_on_play => {
                // The game is running. Set up a launcher to open again once it has closed, then close this window.
                // If that cannot be set up, this window stays open rather than leave nothing running.
                match process::spawn_reopen(child.id()) {
                    Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
                    Err(e) => {
                        self.game_started = true;
                        self.update_error = Some(format!("{e}. The launcher stays open."));
                    }
                }
            }
            Ok(child) => {
                self.game_started = true;
                self.game_child = Some(child);
            }
            Err(e) => self.update_error = Some(format!("Could not start the game: {e}")),
        }
    }

    fn begin_update(&mut self) {
        if install::PACKAGED {
            // The update replaces the program folder, so nothing in it may be running.
            if self.game_child.is_some() {
                self.update_error = Some("Close the game first, then press Update.".into());
                return;
            }
            if self.graphics.busy() {
                self.update_error =
                    Some("A graphics test is running. Wait for it, or cancel it.".into());
                return;
            }
            panorama::stop_for_play();
        }
        let root = self.root.clone();
        if root.is_none() && !install::PACKAGED {
            return;
        }
        self.update_error = None;
        self.running = Some(Running {
            label: process::steps()[0],
            progress: 0.0,
            lines: Vec::new(),
            started: Instant::now(),
            restart: false,
        });
        match root {
            Some(root) if !install::PACKAGED => process::update(root, self.tx.clone()),
            _ => installed::update(self.tx.clone()),
        }
    }

    /// Apply background events. Called once per frame.
    fn drain_events(&mut self) -> bool {
        self.check_game_exit();
        let mut launch_now = false;
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Checked(status) => {
                    let behind = matches!(status, Status::Behind(_) | Status::NewVersion(_));
                    self.update = status;
                    // Auto-update starts once per launch, so a failed update does not retry in a loop.
                    if behind
                        && self.settings.auto_update
                        && !self.auto_started
                        && self.running.is_none()
                    {
                        self.auto_started = true;
                        self.begin_update();
                    }
                }
                Event::History(commits) => self.feed = commits,
                Event::Notes(fetched) => self.notes.extend(fetched),
                Event::Panoramas(Ok(dir)) => self.pending_set = Some(dir),
                Event::Panoramas(Err(message)) => eprintln!("{message}"),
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
                Event::NeedsRestart => {
                    if let Some(run) = self.running.as_mut() {
                        run.restart = true;
                    }
                }
                Event::Updated(launcher_changed) => {
                    self.running = None;
                    if install::PACKAGED {
                        // Downloaded, not installed yet: the restart below installs it.
                        self.restart_needed = true;
                        self.play_queued = false;
                        self.confirmed_at = Some(Instant::now());
                        continue;
                    }
                    // Refresh the update log and notes from the new checkout at once; no launcher restart needed.
                    self.start_check();
                    self.restart_needed = launcher_changed;
                    self.update = Status::UpToDate;
                    self.confirmed_at = Some(Instant::now());
                    // Play was clicked mid-update: the build is finished and swapped in, so launch now. A launcher
                    // restart would drop the click, so only launch when no restart is needed.
                    if self.play_queued && !launcher_changed {
                        launch_now = true;
                    }
                    self.play_queued = false;
                }
                Event::Failed(message) => {
                    self.running = None;
                    self.play_queued = false;
                    self.update_error = Some(message);
                    if install::PACKAGED {
                        // Play opens again; the refresh icon asks once more.
                        self.update = Status::UpdateStuck(String::new());
                        continue;
                    }
                    // Still behind, so Play stays locked; ask origin again.
                    self.start_check();
                }
            }
        }
        launch_now
    }

    /// After the confirmation animation: start the restart script. This window keeps the lock and stays open, showing
    /// "Updating", until the new launcher says it is ready (see `check_handover`).
    fn finish_confirmation(&mut self, ctx: &egui::Context) {
        let Some(at) = self.confirmed_at else { return };
        if at.elapsed() < Duration::from_millis(1400) {
            return;
        }
        self.confirmed_at = None;
        if !self.restart_needed {
            return;
        }
        if install::PACKAGED {
            // The updater waits for this window to close, swaps the program folder and opens Orvale again.
            match installed::install_and_restart() {
                Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
                Err(e) => {
                    self.update_error = Some(e);
                    self.update = Status::UpdateStuck(String::new());
                }
            }
            return;
        }
        let Some(root) = self.root.clone() else {
            return;
        };
        // Clear any "ready" marker left by an earlier restart, so it cannot release the lock early.
        single::clear_ready();
        match process::relaunch(&root) {
            Ok(script) => {
                self.running = Some(Running {
                    label: process::STEPS[3],
                    progress: 1.0,
                    lines: vec![
                        "Orvale is rebuilding. This window closes when the new one opens.".into(),
                    ],
                    started: Instant::now(),
                    restart: true,
                });
                self.handover = Some(Handover {
                    since: Instant::now(),
                    script,
                    ended: None,
                });
            }
            Err(e) => self.update_error = Some(e),
        }
    }

    /// While a restart is under way. When the new launcher says it is ready, let go of the lock and close, so it can
    /// take the lock at once. If the restart script ends with no launcher ready (after `HANDOVER_GRACE`), or the wait
    /// runs out, keep the lock, stay open, and say so.
    fn check_handover(&mut self, ctx: &egui::Context) {
        let Some(handover) = self.handover.as_mut() else {
            return;
        };
        if handover.ended.is_none() && matches!(handover.script.try_wait(), Ok(Some(_))) {
            handover.ended = Some(Instant::now());
        }
        let (since, ended) = (handover.since, handover.ended);
        if single::is_ready() {
            self.handover = None;
            self.running = None;
            single::release(self.lock.take());
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let script_gone = ended.is_some_and(|at| at.elapsed() >= HANDOVER_GRACE);
        let timed_out = since.elapsed() >= HANDOVER_TIMEOUT;
        if !script_gone && !timed_out {
            return;
        }
        self.handover = None;
        self.running = None;
        self.update_error = Some(if timed_out {
            "The restart took too long. Close this window, then start Orvale again from its shortcut.".into()
        } else {
            "Orvale could not restart. Close this window, then start Orvale again. Details are in build_log.txt."
                .into()
        });
        // Ask origin again, as after a failed update.
        self.start_check();
    }

    /// The whole main screen: the slideshow, the top strip, the left column, the carousel controls and the status
    /// line. The round Play button is drawn after this, in its own layer (see `play_slot`).
    fn main_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, screen: Rect) {
        // A bake that just finished replaces the carousel's pictures (see `panorama`).
        if let Some(dir) = self.pending_set.take() {
            self.carousel = Carousel::new(ctx, Some(&dir));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(color(theme::NIGHT)))
            .show(ui, |ui| {
                let now = ctx.input(|i| i.time);
                self.background(ui.painter(), screen, now);
                self.title_strip(ui, ctx);
                // The column sits in the middle of its dark band, both ways: the same margin each side, and the
                // spare height split above and below (the content height is last frame's).
                let column = Rect::from_min_max(
                    Pos2::new(COLUMN_X, screen.top() + TOP + 14.0),
                    Pos2::new(COLUMN_X + COLUMN_W, screen.bottom() - 18.0),
                );
                let lift = ((column.height() - self.column_h) / 2.0).max(0.0).floor();
                let tight = screen.height() < TIGHT_BELOW;
                ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
                    // The column fits at every size the window allows. The scroll area is a safety net: if a
                    // future change makes the column taller than its space, it scrolls instead of running off the
                    // bottom of the window or into the carousel.
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(COLUMN_W);
                            ui.add_space(lift);
                            let top = ui.cursor().top();
                            self.column(ui, ctx, tight, column.height());
                            let h = ui.cursor().top() - top;
                            if (h - self.column_h).abs() > 0.5 {
                                self.column_h = h;
                                ctx.request_repaint();
                            }
                        });
                });
                self.carousel_controls(ui, screen, now);
                self.status_block(ui, screen);
            });
    }

    /// The slideshow across the window (or the flat sunset, if no screenshot decoded), then the flat dark bands
    /// that keep the top strip, the column and the bottom edge readable. The bands step; there are no gradients.
    fn background(&self, painter: &egui::Painter, screen: Rect, now: f64) {
        if self.carousel.slides.is_empty() {
            ui::sunset(painter, screen, 0.74);
        } else {
            self.carousel.paint(painter, screen, now);
        }
        let top = Rect::from_min_size(screen.min, Vec2::new(screen.width(), TOP));
        painter.rect_filled(top, 0.0, ui::with_alpha(theme::NIGHT, 0.55));
        let column = Rect::from_min_max(
            Pos2::new(screen.left(), screen.top()),
            Pos2::new(COLUMN_X * 2.0 + COLUMN_W, screen.bottom()),
        );
        painter.rect_filled(column, 0.0, ui::with_alpha(theme::NIGHT, 0.82));
        // The bottom edge: a vignette that fades from clear to near-black. A mesh gives a smooth gradient.
        let top = screen.bottom() - 230.0;
        let [nr, ng, nb] = theme::NIGHT;
        let [sr, sg, sb] = theme::SHADE;
        let clear = Color32::from_rgba_unmultiplied(nr, ng, nb, 0);
        let dark = Color32::from_rgba_unmultiplied(sr, sg, sb, 240);
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(Pos2::new(screen.left(), top), clear);
        mesh.colored_vertex(Pos2::new(screen.right(), top), clear);
        mesh.colored_vertex(Pos2::new(screen.right(), screen.bottom()), dark);
        mesh.colored_vertex(Pos2::new(screen.left(), screen.bottom()), dark);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(egui::Shape::mesh(mesh));
    }

    /// The top strip: the brand title and the version on the left, the window buttons on the right. Dragging it moves
    /// the borderless window.
    fn title_strip(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (rect, drag) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), TOP), Sense::drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        let painter = ui.painter();
        // A dark band behind the whole strip, so no screenshot text sits behind the version plate.
        painter.rect_filled(rect, 0.0, ui::with_alpha(theme::NIGHT, 0.92));
        // The brand title (the name with the sword), over a gold rule along the foot of the strip.
        let size = self.brand.size_vec2();
        let title = Rect::from_min_size(
            Pos2::new(COLUMN_X, rect.center().y - TITLE_H / 2.0),
            Vec2::new(TITLE_H * size.x / size.y, TITLE_H),
        );
        painter.image(
            self.brand.id(),
            title,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        ui::divider(
            painter,
            Pos2::new(rect.center().x, rect.bottom()),
            rect.width(),
        );
        // The version in Spectral with lining figures (so 0 reads as zero and 1 as one), on the navy plate: light
        // gray digits, a gray separator dot.
        let version = version::label();
        let font = egui::FontId::new(theme::SIZE_CAPTION, FontFamily::Name("text-bold".into()));
        let mut pieces = Vec::new();
        for (i, part) in version.split('·').enumerate() {
            if i > 0 {
                let dot = painter.layout_no_wrap("·".to_owned(), font.clone(), color(VERSION_DOT));
                pieces.push((dot, VERSION_DOT));
            }
            // The version number is gold; the commit id after the dot is dark gray.
            let ink_colour = if i == 0 { VERSION_NUMBER } else { VERSION_ID };
            let ink = painter.layout_no_wrap(part.to_owned(), font.clone(), color(ink_colour));
            pieces.push((ink, ink_colour));
        }
        let width: f32 = pieces.iter().map(|(g, _)| g.size().x).sum();
        let height = pieces.iter().map(|(g, _)| g.size().y).fold(0.0, f32::max);
        let plate = Rect::from_min_size(
            Pos2::new(rect.right() - 132.0 - width, rect.center().y - 15.0),
            Vec2::new(width + 24.0, 30.0),
        );
        painter.add(egui::Shape::convex_polygon(
            ui::bevel_points(plate.translate(Vec2::new(0.0, 2.0)), 5.0),
            color(theme::SHADE),
            Stroke::NONE,
        ));
        ui::plate(painter, plate, 5.0, color(VERSION_PLATE), theme::BRAND_GOLD);
        let mut x = plate.left() + 12.0;
        let y = plate.center().y - height / 2.0;
        for (galley, colour) in pieces {
            let w = galley.size().x;
            painter.galley(Pos2::new(x, y), galley, color(colour));
            x += w;
        }
        let button = |x: f32| {
            Rect::from_center_size(
                Pos2::new(rect.right() - x, rect.center().y),
                Vec2::splat(26.0),
            )
        };
        // Added after the strip, so these clicks win over the drag.
        if ui::icon_button(ui, button(28.0), Id::unique("win_close"), ui::cross).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if ui::icon_button(ui, button(72.0), Id::unique("win_min"), ui::bar).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    }

    /// The left column: the icon row, the latest update, the saved worlds and the How to play button.
    /// `tight` shortens the gaps for a short window (see `TIGHT_BELOW`); `room` is the column's height.
    fn column(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, tight: bool, room: f32) {
        let block_gap = if tight { 10.0 } else { 14.0 };
        // Long lines wrap inside the column. A line that did not wrap used to widen every card past the band,
        // so the column sat off centre.
        ui.set_max_width(COLUMN_W);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        self.icon_row(ui, ctx);
        ui.add_space(block_gap);
        self.latest(ui, tight);
        ui.add_space(block_gap);
        self.worlds_card(ui, ctx, tight, room);
        ui.add_space(block_gap);
        self.help_button(ui);
    }

    /// The saves card: a tab for the saved worlds (glyph, name, size, playtime, last played, Hearth Level) and one for
    /// the characters (race glyph in its skill's colour, name, Hearth Level and the seven skill levels), and a
    /// Continue button for the most recent world. As many rows show as the column has room for. With no saves it
    /// says so instead. Continue is locked while an update is behind, the same as Play.
    fn worlds_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, tight: bool, room: f32) {
        let margin = if tight { 12 } else { 16 };
        let fixed = if tight {
            WORLDS_ROOM_TIGHT
        } else {
            WORLDS_ROOM_FULL
        };
        let rows = (((room - fixed) / WORLD_ROW).floor().max(1.0) as usize).min(WORLDS_MAX);
        let can_play = self.running.is_none() && !self.update.locks_play();
        let mut continue_seed = None;
        let mut tab = self.show_characters;
        let ((), _card) = ui::plate_card(ui, margin as f32, theme::BRAND_GOLD, |ui| {
            // Nothing in the saves card is selectable text.
            ui.style_mut().interaction.selectable_labels = false;
            ui.horizontal(|ui| {
                for (label, characters, n) in [
                    ("WORLDS", false, self.worlds.worlds.len()),
                    ("CHARACTERS", true, self.worlds.characters.len()),
                ] {
                    let on = tab == characters;
                    // A real button: a pointer cursor, a lighter label under the pointer, and no text selection.
                    let id = ui.make_persistent_id(("saves_tab", characters));
                    let galley = ui.painter().layout_no_wrap(
                        format!("{label} {n}"),
                        egui::FontId::proportional(14.0),
                        Color32::WHITE,
                    );
                    let (rect, _) =
                        ui.allocate_exact_size(galley.size() + Vec2::new(4.0, 6.0), Sense::click());
                    let r = ui.interact(rect, id, Sense::click());
                    let hot = r.hovered();
                    if hot {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let tint = if on {
                        theme::EMBER
                    } else if hot {
                        theme::CREAM
                    } else {
                        theme::FAINT
                    };
                    ui.painter().text(
                        rect.left_center(),
                        egui::Align2::LEFT_CENTER,
                        format!("{label} {n}"),
                        egui::FontId::proportional(14.0),
                        color(tint),
                    );
                    if on || hot {
                        ui.painter().hline(
                            rect.x_range(),
                            rect.bottom(),
                            Stroke::new(2.0, color(if on { theme::EMBER } else { theme::STROKE })),
                        );
                    }
                    if r.clicked() {
                        tab = characters;
                    }
                    ui.add_space(8.0);
                }
            });
            ui.add_space(8.0);
            let Some(newest) = self.worlds.worlds.first().map(|w| w.seed) else {
                ui.label(
                    RichText::new("No worlds yet. Press Play to make the first one.")
                        .size(15.0)
                        .color(color(theme::MUTED)),
                );
                return;
            };
            // The rows scroll inside the room the column has, so every world and character can be reached.
            egui::ScrollArea::vertical()
                .id_salt("saves_scroll")
                .max_height(rows as f32 * WORLD_ROW)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if tab {
                        if self.worlds.characters.is_empty() {
                            ui.label(
                                RichText::new("No characters yet. Pick a race in the game.")
                                    .size(15.0)
                                    .color(color(theme::MUTED)),
                            );
                        }
                        for c in &self.worlds.characters {
                            character_row(ui, c);
                        }
                    } else {
                        for world in &self.worlds.worlds {
                            world_row(ui, world);
                        }
                    }
                });
            ui.add_space(6.0);
            // The one primary action on the screen. It is off while an update is behind.
            let response = ui::bevel_button(
                ui,
                "continue_button",
                "CONTINUE",
                Vec2::new(ui.available_width(), 40.0),
                ui::Style::Primary,
                can_play,
            );
            if response.clicked() && can_play {
                continue_seed = Some(newest);
            }
        });
        self.show_characters = tab;
        if let Some(seed) = continue_seed {
            self.play(ctx, Some(seed));
        }
    }

    /// The How to play button under the worlds card. It opens the controls as a side sheet.
    fn help_button(&mut self, ui: &mut egui::Ui) {
        let response = ui::bevel_button(
            ui,
            "help_button",
            "How to play",
            Vec2::new(ui.available_width(), 36.0),
            ui::Style::Secondary,
            true,
        );
        if response.clicked() {
            self.sheet = Some(Sheet::Help);
        }
    }

    /// The icon row: four buttons in one fixed row, no wrap. Hovering one eases it open into a pill with its label
    /// beside the icon. The pill is drawn over its neighbours, so no button moves.
    fn icon_row(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        const LABELS: [&str; ICONS] = [
            "Settings",
            "Graphics",
            "Update history",
            "GitHub",
            "Check origin",
        ];
        let icons: [fn(&egui::Painter, Pos2, f32, theme::Rgb); ICONS] =
            [ui::gear, graphics::icon, ui::list, ui::link, ui::refresh];
        const SIZE: f32 = 40.0;
        const GAP: f32 = 8.0;
        let font = egui::FontId::new(theme::SIZE_LABEL, FontFamily::Name("text-bold".into()));
        // The pill's full width: the icon, then the label with room to breathe.
        let open_w: [f32; ICONS] = std::array::from_fn(|i| {
            let text = ui.painter().layout_no_wrap(
                LABELS[i].to_owned(),
                font.clone(),
                color(theme::CREAM),
            );
            SIZE + 8.0 + text.size().x + 12.0
        });
        // The row is as wide as four closed icons plus the widest open pill, so it never wraps.
        let max_w = open_w.iter().copied().fold(0.0, f32::max);
        let (row, _) = ui.allocate_exact_size(
            // Room for the widest open pill, but never wider than the column: a wider row stretched every card
            // under it past the column, which is what pushed the column off centre.
            Vec2::new(
                ((ICONS as f32 - 1.0) * (SIZE + GAP) + max_w).min(ui.available_width()),
                SIZE,
            ),
            Sense::hover(),
        );
        // Each icon's left edge is set by the pills before it, so an open pill pushes its neighbours right.
        let layout = |open: &[f32; ICONS]| -> [f32; ICONS] {
            let mut x = row.left();
            std::array::from_fn(|i| {
                let at = x;
                x += SIZE + GAP + (open_w[i] - SIZE) * open[i];
                at
            })
        };
        let reach = |i: usize, left: f32, t: f32| {
            Rect::from_min_size(
                Pos2::new(left, row.top()),
                Vec2::new(SIZE + (open_w[i] - SIZE) * t, SIZE),
            )
        };
        // The first button, in order, whose current reach holds the pointer. It is the one drawn on top.
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let lefts_now = layout(&self.icon_open);
        let hovered = pointer.and_then(|p| {
            (0..ICONS).find(|&i| reach(i, lefts_now[i], self.icon_open[i]).contains(p))
        });
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        let mut animating = false;
        for i in 0..ICONS {
            let target = if hovered == Some(i) { 1.0 } else { 0.0 };
            self.icon_open[i] += (target - self.icon_open[i]) * (1.0 - (-dt * 16.0).exp());
            if (target - self.icon_open[i]).abs() > 0.005 {
                animating = true;
            } else {
                self.icon_open[i] = target;
            }
        }
        if animating {
            ctx.request_repaint();
        }
        // This frame's positions, after easing. The closed squares sit at these left edges.
        let lefts = layout(&self.icon_open);
        let base: [Rect; ICONS] = std::array::from_fn(|i| {
            Rect::from_min_size(Pos2::new(lefts[i], row.top()), Vec2::splat(SIZE))
        });
        // Hit areas: each icon's square first, then any open pill on top of them.
        let mut clicked = [false; ICONS];
        for (i, rect) in base.iter().enumerate() {
            clicked[i] |= ui
                .interact(*rect, Id::unique(("icon", i)), Sense::click())
                .clicked();
        }
        for i in 0..ICONS {
            if self.icon_open[i] > 0.02 {
                let hit = reach(i, lefts[i], self.icon_open[i]);
                clicked[i] |= ui
                    .interact(hit, Id::unique(("icon_pill", i)), Sense::click())
                    .clicked();
            }
        }
        // Closed buttons first, the hovered pill last so it sits over its neighbours.
        let mut order: Vec<usize> = (0..ICONS).filter(|&i| hovered != Some(i)).collect();
        order.extend(hovered);
        for i in order {
            let t = self.icon_open[i];
            let pill = reach(i, lefts[i], t);
            let painter = ui.painter();
            painter.rect_filled(
                pill.translate(Vec2::new(0.0, 3.0)),
                6.0,
                color(theme::SHADE),
            );
            painter.rect_filled(pill, 6.0, blend(theme::PANEL, theme::HAZE, t));
            painter.rect_stroke(
                pill,
                6.0,
                Stroke::new(1.0, blend(theme::STROKE, theme::EMBER, t)),
                egui::StrokeKind::Inside,
            );
            let tint = if hovered == Some(i) {
                theme::EMBER
            } else {
                theme::MUTED
            };
            icons[i](painter, base[i].center(), 9.0, tint);
            if t > 0.02 {
                let [r, g, b] = theme::CREAM;
                painter.text(
                    Pos2::new(base[i].left() + SIZE + 4.0, base[i].center().y),
                    egui::Align2::LEFT_CENTER,
                    LABELS[i],
                    font.clone(),
                    Color32::from_rgba_unmultiplied(r, g, b, (t * 255.0) as u8),
                );
            }
        }
        if clicked[0] {
            self.sheet = match self.sheet {
                Some(Sheet::Settings) => None,
                _ => {
                    // Free RAM changes, so read it again each time the sheet opens.
                    self.ram = read_ram().or(self.ram);
                    Some(Sheet::Settings)
                }
            };
        }
        if clicked[1] {
            self.sheet = Some(Sheet::Graphics);
        }
        if clicked[2] {
            self.sheet = Some(Sheet::Updates);
        }
        if clicked[3] {
            // A stuck update sends the player to the download page instead.
            let url = if matches!(self.update, Status::UpdateStuck(_)) {
                installed::DOWNLOAD_PAGE
            } else {
                REPO
            };
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
        if clicked[4] && !matches!(self.update, Status::Checking) {
            self.start_check();
        }
    }

    /// The round Play or Update button, bottom right, in its own layer over the screen. While an update runs it
    /// shows the progress ring; when the update finishes, the confirmation tick.
    fn play_slot(&mut self, ctx: &egui::Context, screen: Rect) {
        let slot = PLAY_SIZE;
        let pos = Pos2::new(
            screen.right() - slot.x - 22.0,
            screen.bottom() - slot.y - 16.0,
        );
        egui::Area::new(Id::unique("play_slot"))
            .fixed_pos(pos)
            .order(Order::Foreground)
            .show(ctx, |ui| {
                if let Some(at) = self.confirmed_at {
                    let (rect, _) = ui.allocate_exact_size(slot, Sense::hover());
                    ui::confirmation(
                        ui.painter(),
                        rect.center(),
                        slot.y / 2.0 - 10.0,
                        at.elapsed().as_secs_f32(),
                    );
                } else if let Some(run) = &self.running {
                    let stage = if self.play_queued && !run.restart {
                        "Starting when ready"
                    } else {
                        ""
                    };
                    if ui::progress_button(ui, "play_button", slot, run.progress, stage).clicked()
                        && !run.restart
                    {
                        self.play_queued = !self.play_queued;
                    }
                } else if matches!(
                    self.update,
                    Status::Behind(_) | Status::NeedsBuild | Status::NewVersion(_)
                ) {
                    let clicked = ui::bevel_button(
                        ui,
                        "play_button",
                        "UPDATE",
                        slot,
                        ui::Style::Update,
                        true,
                    )
                    .clicked();
                    if clicked {
                        self.begin_update();
                    }
                } else {
                    let clicked =
                        ui::bevel_button(ui, "play_button", "PLAY", slot, ui::Style::Primary, true)
                            .clicked();
                    if clicked {
                        self.play(ctx, None);
                    }
                }
            });
    }

    /// The status above the Play button, right aligned: the stage and output while updating, the update line
    /// otherwise, and any error. It is anchored to the bottom, so it grows upward.
    fn status_block(&self, ui: &mut egui::Ui, screen: Rect) {
        let right = screen.right() - 24.0;
        let bottom = screen.bottom() - PLAY_SIZE.y - 16.0 - 14.0;
        let rect = Rect::from_min_max(
            Pos2::new(right - 440.0, bottom - 150.0),
            Pos2::new(right, bottom),
        );
        // The lines in reading order, top to bottom. The flag marks a line that needs attention, which gets the icon.
        let mut lines: Vec<(egui::WidgetText, bool)> = Vec::new();
        if self.confirmed_at.is_some() {
            lines.push((
                label(
                    if self.restart_needed {
                        "Updated. Reopening..."
                    } else {
                        "Updated."
                    },
                    20.0,
                    theme::CREAM,
                )
                .into(),
                false,
            ));
        } else if let Some(run) = &self.running {
            // Painted after the other lines (see `update_steps`); nothing goes into `lines` here.
            let _ = run;
        } else if self.game_started {
            lines.push((label("Game is running.", 20.0, theme::CREAM).into(), false));
        } else {
            let attention = matches!(
                self.update,
                Status::Behind(_)
                    | Status::NeedsBuild
                    | Status::NewVersion(_)
                    | Status::UpdateStuck(_)
            );
            lines.push((status_job(&self.update).into(), attention));
        }
        if let Some(error) = &self.update_error {
            for line in plain_error(error).lines().take(3) {
                lines.push((
                    RichText::new(line)
                        .size(16.0)
                        .color(color(theme::ROSE))
                        .into(),
                    false,
                ));
            }
        }
        if let Some(run) = &self.running {
            if self.confirmed_at.is_none() {
                update_steps(
                    ui,
                    rect,
                    run,
                    self.update_error.is_some(),
                    self.root.as_deref(),
                );
                return;
            }
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                // A dark stone card behind the text, so it reads over a bright sky or sand.
                ui::plate_card_sized(ui, 12.0, theme::BRAND_GOLD, false, |ui| {
                    for (line, attention) in lines.into_iter().rev() {
                        if attention {
                            // The icon sits on the left of the text, centred on it, and the row is only as wide as its content.
                            ui.horizontal(|ui| {
                                let (icon, _) =
                                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                                ui::alert(ui.painter(), icon.center(), 8.0, theme::EMBER);
                                ui.label(line);
                            });
                        } else {
                            ui.label(line);
                        }
                    }
                });
            });
        });
    }

    /// The carousel controls, bottom left of the screen: the caption, previous and next, and a dot per slide.
    fn carousel_controls(&mut self, ui: &mut egui::Ui, screen: Rect, now: f64) {
        let count = self.carousel.slides.len();
        if count == 0 {
            return;
        }
        let x = COLUMN_X + COLUMN_W + 56.0;
        let caption = self.carousel.caption();
        let painter = ui.painter();
        // The caption, in capitals on a dark stone plate with an ember tab, so it reads over any screenshot. It has the
        // same square corners and lined border as the buttons, but it is a label only: no hover arrow, no click.
        let galley = painter.layout_no_wrap(
            caption.to_uppercase(),
            ui::display(20.0),
            color(theme::CREAM),
        );
        let plate = Rect::from_min_size(
            Pos2::new(x, screen.bottom() - 112.0),
            Vec2::new(galley.size().x + 36.0, 36.0),
        );
        // A sharp bevel with its shadow, the same plate as the cards.
        painter.add(egui::Shape::convex_polygon(
            ui::bevel_points(plate.translate(Vec2::new(0.0, 3.0)), ui::CUT),
            color(theme::SHADE),
            Stroke::NONE,
        ));
        ui::plate(
            painter,
            plate,
            ui::CUT,
            ui::with_alpha(theme::PANEL, 0.92),
            theme::BRAND_GOLD,
        );
        let text_pos = plate.left_top() + Vec2::new(18.0, (plate.height() - galley.size().y) / 2.0);
        painter.galley(text_pos, galley, color(theme::CREAM));
        let row = Rect::from_min_size(Pos2::new(x, screen.bottom() - 62.0), Vec2::new(320.0, 43.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(row), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let current = self.carousel.current;
                // The arrows sit on either side of the dots, in the same flat ember and cream as the dots.
                if pager_arrow(ui, Id::unique("shot_prev"), true).clicked() {
                    self.carousel.go_to((current + count - 1) % count, now);
                }
                for i in 0..count {
                    // Each dot has a 26 by 43 pixel target, so it is easy to press.
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(26.0, 43.0), Sense::click());
                    let on = i == self.carousel.current;
                    if resp.hovered() && !on {
                        ui.painter().rect_filled(
                            Rect::from_center_size(rect.center(), Vec2::new(20.0, 20.0)),
                            8.0,
                            ui::with_alpha(theme::HAZE, 0.8),
                        );
                    }
                    let tint = if on {
                        theme::EMBER
                    } else if resp.hovered() {
                        theme::CREAM
                    } else {
                        theme::MUTED
                    };
                    let width = if on { 22.0 } else { 9.0 };
                    let dot = Rect::from_center_size(rect.center(), Vec2::new(width, 9.0));
                    ui.painter().rect_filled(dot, 4.5, color(tint));
                    if resp.clicked() {
                        self.carousel.go_to(i, now);
                    }
                }
                if pager_arrow(ui, Id::unique("shot_next"), false).clicked() {
                    self.carousel.go_to((current + 1) % count, now);
                }
            });
        });
    }
}

/// A flat arrow for the carousel: a chevron in a 34 by 43 pixel target, warming to ember with a soft tint on hover.
fn pager_arrow(ui: &mut egui::Ui, id: Id, left: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(34.0, 43.0), Sense::click());
    let hot = ui.ctx().animate_bool_with_time(id, resp.hovered(), 0.12);
    let pill = Rect::from_center_size(rect.center(), Vec2::new(26.0, 26.0));
    if hot > 0.0 {
        ui.painter()
            .rect_filled(pill, 8.0, ui::with_alpha(theme::HAZE, hot));
    }
    let tint = if resp.hovered() {
        theme::EMBER
    } else {
        theme::MUTED
    };
    ui::chevron(ui.painter(), rect.center(), 8.0, tint, left);
    resp
}

impl eframe::App for Launcher {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.drain_events() {
            self.play(&ctx, None);
        }
        self.graphics.poll();
        self.finish_confirmation(&ctx);
        self.check_handover(&ctx);
        let now = ctx.input(|i| i.time);
        self.carousel.advance(now);
        if self.worlds_at.elapsed() >= WORLDS_REFRESH {
            self.worlds = worlds::load();
            self.worlds_at = Instant::now();
        }
        // The slideshow always moves, so the window redraws about 30 times a second. That also picks up
        // background results that arrive on the channel.
        ctx.request_repaint_after(Duration::from_millis(33));
        let screen = ui.max_rect();
        self.main_screen(ui, &ctx, screen);
        self.play_slot(&ctx, screen);
        self.sheets(&ctx, screen);
        crash::show(&ctx, screen, &mut self.crash);
        // Last, so the grips sit over everything they touch.
        resize_grips(&ctx, screen);
    }
}

/// Resize grips along the window's edges and corners. The launcher is borderless, so the system gives it no resize
/// border. Each grip shows its resize cursor on hover and starts a native resize in its direction on drag. The
/// grips are thin, so the top strip's drag and the buttons in it still work.
fn resize_grips(ctx: &egui::Context, screen: Rect) {
    use egui::{CursorIcon, ResizeDirection};
    let (e, c) = (GRIP_EDGE, GRIP_CORNER);
    let (l, r, t, b) = (screen.left(), screen.right(), screen.top(), screen.bottom());
    let grips = [
        (
            Rect::from_min_max(Pos2::new(l, t), Pos2::new(l + c, t + c)),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNorthWest,
        ),
        (
            Rect::from_min_max(Pos2::new(r - c, t), Pos2::new(r, t + c)),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNorthEast,
        ),
        (
            Rect::from_min_max(Pos2::new(l, b - c), Pos2::new(l + c, b)),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeSouthWest,
        ),
        (
            Rect::from_min_max(Pos2::new(r - c, b - c), Pos2::new(r, b)),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeSouthEast,
        ),
        (
            Rect::from_min_max(Pos2::new(l + c, t), Pos2::new(r - c, t + e)),
            ResizeDirection::North,
            CursorIcon::ResizeNorth,
        ),
        (
            Rect::from_min_max(Pos2::new(l + c, b - e), Pos2::new(r - c, b)),
            ResizeDirection::South,
            CursorIcon::ResizeSouth,
        ),
        (
            Rect::from_min_max(Pos2::new(l, t + c), Pos2::new(l + e, b - c)),
            ResizeDirection::West,
            CursorIcon::ResizeWest,
        ),
        (
            Rect::from_min_max(Pos2::new(r - e, t + c), Pos2::new(r, b - c)),
            ResizeDirection::East,
            CursorIcon::ResizeEast,
        ),
    ];
    egui::Area::new(Id::unique("resize_grips"))
        .fixed_pos(screen.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            for (i, (rect, direction, cursor)) in grips.into_iter().enumerate() {
                let resp = ui.interact(rect, Id::unique(("resize_grip", i)), Sense::drag());
                if resp.hovered() || resp.dragged() {
                    ctx.set_cursor_icon(cursor);
                }
                if resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
                }
            }
        });
}

/// The version plate in the top strip: a light stone with dark gray digits and a gray separator dot.
const VERSION_PLATE: theme::Rgb = theme::PANEL;
const VERSION_NUMBER: theme::Rgb = theme::EMBER;
// Lifted from a darker gray so it still reads on the navy plate (about 4.9 to 1 contrast).
const VERSION_ID: theme::Rgb = [0x9A, 0xA0, 0xB6];
const VERSION_DOT: theme::Rgb = [0x80, 0x84, 0x9A];

/// The How to play sheet: each key in a stone chip, and what it does.
fn help_body(ui: &mut egui::Ui, keys: &[String]) {
    let bind = |action: &str| -> Option<String> {
        let i = orvale_shell::settings::KEY_ACTIONS
            .iter()
            .position(|a| *a == action)?;
        let raw = keys
            .get(i)
            .map(String::as_str)
            .unwrap_or(orvale_shell::settings::DEFAULT_KEYS[i]);
        (raw != "none").then(|| key_name(raw))
    };
    let width = ui.available_width();
    let col_w = ((width - 28.0) / 2.0).floor();
    let mut groups = HELP.iter().map(|(title, rows)| {
        let rows: Vec<(String, &str)> = rows
            .iter()
            .filter_map(|(actions, what)| {
                let names: Vec<String> = actions.iter().filter_map(|a| bind(a)).collect();
                if names.is_empty() {
                    return None;
                }
                // Two actions are a range (1 to 9); four are the walk keys, shown together.
                let chip = match names.len() {
                    2 => format!("{} – {}", names[0], names[1]),
                    _ => names.join(" "),
                };
                Some((chip, *what))
            })
            .collect();
        (*title, rows)
    });
    let group = |ui: &mut egui::Ui, title: &str, rows: &[(String, &str)]| {
        ui.vertical(|ui| {
            ui.set_width(col_w);
            section_title(ui, title);
            ui.spacing_mut().item_spacing.y = 7.0;
            for (chip, what) in rows {
                key_row(ui, chip, what);
            }
        });
    };
    let (a, b, c) = (groups.next(), groups.next(), groups.next());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 28.0;
        if let Some((t, r)) = &a {
            group(ui, t, r);
        }
        ui.vertical(|ui| {
            if let Some((t, r)) = &b {
                group(ui, t, r);
            }
        });
    });
    ui.add_space(14.0);
    if let Some((t, r)) = &c {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 28.0;
            let half = r.len().div_ceil(2);
            group(ui, t, &r[..half]);
            ui.vertical(|ui| {
                ui.set_width(col_w);
                ui.add_space(30.0);
                ui.spacing_mut().item_spacing.y = 7.0;
                for (chip, what) in &r[half..] {
                    key_row(ui, chip, what);
                }
            });
        });
    }
    ui.add_space(12.0);
    ui.label(
        RichText::new("Keys follow your game settings. Change them in the game's Options, under Controls. Esc pauses.")
            .size(14.0)
            .color(color(theme::FAINT)),
    );
}

/// The game's section title: cream display type, a short ember bar under it and a hairline rule to the right.
fn section_title(ui: &mut egui::Ui, title: &str) {
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let painter = ui.painter();
    let font = ui::display(17.0);
    let tw = painter
        .layout_no_wrap(title.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    painter.text(
        row.left_top(),
        egui::Align2::LEFT_TOP,
        title,
        font,
        color(theme::CREAM),
    );
    painter.rect_filled(
        Rect::from_min_size(
            row.left_top() + Vec2::new(0.0, 21.0),
            Vec2::new(tw.min(18.0), 2.0),
        ),
        0.0,
        color(theme::EMBER),
    );
    let x = row.left() + tw + 10.0;
    if row.right() - x > 12.0 {
        painter.line_segment(
            [
                Pos2::new(x, row.top() + 11.0),
                Pos2::new(row.right(), row.top() + 11.0),
            ],
            Stroke::new(1.0, color(theme::RULE)),
        );
    }
}

/// A saved bind as a player reads it: "KeyW" is W, "Digit1" is 1, "MouseLeft" is Left click.
fn key_name(raw: &str) -> String {
    let base = raw.rsplit('+').next().unwrap_or(raw);
    let mods: Vec<&str> = raw
        .split('+')
        .rev()
        .skip(1)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let name = if let Some(k) = base.strip_prefix("Key") {
        k.to_owned()
    } else if let Some(d) = base.strip_prefix("Digit") {
        d.to_owned()
    } else {
        match base {
            "MouseLeft" => "Left click".into(),
            "MouseRight" => "Right click".into(),
            "MouseMiddle" => "Middle click".into(),
            "ShiftLeft" | "ShiftRight" => "Shift".into(),
            "ControlLeft" | "ControlRight" => "Ctrl".into(),
            "AltLeft" | "AltRight" => "Alt".into(),
            "Slash" => "/".into(),
            "Backquote" => "`".into(),
            "Comma" => ",".into(),
            "Period" => ".".into(),
            "Minus" => "-".into(),
            "Equal" => "=".into(),
            other => other.replace("Arrow", ""),
        }
    };
    if mods.is_empty() {
        name
    } else {
        format!("{}+{name}", mods.join("+"))
    }
}

/// One line of the How to play sheet: a stone key chip with a shadow, then the action.
fn key_row(ui: &mut egui::Ui, key: &str, action: &str) {
    ui.horizontal(|ui| {
        let (chip, _) = ui.allocate_exact_size(Vec2::new(100.0, 24.0), Sense::hover());
        let face = Rect::from_min_size(chip.min, Vec2::new(chip.width(), 22.0));
        let painter = ui.painter();
        painter.rect_filled(
            face.translate(Vec2::new(0.0, 2.0)),
            3.0,
            color(theme::SHADE),
        );
        painter.rect_filled(face, 3.0, color(theme::DUSK));
        painter.rect_stroke(
            face,
            3.0,
            Stroke::new(1.0, color(theme::STROKE)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            face.center(),
            egui::Align2::CENTER_CENTER,
            key,
            egui::FontId::new(theme::SIZE_LABEL, FontFamily::Name("text-bold".into())),
            color(theme::CREAM),
        );
        ui.label(RichText::new(action).size(15.0).color(color(theme::MUTED)));
    });
}

/// A 40 point tile with a glyph in it: chamfer-less dark plate, one-colour glyph with the game's hard shade.
fn glyph_tile(ui: &mut egui::Ui, code: &str, c: theme::Rgb) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 3.0, ui::with_alpha(theme::SHADE, 0.85));
    paint_glyph(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(28.0)),
        code,
        color(c),
    );
}

/// A thin fill bar, `fill` 0 to 1, in `c`.
fn thin_bar(ui: &mut egui::Ui, width: f32, fill: f32, c: theme::Rgb) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 4.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, ui::with_alpha(theme::SHADE, 0.9));
    let mut f = rect;
    f.set_width(width * fill.clamp(0.0, 1.0));
    ui.painter().rect_filled(f, 0.0, color(c));
}

/// One saved world: its glyph in ember, name (star if favourite), size, seed, playtime, when it was last played and
/// its Hearth Level with the fill toward the next.
fn world_row(ui: &mut egui::Ui, world: &worlds::World) {
    ui.horizontal(|ui| {
        glyph_tile(ui, world.glyph, world.hue);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let star = if world.favorite { "* " } else { "" };
                ui.label(
                    RichText::new(format!("{star}{}", world.name))
                        .family(FontFamily::Name("text-bold".into()))
                        .size(15.0)
                        .color(color(theme::CREAM)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(worlds::ago_unix(world.played))
                            .size(13.0)
                            .color(color(theme::FAINT)),
                    );
                });
            });
            let size = if world.size.is_empty() {
                String::new()
            } else {
                format!("{}  ·  ", world.size)
            };
            ui.label(
                RichText::new(format!(
                    "{size}Seed {}  ·  {} played",
                    world.seed,
                    worlds::playtime(world.playtime)
                ))
                .size(13.0)
                .color(color(theme::MUTED)),
            );
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Hearth Lv {}", world.peek.hearth))
                        .size(12.0)
                        .color(color(theme::EMBER_SOFT)),
                );
                thin_bar(ui, 90.0, world.peek.fill, theme::EMBER);
            });
        });
    });
    ui.add_space(4.0);
}

/// One character: its race glyph in the race's skill colour, name, race, Hearth Level, and the seven skill levels
/// each under its own glyph and colour.
fn character_row(ui: &mut egui::Ui, c: &worlds::Character) {
    let (code, accent) = worlds::race_mark(c);
    ui.horizontal(|ui| {
        glyph_tile(ui, code, accent);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&c.name)
                        .family(FontFamily::Name("text-bold".into()))
                        .size(15.0)
                        .color(color(theme::CREAM)),
                );
                ui.label(RichText::new(c.race).size(13.0).color(color(accent)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("Hearth Lv {}", c.peek.hearth))
                            .size(13.0)
                            .color(color(theme::EMBER_SOFT)),
                    );
                });
            });
            thin_bar(ui, ui.available_width().min(220.0), c.peek.fill, accent);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for (i, (_, glyph, tint)) in worlds::SKILLS.iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    paint_glyph(ui.painter(), rect, glyph, color(*tint));
                    ui.label(
                        RichText::new(c.peek.skills[i].to_string())
                            .size(12.0)
                            .color(color(theme::MUTED)),
                    );
                    ui.add_space(5.0);
                }
            });
        });
    });
    ui.add_space(4.0);
}

fn label(text: &str, size: f32, c: theme::Rgb) -> RichText {
    RichText::new(text)
        .family(FontFamily::Name("display".into()))
        .size(size)
        .color(color(c))
}

fn meta_line(commit: &Commit) -> String {
    match commit.pr {
        Some(pr) => format!("{}  ·  PR#{pr}  ·  {}", commit.date, commit.hash),
        None => format!("{}  ·  {}", commit.date, commit.hash),
    }
}

/// The text under the button when Play is available, and its tone.
fn status_line(status: &Status) -> (String, theme::Rgb) {
    match status {
        Status::Checking if install::PACKAGED => {
            ("Checking for a new version...".into(), theme::FAINT)
        }
        Status::UpToDate if install::PACKAGED => {
            ("You have the newest version.".into(), theme::FAINT)
        }
        Status::Offline(_) if install::PACKAGED => (
            "Can't check for updates right now. You can still play.".into(),
            theme::FAINT,
        ),
        Status::Skipped if install::PACKAGED => ("Update checks are off.".into(), theme::FAINT),
        Status::NoRepo if install::PACKAGED => (
            "This copy was not installed, so it can't update itself.".into(),
            theme::FAINT,
        ),
        Status::NewVersion(v) => (format!("Version {v} is ready."), theme::CREAM),
        Status::UpdateStuck(v) if v.is_empty() => (
            "The update didn't finish. You can still play.".into(),
            theme::CREAM,
        ),
        Status::UpdateStuck(v) => (
            format!("Version {v} didn't install. Get it from the website; your worlds are safe."),
            theme::CREAM,
        ),
        Status::Checking => ("Checking origin for updates...".into(), theme::FAINT),
        Status::UpToDate => ("Up to date with origin/main.".into(), theme::FAINT),
        Status::Behind(n) => (
            format!(
                "origin/main has {n} new commit{}.",
                if *n == 1 { "" } else { "s" }
            ),
            theme::CREAM,
        ),
        Status::NeedsBuild => (
            "The last build of origin/main failed. Press Update to build it again.".into(),
            theme::CREAM,
        ),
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

/// The status line as a layout. The branch name, origin/main, takes the ember accent wherever the line names it.
fn status_job(status: &Status) -> egui::text::LayoutJob {
    use egui::text::{LayoutJob, TextFormat};
    const BRANCH: &str = "origin/main";
    let (text, tone) = status_line(status);
    let format = |c: theme::Rgb| TextFormat {
        font_id: egui::FontId::new(theme::SIZE_BODY, FontFamily::Proportional),
        color: color(c),
        ..Default::default()
    };
    let mut job = LayoutJob::default();
    let mut rest = text.as_str();
    while let Some(at) = rest.find(BRANCH) {
        job.append(&rest[..at], 0.0, format(tone));
        job.append(BRANCH, 0.0, format(theme::EMBER));
        rest = &rest[at + BRANCH.len()..];
    }
    job.append(rest, 0.0, format(tone));
    job
}

/// The update's steps in plain words on a stone card above the button: a tick on each step done, a glowing dot on
/// the current one with how long it has left, and a hollow ring on the rest. It always shows every step, so the end
/// is easy to see coming.
fn update_steps(
    ui: &mut egui::Ui,
    area: Rect,
    run: &Running,
    _failed: bool,
    root: Option<&std::path::Path>,
) {
    const ROW: f32 = 26.0;
    const W: f32 = 330.0;
    let steps = process::steps();
    let current = steps.iter().position(|s| *s == run.label).unwrap_or(0);
    let count = if run.restart {
        steps.len()
    } else {
        steps.len() - 1
    };
    let h = 22.0 + ROW * count as f32;
    let card = Rect::from_min_size(
        Pos2::new(area.right() - W, area.bottom() - h),
        Vec2::new(W, h),
    );
    let painter = ui.painter();
    painter.add(egui::Shape::Vec(ui::game_panel(card)));
    let font = egui::FontId::new(16.0, FontFamily::Proportional);
    let small = egui::FontId::new(13.0, FontFamily::Proportional);
    let t = ui.input(|i| i.time) as f32;
    for (i, step) in steps.iter().take(count).enumerate() {
        let y = card.top() + 11.0 + ROW * (i as f32 + 0.5);
        let mark = Pos2::new(card.left() + 24.0, y);
        let (tone, done) = (
            match i.cmp(&current) {
                std::cmp::Ordering::Less => theme::MUTED,
                std::cmp::Ordering::Equal => theme::EMBER,
                std::cmp::Ordering::Greater => theme::STONE,
            },
            i < current,
        );
        if done {
            painter.circle_filled(mark, 7.0, color(theme::EMBER_SOFT));
            painter.add(egui::Shape::line(
                vec![
                    mark + Vec2::new(-3.5, 0.0),
                    mark + Vec2::new(-1.0, 2.8),
                    mark + Vec2::new(3.8, -2.8),
                ],
                Stroke::new(1.8, color(theme::SHADE)),
            ));
        } else if i == current {
            // A slow pulse, so the step reads as alive even when the bar is between jumps.
            let pulse = 0.5 + 0.5 * (t * 3.0).sin();
            painter.circle_filled(mark, 7.0 + 2.0 * pulse, ui::with_alpha(theme::GLOW, 0.18));
            painter.circle_filled(mark, 5.0, color(theme::GLOW));
            ui.ctx().request_repaint();
        } else {
            painter.circle_stroke(mark, 6.0, Stroke::new(1.5, color(theme::RULE)));
        }
        if i + 1 < count {
            painter.line_segment(
                [mark + Vec2::new(0.0, 9.0), mark + Vec2::new(0.0, ROW - 9.0)],
                Stroke::new(
                    1.0,
                    color(if done { theme::EMBER_SOFT } else { theme::RULE }),
                ),
            );
        }
        painter.text(
            Pos2::new(mark.x + 18.0, y),
            egui::Align2::LEFT_CENTER,
            *step,
            font.clone(),
            color(tone),
        );
        if i == current {
            if let Some(eta) = root.and_then(|r| eta_text(ui, run, r)) {
                painter.text(
                    Pos2::new(card.right() - 16.0, y),
                    egui::Align2::RIGHT_CENTER,
                    eta,
                    small.clone(),
                    color(theme::FAINT),
                );
            }
        }
    }
}

/// A failed update in plain words. Git and cargo errors are long and technical; the launcher says what failed
/// and what to do, and the full text stays in the console the launcher started from.
fn plain_error(error: &str) -> String {
    if error.starts_with("cargo") {
        eprintln!("{error}");
        "The game didn't build. Main may be broken for a moment.\nYour last build is still there: press Update later to try again.".into()
    } else if error.starts_with("git") {
        eprintln!("{error}");
        "Couldn't download the latest changes.\nCheck the internet connection, then press Update again.".into()
    } else {
        error.lines().next().unwrap_or_default().to_owned()
    }
}

/// The countdown as `m:ss`, from past update timings and how this build is going (see `eta`). Smoothed in egui's
/// memory so it falls one second per second and never jumps up.
fn eta_text(ui: &egui::Ui, run: &Running, root: &std::path::Path) -> Option<String> {
    #[derive(Clone)]
    struct State {
        label: &'static str,
        phase_at: Instant,
        last: Instant,
        smooth: eta::Smoother,
        history: Arc<eta::History>,
    }
    #[allow(deprecated)]
    let id = Id::new("update_eta");
    let now = Instant::now();
    let mut st = ui.ctx().data_mut(|d| {
        d.get_temp::<State>(id).unwrap_or_else(|| State {
            label: run.label,
            phase_at: run.started,
            last: now,
            smooth: eta::Smoother::default(),
            history: Arc::new(eta::History::load(root)),
        })
    });
    if st.label != run.label {
        st.label = run.label;
        st.phase_at = now;
    }
    let building = run.label == process::STEPS[2];
    let phase = if building {
        eta::Phase::Build
    } else {
        eta::Phase::Download
    };
    let est = eta::estimate(
        &st.history,
        phase,
        st.phase_at.elapsed().as_secs_f32(),
        eta::crates_from_progress(run.progress),
    );
    let shown = st
        .smooth
        .step(now.duration_since(st.last).as_secs_f32(), est);
    st.last = now;
    ui.ctx().data_mut(|d| d.insert_temp(id, st));
    ui.ctx().request_repaint_after(Duration::from_millis(250));
    Some(eta::clock(shown))
}

/// Where the game program is: in the folder the settings name, or beside the launcher when that is empty.
/// An installed copy always plays its own game: the settings file is shared with a build from a checkout on the same machine.
fn game_path(folder: &str) -> Option<PathBuf> {
    let file = format!("{GAME}{}", std::env::consts::EXE_SUFFIX);
    if !folder.trim().is_empty() && !install::PACKAGED {
        return Some(PathBuf::from(folder.trim()).join(file));
    }
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join(file))
}

/// A colour part way from `a` (t = 0) to `b` (t = 1).
fn blend(a: theme::Rgb, b: theme::Rgb, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    Color32::from_rgb(f(0), f(1), f(2))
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

/// Width of a centred modal: 680 px, or the window less a margin when the window is narrower.
fn modal_width(screen: Rect) -> f32 {
    MODAL_WIDTH.min(screen.width() - 48.0)
}

/// A centred modal dialog: one titled panel over the dimmed window, fading and rising in as `t` goes from 0 to 1.
/// Closes on its close button, the backdrop or Escape (the caller handles the backdrop and Escape).
fn modal_panel(
    ctx: &egui::Context,
    id: Id,
    screen: Rect,
    t: f32,
    title: &str,
    body: impl FnOnce(&mut egui::Ui, f32),
) -> bool {
    modal_panel_with(ctx, id, screen, t, title, 22, body)
}

/// `modal_panel` with its own bottom margin: a body that scrolls to the panel's edge (the Update log) asks for a
/// thin one, and gets the freed height in the `h` it is handed.
fn modal_panel_with(
    ctx: &egui::Context,
    id: Id,
    screen: Rect,
    t: f32,
    title: &str,
    bottom: i8,
    body: impl FnOnce(&mut egui::Ui, f32),
) -> bool {
    let mut close = false;
    let width = modal_width(screen);
    let height = (screen.height() - 48.0).min(MODAL_MAX_HEIGHT);
    // Ease the timer so the panel slows into place rather than moving at a constant speed.
    let e = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
    // A dialog is as tall as what it holds (a scrolling body fills `height`); it is centred on last frame's size.
    let shown_h: f32 = ctx
        .data(|d| d.get_temp(id.with("shown_h")))
        .unwrap_or(height)
        .min(height);
    let pos = Pos2::new(
        screen.center().x - width / 2.0,
        screen.center().y - shown_h / 2.0 + (1.0 - e) * 24.0,
    );
    egui::Area::new(id)
        .fixed_pos(pos)
        .order(Order::Tooltip)
        .show(ctx, |ui| {
            ui.set_opacity(e);
            // The game's raised stone panel goes into a slot reserved now, so it paints behind the content.
            let slot = ui.painter().add(egui::Shape::Noop);
            let framed = egui::Frame::NONE
                .inner_margin(egui::Margin {
                    left: 26,
                    right: 26,
                    top: 22,
                    bottom,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 52.0);
                    // The title in the game's section-title style: cream display type, a short ember bar under
                    // its first letters and a hairline rule running on to the close button.
                    let (row, _) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
                    let painter = ui.painter();
                    let font = ui::display(24.0);
                    let tw = painter
                        .layout_no_wrap(title.to_owned(), font.clone(), Color32::WHITE)
                        .size()
                        .x;
                    painter.text(
                        Pos2::new(row.left() + 1.0, row.center().y + 2.0),
                        egui::Align2::LEFT_CENTER,
                        title,
                        font.clone(),
                        color(theme::SHADE),
                    );
                    painter.text(
                        Pos2::new(row.left(), row.center().y),
                        egui::Align2::LEFT_CENTER,
                        title,
                        font,
                        color(theme::CREAM),
                    );
                    painter.rect_filled(
                        Rect::from_min_size(
                            Pos2::new(row.left(), row.bottom() - 1.0),
                            Vec2::new(tw.min(22.0), 2.0),
                        ),
                        0.0,
                        color(theme::EMBER),
                    );
                    let close_rect = Rect::from_center_size(
                        Pos2::new(row.right() - 14.0, row.center().y),
                        Vec2::splat(28.0),
                    );
                    let rule_x = row.left() + tw + 14.0;
                    if close_rect.left() - 12.0 > rule_x {
                        painter.line_segment(
                            [
                                Pos2::new(rule_x, row.center().y),
                                Pos2::new(close_rect.left() - 12.0, row.center().y),
                            ],
                            Stroke::new(1.0, color(theme::RULE)),
                        );
                    }
                    if ui::icon_button(ui, close_rect, id.with("close"), ui::cross).clicked() {
                        close = true;
                    }
                    ui.add_space(14.0);
                    body(ui, height - 68.0 - f32::from(bottom));
                });
            let r = framed.response.rect;
            ui.painter().set(slot, egui::Shape::Vec(ui::game_panel(r)));
            ctx.data_mut(|d| d.insert_temp(id.with("shown_h"), r.height()));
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

impl Launcher {
    /// The latest-update card, with a button to the full feed.
    fn latest(&mut self, ui: &mut egui::Ui, tight: bool) {
        // The newest merge that reads as a player change, with its player-language lines.
        let latest = self
            .feed
            .iter()
            .map(|c| (c, patch_notes::lines(&c.title, &c.hash, &self.notes)))
            .find(|(_, lines)| !lines.is_empty())
            .map(|(c, lines)| (c.clone(), lines));
        let (margin, gap) = if tight { (12.0, 6.0) } else { (16.0, 10.0) };
        let (button_rect, card) = ui::plate_card(ui, margin, theme::BRAND_GOLD, |ui| {
            ui.label(
                RichText::new("LATEST UPDATE")
                    .size(14.0)
                    .color(color(theme::EMBER)),
            );
            match &latest {
                Some((commit, lines)) => {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(&lines[0])
                                .family(FontFamily::Name("text-bold".into()))
                                .size(15.0)
                                .color(color(theme::CREAM)),
                        )
                        .wrap(),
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
            ui.add_space(gap);
            let response = ui::bevel_button(
                ui,
                "all_updates",
                "All updates",
                Vec2::new(ui.available_width(), 36.0),
                ui::Style::Secondary,
                true,
            );
            if response.clicked() {
                self.sheet = Some(Sheet::Updates);
            }
            response.rect
        });
        // The whole card opens the detail view, except the button, which has its own action.
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let over_card = pointer.is_some_and(|p| card.contains(p) && !button_rect.contains(p));
        if over_card {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            ui.painter().rect_stroke(
                card.shrink(1.0),
                0.0,
                Stroke::new(1.5, color(theme::EMBER)),
                egui::StrokeKind::Inside,
            );
            if ui.input(|i| i.pointer.primary_clicked()) {
                self.sheet = Some(Sheet::Updates);
            }
        }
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
        let t_help = ctx.animate_bool_with_time(
            Id::unique("sheet_help"),
            self.sheet == Some(Sheet::Help),
            SHEET_TIME,
        );
        let t_graphics = ctx.animate_bool_with_time(
            Id::unique("sheet_graphics"),
            self.sheet == Some(Sheet::Graphics),
            SHEET_TIME,
        );
        let t = t_settings.max(t_updates).max(t_help).max(t_graphics);
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.sheet = None;
        }
        if t <= 0.0 {
            return;
        }
        let mut close = false;

        // The dim and the dialogs sit in the tooltip layer, above the Play button's own Foreground layer, so nothing
        // behind an open dialog can be hovered or clicked. egui can reorder areas inside one layer when one is
        // clicked, which is how Play used to rise over the dim.
        egui::Area::new(Id::unique("sheet_dim"))
            .fixed_pos(screen.min)
            .order(Order::Tooltip)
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
            let ram = self.ram;
            if modal_panel(
                ctx,
                Id::unique("settings_modal"),
                screen,
                t_settings,
                "Settings",
                |ui, h| {
                    changed = settings_body(ui, &mut self.settings, ram, h);
                },
            ) {
                close = true;
            }
            if changed {
                self.save();
            }
        }
        if t_graphics > 0.0 {
            let mut changed = false;
            let mut body = |ui: &mut egui::Ui, h: f32| changed = self.graphics_body(ui, h);
            if modal_panel(
                ctx,
                Id::unique("graphics_modal"),
                screen,
                t_graphics,
                "Graphics",
                &mut body,
            ) {
                close = true;
            }
            if changed {
                self.save();
            }
        }
        if t_updates > 0.0 {
            let feed = &self.feed;
            let notes = &self.notes;
            let shown = &mut self.feed_shown;
            if modal_panel_with(
                ctx,
                Id::unique("updates_modal"),
                screen,
                t_updates,
                "Update log",
                6,
                |ui, h| {
                    updates_body(ui, feed, notes, shown, h);
                },
            ) {
                close = true;
            }
        }
        let keys = self.settings.keys.clone();
        if t_help > 0.0
            && modal_panel(
                ctx,
                Id::unique("help_modal"),
                screen,
                t_help,
                "How to play",
                |ui, _| help_body(ui, &keys),
            )
        {
            close = true;
        }
        if close {
            self.sheet = None;
        }
    }
}

/// The Settings sheet: the launcher's own settings. The game's graphics and controls are in the game's Options menu.
/// Returns true when a setting changed, so it can be saved.
fn settings_body(ui: &mut egui::Ui, s: &mut Settings, ram: Option<Ram>, height: f32) -> bool {
    let mut changed = false;
    ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
    // Three tabs in the game's Options style instead of one long scroll. The open tab is kept for the session.
    let tab_id = Id::unique("settings_tab");
    let mut tab: usize = ui.ctx().data(|d| d.get_temp(tab_id)).unwrap_or(0);
    if settings_tabs(ui, &["Game", "Performance", "Updates"], &mut tab) {
        ui.ctx().data_mut(|d| d.insert_temp(tab_id, tab));
    }
    ui.add_space(10.0);
    egui::ScrollArea::vertical()
        .id_salt(("settings_scroll", tab))
        .max_height(height - 46.0)
        .min_scrolled_height(height - 46.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            changed |= tab == 0 && card(ui, "Game", |ui| {
                let mut c = ui::stone_toggle(
                    ui,
                    "Close launcher on play",
                    &mut s.close_on_play,
                );
                if !install::PACKAGED {
                    c |= ui::stone_text(
                        ui,
                        "Game folder",
                        &mut s.game_folder,
                        "Next to the launcher",
                    );
                }
                c
            });
            changed |= tab == 0 && card(ui, "Launch", |ui| {
                let mut c = ui::stone_text(
                    ui,
                    "Launch arguments",
                    &mut s.launch_args,
                    "Extra command-line arguments",
                );
                c |= ui::stone_toggle(ui, "Allow cheats", &mut s.cheats);
                c
            });
            changed |= tab == 1 && card(ui, "Performance", |ui| {
                let mut c = false;
                // Without a reading, size the slider as for the largest machine the setting allows.
                let total_mb = ram.map_or(u64::from(sizing::SETTING_MAX_MB), |r| r.total_mb);
                let max = sizing::max_mb(total_mb);
                let recommended = sizing::recommended_mb(
                    total_mb,
                    sizing::MEASURED_IDLE_MB,
                    sizing::MEASURED_PEAK_MB,
                );
                let context = match ram {
                    Some(r) => format!(
                        "This PC: {} of RAM, {} free now.",
                        sizing::gb_text(r.total_mb),
                        sizing::gb_text(r.available_mb)
                    ),
                    None => "Could not read this PC's memory.".to_owned(),
                };
                ui.label(
                    RichText::new(context)
                        .size(14.0)
                        .color(color(theme::FAINT)),
                );
                ui.label(
                    RichText::new(format!(
                        "Recommended {}, from measured use. The most is {}, which leaves room for the system.",
                        sizing::label_mb(recommended),
                        sizing::label_mb(max),
                    ))
                    .size(14.0)
                    .color(color(theme::FAINT)),
                );
                ui.add_space(4.0);
                // Recommended (0) shows as the recommended value; a saved value above this machine's most is shown at that most.
                let memory = sizing::setting_for(s.memory_mb, total_mb);
                if let Some(v) = ui::stone_slider_marked(
                    ui,
                    "Memory",
                    memory as f64,
                    (sizing::MIN_MB as f64, max.max(sizing::MIN_MB + sizing::STEP_MB) as f64),
                    Some(sizing::STEP_MB as f64),
                    &sizing::label_mb(memory),
                    Some(recommended as f64),
                ) {
                    s.memory_mb = v.round() as u32;
                    c = true;
                }
                let threads = if s.worker_threads == 0 {
                    "Auto".to_owned()
                } else {
                    s.worker_threads.to_string()
                };
                if let Some(v) = ui::stone_slider(
                    ui,
                    "Worker threads",
                    s.worker_threads as f64,
                    (0.0, 16.0),
                    Some(1.0),
                    &threads,
                ) {
                    s.worker_threads = v.round() as u8;
                    c = true;
                }
                c
            });
            changed |= tab == 2 && card(ui, "Updates", |ui| {
                let mut c = ui::stone_toggle(
                    ui,
                    if install::PACKAGED {
                        "Check for updates on open"
                    } else {
                        "Check origin/main on open"
                    },
                    &mut s.check_updates,
                );
                let mut stable = s.update_channel == "stable";
                if !install::PACKAGED
                    && ui::stone_toggle(ui, "Stable channel (main until tags exist)", &mut stable)
                {
                    s.update_channel = if stable { "stable" } else { "main" }.to_owned();
                    c = true;
                }
                c |= ui::stone_toggle(ui, "Update by itself when behind", &mut s.auto_update);
                c
            });
            ui.label(
                RichText::new("Changes save as you make them. Graphics and controls are in the game's Options.")
                    .size(14.0)
                    .color(color(theme::FAINT)),
            );
        });
    changed
}

/// A row of tabs in the game's Options style: the open tab in gold with an ember bar under it, a hovered tab in
/// lighter gold, the rest gray, and a hairline rule under the row. Returns true when a tab was picked.
fn settings_tabs(ui: &mut egui::Ui, names: &[&str], open: &mut usize) -> bool {
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let font = ui::display(18.0);
    let mut x = row.left();
    let mut picked = false;
    ui.painter().line_segment(
        [
            Pos2::new(row.left(), row.bottom() - 0.5),
            Pos2::new(row.right(), row.bottom() - 0.5),
        ],
        Stroke::new(1.0, color(theme::RULE)),
    );
    for (i, name) in names.iter().enumerate() {
        let w = ui
            .painter()
            .layout_no_wrap((*name).to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x;
        let hit = Rect::from_min_max(
            Pos2::new(x, row.top()),
            Pos2::new(x + w + 8.0, row.bottom()),
        );
        let resp = ui
            .interact(hit, Id::unique("settings_tab_hit").with(i), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() && *open != i {
            *open = i;
            picked = true;
        }
        let active = *open == i;
        let tone = if active {
            theme::EMBER
        } else if resp.hovered() {
            theme::GLOW
        } else {
            theme::FAINT
        };
        let t =
            ui.ctx()
                .animate_bool_with_time(Id::unique("settings_tab_bar").with(i), active, 0.18);
        ui.painter().text(
            Pos2::new(x + 4.0, row.center().y - 2.0),
            egui::Align2::LEFT_CENTER,
            *name,
            font.clone(),
            color(tone),
        );
        if t > 0.0 {
            let bw = w * t;
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(x + 4.0 + (w - bw) / 2.0, row.bottom() - 2.0),
                    Vec2::new(bw, 2.0),
                ),
                0.0,
                color(theme::EMBER),
            );
        }
        x = hit.right() + 22.0;
    }
    picked
}

/// The Latest update sheet: the newest update in full, then the changelog, one line per commit on origin/main,
/// with the PR number where the subject has one. The titles are commit subjects, which on this repository are PR titles.
/// The Updates sheet: the cached feed grouped into milestones, newest first, drawn with the same theme and layout as
/// the game's Updates screen (see `orvale_shell::updates`). More commits load as the user nears the bottom.
fn updates_body(ui: &mut egui::Ui, feed: &[Commit], notes: &Notes, shown: &mut usize, height: f32) {
    let total = feed.len();
    let visible = (*shown).min(total);
    let groups = updates::groups(&feed[..visible]);
    let top = ui.cursor().top();
    let latest = match updates::latest(&groups) {
        Some(_) => "Kept on this PC. Works offline.".to_string(),
        None => "No update history yet.".to_string(),
    };
    ui.label(RichText::new(latest).size(14.0).color(color(theme::FAINT)));
    ui.add_space(10.0);
    ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
    let out = egui::ScrollArea::vertical()
        // Fill whatever the panel has left under the caption, so the list reaches the bottom edge and grows
        // with the window.
        .max_height((height - (ui.cursor().top() - top)).max(80.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Keep the text clear of the scrollbar.
            ui.set_max_width(ui.available_width() - 12.0);
            for (i, group) in groups.iter().enumerate() {
                milestone_block(ui, group, notes, i == 0);
                ui.add_space(10.0);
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

/// Height of a release row's header. Everything in it (arrow, glyph, text) is centred on this.
const HEAD_H: f32 = 68.0;

/// One milestone: a header that folds its patches away, then each patch tag with the changes it carries. The newest
/// milestone opens by default; the rest start folded so the log is short to scan.
fn milestone_block(ui: &mut egui::Ui, group: &updates::Group, notes: &Notes, open: bool) {
    let accent = color(group.theme.accent);
    let id = ui.make_persistent_id(("milestone", group.milestone.clone()));
    ui::plate_card(ui, 12.0, group.theme.accent, |ui| {
        let mut state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
        let (head, resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), HEAD_H), Sense::click());
        if resp.clicked() {
            state.toggle(ui);
        }
        let t = state.openness(ui.ctx());
        milestone_header(ui, head, group, accent, t, resp.hovered());
        // The patches hang from the arrow on one tree line, so the body is laid out here rather than by egui's
        // indent (which would draw its own line in a different place).
        let cx = head.left() + ARROW_X;
        let lx = ui.max_rect().left();
        let open_now = state.is_open();
        state.show_body_unindented(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.add_space(cx - lx + 12.0);
                ui.vertical(|ui| milestone_patches(ui, group, notes, accent));
            });
        });
        if open_now {
            let bottom = ui.min_rect().bottom() - 6.0;
            ui.painter().line_segment(
                [
                    Pos2::new(cx, head.center().y - TITLE_DY + 10.0),
                    Pos2::new(cx, bottom),
                ],
                Stroke::new(1.5, ui::with_alpha(theme::STROKE, 0.8)),
            );
        }
        state.store(ui.ctx());
    });
}

/// Distance of the arrow's centre from the header's left edge.
const ARROW_X: f32 = 8.0;
/// How far above the header's middle the title line sits (the arrow rests there once the row is open).
const TITLE_DY: f32 = 11.0;
/// Side of the glyph box: 14 pixels at 3 points each.
const GLYPH_PX: f32 = 42.0;

/// Paint the header into `head`: the arrow, the material glyph and three lines of text, all centred on the row.
/// `t` is how open the row is (0 to 1): the arrow turns from right to down and slides from the row's middle up to the
/// title line.
fn milestone_header(
    ui: &mut egui::Ui,
    head: Rect,
    group: &updates::Group,
    accent: Color32,
    t: f32,
    hovered: bool,
) {
    let p = ui.painter();
    let mid = head.center().y;
    let ease = t * t * (3.0 - 2.0 * t);
    // Arrow.
    let c = Pos2::new(head.left() + ARROW_X, mid - TITLE_DY * ease);
    let (sin, cos) = (ease * std::f32::consts::FRAC_PI_2).sin_cos();
    let pts = [(-2.5, -4.5), (4.5, 0.0), (-2.5, 4.5)]
        .map(|(x, y): (f32, f32)| c + Vec2::new(x * cos - y * sin, x * sin + y * cos));
    let tint = if hovered { color(theme::EMBER) } else { accent };
    p.add(egui::Shape::convex_polygon(
        pts.to_vec(),
        tint,
        Stroke::NONE,
    ));
    // Glyph, centred on the row.
    let gx = head.left() + 30.0;
    let grect = Rect::from_min_size(Pos2::new(gx, mid - GLYPH_PX / 2.0), Vec2::splat(GLYPH_PX));
    paint_glyph(p, grect, group.theme.glyph, accent);
    // Text, a block centred on the row.
    let tx = grect.right() + 14.0;
    let bold = FontFamily::Name("text-bold".into());
    let name = match &group.milestone {
        Some(v) => format!("v{v}"),
        None => "Unreleased".to_string(),
    };
    let w = p
        .text(
            Pos2::new(tx, mid - TITLE_DY),
            egui::Align2::LEFT_CENTER,
            name,
            egui::FontId::new(20.0, bold.clone()),
            accent,
        )
        .width();
    let bar = tx + w + 8.0;
    let w2 = p
        .text(
            Pos2::new(bar, mid - TITLE_DY),
            egui::Align2::LEFT_CENTER,
            "|",
            egui::FontId::proportional(18.0),
            color(theme::FAINT),
        )
        .width();
    p.text(
        Pos2::new(bar + w2 + 8.0, mid - TITLE_DY),
        egui::Align2::LEFT_CENTER,
        group.theme.name,
        egui::FontId::new(18.0, bold),
        accent,
    );
    let changes: usize = group.patches.iter().map(|p| p.changes.len()).sum();
    p.text(
        Pos2::new(tx, mid + TITLE_DY),
        egui::Align2::LEFT_CENTER,
        format!(
            "{}  ·  {} {}",
            orvale_shell::updates::pretty_date(&group.date),
            changes,
            if changes == 1 { "change" } else { "changes" }
        ),
        egui::FontId::proportional(13.0),
        color(theme::FAINT),
    );
}

/// Paint an Orvale glyph (`orvale_shell::glyph_set`) into `rect` in one colour with the hard blue-purple drop
/// shadow the game uses. Each row is drawn as runs, so no seams show between pixels.
fn paint_glyph(painter: &egui::Painter, rect: Rect, code: &str, c: Color32) {
    let cell = rect.width() / 14.0;
    let glyph = orvale_shell::glyph_set::glyph(code);
    for (pass, tint) in [(1.0_f32, color(theme::SHADE)), (0.0, c)] {
        let off = Vec2::splat(pass * cell * 2.0 * 0.5);
        for (y, row) in glyph.iter().enumerate() {
            let b = row.as_bytes();
            let mut x = 0;
            while x < 14 {
                if b[x] != b'X' {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < 14 && b[x] == b'X' {
                    x += 1;
                }
                painter.rect_filled(
                    Rect::from_min_max(
                        rect.min + off + Vec2::new(start as f32 * cell, y as f32 * cell),
                        rect.min + off + Vec2::new(x as f32 * cell, (y + 1) as f32 * cell),
                    ),
                    0.0,
                    tint,
                );
            }
        }
    }
}

fn milestone_patches(ui: &mut egui::Ui, group: &updates::Group, notes: &Notes, accent: Color32) {
    ui.add_space(8.0);
    for patch in &group.patches {
        // Player-language lines for every change in the patch. A patch with only dev commits (session logs,
        // retros, tooling) has nothing to show, so it is left out.
        let mut lines: Vec<String> = Vec::new();
        for commit in &patch.changes {
            for line in patch_notes::lines(&commit.title, &commit.hash, notes) {
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
        }
        if lines.is_empty() {
            continue;
        }
        // An untagged patch sits under the Unreleased header already, so it gets no label of its own.
        if let Some(v) = &patch.version {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("v{v}"))
                        .family(FontFamily::Name("text-bold".into()))
                        .size(15.0)
                        .color(accent),
                );
                ui.label(
                    RichText::new(&patch.date)
                        .size(13.0)
                        .color(color(theme::FAINT)),
                );
            });
        }
        for line in &lines {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new("•").size(15.0).color(accent));
                ui.vertical(|ui| {
                    ui.add(
                        egui::Label::new(RichText::new(line).size(15.0).color(color(theme::CREAM)))
                            .wrap(),
                    );
                });
            });
            ui.add_space(4.0);
        }
        ui.add_space(6.0);
    }
}

#[cfg(test)]
mod brand_tests {
    #[test]
    fn the_brand_title_decodes() {
        assert_eq!(super::brand_title().size, [400, 144]);
    }
}
