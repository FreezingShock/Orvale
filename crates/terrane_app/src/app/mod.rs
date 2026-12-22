//! The app: owns the window, the GPU, the world thread and the player, and runs the event loop.
//! `frame.rs` is one frame; `input.rs` is keys, the mouse and the cursor grab. The map and the per-frame
//! order are in docs/engine/APP_STRUCTURE.md.
mod attack;
mod biome;
mod character;
mod chat_keys;
mod switch_gate;

/// A world started ahead of a seed switch. It generates around its spawn until enough of it has arrived to swap.
struct Staged {
    seed: u64,
    plan: Arc<WorldPlan>,
    to_world: mpsc::Sender<Cmd>,
    from_world: mpsc::Receiver<Msg>,
    thread: std::thread::JoinHandle<()>,
    link: crate::map::Link,
    backlog: Arc<std::sync::atomic::AtomicUsize>,
    since: Instant,
}

/// Finest-level chunks near the player that count the plaza as filled (a plaza at height has few: 9-14 seen).
const PLAZA_FILLED_CHUNKS: usize = 8;

/// Mesh, solid and prop messages a staged world must have ready before the swap, and the longest it may take.
const PREFETCH_READY_MSGS: usize = 64;
const PREFETCH_MAX_WAIT: Duration = Duration::from_millis(2500);
mod frame;
mod gateway;
mod hand;
mod input;
mod notify;
mod rest_cam;
mod script;
mod sky;
mod splash;
mod swings;
mod switcher;
mod travel;
mod weather;

use crate::capture::Capture;

/// The title intro's time in a capture when TERRANE_INTRO_AT is not set: the finished intro.
const CAPTURE_INTRO_TIME: f32 = 9.0;
/// Frames a second while a menu is open and the player set no frame cap (see `about_to_wait`).
const MENU_FRAME_CAP: u32 = 60;
/// How long after the last key, click or pointer move an open menu keeps the monitor's full rate. Every menu motion
/// starts from input and is over by then, so motion is never held to `MENU_FRAME_CAP` and a menu at rest still is.
const MENU_AWAKE: std::time::Duration = std::time::Duration::from_millis(900);
use crate::game::{Act, Game, MenuIo};
use crate::player::Player;
use crate::render::Gpu;
use crate::worker::{self, Cmd, Msg};
use crate::{frame_stats, pacing, seed};
use glam::Vec3;
use input::Input;
use orvale_core::gameplay::profile::Profile;
use orvale_core::mode::GameMode;
use orvale_core::notice::Kind;
use orvale_core::save::{GroundDrop, Pose, Snapshot, Start};
use orvale_core::settings::Settings;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use terrane_core::chat::Kind as ChatKind;
use terrane_core::plan::WorldPlan;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

struct App {
    seed: u64,
    /// The ground height function for `seed`, used to keep the camera above the ground.
    terrain: terrane_core::terrain::Terrain,
    settings: Settings,
    /// When the last frame was drawn, for the frame cap (`Settings::effective_frame_cap`).
    last_draw: Option<std::time::Instant>,
    /// Whether the window has focus (false also while minimized), for the unfocused frame cap.
    focused: bool,
    /// The last frame ran while the window was away (see `frame`), so the next one catches the world up.
    was_away: bool,
    /// Whether the machine is on battery, read every `power::RECHECK_EVERY` (macOS; see `power.rs`).
    on_battery: bool,
    power_check: Option<std::time::Instant>,
    /// Sound out. Silent when no output device could be opened.
    audio: orvale_core::sound::playback::Audio,
    /// The music: its thread and stream (`orvale_core::music::stream`).
    music: orvale_core::music::stream::Player,
    /// When feet fall and what each footfall layers (`sound::steps`).
    footsteps: orvale_core::sound::Footsteps,
    /// The footstep cues of this frame, kept to reuse the allocation.
    step_cues: Vec<orvale_core::sound::Cue>,
    /// The real block under the feet and the block the feet stand in, as the world last reported them (`Msg::Feet`).
    feet_blocks: (terrane_core::block::BlockId, terrane_core::block::BlockId),
    /// The place's sound: wind, water, birds (`sound::ambient`), what the world last found around the eye, and
    /// seconds until the next look.
    ambience: orvale_core::sound::Ambience,
    surround: orvale_core::sound::Surround,
    listen_in: f32,
    /// The biome under the eye at the last look (the terrain column is not free to read every frame).
    listen_biome: terrane_core::terrain::Biome,
    /// The hotbar slot last frame, so a change plays its sound. None until the first frame.
    hotbar_seen: Option<usize>,
    /// Doors (by lowest cell) last heard opening, so the next swing of one is heard shutting.
    /// Sounds the world thread's news asked for at a place (a door, a trapdoor), played with the frame's cues.
    spot_sounds: Vec<(orvale_core::sound::Sound, [f32; 3])>,
    doors_open: std::collections::HashSet<[i32; 3]>,
    /// Block changes the world thread reported for a script's `watch` cells, taken by the script next frame.
    watched: Vec<([i32; 3], String)>,
    gpu: Option<Gpu>,
    to_world: mpsc::Sender<Cmd>,
    from_world: mpsc::Receiver<Msg>,
    /// Mesh, solid and prop messages the world has sent and the app has not yet taken (see `worker::MESH_BACKLOG`).
    backlog: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    world_thread: Option<std::thread::JoinHandle<()>>,
    /// Worker threads of worlds that were replaced by a seed change. Each one saves its chunks in the
    /// background; they are joined when the app closes.
    retired: Vec<std::thread::JoinHandle<()>>,
    /// A seed switch whose plan is still being built off the main thread (`TERRANE_SWITCH_FAST`). The old world keeps
    /// running until the plan arrives, then `poll_switch` swaps.
    pending_switch: Option<mpsc::Receiver<(u64, Arc<WorldPlan>)>>,
    /// Keeps spammed switch requests to one running plan build and the newest target.
    switch_gate: switch_gate::SwitchGate,
    /// The next world, started and generating at its spawn while the old one still runs (`TERRANE_SWITCH_PREFETCH`).
    staged: Option<Staged>,
    /// Thinway travel to and from a dimension (`travel.rs`).
    travel: travel::Travel,
    /// When the latest switch was asked for, and when it swapped: for the click-to-filled log line.
    switch_asked: Option<Instant>,
    /// The listed world to make active when the next switch has saved the old one (`open_world`).
    next_world: Option<orvale_core::save::worlds::World>,
    /// The listed world being played, and since when the play clock has run (None while a menu is open).
    play_id: Option<u64>,
    play_mark: Option<Instant>,
    switch_swapped: Option<Instant>,
    /// Where the eye is and which way it looks.
    player: Player,
    /// The keys held down and whether the mouse is captured.
    input: Input,
    /// The solid and water bits of the chunks near the player, sent by the world thread (see `player.rs`).
    collision: crate::player::Collision,
    /// The blocks around the camera that stop lantern light, packed for the shaders. See `light_grid`.
    light: crate::light_grid::LightGrid,
    /// The top of what stops rain over each column around the camera, packed for the shaders. See `rain_grid`.
    rain: crate::rain_grid::RainGrid,
    /// Rain, snow, cloud, wind, wet ground and rainbows, eased from the world clock. See `app/weather.rs`.
    weather: weather::Weather,
    /// Each lantern's fade in and out, so its light eases in and out instead of snapping. See `render::LampFade`.
    lamp_fade: crate::render::LampFade,
    /// True until the body is set down on the ground under the spawn (see `App::update_player`).
    spawn_settle: bool,
    /// Where `/back` returns to: the feet's position before the last command move. Kept for this session only.
    back: Option<[f32; 3]>,
    /// This world's home point (`/home`), saved beside the world's player save.
    home: Option<[f32; 3]>,
    /// This world's respawn bed: the bed last used. A respawn goes beside it instead of the plaza.
    bed_spawn: Option<orvale_core::save::bed_spawn::BedSpawn>,
    /// A sleep in progress: the dwarf lies in the bed, the camera circles it and the screen fades
    /// (`orvale_core::sleep`, `sleep_frame` in frame.rs).
    sleep: Option<orvale_core::sleep::Sleep>,
    /// The camera of that sleep (`rest_cam`), and its view this frame.
    rest_cam: Option<rest_cam::RestCam>,
    rest_view: Option<rest_cam::View>,
    /// This world's waypoints: the built-in Spawn and Home, and the player's own (`waypoint.rs`).
    waypoints: orvale_core::waypoint::Waypoints,
    /// The running speed multiplier from `/speed` (1 is normal). Kept for this session only.
    cheat_speed: f32,
    last: Instant,
    /// When the app started; the wave clock counts from here (see `wave_clock`).
    started: Instant,
    /// The fixed clock of `TERRANE_FIXED_CLOCK=1`: seconds, one 60th added a frame (see `App::clock`).
    sim_clock: f32,
    /// Whether the game window has been shown. A game window starts hidden and shows after its first frame.
    window_shown: bool,
    /// The launch splash's clock (see `splash.rs`).
    splash: splash::Splash,
    /// The listed worlds' plans have been asked for since this menu opened (see `worker::prefetch_plans`).
    plans_prefetched: bool,
    /// Whether the player has taken control of a world since launch (Play or resume). Until then the open world is
    /// the title's backdrop and holds no edits, so opening a listed world need not wait for it to save.
    resumed: bool,
    pacer: pacing::Pacer,
    vsync: bool,
    hz: f32,
    /// The last key, click, wheel or pointer event (see `MENU_AWAKE`).
    last_input: Instant,
    /// The stream centre last sent to the world thread (see `sync_stream_centre`). `i32::MAX` forces a send.
    sent_centre: [i32; 3],
    /// The preload point last sent to the world (`Cmd::Preload`).
    sent_preload: Option<([i32; 3], (i32, u8))>,
    /// When the pool dump last ran (`TERRANE_POOL_DUMP`).
    pool_dump_at: f32,
    /// A scene (the character select) has been up since launch. After it ends the chunks are drawn on the CPU path
    /// only if `TERRANE_CPU_AFTER_SELECT=1` (diagnostic).
    scene_seen: bool,
    frames: u32,
    fps_at: Instant,
    /// Set when TERRANE_FRAME_LOG is set: frame-time percentiles go to that file.
    frame_stats: Option<frame_stats::FrameStats>,
    /// Set when TERRANE_MEM_LOG is set: the memory breakdown goes to that file (see `mem_log.rs`).
    mem_log: Option<crate::mem_log::MemLog>,
    /// The FPS counter's smoothed frame time (see `hud/fps.rs`).
    fps: crate::hud::fps::FpsMeter,
    /// The top right readout as of the last sample, and when the next one is due (see `chat_keys.rs`). Sampled four
    /// times a second, so the text is not rebuilt every frame.
    readout_shown: crate::hud::readout::Info,
    readout_next: f32,
    /// The rows of the open debug plate, built from `readout_shown` (see `hud/readout.rs`, `Layout`).
    readout_layout: crate::hud::readout::Layout,
    /// The world thread's numbers for the overlay: memory, mesh queue and biome (see `worker::WorldStats`).
    world_stats: crate::worker::WorldStats,
    /// A scripted `wait_settled`: the sync asked of the world thread and whether it has answered.
    settle_sync: Option<(u64, bool)>,
    settle_serial: u64,
    /// The equipped-item title above the hotbar, and how far the sprint bar has lifted for it (see `hud/item_title.rs`).
    item_title: crate::hud::item_title::ItemTitle,
    /// Hinged shapes turning right now (see `swings`).
    swings: swings::Swings,
    triangles: u32,
    /// Set when TERRANE_CAPTURE is on: the camera is then driven by the script, not by input.
    capture: Option<Capture>,
    /// Set when TERRANE_INPUT is on: scripted keys, mouse and checks replayed by `script.rs` (see `script_input`).
    script: Option<crate::script_input::Runner>,
    /// Set for the whole run of a scripted-input run. `script` is taken out while a step runs, so it cannot tell.
    scripted: bool,
    /// Set by the `nobody` script line: the player's own figure is kept out of the frame, for overhead captures.
    pub hide_body: bool,
    /// What is drawn over the world and what the player asks for in it (see `game`).
    game: Box<dyn Game<Settings = Settings, Profile = Profile>>,
    /// Set when a scripted-input run failed an expect: the process exits with status 1 after the report.
    script_failed: bool,
    /// Set by "Save and quit" in the menu; the loop closes the window on the next turn.
    want_quit: bool,
    /// The world's last save failed and the player has been told. Cleared by the next save that writes.
    world_save_failing: bool,
    /// A quit was held back by a failed world save. The next quit closes without it.
    quit_refused: bool,
    /// Save messages from the world thread, drained in the frame loop and said at the start of the next frame.
    save_news: Vec<Msg>,
    /// The player's dwarf: its models, movement effects and sprint bar (see `character.rs`).
    character: character::Character,
    /// Spray and mist at falls, splashes and bubbles (`water_fx`).
    water_fx: crate::water_fx::WaterFx,
    /// Flicker, embers and smoke over burning props (`flame_fx`).
    flame_fx: crate::flame_fx::FlameFx,
    /// Fireflies, falling leaves, sun motes, butterflies and birds (`ambient.rs`).
    ambient: orvale_core::ambient_life::Life,
    /// Wind, the bending of plants round bodies and the leaf rattle after a hit on a tree (`wind.rs`).
    wind: crate::wind::Wind,
    /// Canopy leaves that start to fall (`orvale_core::leaf_fall`): the drops the world found, the flakes in flight,
    /// the seconds to the next look, and a counter that varies each flake's flutter.
    leaf_drops: Vec<orvale_core::leaf_fall::Drop>,
    leaf_flakes: Vec<orvale_core::leaf_fall::Flake>,
    /// Capture only: seconds to the next demo flakes (`TERRANE_LEAF_FALL_DEMO`) and how many rounds were set.
    leaf_demo_in: f32,
    leaf_demo_round: u32,
    leaf_pool: terrane_core::particles::Pool,
    leaf_fall_on: bool,
    fall_in: f32,
    /// Crop feel (`TERRANE_CROP_FX`, default on): the break burst, the ripe sparkle and the hand's hit-stop.
    crop_fx_on: bool,
    /// Seconds to the next look for ripe crops, and the spots the world found that are waiting to sparkle.
    ripe_in: f32,
    ripe_spots: Vec<[f32; 3]>,
    ripe_spin: u32,
    leaf_spin: u32,
    /// Capture only: bodies a preset puts on the plants (`+push=x_y_z`).
    wind_preview: Vec<[f32; 3]>,
    /// Capture only: a body stands on the ground the crosshair is on (`+pushaim=`).
    wind_aim: bool,
    /// How loud the falls near the eye are this frame (`sound::ambient::falls_level`), for the ambience.
    falls_loud: f32,
    /// Splashes from the world thread waiting to play: where, and how hard (0 to 1).
    splashes: Vec<([f32; 3], f32)>,
    /// The eye was under water last frame, so coming up short of breath is heard.
    was_under: bool,
    /// The game mode and its changes not yet shown in chat (`take_mode_events`). Others read `mode.mode()`.
    mode: orvale_core::mode::ModeLog,
    /// The block the aim meets, as the world thread last reported it.
    aimed: Option<crate::worker::Aimed>,
    /// The hold-to-mine run: the block being broken, how long the button has been held on it, and the rest
    /// left before the next target starts (see `orvale_core::mining`).
    mining: orvale_core::mining::Mining,
    /// Capture only: a crack stage to show on the aimed block, without breaking it.
    crack_preview: Option<u8>,
    /// The last cell and crack stage a hit tick played for, so each stage plays once (see `frame::hit_tick`).
    last_hit: Option<([i32; 3], u8)>,
    /// The G quick switcher.
    switcher: switcher::Switcher,
    /// The gateway wheel and the standing gateway (`gateway.rs`).
    gateway: gateway::GatewayState,
    /// Dropped items and the Pack's open state (see `hud`).
    hud: crate::hud::Hud,
    /// The player's health and its timers (`orvale_core::health`).
    vitals: orvale_core::health::Vitals,
    /// Animals in the world (`orvale_core::creatures`), their models (meshed on first draw), what the last draw
    /// did, and their bars and numbers for the HUD pass (see the creatures section of `frame.rs`).
    creatures: orvale_core::creatures::Creatures,
    crowd: Option<crate::crowd::Crowd>,
    crowd_job: crate::crowd::Job,
    crowd_drawn: crate::crowd::Drawn,
    crowd_overlay: (Vec<crate::crowd::Bar>, Vec<crate::crowd::Pop>),
    /// The spawn village's people (`orvale_core::villagers`) and their models, meshed on first draw (`app/villagers.rs`).
    villagers: orvale_core::villagers::sim::Villagers,
    /// Villager quest progress and friendship, kept in the world's save folder (`villagers/keeper.rs`).
    bond_keeper: orvale_core::villagers::keeper::BondKeeper,
    /// The guide has said its step once this session.
    guide_said: bool,
    villager_crowd: Option<crate::crowd::Crowd>,
    villager_crowd_job: crate::crowd::Job,
    villager_bubbles: Vec<crate::crowd::Bubble>,
    /// The body's fall since it last left the ground.
    fall: orvale_core::health::Fall,
    /// Whether the world last reported the body against a cactus, and the timer between pricks.
    cactus_touch: bool,
    cactus_prick: orvale_core::cactus::Prick,
    /// The bag, hotbar and equipment the HUD and the Pack use.
    profile: orvale_core::gameplay::profile::Profile,
    /// The companion at your side, floating beside the player in the world (see `follow.rs` and `pet_draw`).
    pet: crate::hud::model::Pet,
    /// The books floating over enchanting tables near the camera (see `tables_draw`).
    tables: frame::TableBooks,
    /// Writes the player's save for the open world (see `persist.rs`).
    save: orvale_core::save::Saver,
    /// Writes the chests' and furnaces' contents (`containers.dat`), and the part of a furnace tick carried over.
    container_saver: orvale_core::containers::store::ContainerSaver,
    furnace_carry: f32,
    /// The app clock at which the Hearth Level is next recomputed (once a second).
    hearth_next: f32,
    /// Container block swaps asked for (cell to the state asked for and when), the time since the last look at
    /// which containers should change state, and the fraction of an ember owed to the lit furnaces.
    container_pending: std::collections::HashMap<[i32; 3], (bool, f32)>,
    container_look: f32,
    ember_owed: f32,
    crackle_in: f32,
    /// The chests with a lid in play (open, opening, or just landed), and the lid's model (`chests_draw`).
    lids: std::collections::HashMap<[i32; 3], orvale_core::chest_model::Lid>,
    lid_model: Option<crate::actor::Model>,
    /// Glass panels of the HUD's egui frame (the mode switcher), drawn when the menus are closed.
    hud_panels: Vec<terrane_ui::glass::Panel>,
    /// The HUD's show and hide move (the hide bind, F1 by default). At rest it reads 1 when the HUD is shown.
    ui_shown: terrane_ui::motion::Tween,
    /// Whether the player has hidden the HUD with the hide bind. The move in `ui_shown` follows it.
    ui_hidden: bool,
    /// When Space was last pressed, for the double tap that toggles flight.
    last_space: Option<std::time::Instant>,
    /// The chat lines and the command box (see `chat.rs` and `chat_keys.rs`).
    chat: crate::chat::Chat,
    /// What is written on the world's signs, the box a sign is being written in, and the file writer (see `sign_keys.rs`).
    sign_texts: orvale_core::signs_text::SignTexts,
    sign_edit: Option<orvale_core::signs_text::SignEdit>,
    sign_saver: orvale_core::signs_text::SignSaver,
    banner_saver: orvale_core::banner_designs::DesignSaver,
    /// Blocks the player put down here, which train no skill when broken (`orvale_core::placed`).
    placed: orvale_core::placed::Placed,
    banner_draws: Vec<crate::sign_view::DecalDraw>,
    /// The signs to draw on this frame, and the box's lines (rebuilt every frame).
    sign_draws: Vec<crate::sign_view::SignDraw>,
    /// A sign the world just put down: its box opens at the end of the frame's world messages.
    sign_to_open: Option<(terrane_core::block::BlockId, [i32; 3])>,
    /// The world clock, the seasons and the time panel (see `sky.rs`).
    sky: sky::Sky,
    /// The toasts on screen (see `toast.rs` and `notify.rs`).
    toasts: terrane_core::toast::Stack,
    /// The view the world thread was last told to stream (see `sync_world_view`).
    world_view: (i32, u8),
    /// Whether the world thread was told to stream only the authored zones (a staged scene is up).
    zones_only: bool,
    /// Frames left in which a slow frame is still tagged as just after a scene (the return to the world).
    scene_tail: u32,
    /// The skill buttons beside the plaza: ledger, press clock and effects (see `character.rs`).
    buttons: character::ButtonLine,
    /// Whether the launch timeline was written after the first frame, and after the window first settled.
    startup_logged: bool,
    startup_settled: bool,
    /// The chunk count last seen after Play and for how many frames it has held (see `play_marks`).
    play_chunks: (usize, u32),
    /// Whether a frame has been drawn to the window (set after the first `gpu.draw`, with or without frame stats).
    first_drawn: bool,
    /// The world map: its thread's link, the tile textures and the fullscreen map's state (see `map`).
    map: crate::map::MapView,
}

/// The window's entry point. The seed comes from the first command-line argument, else the launcher's last world
/// (seed 7 in capture mode, which must not overwrite the player's last world), then the app starts on it.
pub fn start_from_args(game: Box<dyn Game<Settings = Settings, Profile = Profile>>) {
    crate::startup::begin();
    let typed: Option<u64> = std::env::args().nth(1).and_then(|s| s.parse().ok());
    // Capture mode keeps seed 7, the seed its presets were drawn on, and must not overwrite the player's last world.
    let capturing = std::env::var_os("TERRANE_CAPTURE").is_some()
        || std::env::var_os("TERRANE_INPUT").is_some();
    let seed = match typed {
        Some(seed) => seed,
        None if capturing => 7,
        None => crate::seed::launch(),
    };
    // `TERRANE_STREAM_CHECK`: the windowless streaming check (see `stream_check`), then exit.
    if let Ok(list) = std::env::var("TERRANE_STREAM_CHECK") {
        let s = Settings::load();
        let seed = typed.unwrap_or(7);
        let view = (s.view_distance, s.detail_levels);
        std::process::exit(crate::stream_check::main(
            seed,
            &list,
            view,
            s.effective_leaf_quality(false),
        ));
    }
    if !capturing {
        crate::seed::remember(seed);
    }
    crate::startup::mark("seed");
    run(seed, game);
}

/// Start the app on `seed` and run the event loop until the window closes (or the capture script ends).
pub fn run(seed: u64, game: Box<dyn Game<Settings = Settings, Profile = Profile>>) {
    // One plan for the whole launch: the world thread and the app share it. It used to be built three times here
    // (about 110 ms each on a 4-core box, two of them on the main thread before the window opened).
    // TERRANE_CAPTURE_DIRECT=1 (set by tools/snap.sh): a capture starts its world at its first pose, not at the spawn, and
    // TERRANE_CAPTURE_DIM picks a dimension to shoot in (see `capture_dimension`).
    let direct = std::env::var_os("TERRANE_CAPTURE").is_some()
        && std::env::var_os("TERRANE_CAPTURE_DIRECT").is_some();
    // TERRANE_CAPTURE_DIM works in any capture or scripted-input run, direct or not (a script on the PC does not set DIRECT).
    let cap_dim = (std::env::var_os("TERRANE_CAPTURE").is_some()
        || std::env::var_os("TERRANE_INPUT").is_some())
    .then(capture_dimension)
    .flatten();
    if std::env::var_os("TERRANE_CAPTURE").is_some() {
        // One line so a capture log says which world it shot in (the PC reads it).
        eprintln!(
            "capture world: {} (TERRANE_CAPTURE_DIM={:?}, direct={direct})",
            cap_dim
                .as_ref()
                .map_or("home".to_string(), |d| format!("dimension {}", d.id)),
            std::env::var("TERRANE_CAPTURE_DIM").unwrap_or_default()
        );
    }
    let plan = match &cap_dim {
        Some(d) => worker::plan_for(d.seed),
        // Through the plan cache: opening the world the title already shows then finds its plan built.
        None => worker::plan_for(seed),
    };
    let ground = plan.landmarks[0].ground;
    let settings = Settings::load();
    // The Performance options stand for environment variables the game reads once at start. A variable that is
    // already set (the command line, a test script) wins.
    for (name, value) in settings.perf_env() {
        if std::env::var_os(name).is_none() {
            std::env::set_var(name, value);
        }
    }
    crate::render::set_assemble(settings.seed_switch == 1);
    // After the environment is set: the drivers read it as they load.
    crate::render::start_instance();
    crate::startup::mark("settings");
    let view = crate::capture::view_for((settings.view_distance, settings.detail_levels));
    let on_battery = crate::power::on_battery();
    crate::thread_priority::install();
    let (to_world, from_world, world_thread, map_link, backlog) = worker::start_world_in(
        seed,
        view,
        settings.effective_leaf_quality(settings.saver_on(on_battery)),
        Some(plan.clone()),
        cap_dim.clone(),
    );
    crate::startup::mark("world_thread");
    // Start on the plaza, looking at the cairn (see `village::spawn_view`). A dimension starts at its arrival spot.
    let at = orvale_core::village::plaza_centre(&plan);
    let (eye, start_yaw, start_pitch) = cap_dim
        .as_ref()
        .and_then(|d| orvale_core::thinway::dimension_spawn(d.id))
        .unwrap_or_else(|| orvale_core::village::spawn_view(at, ground));
    let capture = match Capture::from_env(ground) {
        Some(Ok(c)) => Some(c),
        Some(Err(e)) => {
            eprintln!("TERRANE_CAPTURE: {e}");
            std::process::exit(2);
        }
        None => None,
    };
    // A direct capture loads around its first pose: the spawn plaza would be built, meshed and thrown away.
    let first = capture
        .as_ref()
        .filter(|_| direct)
        .and_then(|c| c.first_pos());
    let pos = first.unwrap_or(Vec3::new(eye[0], eye[1], eye[2]));
    let _ = to_world.send(Cmd::Camera([pos.x as i32, pos.y as i32, pos.z as i32]));
    let script = script_from_env();
    if capture.is_some() && script.is_some() {
        eprintln!("TERRANE_CAPTURE and TERRANE_INPUT cannot run together: use one");
        std::process::exit(2);
    }
    let keymap = crate::keys::Map::from_settings(&settings);
    keymap.publish();
    crate::startup::mark("plan");
    let audio = orvale_core::sound::playback::Audio::open(settings.sound_prewarm);
    crate::startup::mark("audio");
    // The score plays on its own thread from the mixer; it never waits on the game (`orvale_core::music`).
    let music = orvale_core::music::stream::Player::start(&audio, seed);
    let mut app = App {
        seed,
        terrain: terrane_core::terrain::Terrain::new(plan),
        vsync: settings.vsync,
        last_draw: None,
        focused: true,
        was_away: false,
        on_battery,
        power_check: None,
        audio,
        music,
        footsteps: orvale_core::sound::Footsteps::new(),
        step_cues: Vec::new(),
        feet_blocks: (terrane_core::block::AIR, terrane_core::block::AIR),
        ambience: orvale_core::sound::Ambience::new(),
        // Open sky until the first look comes back, so a new world starts with wind rather than a cave hum.
        surround: orvale_core::sound::Surround {
            open: 1.0,
            ..Default::default()
        },
        listen_in: 0.0,
        listen_biome: terrane_core::terrain::Biome::Meadow,
        hotbar_seen: None,
        spot_sounds: Vec::new(),
        doors_open: std::collections::HashSet::new(),
        watched: Vec::new(),
        settings,
        gpu: None,
        to_world,
        from_world,
        backlog,
        world_thread: Some(world_thread),
        retired: Vec::new(),
        pending_switch: None,
        switch_gate: Default::default(),
        staged: None,
        travel: Default::default(),
        switch_asked: None,
        next_world: None,
        play_id: None,
        play_mark: None,
        switch_swapped: None,
        player: Player::new(pos, start_yaw, start_pitch),
        input: Input {
            map: keymap,
            ..Default::default()
        },
        collision: Default::default(),
        light: Default::default(),
        rain: Default::default(),
        weather: {
            let _ = crate::mesher::NEVER_SNOW
                .set(|b| orvale_core::seasons::weather_local(b).never_snow);
            weather::Weather::new(
                orvale_core::seasons::climate(),
                orvale_core::seasons::weather_local,
            )
        },
        lamp_fade: Default::default(),
        spawn_settle: true,
        back: None,
        home: None,
        bed_spawn: None,
        sleep: None,
        rest_cam: None,
        rest_view: None,
        waypoints: orvale_core::waypoint::Waypoints::new(),
        cheat_speed: 1.0,
        last: Instant::now(),
        started: Instant::now(),
        sim_clock: 0.0,
        window_shown: false,
        splash: splash::Splash::from_env(),
        plans_prefetched: false,
        resumed: false,
        pacer: pacing::Pacer::new(pacing::FALLBACK_HZ),
        hz: pacing::FALLBACK_HZ,
        last_input: Instant::now(),
        sent_centre: [i32::MAX; 3],
        sent_preload: None,
        pool_dump_at: 0.0,
        scene_seen: false,
        frames: 0,
        fps_at: Instant::now(),
        frame_stats: frame_stats::FrameStats::from_env(),
        mem_log: crate::mem_log::MemLog::from_env(),
        fps: Default::default(),
        readout_shown: Default::default(),
        readout_next: 0.0,
        readout_layout: Default::default(),
        world_stats: Default::default(),
        settle_sync: None,
        settle_serial: 0,
        item_title: Default::default(),
        swings: Default::default(),
        triangles: 0,
        capture,
        scripted: script.is_some(),
        hide_body: false,
        script,
        script_failed: false,
        game,
        want_quit: false,
        world_save_failing: false,
        quit_refused: false,
        save_news: Vec::new(),
        character: character::Character::new(),
        water_fx: crate::water_fx::WaterFx::new(),
        flame_fx: crate::flame_fx::FlameFx::new(),
        ambient: {
            let mut l = orvale_core::ambient_life::Life::new();
            l.density = character::ambient_density_from_env();
            if let Some(r) = std::env::var("TERRANE_AMBIENT_RANGE")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
            {
                l.range = r.clamp(0.2, 1.0);
            }
            l
        },
        wind: crate::wind::Wind::new(),
        leaf_drops: Vec::new(),
        leaf_flakes: Vec::new(),
        leaf_demo_in: 0.0,
        leaf_demo_round: 0,
        leaf_pool: terrane_core::particles::Pool::with_cap(640),
        leaf_fall_on: std::env::var("TERRANE_LEAF_FALL").map_or(true, |v| v != "off"),
        fall_in: 0.0,
        crop_fx_on: orvale_core::crop_fx::enabled(),
        ripe_in: 0.0,
        ripe_spots: Vec::new(),
        ripe_spin: 0,
        leaf_spin: 0,
        wind_preview: Vec::new(),
        wind_aim: false,
        falls_loud: 0.0,
        splashes: Vec::new(),
        was_under: false,
        mode: orvale_core::mode::ModeLog::default(),
        aimed: None,
        mining: orvale_core::mining::Mining::default(),
        crack_preview: None,
        last_hit: None,
        switcher: switcher::Switcher::default(),
        gateway: gateway::GatewayState::default(),
        hud: Default::default(),
        vitals: Default::default(),
        creatures: orvale_core::creatures::Creatures::new(0),
        crowd: None,
        crowd_job: crate::crowd::start(frame::build_creature_crowd),
        crowd_drawn: Default::default(),
        crowd_overlay: Default::default(),
        villagers: orvale_core::villagers::sim::Villagers::new(0),
        bond_keeper: Default::default(),
        guide_said: false,
        villager_crowd: None,
        villager_crowd_job: crate::crowd::start(frame::build_villager_crowd),
        villager_bubbles: Vec::new(),
        fall: Default::default(),
        cactus_touch: false,
        cactus_prick: Default::default(),
        profile: crate::hud::fresh_profile(),
        pet: Default::default(),
        tables: Default::default(),
        save: orvale_core::save::Saver::new(crate::seed::saves_dir()),
        container_saver: Default::default(),
        furnace_carry: 0.0,
        hearth_next: 0.0,
        container_pending: Default::default(),
        container_look: 0.0,
        ember_owed: 0.0,
        crackle_in: 0.0,
        lids: Default::default(),
        lid_model: None,
        hud_panels: Vec::new(),
        ui_hidden: false,
        ui_shown: {
            let mut t =
                terrane_ui::motion::Tween::new(terrane_ui::motion::BASE, terrane_ui::motion::BASE);
            t.pose(1.0);
            t
        },
        last_space: None,
        chat: Default::default(),
        sign_texts: Default::default(),
        sign_edit: None,
        sign_saver: Default::default(),
        banner_saver: Default::default(),
        placed: Default::default(),
        banner_draws: Vec::new(),
        sign_draws: Vec::new(),
        sign_to_open: None,
        sky: Default::default(),
        toasts: Default::default(),
        world_view: view,
        zones_only: false,
        scene_tail: 0,
        buttons: Default::default(),
        startup_logged: false,
        startup_settled: false,
        play_chunks: (usize::MAX, 0),
        first_drawn: false,
        map: crate::map::MapView::new(map_link),
    };
    // The player saved for this world (a capture run keeps its sample player and writes nothing).
    app.load_player(seed);
    if let Some(spec) = cap_dim {
        // Inside a dimension: its sky (clear weather) and its own way home, as after a walk through a Thinway.
        app.travel.inside = Some((spec, [pos.x, pos.y, pos.z], start_yaw));
        app.weather.forced = Some((
            crate::app::weather::Forced::Kind(terrane_core::weather::Kind::Clear),
            None,
        ));
    }
    if let Some(p) = first {
        app.player.set_eye(p);
    }
    let _ = app
        .to_world
        .send(Cmd::Camera(app.player.pos.to_array().map(|v| v as i32)));
    crate::startup::mark("app_built");
    let event_loop = EventLoop::new().expect("create event loop");
    event_loop.run_app(&mut app).expect("run");
    // Capture mode leaves without a close event, so stop the world thread here (a no-op otherwise).
    if let Some(t) = app.world_thread.take() {
        let _ = app.to_world.send(Cmd::Quit);
        let _ = t.join();
    }
    if let Some(st) = app.staged.take() {
        let _ = st.to_world.send(Cmd::Quit);
        let _ = st.thread.join();
    }
    for t in app.retired.drain(..) {
        let _ = t.join();
    }
    if app.script_failed {
        // Returned to the binary, which exits with it after its heap profile (if any) is written.
        SCRIPT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

static SCRIPT_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Exit code for the binary once the window has closed: 1 when a scripted run had a failed check, else 0.
pub fn exit_code() -> i32 {
    SCRIPT_FAILED.load(std::sync::atomic::Ordering::Relaxed) as i32
}

/// The dimension TERRANE_CAPTURE_DIM names, as a number (`1`) or part of a Hold's key (`garden`); `None` when it is
/// unset, `0` or `home`, or names nothing built. The capture then runs inside that dimension's world.
fn capture_dimension() -> Option<terrane_core::dimension::DimensionSpec> {
    let want = std::env::var("TERRANE_CAPTURE_DIM").ok()?;
    let want = want.trim().to_lowercase();
    if want.is_empty() || want == "0" || want == "home" {
        return None;
    }
    let found = orvale_core::thinway::HOLDS.iter().find_map(|h| {
        let spec = orvale_core::thinway::dimension(h)?;
        (want == spec.id.to_string() || h.key.contains(&want)).then_some(spec)
    });
    if found.is_none() {
        eprintln!(
            "TERRANE_CAPTURE_DIM: '{want}' is not a built dimension; shooting in the home world"
        );
    }
    found
}

/// The scripted-input run from TERRANE_INPUT (a script file). Shots go to TERRANE_INPUT_OUT, else captures/input.
fn script_from_env() -> Option<crate::script_input::Runner> {
    let path = std::env::var_os("TERRANE_INPUT")?;
    let out = std::env::var_os("TERRANE_INPUT_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("captures/input"));
    match crate::script_input::from_file(std::path::Path::new(&path)) {
        Ok(ops) => Some(crate::script_input::Runner::new(ops, out)),
        Err(e) => {
            eprintln!("TERRANE_INPUT: {e}");
            std::process::exit(2);
        }
    }
}

/// `TERRANE_FIXED_CLOCK=1`: the app clock and the frame gap are exactly 1/60 s a frame, whatever the machine's pace, so a
/// capture shows the same particles, wind and glints on every run. Off by default (the clock is the wall clock).
pub(crate) fn fixed_clock() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_FIXED_CLOCK").is_ok_and(|v| v == "1"))
}

/// The app clock in seconds from the start `started` and the fixed clock `sim`: a function, not a method, so it can be read
/// while another field of the app is borrowed.
pub(crate) fn clock_at(started: Instant, sim: f32) -> f32 {
    if fixed_clock() {
        sim
    } else {
        started.elapsed().as_secs_f32()
    }
}

impl App {
    /// Script verb `quest track`: toggle a pin. `None` when the key is not a quest or errand.
    pub(crate) fn script_quest_track(&mut self, key: &str) -> Option<bool> {
        orvale_core::hub::quests::known_key(key)
            .then(|| orvale_core::hub::quests::toggle_track(&mut self.profile, key))
    }

    /// Script verb `quest open`: the book jumps to the quest's window. False when the key is unknown.
    pub(crate) fn script_quest_open(&mut self, key: &str) -> bool {
        match orvale_core::hub::quests::ALL.iter().find(|q| q.key == key) {
            Some(q) => {
                self.hud.book_jump = Some(q.key);
                true
            }
            None => false,
        }
    }
}

impl App {
    /// The app clock in seconds: the wall time since the start, or the fixed clock when `TERRANE_FIXED_CLOCK=1`.
    pub(crate) fn clock(&self) -> f32 {
        clock_at(self.started, self.sim_clock)
    }

    /// Leave the pause menu and take the mouse back, as a click does.
    /// Open the listed world `id`: save the one that is open, switch to this one's seed and folder, and hand over to the
    /// game's next screen. The switch is the synchronous one, so the old world is saved into its own folder before the
    /// new folder becomes the active one (two worlds can share a seed).
    fn open_world(&mut self, id: u64) {
        let root = seed::saves_dir();
        let Some(world) = orvale_core::save::worlds::load(root)
            .into_iter()
            .find(|w| w.id == id)
        else {
            return;
        };
        let _ = orvale_core::save::worlds::touch(root, id);
        self.switch_gate.cancel();
        self.drop_staged();
        crate::load_log::restart();
        let t_plan = Instant::now();
        let plan = crate::worker::plan_for(world.seed);
        crate::pool::log_mark(&format!(
            "open_world: plan wait {:.1} ms",
            t_plan.elapsed().as_secs_f32() * 1e3
        ));
        self.next_world = Some(world.clone());
        let t0 = Instant::now();
        // The title's backdrop has no edits to save (`resumed`); the old thread saves on its way out anyway. Past
        // that, the save stays synchronous so a failed save cancels the switch. TERRANE_OPEN_SAVE=sync keeps it.
        let sync = self.resumed || std::env::var("TERRANE_OPEN_SAVE").as_deref() == Ok("sync");
        self.finish_switch(world.seed, plan, sync, None);
        let switched = t0.elapsed().as_secs_f32() * 1e3;
        // A failed save leaves the old world open and the switch undone.
        if self.next_world.take().is_none() {
            let t1 = Instant::now();
            self.game.world_chosen(&id.to_string());
            // Laps for the hall's opening stall: the world switch (its own `switch:` marks split it) and the
            // character list that follows it.
            crate::pool::log_mark(&format!(
                "open_world: switch {switched:.1} ms, world_chosen {:.1} ms",
                t1.elapsed().as_secs_f32() * 1e3
            ));
        }
    }

    /// Adds the time played since the last flush to the listed world. Time with a menu open is not counted.
    fn flush_playtime(&mut self) {
        let (Some(id), Some(mark)) = (self.play_id, self.play_mark) else {
            return;
        };
        let secs = mark.elapsed().as_secs();
        if secs > 0 {
            let _ = orvale_core::save::worlds::add_playtime(seed::saves_dir(), id, secs);
            self.play_mark = Some(mark + std::time::Duration::from_secs(secs));
        }
    }

    /// Runs the play clock only while no menu is open: it starts on the first frame with the menus closed, and the
    /// time up to the moment a menu opens is added then, so a save made from the pause menu already has it.
    fn track_playtime(&mut self) {
        if self.play_id.is_none() {
            return;
        }
        if self.game.menu_open() {
            if self.play_mark.is_some() {
                self.flush_playtime();
                self.play_mark = None;
            }
        } else if self.play_mark.is_none() {
            self.play_mark = Some(Instant::now());
        }
    }

    fn resume(&mut self) {
        // The first Play (or resume) click: the start of the launch-to-playable timing in the frame log.
        crate::startup::mark("play");
        self.resumed = true;
        self.game.close();
        self.grab(true);
    }

    /// Stop the world thread, after the player and the world are saved. Returns false when the world did not save:
    /// the window then stays open with the changes still in memory, and quitting again retries the save.
    fn shutdown(&mut self) -> bool {
        self.bond_keeper.sync(&self.villagers);
        self.save_player();
        if let Err(e) = self.save_world_now() {
            if !self.quit_refused {
                // The first refusal. A second quit with the save still failing closes anyway, so a read-only or
                // full disk cannot trap the player in the game.
                self.quit_refused = true;
                self.world_not_saved(
                    &e,
                    "Orvale stays open with your changes in memory. Quit again to close without saving them.",
                );
                return false;
            }
            self.notify(
                Kind::Warning,
                "Closing without saving",
                Some(&format!(
                    "The world could not be saved ({e}), and you chose to quit again. Edits since the last good save \
                     are lost."
                )),
            );
        }
        let _ = self.to_world.send(Cmd::Quit);
        crate::watchdog::note(1);
        if let Some(t) = self.world_thread.take() {
            let _ = t.join();
        }
        for t in self.retired.drain(..) {
            let _ = t.join();
        }
        crate::watchdog::note(0);
        true
    }

    /// Write the world's changed chunks now and wait for the answer, for up to 10 seconds. Ok when there is no
    /// world to save. The world keeps running either way.
    fn save_world_now(&mut self) -> Result<(), String> {
        if self.world_thread.is_none() {
            return Ok(());
        }
        let (tx, rx) = mpsc::channel();
        if self.to_world.send(Cmd::Save(tx)).is_err() {
            return Err("the world thread has stopped".to_string());
        }
        crate::watchdog::note(2);
        let result = rx
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| Err("the save did not finish in 10 seconds".to_string()));
        crate::watchdog::note(0);
        if result.is_ok() {
            self.world_saved_again();
        }
        result
    }

    /// The world did not save. One notice says why and what happens next. `world_save_failing` keeps the
    /// 30-second retries from repeating it.
    pub(super) fn world_not_saved(&mut self, why: &str, next: &str) {
        self.world_save_failing = true;
        let detail = format!(
            "Saving this world failed ({why}). {next} Check that the saves folder is writable and has free space."
        );
        self.notify(Kind::Warning, "World not saved", Some(&detail));
    }

    /// The world saves again after a failure. Clears the flag and says so once.
    pub(super) fn world_saved_again(&mut self) {
        if std::mem::take(&mut self.world_save_failing) {
            self.notify(Kind::Saved, "World saved again", None);
        }
    }

    /// Let the current world's thread finish its save in the background, without waiting for it here.
    /// Waiting on the UI thread stalled every seed change by 20 to 40 ms or more.
    fn retire_world(&mut self) {
        let _ = self.to_world.send(Cmd::Quit);
        if let Some(t) = self.world_thread.take() {
            self.retired.push(t);
        }
    }

    /// Whether a seed switch builds its plan off the main thread and skips the blocking save (`TERRANE_SWITCH_FAST`,
    /// on unless set to 0). Captures and a switch to the same seed keep the synchronous path, so they stay in order.
    fn fast_switch(&self, seed: u64) -> bool {
        self.capture.is_none()
            && seed != self.seed
            && std::env::var("TERRANE_SWITCH_FAST").map_or(true, |v| v != "0")
    }

    /// Builds the plan for `seed` on a thread; `poll_switch` takes the result.
    fn start_plan_build(&mut self, seed: u64) {
        let (tx, rx) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("switch-plan".into())
            .spawn(move || {
                let plan = crate::worker::plan_for(seed);
                let _ = tx.send((seed, plan));
            });
        self.pending_switch = Some(rx);
    }

    /// Start a new world for `seed` at the plaza. The fast path builds the new plan on a thread and swaps when it is
    /// ready, so no frame waits on it; the old world keeps drawing meanwhile. Spammed requests (F6 held down) keep
    /// one build running and swap to the newest seed (`SwitchGate`).
    fn set_seed(&mut self, seed: u64) {
        self.switch_asked = Some(Instant::now());
        // Asking for the world that is open while a switch away from it is still in flight: stay, and drop the
        // switch. (Under spam this took the synchronous path: a plan build and a save on the main thread, 80-150 ms.)
        if seed == self.seed && (self.pending_switch.is_some() || self.staged.is_some()) {
            self.switch_gate.cancel();
            self.drop_staged();
            return;
        }
        if self.fast_switch(seed) {
            if self.switch_gate.request(seed) {
                self.start_plan_build(seed);
            }
            return;
        }
        // A synchronous switch (capture, same seed, fast path off) wins over anything still being built.
        self.switch_gate.cancel();
        let plan = crate::worker::plan_for(seed);
        self.drop_staged();
        self.finish_switch(seed, plan, true, None);
    }

    /// True when no seed switch is building, waiting or staged.
    pub(super) fn switch_idle(&self) -> bool {
        self.pending_switch.is_none() && self.staged.is_none()
    }

    /// Whether switches start the new world early (`TERRANE_SWITCH_PREFETCH`, on unless set to 0).
    fn prefetch_on() -> bool {
        std::env::var("TERRANE_SWITCH_PREFETCH").map_or(true, |v| v != "0")
    }

    /// Throws a staged world away: it is asked to quit, and joined at exit like any retired one.
    fn drop_staged(&mut self) {
        if let Some(st) = self.staged.take() {
            let _ = st.to_world.send(Cmd::Quit);
            self.retired.push(st.thread);
        }
    }

    /// Takes a finished plan (starting that world early), and swaps to a staged world once enough of it has loaded.
    /// Called once per frame.
    pub(super) fn poll_switch(&mut self) {
        if let Some(rx) = self.pending_switch.as_ref() {
            if let Ok((seed, plan)) = rx.try_recv() {
                self.pending_switch = None;
                match self.switch_gate.done(seed) {
                    switch_gate::Done::Swap(s) if s != self.seed => {
                        if Self::prefetch_on() {
                            self.stage_world(s, plan);
                        } else {
                            self.finish_switch(s, plan, false, None);
                        }
                    }
                    switch_gate::Done::Swap(_) | switch_gate::Done::Drop => {}
                    switch_gate::Done::Rebuild(q) => self.start_plan_build(q),
                }
            }
        }
        // The plaza counts as filled once 8 full-detail chunks are in the pool near the player.
        if let (Some(swapped), Some(gpu)) = (self.switch_swapped, self.gpu.as_ref()) {
            let near = self.loaded_near(gpu);
            if near >= PLAZA_FILLED_CHUNKS {
                let asked = self
                    .switch_asked
                    .map_or(0.0, |a| a.elapsed().as_secs_f32() * 1e3);
                crate::pool::log_mark(&format!(
                    "switch: plaza filled {:.0} ms after the swap, {asked:.0} ms after the request ({near} chunks)",
                    swapped.elapsed().as_secs_f32() * 1e3
                ));
                self.switch_swapped = None;
            } else if swapped.elapsed().as_secs_f32() > 5.0 {
                let total = gpu.pool.chunks.len();
                let finest = gpu.pool.chunks.keys().filter(|p| p.lod == 0).count();
                crate::pool::log_mark(&format!(
                    "switch: plaza NOT filled after 5 s: {near} finest chunks within 48 blocks, {finest} finest and {total} in all, eye {:.0} {:.0} {:.0}",
                    self.player.pos.x, self.player.pos.y, self.player.pos.z
                ));
                self.switch_swapped = None;
            }
        }
        let ready = self.staged.as_ref().is_some_and(|st| {
            st.backlog.load(std::sync::atomic::Ordering::Relaxed) >= PREFETCH_READY_MSGS
                || st.since.elapsed() >= PREFETCH_MAX_WAIT
        });
        if ready {
            if let Some(st) = self.staged.take() {
                let (seed, plan) = (st.seed, st.plan.clone());
                self.finish_switch(seed, plan, false, Some(st));
            }
        }
    }

    /// Starts the world for `seed` generating around its spawn, while the old world keeps running.
    fn stage_world(&mut self, seed: u64, plan: Arc<WorldPlan>) {
        self.drop_staged();
        let view = (self.settings.view_distance, self.settings.detail_levels);
        let (to_world, from_world, thread, link, backlog) = worker::start_world(
            seed,
            view,
            self.settings.effective_leaf_quality(self.saver()),
            Some(plan.clone()),
        );
        let (eye, _, _) = orvale_core::village::spawn_view(
            orvale_core::village::plaza_centre(&plan),
            plan.landmarks[0].ground,
        );
        let _ = to_world.send(Cmd::Camera([eye[0] as i32, eye[1] as i32, eye[2] as i32]));
        self.staged = Some(Staged {
            seed,
            plan,
            to_world,
            from_world,
            thread,
            link,
            backlog,
            since: Instant::now(),
        });
    }

    /// The switch itself. With `sync_save` the old world is saved first and a failed save cancels the switch so no
    /// edit is dropped. Without it the old thread saves on its way out (`Cmd::Quit` saves), off the main thread.
    fn finish_switch(
        &mut self,
        seed: u64,
        plan: Arc<WorldPlan>,
        sync_save: bool,
        staged: Option<Staged>,
    ) {
        let t0 = Instant::now();
        // The old world's player is saved before the seed changes.
        self.save_player();
        if sync_save {
            if let Err(e) = self.save_world_now() {
                self.world_not_saved(
                    &e,
                    "The seed did not change, and your changes stay in memory.",
                );
                return;
            }
        }
        crate::pool::log_mark(&format!(
            "switch: save {:.1} ms",
            t0.elapsed().as_secs_f32() * 1e3
        ));
        self.retire_world();
        // The old world is saved; from here its files are the new world's folder.
        self.play_mark = None;
        if let Some(w) = self.next_world.take() {
            self.play_id = Some(w.id);
            orvale_core::save::worlds::set_active(Some(&w));
        } else {
            self.play_id = None;
            orvale_core::save::worlds::set_active(None);
        }
        // The next launch opens this world. Capture mode changes seeds for its presets and keeps the saved one.
        if self.capture.is_none() {
            crate::seed::remember(seed);
        }
        self.seed = seed;
        // One plan serves both the terrain and the spawn's ground height. Building it twice cost a second full pass.
        let ground = plan.landmarks[0].ground;
        self.terrain = terrane_core::terrain::Terrain::new(plan.clone());
        crate::pool::log_mark(&format!(
            "switch: plan {:.1} ms",
            t0.elapsed().as_secs_f32() * 1e3
        ));
        let (eye, yaw, pitch) =
            orvale_core::village::spawn_view(orvale_core::village::plaza_centre(&plan), ground);
        self.player.set_eye(Vec3::new(eye[0], eye[1], eye[2]));
        self.player.yaw = yaw;
        self.player.pitch = pitch;
        // The new world's chunks are not here yet; the body waits for the chunk under its feet.
        // The old collision table holds tens of thousands of chunks after a long flight: freeing it here cost the main
        // thread about 60 to 280 ms in the long-play audit (12 Dec), so another thread drops it.
        let old = std::mem::take(&mut self.collision);
        if old.chunk_count() > 256 {
            let _ = std::thread::Builder::new()
                .name("collision-free".into())
                .spawn(move || drop(old));
        }
        crate::pool::log_mark(&format!(
            "switch: collision swapped {:.1} ms",
            t0.elapsed().as_secs_f32() * 1e3
        ));
        self.light.mark_dirty();
        self.rain.mark_dirty();
        self.spawn_settle = true;
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.ring.start();
        }
        crate::pool::log_mark(&format!(
            "switch: ring started {:.1} ms",
            t0.elapsed().as_secs_f32() * 1e3
        ));
        // The new world's own player (a new world starts a new player at its spawn).
        self.load_player(seed);
        crate::pool::log_mark(&format!(
            "switch: load_player {:.1} ms",
            t0.elapsed().as_secs_f32() * 1e3
        ));
        let (to_world, from_world, thread, map_link, backlog) = match staged {
            Some(st) => (st.to_world, st.from_world, st.thread, st.link, st.backlog),
            None => {
                let view = (self.settings.view_distance, self.settings.detail_levels);
                worker::start_world(
                    seed,
                    view,
                    self.settings.effective_leaf_quality(self.saver()),
                    Some(plan),
                )
            }
        };
        self.map.reset(map_link);
        crate::pool::log_mark(&format!(
            "switch: map reset {:.1} ms",
            t0.elapsed().as_secs_f32() * 1e3
        ));
        let _ = to_world.send(Cmd::Camera([
            self.player.pos.x as i32,
            self.player.pos.y as i32,
            self.player.pos.z as i32,
        ]));
        self.to_world = to_world;
        self.from_world = from_world;
        self.backlog = backlog;
        self.world_thread = Some(thread);
        self.sent_centre = [i32::MAX; 3];
        self.sent_preload = None;
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.reset_world();
            // The new chunks reveal from the spawn outwards in the switch's mode (see `render::SwitchMode`).
            let origin = [eye[0], eye[1], eye[2]];
            match crate::render::switch_mode() {
                crate::render::SwitchMode::Front => gpu.pool.begin_front(origin),
                crate::render::SwitchMode::Assemble => gpu.pool.begin_assembly(origin),
                crate::render::SwitchMode::Screen => gpu.pool.begin_plain(origin),
            }
        }
        crate::pool::log_mark(&format!(
            "switch: gpu reset {:.1} ms",
            t0.elapsed().as_secs_f32() * 1e3
        ));
        self.switch_swapped = Some(Instant::now());
    }

    /// Save the settings file and apply the changes the menu made.
    fn apply_settings(&mut self, before: &Settings) {
        let now = self.settings.clone();
        self.input.map = crate::keys::Map::from_settings(&now);
        self.input.map.publish();
        crate::render::set_assemble(now.seed_switch == 1);
        let on_battery = self.on_battery;
        if now.effective_leaf_quality(now.saver_on(on_battery))
            != before.effective_leaf_quality(before.saver_on(on_battery))
        {
            let _ = self.to_world.send(Cmd::Leaf(
                now.effective_leaf_quality(now.saver_on(on_battery)),
            ));
        }
        if now.vsync != before.vsync {
            self.vsync = now.vsync;
            if let Some(gpu) = self.gpu.as_mut() {
                gpu.set_vsync(now.vsync);
            }
        }
        // Capture never goes fullscreen: a capture window must not take the screen or focus from the desktop.
        if now.fullscreen != before.fullscreen && self.capture.is_none() {
            if let Some(gpu) = self.gpu.as_ref() {
                let mode = now
                    .fullscreen
                    .then(|| winit::window::Fullscreen::Borderless(None));
                gpu.window.set_fullscreen(mode);
            }
        }
        // A scripted or capture run changes binds to test them. It must not write them to the player's own settings
        // file, or a test left a bind changed (Walk forward unbound, for one) in the game the player starts next.
        if self.capture.is_some() || self.scripted {
            return;
        }
        if let Err(e) = now.save() {
            eprintln!("settings not saved: {e}");
        }
    }

    /// Run the menus for this frame and act on what the player chose.
    fn menu_frame(&mut self) {
        // The launch splash covers the window while the spawn loads; captures and scripted runs never show it.
        let splash = if self.headless() {
            None
        } else {
            let now = std::time::Instant::now();
            let near = self.gpu.as_ref().map_or(0, |g| self.loaded_near(g));
            self.splash.look(now, self.started, self.first_drawn, near)
        };
        let open = self.game.menu_open();
        // A menu is up: build the plans of the most recent worlds in the background, so Play on one does not build it
        // on the frame that opens it.
        if !open {
            self.plans_prefetched = false;
        } else if !self.plans_prefetched && !self.headless() {
            self.plans_prefetched = true;
            let mut worlds = orvale_core::save::worlds::load(seed::saves_dir());
            worlds.sort_by_key(|w| std::cmp::Reverse(w.played));
            worlds.truncate(3);
            crate::worker::prefetch_plans(worlds.iter().map(|w| w.seed).collect());
        }
        if !open && splash.is_none() {
            return;
        }
        if open {
            // The title's intro runs on real time in the game. A capture uses a fixed time: TERRANE_INTRO_AT (seconds)
            // picks a point in the intro, and the default is the finished intro.
            let intro = self.capture.is_some().then(|| {
                std::env::var("TERRANE_INTRO_AT")
                    .ok()
                    .and_then(|v| v.trim().parse::<f32>().ok())
                    .unwrap_or(CAPTURE_INTRO_TIME)
            });
            // The pause menu's sky picker lights the live choices.
            let sky = crate::game::SkyNow {
                time: self.sky.time_word(),
                season: orvale_core::seasons::season_name(&self.sky.time),
                held: self.weather.held_word(),
                weather: self.weather.word(),
            };
            self.game.tick(std::time::Instant::now(), intro, sky);
        }
        let before = self.settings.clone();
        let seed = self.seed;
        let scale = self.settings.gui_scale;
        let Some(gpu) = self.gpu.as_mut() else { return };
        let glass_ok = gpu.glass_ok;
        // The Hearthbook's profile and bag are lent to the game, except in captures, which keep their sample profile.
        let lend = self.capture.is_none();
        let ui_t = std::time::Instant::now();
        let acts = gpu.ui.run(&gpu.window, |ctx| {
            ctx.set_zoom_factor(scale);
            if let Some(look) = splash {
                self.game.splash(ctx, look);
            }
            // The title waits behind the splash: it is drawn once the splash has faded out, so the two never overlap.
            if !open || splash.is_some() {
                return Vec::new();
            }
            let io = MenuIo {
                seed,
                settings: &mut self.settings,
                glass_ok,
                lend,
                profile: &mut self.profile,
                hud: &mut self.hud,
            };
            self.game.frame(ctx, io)
        });
        let egui_ms = ui_t.elapsed().as_secs_f32() * 1e3;
        crate::gpu_ab::record_ui("egui run", egui_ms);
        // A menu frame that takes long names its parts in the chunk log: the egui run, then each act below.
        if egui_ms > 20.0 {
            crate::pool::log_mark(&format!("slow menu egui run: {egui_ms:.1} ms"));
        }
        for act in acts {
            let t_act = Instant::now();
            let named = format!("{act:?}");
            match act {
                Act::Resume => self.resume(),
                Act::OpenBook => {
                    self.resume();
                    if self.mode.mode().can_interact() && !self.hud.book_open {
                        self.toggle_book();
                    }
                }
                Act::OpenWorld(id) => self.open_world(id),
                Act::UseSeed(text) => {
                    self.set_seed(seed::from_text(&text));
                    self.resume();
                }
                Act::RandomSeed => {
                    self.set_seed(seed::random());
                    self.resume();
                }
                Act::Save => {
                    self.save_player();
                    if let Err(e) = self.save_world_now() {
                        self.world_not_saved(
                            &e,
                            "Orvale keeps the changes in memory and tries again every 30 seconds.",
                        );
                    }
                }
                Act::SetTime(hour) => self.sky.glide_to_hour(hour),
                Act::SetWeather(word) => self.weather.pick(word),
                Act::SetSeason(season) => {
                    self.sky.land();
                    let day = self.sky.time.day_of_season(&self.sky.cal);
                    self.sky.time.set_season_day(&self.sky.cal, season, day);
                }
                Act::Quit => self.want_quit = true,
            }
            let act_ms = t_act.elapsed().as_secs_f32() * 1e3;
            if act_ms > 20.0 {
                let name = named.split(['(', ' ']).next().unwrap_or("act");
                crate::pool::log_mark(&format!("slow menu act {name}: {act_ms:.1} ms"));
            }
        }
        if self.settings != before {
            self.apply_settings(&before);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        // Capture mode ignores the saved fullscreen setting: it never goes fullscreen, so it cannot take the screen.
        let capturing = self.headless();
        let fullscreen = (self.settings.fullscreen && !capturing)
            .then(|| winit::window::Fullscreen::Borderless(None));
        // Capture mode never shows the window: it draws offscreen-style and exits.
        // A capture draws at TERRANE_CAPTURE_SIZE when set (exact pixels), else at the usual 1280x720 window.
        let size: winit::dpi::Size = match self
            .headless()
            .then(crate::capture::size_from_env)
            .flatten()
        {
            Some((w, h)) => winit::dpi::PhysicalSize::new(w, h).into(),
            None => winit::dpi::LogicalSize::new(1280.0, 720.0).into(),
        };
        #[cfg(target_os = "windows")]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            Window::default_attributes().with_skip_taskbar(capturing)
        };
        #[cfg(not(target_os = "windows"))]
        let attrs = Window::default_attributes();
        let attrs = attrs
            .with_title(format!("Orvale {}", orvale_core::version::label()))
            .with_window_icon(
                winit::window::Icon::from_rgba(
                    orvale_core::icon::RGBA.to_vec(),
                    orvale_core::icon::SIZE,
                    orvale_core::icon::SIZE,
                )
                .ok(),
            )
            .with_inner_size(size)
            .with_fullscreen(fullscreen)
            // Hidden until the first frame is drawn (see `show_window`). A window shown before its first paint
            // is blank on Windows, which is the white-and-black start the player saw.
            .with_visible(false)
            // A capture window is created inactive, so it never takes keyboard focus from the desktop.
            .with_active(!capturing);
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
        crate::startup::mark("window");
        self.hz = pacing::monitor_hz(&window);
        self.pacer.set_hz(self.hz);
        self.gpu = Some(pollster::block_on(Gpu::new(window, self.headless())));
        crate::startup::mark("gpu");
        if capturing {
            if let Some(gpu) = self.gpu.as_ref() {
                let window = gpu.window.inner_size();
                eprintln!(
                    "capture: requested {:?}, window {}x{}, surface {}x{}",
                    size, window.width, window.height, gpu.config.width, gpu.config.height
                );
            }
        }
        if let Some(gpu) = self.gpu.as_ref() {
            self.game.apply_look(gpu.ui.ctx());
            self.game.apply_look(gpu.under.ctx());
        }
        crate::startup::mark("look");
        // The saved V-sync setting replaces the default of on. Capture runs turn it off, so their frame
        // times show the work done, not the monitor's refresh. TERRANE_CAPTURE_VSYNC=1 keeps it on.
        let capture_vsync_off =
            self.headless() && std::env::var_os("TERRANE_CAPTURE_VSYNC").is_none();
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.set_vsync(self.vsync && !capture_vsync_off);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let _watch = crate::watchdog::event();
        // egui sees every event first. While the pause menu is open it takes the pointer and keys. The press that
        // opens the Pack by its key is kept from egui, so its letter is not typed into the creative search (10 Dec).
        let hide_from_egui = match &event {
            WindowEvent::KeyboardInput { event: key, .. } => self.hide_key_from_egui(key),
            WindowEvent::Ime(winit::event::Ime::Commit(_)) => self.hide_ime_from_egui(),
            _ => false,
        };
        if let Some(gpu) = self.gpu.as_mut().filter(|_| !hide_from_egui) {
            gpu.ui.on_event(&gpu.window, &event);
        }
        if matches!(
            event,
            WindowEvent::KeyboardInput { .. }
                | WindowEvent::MouseInput { .. }
                | WindowEvent::MouseWheel { .. }
                | WindowEvent::CursorMoved { .. }
        ) {
            self.last_input = Instant::now();
        }
        match event {
            WindowEvent::CloseRequested => {
                // Waits for the edits to save. If they cannot, the window stays open.
                if self.shutdown() {
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.resize(size.width, size.height);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // The chat takes the presses it needs (T, /, and the keys in the box). The rest go to the game.
                if event.state == ElementState::Pressed && self.sign_key(&event) {
                    return;
                }
                if event.state == ElementState::Pressed
                    && !self.map.full.open
                    && self.chat_key(&event)
                {
                    return;
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    self.on_key(code, event.state == ElementState::Pressed, event.repeat);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if let Some(key) = crate::keys::mouse_key(button) {
                    match state {
                        ElementState::Pressed => self.on_mouse(key),
                        ElementState::Released => self.on_mouse_release(key),
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => self.on_scroll(delta),
            WindowEvent::Focused(f) if f => self.focused = true,
            WindowEvent::Focused(false) => {
                self.focused = false;
                // A release outside the window never arrives, so the held button is let go here.
                self.input.mouse_left = false;
                self.input.mouse_break = None;
                self.buttons.right_held = false;
                self.grab(false);
            }
            WindowEvent::Moved(_) => {
                // Another monitor may have another refresh rate.
                if let Some(gpu) = self.gpu.as_ref() {
                    let hz = pacing::monitor_hz(&gpu.window);
                    if hz != self.hz {
                        self.hz = hz;
                        self.pacer.set_hz(hz);
                    }
                }
            }
            WindowEvent::RedrawRequested => self.frame(),
            _ => {}
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event {
            self.on_look(delta.0, delta.1);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.capture.as_ref().is_some_and(|c| c.done) {
            event_loop.exit();
            return;
        }
        if self.script.as_ref().is_some_and(|s| s.done()) {
            self.finish_script();
            // Ends as closing the window does, so a relaunch finds what the run did (TERRANE_SAVES_DIR).
            self.shutdown();
            event_loop.exit();
            return;
        }
        if self.want_quit {
            self.want_quit = false;
            if self.shutdown() {
                event_loop.exit();
            }
            return;
        }
        self.track_playtime();
        self.autosave();
        // The window is created hidden (see `resumed`). A hidden window gets no paint events, so until its first frame
        // is drawn, this loop draws from here. If nothing has drawn after 3 seconds, show the window anyway, so a
        // stalled start never leaves an invisible window. Captures never show their window.
        if self.started.elapsed() > std::time::Duration::from_secs(3) {
            self.show_window();
        }
        let pumping = self.headless() || !self.window_shown;
        event_loop.set_control_flow(if pumping {
            winit::event_loop::ControlFlow::Poll
        } else {
            winit::event_loop::ControlFlow::Wait
        });
        if pumping {
            self.frame();
        }
        self.recheck_power();
        if !self.headless() {
            // The frame cap: wait for the next slot instead of asking for a frame now.
            // A menu with no cap set still repaints uncapped and spends about 4.4 ms a frame doing nothing new
            // (PC baseline, 3dc96a08). Menus get 60 a second; the player's own cap wins when it is set.
            let minimized = self
                .gpu
                .as_ref()
                .and_then(|g| g.window.is_minimized())
                .unwrap_or(false);
            // Minimized with a background cap set: draw nothing at all. The window events wake the loop on return,
            // and the next frame catches the world up (`App::catch_up`).
            if minimized && self.settings.bg_frame_cap != 0 {
                self.focused = false;
                event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
                return;
            }
            let cap = self
                .settings
                .effective_frame_cap(self.saver(), self.hz, !self.focused || minimized)
                .or_else(|| {
                    self.game.menu_open().then(|| {
                        if self.last_input.elapsed() < MENU_AWAKE {
                            MENU_FRAME_CAP.max(self.hz.round() as u32)
                        } else {
                            MENU_FRAME_CAP
                        }
                    })
                });
            if let Some(fps) = cap {
                // Precise limiter: slots advance by whole intervals (no drift from late wake-ups). The OS timer
                // wakes late by up to a few ms, so sleep to just before the slot and spin the rest.
                const SPIN: std::time::Duration = std::time::Duration::from_micros(1500);
                let now = std::time::Instant::now();
                let interval = std::time::Duration::from_secs_f64(1.0 / f64::from(fps));
                let due = self.last_draw.map_or(now, |d| d + interval);
                if due > now + SPIN {
                    event_loop
                        .set_control_flow(winit::event_loop::ControlFlow::WaitUntil(due - SPIN));
                    return;
                }
                while std::time::Instant::now() < due {
                    std::hint::spin_loop();
                }
                // After a stall, restart the grid instead of drawing a burst to catch up.
                self.last_draw = Some(if now > due + interval { now } else { due });
            }
        }
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}

impl App {
    /// Whether the battery saver is active now: turned on in Options, or on by itself on battery.
    fn saver(&self) -> bool {
        self.settings.saver_on(self.on_battery)
    }

    /// Re-read the power source every `power::RECHECK_EVERY`. When the saver's leaf setting changes with it,
    /// the world is told to remesh the leaves.
    fn recheck_power(&mut self) {
        let due = self
            .power_check
            .is_none_or(|t| t.elapsed() >= crate::power::RECHECK_EVERY);
        if !due {
            return;
        }
        self.power_check = Some(std::time::Instant::now());
        let on_battery = crate::power::on_battery();
        if on_battery == self.on_battery {
            return;
        }
        let before = self.settings.effective_leaf_quality(self.saver());
        self.on_battery = on_battery;
        let after = self.settings.effective_leaf_quality(self.saver());
        if before != after {
            let _ = self.to_world.send(Cmd::Leaf(after));
        }
    }
}

/// The player's save, as the window holds it: loaded per world and written when the player leaves a world or
/// every `AUTOSAVE_EVERY`. A capture run never reads or writes a save, so its presets stay the same whatever the
/// player has saved. (Kept in this file, a known break of the engine rule: see `KNOWN_BREAKS` in the boundaries test.)
impl App {
    /// Adds the spawn village's painted banners (a world's own saved designs win). The plaza's centre and ground come
    /// from the seed's plan, the same one the world thread builds.
    fn add_village_banners(&mut self, seed: u64) {
        // The window already holds this seed's plan (`self.terrain`). Building it again cost about 250 ms on the menu
        // frame that opens a world (PC, 16 Dec), and `load_player` calls this twice.
        let plan = if self.seed == seed {
            self.terrain.plan.clone()
        } else {
            crate::worker::plan_for(seed)
        };
        let at = orvale_core::village::plaza_centre(&plan);
        let ground = plan.landmarks[0].ground as i32;
        for (cell, design) in
            orvale_core::village::banner_designs(seed, [at[0] as i32, at[1] as i32], ground)
        {
            self.hud.banner_designs.entry(cell).or_insert(design);
        }
    }

    /// Puts the saved sign text, banner paintings and chest contents of the character hall over the world's own, so
    /// the hall is the same in every world (`orvale_core::structure`).
    fn merge_structures(&mut self) {
        orvale_core::structure::merge_extras(
            seed::saves_dir(),
            orvale_core::character_hall::NAME,
            orvale_core::character_hall::bounds(),
            orvale_core::character_hall::ORIGIN,
            &mut self.sign_texts,
            &mut self.hud.banner_designs,
            &mut self.hud.containers,
        );
    }

    /// Reads the player for `seed` into the window and says what was recovered in the chat. A world with no save
    /// starts a new player where the caller put the camera. Each world has its own bag and progress.
    pub(super) fn load_player(&mut self, seed: u64) {
        self.hud.drops.clear();
        // A new world has no way back and no home until its own are read.
        self.back = None;
        self.home = None;
        self.bed_spawn = None;
        self.sleep = None;
        self.rest_cam = None;
        self.rest_view = None;
        // Waypoints are read even in a scripted run or a capture (read only), so their pictures show the player's list.
        // Chests and furnaces belong to the world: none carry over a seed switch.
        self.hud.containers.clear();
        self.hud.container_at = None;
        self.hud.banner_designs.clear();
        self.hud.banner_at = None;
        self.furnace_carry = 0.0;
        self.container_saver.open(false);
        self.sign_texts.clear();
        self.sign_edit = None;
        self.sign_saver.open(false);
        self.banner_saver.open(false);
        self.placed = Default::default();
        self.waypoints = orvale_core::save::waypoints::read(crate::seed::saves_dir(), seed);
        self.refresh_builtin_waypoints();
        // The door lab's banners come painted, so a capture shows the glyphs.
        if std::env::var_os("TERRANE_DOOR_LAB").is_some() {
            self.hud
                .banner_designs
                .extend(orvale_core::doors::lab_banner_designs());
        }
        // The village's banners hang painted: its designs are added where the world has none of its own.
        self.add_village_banners(seed);
        // A scripted run saves too when it names its own saves folder (`TERRANE_SAVES_DIR`), to test relaunching.
        if self.headless() && std::env::var_os("TERRANE_SAVES_DIR").is_none() {
            self.save.open(false);
            self.merge_structures();
            return;
        }
        self.home = orvale_core::save::home::read(crate::seed::saves_dir(), seed);
        self.bed_spawn = orvale_core::save::bed_spawn::read(crate::seed::saves_dir(), seed);
        self.refresh_builtin_waypoints();
        let start = orvale_core::save::start(crate::seed::saves_dir(), seed);
        self.save
            .open(!matches!(start, Start::Newer { .. } | Start::Locked { .. }));
        let folder = orvale_core::save::store::world_dir(crate::seed::saves_dir(), seed);
        self.load_block_files(&folder);
        self.add_village_banners(seed);
        self.placed = orvale_core::placed::Placed::load(&folder, self.save.writable());
        self.merge_structures();
        // A world with no player save yet may still have an old buttons file (from before player saves).
        let note = orvale_core::save::store::note;
        let legacy_new = if matches!(start, Start::New) {
            orvale_core::buttons::save::load_legacy(seed)
        } else {
            None
        };
        let mut imported = false;
        let (restored, notes) = match start {
            Start::New => (None, Vec::new()),
            Start::Restored {
                snapshot,
                notes,
                imported: from_file,
            } => {
                imported = from_file;
                (Some(snapshot), notes)
            }
            Start::Newer { version } => {
                note(format!(
                    "This world's player save is format {version}, from a newer Orvale. Your bag, chests and \
                     progress are not saved until you update; blocks you change are."
                ));
                (None, Vec::new())
            }
            Start::Locked { why } => {
                note(format!(
                    "Your player save could not be opened ({why}). Nothing was changed, and progress made now is \
                     not saved. Close other programs using the saves folder, then open the world again."
                ));
                (None, Vec::new())
            }
            Start::Damaged { kept, notes } => {
                let mut detail = notes.join(" ");
                match kept {
                    Some(path) => detail.push_str(&format!(
                        " The damaged file was kept at {}. A new player was started.",
                        path.display()
                    )),
                    None => detail.push_str(" A new player was started."),
                }
                note(detail);
                (None, Vec::new())
            }
        };
        match restored {
            Some(snapshot) => self.apply_snapshot(*snapshot),
            None => {
                self.profile = crate::hud::fresh_profile();
                self.mode.reset(GameMode::default());
                self.hud.grid = [None; orvale_core::gameplay::slots::CELLS];
            }
        }
        // Button stats from before they moved into the player save (#285) come across once: the save retires the
        // old file after its first write (`Saver::retire_legacy_on_write`).
        if let Some(ledger) = legacy_new {
            self.profile.buttons = ledger;
            imported = true;
        }
        if imported {
            self.save.retire_legacy_on_write(seed);
        }
        for line in notes {
            note(line);
        }
    }

    /// Puts a saved player into the window: bag, hotbar, equipment, progress, mode, crafting grid and, when the
    /// save names one, the pose.
    fn apply_snapshot(&mut self, s: Snapshot) {
        self.profile = s.profile;
        self.mode.reset(s.mode);
        self.hud.grid = [None; orvale_core::gameplay::slots::CELLS];
        *orvale_core::gameplay::slots::pack_cells_mut(&mut self.hud.grid) = s.grid;
        let now = self.wave_clock();
        for drop in s.drops {
            self.hud.spawn(drop.stack, Vec3::from(drop.at), now);
        }
        // A pose inside the character hall (an admin visit left it) is never restored: the player spawns on the
        // surface as a new one does.
        let pose = s.pose.filter(|p| !in_hall(p.eye));
        if let Some(pose) = pose {
            self.player.set_eye(Vec3::from(pose.eye));
            self.player.yaw = pose.yaw;
            self.player.pitch = pose.pitch;
            if pose.flying && self.mode.mode().can_fly() && !self.player.flying() {
                self.player.toggle_fly();
            }
            // A walking player is set down on the ground under them once the chunk arrives, as at spawn.
            self.spawn_settle = !self.player.flying();
        }
    }

    /// The profile as a save keeps it: what sits in the Workbench's cells goes back into the saved bag, since a save
    /// keeps only the Pack's four cells.
    fn saved_profile(&self) -> orvale_core::gameplay::profile::Profile {
        let mut profile = self.profile.clone();
        let bench = &self.hud.grid[orvale_core::gameplay::slots::BENCH..];
        for &(key, count) in bench.iter().flatten() {
            let _ = profile.inventory.add_material(key, count);
        }
        profile
    }

    /// The player as the window holds it now.
    fn player_snapshot(&self) -> Snapshot {
        let p = &self.player;
        Snapshot {
            seed: self.seed,
            mode: self.mode.mode(),
            // The hall is never a place to wake up in, so a save made there keeps no pose.
            // Inside a dimension the save keeps the main-world spot the player left from: a relaunch wakes there.
            // Inside a dimension the save keeps no pose: a relaunch wakes at the world spawn, where its way home leads.
            pose: match self.travel_dimension() {
                Some(_) => None,
                None => (!in_hall(p.pos.to_array())).then(|| Pose {
                    eye: p.pos.to_array(),
                    yaw: p.yaw,
                    pitch: p.pitch,
                    flying: p.flying(),
                }),
            },
            profile: self.saved_profile(),
            grid: *orvale_core::gameplay::slots::pack_cells(&self.hud.grid),
            drops: self
                .hud
                .saved_drops()
                .into_iter()
                .map(|(stack, at)| GroundDrop {
                    stack,
                    at: at.to_array(),
                })
                .collect(),
        }
    }

    /// Writes the player for the open world if anything changed. A failed write is shown once, and the next
    /// autosave tries again.
    pub(super) fn save_player(&mut self) {
        self.flush_playtime();
        if !self.save.writable() {
            return;
        }
        self.save_containers();
        self.save_signs();
        self.save_banners();
        let snapshot = self.player_snapshot();
        self.game.profile_saved(&snapshot.profile);
        let was_failing = self.save.failing();
        if let Err(e) = self.save.save(&snapshot) {
            eprintln!("player not saved: {e}");
            if !was_failing {
                let detail = format!(
                    "Saving this world failed ({e}). Orvale will keep trying every 30 seconds. Check that the \
                     saves folder is writable and has free space."
                );
                self.notify(
                    Kind::Warning,
                    "Your progress could not be saved",
                    Some(&detail),
                );
            }
        }
    }

    /// Writes the chests and furnaces when their contents changed since the last write.
    fn save_banners(&mut self) {
        let folder = self.world_folder();
        if let Err(e) = self.banner_saver.save(&folder, &self.hud.banner_designs) {
            orvale_core::save::store::note(format!(
                "Some of your world (banners) could not be saved: {e}."
            ));
        }
        if let Err(e) = self.placed.save(&folder) {
            orvale_core::save::store::note(format!(
                "Some of your world (placed blocks) could not be saved: {e}."
            ));
        }
    }

    fn save_containers(&mut self) {
        let folder = self.world_folder();
        if let Err(e) = self.container_saver.save(&folder, &self.hud.containers) {
            orvale_core::save::store::note(format!(
                "Some of your world (containers) could not be saved: {e}."
            ));
        }
    }

    /// Capture or scripted input: the window is hidden and never grabs the pointer, and no save is read or written.
    pub(super) fn headless(&self) -> bool {
        self.capture.is_some() || self.script.is_some()
    }

    /// Scripted `give`: puts `n` of a material in the bag, as a pickup would. `name` is a key from the material table.
    /// The text is a bare name (`oak_log`) or a canonical key. Materials, blocks and gear all come from the item
    /// registry (`inventory::giveable`). Returns the item's name for the chat.
    /// Gives `n` pieces of gear that already carry a reforge prefix (named by its bare key, e.g. `swift`).
    pub(super) fn give_prefixed(
        &mut self,
        text: &str,
        n: u32,
        prefix: &str,
    ) -> Result<&'static str, String> {
        use orvale_core::gameplay::data;
        use orvale_core::gameplay::inventory::find_giveable;
        use orvale_core::gameplay::item::Gear;
        let item = find_giveable(text).ok_or_else(|| format!("No item called {text}."))?;
        let def = data::item(item.key)
            .ok_or_else(|| format!("{} is not gear, so it has no prefix.", item.name))?;
        let prefix = data::PREFIXES
            .iter()
            .find(|p| orvale_core::ids::bare(p.key).eq_ignore_ascii_case(prefix))
            .ok_or_else(|| format!("No prefix called {prefix}."))?;
        let mut gear = Gear::new(def.key);
        gear.prefix = Some(prefix.key);
        for _ in 0..n {
            self.profile
                .inventory
                .add_gear(gear.clone())
                .map_err(|e| format!("Could not give {}: {e:?}.", item.name))?;
        }
        Ok(item.name)
    }

    /// `/enchant`: puts an enchant at any level on the item in the selected hotbar slot (`enchant::force`). An empty
    /// `key` with level 0 is `/enchant clear`. `level` None is the enchant's in-game max.
    pub(super) fn enchant_held(&mut self, key: &str, level: Option<u8>) -> Result<String, String> {
        use orvale_core::gameplay::enchant;
        use orvale_core::gameplay::inventory::Stack;
        let slot = self
            .profile
            .hotbar
            .binding(self.profile.hotbar.selected())
            .ok_or_else(|| "The selected hotbar key has no slot.".to_string())?;
        let Some(Stack::Gear(mut gear)) = self.profile.inventory.get(slot).cloned() else {
            return Err("Hold a tool, weapon or piece of gear to enchant it.".into());
        };
        let line = if key.is_empty() {
            gear.enchants.clear();
            "Took every enchant off the held item.".to_string()
        } else {
            let max = enchant::def(key)
                .ok_or_else(|| format!("No enchant called {key}."))?
                .max;
            let level = level.unwrap_or(max);
            let d = enchant::force(&mut gear, key, level)
                .ok_or_else(|| format!("No enchant called {key}."))?;
            if level == 0 {
                format!("Took {} off the held item.", d.name)
            } else {
                format!(
                    "Enchanted the held item with {} {} (in-game max {}).",
                    d.name,
                    enchant::numeral(level),
                    enchant::numeral(d.peak())
                )
            }
        };
        self.profile
            .inventory
            .set_slot(slot, Some(Stack::Gear(gear)));
        Ok(line)
    }

    pub(super) fn give_material(&mut self, text: &str, n: u32) -> Result<&'static str, String> {
        use orvale_core::gameplay::inventory::{find_giveable, InvError};
        let item = find_giveable(text).ok_or_else(|| format!("No item called {text}."))?;
        self.profile.inventory.give(item, n).map_err(|e| match e {
            InvError::Full => format!("Your bag has no room for {n} {}.", item.name),
            other => format!("Could not give {}: {other:?}.", item.name),
        })?;
        Ok(item.name)
    }

    /// Puts one of `text` (gear or a material, by name) on the selected hotbar key, replacing what was there. Scripted
    /// input's `wield`.
    /// A script's `side <item>`: the companion goes in the pen (if it is not there) and to the player's side.
    pub(super) fn script_side(&mut self, key: &str) -> bool {
        let Some(c) = orvale_core::gameplay::companion::of(key) else {
            return false;
        };
        let key = c.key;
        let pen = &mut self.profile.companions;
        if !pen.items().iter().any(|g| g.item == key) {
            let _ = pen.insert(orvale_core::gameplay::item::Gear::new(key));
        }
        pen.set_active(key)
    }

    pub(super) fn wield(&mut self, text: &str) -> Result<&'static str, String> {
        use orvale_core::gameplay::data;
        use orvale_core::gameplay::inventory::{find_giveable, Stack};
        use orvale_core::gameplay::item::Gear;
        let item = find_giveable(text).ok_or_else(|| format!("No item called {text}."))?;
        let stack = match data::item(item.key) {
            Some(def) => Stack::Gear(Gear::new(def.key)),
            None => Stack::Material {
                key: item.key,
                count: 1,
            },
        };
        let key = self.profile.hotbar.selected();
        let slot = self
            .profile
            .hotbar
            .binding(key)
            .ok_or_else(|| "The selected hotbar key has no slot.".to_string())?;
        self.profile.inventory.set_slot(slot, Some(stack));
        Ok(item.name)
    }

    /// Mana left: the Intelligence total less what abilities have spent.
    pub(super) fn mana_left(&self) -> f32 {
        let t = orvale_core::stats::totals(&self.profile);
        self.vitals
            .mana(t.get(orvale_core::stats::Stat::Intelligence))
    }

    /// Saves the player if the autosave interval has passed.
    pub(super) fn autosave(&mut self) {
        self.tell_save_notes();
        if self.save.autosave_due() {
            self.save_player();
        }
    }
}

// The waypoints on the map, as pins. The rules are in the game crate's `waypoint` module.
use crate::map::draw::{Pin, PinShape};
use orvale_core::waypoint::Waypoints;

impl App {
    /// Puts Spawn (the plaza at the seed's first landmark) and Home (if set) into the world's list. Called when a world
    /// opens and when home changes; the player's own waypoints are left as they are.
    /// The folder the open world's chests, signs and banners live in: the seed's folder, or inside a dimension that
    /// dimension's own folder within it (`dim_garden`), so nothing placed in one world shows or saves in the other.
    pub(super) fn world_folder(&self) -> std::path::PathBuf {
        let base = orvale_core::save::store::world_dir(crate::seed::saves_dir(), self.seed);
        match self.travel_dimension_dir() {
            Some(d) => base.join(d),
            None => base,
        }
    }

    /// A trip changed the world: write the old world's chests, signs and banners to its folder (before `travel.inside`
    /// changes), then call `world_files_load` after it has.
    pub(super) fn world_files_save(&mut self) {
        self.save_containers();
        self.save_signs();
        self.save_banners();
    }

    /// Reads the open world's chests, signs, banners and waypoints (a dimension keeps no waypoints of its own yet:
    /// only Spawn, at its way home).
    pub(super) fn world_files_load(&mut self) {
        let folder = self.world_folder();
        self.load_block_files(&folder);
        self.hud.container_at = None;
        self.hud.banner_at = None;
        self.placed = orvale_core::placed::Placed::load(&folder, self.save.writable());
        self.sign_edit = None;
        self.waypoints = if self.travel_dimension().is_some() {
            Default::default()
        } else {
            orvale_core::save::waypoints::read(crate::seed::saves_dir(), self.seed)
        };
        self.refresh_builtin_waypoints();
    }

    /// Reads the chests, banners and signs of one world folder. Each saver may write only if its own file was read
    /// or recovered, so a file that must be left alone is never replaced by an empty one.
    fn load_block_files(&mut self, folder: &std::path::Path) {
        let writable = self.save.writable();
        let (containers, ok) = orvale_core::containers::store::load(folder);
        self.hud.containers = containers;
        self.container_saver.open(writable && ok);
        let (designs, ok) = orvale_core::banner_designs::load(folder);
        self.hud.banner_designs = designs;
        self.banner_saver.open(writable && ok);
        let (signs, ok) = orvale_core::signs_text::load(folder);
        self.sign_texts = signs;
        self.sign_saver.open(writable && ok);
    }

    /// Shows what was recovered or left alone since the last look, in a notice and in the chat.
    pub(super) fn tell_save_notes(&mut self) {
        // Held while a menu is up: a world is loaded behind the title screen, where a notice would be gone before
        // Play.
        if self.game.menu_open() {
            return;
        }
        let notes = orvale_core::save::store::take_notes();
        if notes.is_empty() {
            return;
        }
        let now = self.wave_clock();
        for note in &notes {
            self.chat.log.push(ChatKind::System, note, now);
        }
        let body = match notes.as_slice() {
            [one] => one.clone(),
            _ => format!(
                "{} files needed attention. The chat says which.",
                notes.len()
            ),
        };
        self.notify(Kind::Warning, "Check your save", Some(&body));
    }

    fn refresh_builtin_waypoints(&mut self) {
        // The window's terrain already holds this seed's plan (built once per switch). Building a new one here cost
        // tens of milliseconds, and load_player calls this twice per switch.
        // In a dimension, Spawn points at its way home (the return portal).
        if let Some((at, _)) = self
            .travel_dimension()
            .and_then(orvale_core::thinway::dimension_return)
        {
            self.waypoints.set_builtins(at, None);
            return;
        }
        let plaza = &self.terrain.plan.landmarks[0];
        let spawn = [
            plaza.x as f32 + 0.5,
            plaza.ground + 1.0,
            plaza.z as f32 + 0.5,
        ];
        self.waypoints.set_builtins(spawn, self.home);
    }
}

/// The pins for every waypoint that is on the map.
pub(super) fn pins_for(list: &Waypoints) -> Vec<Pin> {
    list.all()
        .iter()
        .filter(|w| w.on_map)
        .map(|w| {
            let [r, g, b] = w.rgb();
            Pin {
                x: w.at[0],
                z: w.at[2],
                color: egui::Color32::from_rgb(r, g, b),
                shape: PinShape::from_index(w.icon.map_shape()),
                label: w.name.clone(),
            }
        })
        .collect()
}

impl App {
    /// Show the game window once, if it is not a capture or scripted run. Called after the first frame is drawn,
    /// and after 3 seconds at most, so a stalled start never leaves an invisible window.
    pub(super) fn show_window(&mut self) {
        if self.headless() || self.window_shown {
            return;
        }
        self.window_shown = true;
        if let Some(gpu) = &self.gpu {
            gpu.window.set_visible(true);
        }
    }
}

impl App {
    /// Finest chunks loaded within `splash::NEAR_BLOCKS` of the player, for the splash's bar.
    fn loaded_near(&self, gpu: &Gpu) -> usize {
        let cam = [self.player.pos.x, self.player.pos.y, self.player.pos.z];
        let r2 = splash::NEAR_BLOCKS * splash::NEAR_BLOCKS;
        gpu.pool
            .chunks
            .keys()
            .filter(|p| p.lod == 0 && crate::pool::chunk_dist2(p, cam) <= r2)
            .count()
    }
}

/// Whether a position (eye or feet, in blocks) is inside the character hall's box.
fn in_hall(p: [f32; 3]) -> bool {
    orvale_core::character_hall::bounds().contains([
        p[0].floor() as i32,
        p[1].floor() as i32,
        p[2].floor() as i32,
    ])
}
