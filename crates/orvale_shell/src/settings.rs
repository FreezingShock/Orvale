//! Settings shared by the launcher and the game: one plain text file, one `key = value` per line.
//! Unknown keys are ignored, a bad value falls back to its default, and a missing file means defaults.
//! Every value is clamped to a range the game can draw, so a hand-edited file cannot break the game.
use std::fs;
use std::io;
use std::path::PathBuf;

/// The actions that have a rebindable bind, in the order of `Settings::keys`. The file names them `key_<action>`.
/// The game's `keys` module holds the matching `Action` enum; keep the two lists in the same order.
/// `debug` is the F3 info key (its name predates the rest and is kept so old files still work).
pub const KEY_ACTIONS: [&str; 39] = [
    "forward",
    "left",
    "back",
    "right",
    "up",
    "down",
    "sprint",
    "fly",
    "break",
    "place",
    "mode",
    "pack",
    "drop",
    "hotbar_prev",
    "hotbar_next",
    "hotbar_1",
    "hotbar_2",
    "hotbar_3",
    "hotbar_4",
    "hotbar_5",
    "hotbar_6",
    "hotbar_7",
    "hotbar_8",
    "hotbar_9",
    "hub",
    "buttons",
    "time",
    "chat",
    "chat_command",
    "view",
    "debug",
    "vsync",
    "new_seed",
    "seed_prompt",
    "map",
    "pick_block",
    "hide_ui",
    "sword_ability",
    "gateway",
];

/// The bind each action starts with, as text: a winit key name ("KeyW", "Space"), a modifier chord
/// ("Ctrl+KeyS"), a mouse button ("MouseLeft"), or "none" for an action with no bind. Read by the game's `keys`
/// module.
pub const DEFAULT_KEYS: [&str; 39] = [
    "KeyW",
    "KeyA",
    "KeyS",
    "KeyD",
    "Space",
    "KeyC",
    "ShiftLeft",
    "KeyF",
    "MouseLeft",
    "MouseRight",
    "KeyG",
    "KeyE",
    "KeyQ",
    "none",
    "none",
    "Digit1",
    "Digit2",
    "Digit3",
    "Digit4",
    "Digit5",
    "Digit6",
    "Digit7",
    "Digit8",
    "Digit9",
    "KeyM",
    "KeyK",
    "KeyY",
    "KeyT",
    "Slash",
    "KeyR",
    "F3",
    "KeyV",
    "F6",
    "F7",
    "KeyN",
    "MouseMiddle",
    "F1",
    "KeyX",
    "KeyH",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Wait for the screen before showing each frame. Stored now; the renderer reads it once it supports it.
    pub vsync: bool,
    /// Start in borderless fullscreen.
    pub fullscreen: bool,
    /// Vertical field of view in degrees, 40 to 90.
    pub fov_deg: f32,
    /// Chunks drawn each way from the camera, per detail level. Even, 2 to 12.
    pub view_distance: i32,
    /// How many detail levels are drawn, 3 to 6. More levels reach farther.
    pub detail_levels: u8,
    /// Scale on mouse look speed, 0.25 to 3.0.
    pub mouse_sensitivity: f32,
    /// Flip the vertical look: moving the mouse up looks down.
    pub invert_y: bool,
    /// Smooth the mouse look: the turn eases in over a few frames instead of following the mouse count by count.
    /// Off is the raw feel most players want.
    pub smooth_look: bool,
    /// Head bob while walking, and a small dip of the eye when landing from a fall. Off keeps the camera still.
    pub head_bob: bool,
    /// A small view shake when the player takes damage. Off keeps the view still.
    pub screen_shake: bool,
    /// How strong the camera shake is (hits, crits, slams, hard landings), 0.25 to 1.5. 1 is the default.
    pub shake_strength: f32,
    /// A slight widening of the view when sprinting and a slight zoom as a bow is drawn. Off keeps the view width.
    pub fov_effects: bool,
    /// How tall the head bob is, 0.25 to 1.5, when `head_bob` is on. 1 is the default.
    pub bob_amount: f32,
    /// A faint trail behind a sword's blade through the hit of a stroke. Off draws the blade alone.
    pub slash_trail: bool,
    /// The most tiny icons a pickup streak's burst puts on screen, 0 to 64. 0 lets the count fade with no burst.
    pub pickup_icons: u8,
    /// A rarity-coloured outline round an enchanted item held in the hand.
    pub enchant_outline: bool,
    /// A rarity-coloured glint with a sweeping band over an enchanted item held in the hand.
    pub enchant_glint: bool,
    /// Letting go of the walk keys on the ground stops the body at once. Off keeps the old soft, gliding stop.
    pub crisp_stop: bool,
    /// Firmer control in the air and in water, and a shorter slow after a hard landing, a wider view while sprinting, and a
    /// smooth step up stairs and slabs. Off keeps the old floaty values.
    pub snappy_feel: bool,
    /// A brief soft glow at the screen's edges on a critical hit and a skill level up. Off keeps the view clear.
    pub screen_flash: bool,
    /// Hits weigh what they are: hit-stop grows on a crit or a kill, and knockback follows the creature's weight and
    /// the blow's share of its health. Off keeps the flat 0.025 s stop and the flat push.
    pub combat_feel: bool,
    /// Scale of the menus and the HUD, 0.75 to 1.5. 1.0 is the normal size.
    pub gui_scale: f32,
    /// Sound levels, 0 to 100 percent. Master scales everything. `effects_volume` is the World slider (blocks, feet,
    /// the body); `ui_volume` is the interface (menus, the Pack, slots, chat, levels). The key names stay as they were
    /// so saved files still load.
    pub master_volume: u8,
    pub music_volume: u8,
    pub effects_volume: u8,
    pub ui_volume: u8,
    /// The Ambient slider: the place's own sound (wind, water, birds, night, caves). Master scales it too.
    pub ambient_volume: u8,
    /// Renders every sound's clips in a background thread when the game starts, so the first use of each is instant.
    /// Off, clips are made on first use instead. A perf toggle: it changes timing only, never the sound.
    pub sound_prewarm: bool,
    /// The bind for each action in `KEY_ACTIONS`, as text (see `DEFAULT_KEYS`).
    pub keys: Vec<String>,
    /// Check origin/main when the launcher starts.
    pub check_updates: bool,
    /// Leaf quality: 0 solid cubes, 1 holes only, 2 holes and bushy edge (default), 3 fancy (adds inner leaves
    /// and a second bushy layer). Lower is faster on weak GPUs.
    pub leaf_quality: u8,
    /// Cloud quality: 0 off, 1 low (the default everywhere since 10 Dec; it is the Medium graphics preset), 2 high. The volumetric clouds are the most
    /// expensive part of the sky.
    pub cloud_quality: u8,
    /// Smooth lighting: soft darkening in the corners and creases where blocks meet (ambient occlusion), in the
    /// blue-purple shade, never black. Off gives the flat look. The game also reads TERRANE_AO=off for an A/B check.
    pub smooth_lighting: bool,
    /// God rays (the light shafts, one screen-space pass): 0 off, 1 low, 2 high (the default). Read once when the game
    /// starts (see `perf_env`); TERRANE_GODRAYS still wins when it is set.
    pub godrays: u8,
    /// Draw the sky at half resolution (TERRANE_SKY_HALF). Cheaper, a little softer. Off by default. Read at start.
    pub sky_half: bool,
    /// Connected ground: the soft blend between neighbouring ground blocks (TERRANE_BLEND). On by default. Read at start.
    pub ground_blend: bool,
    /// The pixel pattern on every block face (TERRANE_BLOCK_ART). Off draws flat palette colours, for timing. Read at start.
    pub block_art: bool,
    /// The GPU timer (TERRANE_GPU_TIME): 0 off, 1 while F3 shows a readout, 2 all run. The timer itself costs frame time.
    pub gpu_timer: u8,
    /// How a new world comes in on a seed switch: 0 ring (the old frame, with the new world growing in from the
    /// middle, the default), 1 assemble (new chunks rise into place as they arrive).
    pub seed_switch: u8,
    // The launcher's own settings. The game reads the first three from the environment when it starts.
    /// Memory the game may use, in megabytes, 1024 to 32768. 0 means the Recommended value for this machine (see
    /// `memory::setting_for`). Passed to the game as TERRANE_MEMORY_MB.
    pub memory_mb: u32,
    /// Worker threads for world generation. 0 means automatic. The launcher sets TERRANE_MESH_THREADS to a
    /// non-zero value (the engine's mesh thread count); it also passes ORVALE_THREADS, which nothing reads yet.
    pub worker_threads: u8,
    /// Extra command-line arguments for the game, split on spaces.
    pub launch_args: String,
    /// Allow cheat commands in the game. Passed to the game as ORVALE_CHEATS=1 or 0.
    pub cheats: bool,
    /// Which branch updates follow: "main" (the latest) or "stable". Stable follows main until there are stable tags.
    pub update_channel: String,
    /// Start the update by itself when origin/main is ahead, instead of waiting for the button.
    pub auto_update: bool,
    /// The folder holding the game program. Empty means the folder the launcher is in.
    pub game_folder: String,
    /// Close the launcher when the game starts.
    pub close_on_play: bool,
    /// Show the frame rate in the top left corner of the game. Options > Interface turns it on and off.
    pub show_fps: bool,
    /// Show the minimap in the top right corner. Options > Interface.
    pub minimap: bool,
    /// The minimap's frame: 0 plate (bevelled, the default), 1 circle, 2 rounded square, 3 hexagon, 4 octagon,
    /// 5 diamond.
    pub minimap_shape: u8,
    /// The minimap's width in interface points, 120 to 280.
    pub minimap_size: u16,
    /// Blocks across the minimap, 48 to 512. Fewer is closer.
    pub minimap_span: u16,
    /// Turn the minimap with the player (facing up) instead of keeping north up.
    pub minimap_rotate: bool,
    /// Show the info sidebar (dusk countdown, weather, quest, session gains, companion) under the minimap.
    /// Options > Interface.
    pub info_side: bool,
    /// Where the shift (sprint) bar sits: 0 in the strip above the vitals row (the default), 1 beside the hotbar's
    /// left end. Options > Interface > Shift bar.
    pub shift_bar: u8,
    /// Frame rate cap: 0 off (vsync or the monitor decides), 1 is 30 frames a second, 2 is 60. Lower caps use less
    /// power on a laptop. Ignored while `battery_saver` is on, which sets its own cap.
    pub frame_cap: u8,
    /// Frame cap while the window is not focused or is minimized: 0 same as `frame_cap`, 1 is 30, 2 is 15, 3 is 5, 4 is 1. Minimized with a cap set draws nothing.
    pub bg_frame_cap: u8,
    /// Battery saver: caps frames at 30 a second, turns cloud shadows off and leaves to Fast, and keeps the saved
    /// values, so turning it off restores them. Read through `effective_*`, never directly, when drawing.
    pub battery_saver: bool,
    /// Turn the battery saver on by itself while the Mac runs on battery (macOS only; `pmset` reports the power
    /// source). Opt-in (off by default): it was on by default on macOS and capped 8 GB Airs at 30 fps unasked. A no-op off macOS.
    pub auto_battery_saver: bool,
    /// Enchant levels as Roman numerals (V) in tooltips; off shows plain numbers (5).
    pub roman_numerals: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            vsync: true,
            fullscreen: false,
            fov_deg: 60.0,
            view_distance: 6,
            detail_levels: 5,
            mouse_sensitivity: 1.0,
            invert_y: false,
            smooth_look: false,
            head_bob: true,
            screen_shake: true,
            shake_strength: 1.0,
            fov_effects: true,
            bob_amount: 1.0,
            slash_trail: true,
            pickup_icons: 64,
            enchant_outline: true,
            enchant_glint: true,
            crisp_stop: true,
            snappy_feel: true,
            screen_flash: true,
            combat_feel: true,
            gui_scale: 1.0,
            master_volume: 80,
            music_volume: 60,
            effects_volume: 80,
            ui_volume: 80,
            ambient_volume: 80,
            sound_prewarm: true,
            keys: DEFAULT_KEYS.iter().map(|k| k.to_string()).collect(),
            check_updates: true,
            leaf_quality: 2,
            cloud_quality: 1,
            smooth_lighting: true,
            godrays: 2,
            sky_half: false,
            ground_blend: true,
            block_art: true,
            gpu_timer: 0,
            seed_switch: 0,
            memory_mb: 0,
            worker_threads: 0,
            launch_args: String::new(),
            cheats: false,
            update_channel: "main".into(),
            auto_update: false,
            game_folder: String::new(),
            close_on_play: true,
            show_fps: true,
            minimap: true,
            minimap_shape: 0,
            minimap_size: 180,
            minimap_span: 160,
            minimap_rotate: false,
            info_side: true,
            shift_bar: 0,
            frame_cap: 0,
            bg_frame_cap: 4,
            battery_saver: false,
            auto_battery_saver: false,
            roman_numerals: true,
        }
    }
}

impl Settings {
    /// The level of the world's sounds (placing, breaking, walking, landing), from 0 to 1: master times World.
    pub fn world_gain(&self) -> f32 {
        let level = |v: u8| f32::from(v.min(100)) / 100.0;
        level(self.master_volume) * level(self.effects_volume)
    }

    /// The level of the interface sounds (menus, slots, chat, levels), from 0 to 1: master times UI.
    pub fn ui_gain(&self) -> f32 {
        let level = |v: u8| f32::from(v.min(100)) / 100.0;
        level(self.master_volume) * level(self.ui_volume)
    }

    /// The level of the ambience, from 0 to 1: master times Ambient.
    pub fn ambient_gain(&self) -> f32 {
        let level = |v: u8| f32::from(v.min(100)) / 100.0;
        level(self.master_volume) * level(self.ambient_volume)
    }

    /// The level of the music, from 0 to 1: master times Music.
    pub fn music_gain(&self) -> f32 {
        let level = |v: u8| f32::from(v.min(100)) / 100.0;
        level(self.master_volume) * level(self.music_volume)
    }

    /// The level for a sound in `category`.
    pub fn gain_for(&self, category: crate::sound_category::Category) -> f32 {
        match category {
            crate::sound_category::Category::Ui => self.ui_gain(),
            crate::sound_category::Category::World => self.world_gain(),
            crate::sound_category::Category::Ambient => self.ambient_gain(),
        }
    }

    /// Read settings from text. Missing or bad lines keep their defaults.
    pub fn from_text(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            let key = key.trim();
            if let Some(action) = key.strip_prefix("key_") {
                if let Some(i) = KEY_ACTIONS.iter().position(|a| *a == action) {
                    s.keys[i] = value.to_string();
                }
                continue;
            }
            match key {
                "vsync" => s.vsync = parse_bool(value).unwrap_or(s.vsync),
                "fullscreen" => s.fullscreen = parse_bool(value).unwrap_or(s.fullscreen),
                "fov_deg" => s.fov_deg = value.parse().unwrap_or(s.fov_deg),
                "view_distance" => s.view_distance = value.parse().unwrap_or(s.view_distance),
                "detail_levels" => s.detail_levels = value.parse().unwrap_or(s.detail_levels),
                "leaf_quality" => s.leaf_quality = value.parse().unwrap_or(s.leaf_quality),
                "cloud_quality" => s.cloud_quality = value.parse().unwrap_or(s.cloud_quality),
                "smooth_lighting" => {
                    s.smooth_lighting = parse_bool(value).unwrap_or(s.smooth_lighting)
                }
                "godrays" => s.godrays = value.parse().unwrap_or(s.godrays),
                "sky_half" => s.sky_half = parse_bool(value).unwrap_or(s.sky_half),
                "ground_blend" => s.ground_blend = parse_bool(value).unwrap_or(s.ground_blend),
                "block_art" => s.block_art = parse_bool(value).unwrap_or(s.block_art),
                "gpu_timer" => s.gpu_timer = value.parse().unwrap_or(s.gpu_timer),
                "seed_switch" => s.seed_switch = value.parse().unwrap_or(s.seed_switch),
                "check_updates" => s.check_updates = parse_bool(value).unwrap_or(s.check_updates),
                "mouse_sensitivity" => {
                    s.mouse_sensitivity = value.parse().unwrap_or(s.mouse_sensitivity)
                }
                "invert_y" => s.invert_y = parse_bool(value).unwrap_or(s.invert_y),
                "smooth_look" => s.smooth_look = parse_bool(value).unwrap_or(s.smooth_look),
                "head_bob" => s.head_bob = parse_bool(value).unwrap_or(s.head_bob),
                "shake_strength" => s.shake_strength = value.parse().unwrap_or(s.shake_strength),
                "fov_effects" => s.fov_effects = parse_bool(value).unwrap_or(s.fov_effects),
                "bob_amount" => s.bob_amount = value.parse().unwrap_or(s.bob_amount),
                "screen_shake" => s.screen_shake = parse_bool(value).unwrap_or(s.screen_shake),
                "crisp_stop" => s.crisp_stop = parse_bool(value).unwrap_or(s.crisp_stop),
                "snappy_feel" => s.snappy_feel = parse_bool(value).unwrap_or(s.snappy_feel),
                "slash_trail" => s.slash_trail = parse_bool(value).unwrap_or(s.slash_trail),
                "pickup_icons" => {
                    s.pickup_icons = value.parse::<u8>().unwrap_or(s.pickup_icons).min(64)
                }
                "enchant_outline" => {
                    s.enchant_outline = parse_bool(value).unwrap_or(s.enchant_outline)
                }
                "enchant_glint" => s.enchant_glint = parse_bool(value).unwrap_or(s.enchant_glint),
                "screen_flash" => s.screen_flash = parse_bool(value).unwrap_or(s.screen_flash),
                "combat_feel" => s.combat_feel = parse_bool(value).unwrap_or(s.combat_feel),
                "gui_scale" => s.gui_scale = value.parse().unwrap_or(s.gui_scale),
                "master_volume" => s.master_volume = value.parse().unwrap_or(s.master_volume),
                "music_volume" => s.music_volume = value.parse().unwrap_or(s.music_volume),
                "effects_volume" => s.effects_volume = value.parse().unwrap_or(s.effects_volume),
                "ui_volume" => s.ui_volume = value.parse().unwrap_or(s.ui_volume),
                "ambient_volume" => s.ambient_volume = value.parse().unwrap_or(s.ambient_volume),
                "sound_prewarm" => s.sound_prewarm = parse_bool(value).unwrap_or(s.sound_prewarm),
                "memory_mb" => s.memory_mb = value.parse().unwrap_or(s.memory_mb),
                "worker_threads" => s.worker_threads = value.parse().unwrap_or(s.worker_threads),
                "launch_args" => s.launch_args = value.to_string(),
                "cheats" => s.cheats = parse_bool(value).unwrap_or(s.cheats),
                "update_channel" => s.update_channel = value.to_string(),
                "auto_update" => s.auto_update = parse_bool(value).unwrap_or(s.auto_update),
                "game_folder" => s.game_folder = value.to_string(),
                "close_on_play" => s.close_on_play = parse_bool(value).unwrap_or(s.close_on_play),
                "show_fps" => s.show_fps = parse_bool(value).unwrap_or(s.show_fps),
                "minimap" => s.minimap = parse_bool(value).unwrap_or(s.minimap),
                "minimap_shape" => s.minimap_shape = value.parse().unwrap_or(s.minimap_shape),
                "minimap_size" => s.minimap_size = value.parse().unwrap_or(s.minimap_size),
                "minimap_span" => s.minimap_span = value.parse().unwrap_or(s.minimap_span),
                "frame_cap" => s.frame_cap = value.parse().unwrap_or(s.frame_cap),
                "bg_frame_cap" => s.bg_frame_cap = value.parse().unwrap_or(s.bg_frame_cap),
                "battery_saver" => s.battery_saver = parse_bool(value).unwrap_or(s.battery_saver),
                "auto_battery_saver" => {
                    s.auto_battery_saver = parse_bool(value).unwrap_or(s.auto_battery_saver)
                }
                "roman_numerals" => {
                    s.roman_numerals = parse_bool(value).unwrap_or(s.roman_numerals)
                }
                "info_side" => s.info_side = parse_bool(value).unwrap_or(s.info_side),
                "minimap_rotate" => {
                    s.minimap_rotate = parse_bool(value).unwrap_or(s.minimap_rotate)
                }
                "shift_bar" => s.shift_bar = value.parse::<u8>().unwrap_or(s.shift_bar).min(1),
                _ => {}
            }
        }
        s.clamped()
    }

    /// The file's text. Written by `save`, read back by `from_text`.
    pub fn to_text(&self) -> String {
        let mut text = format!(
            "# Orvale settings. The launcher and the in-game menu write this file.\n\
             vsync = {}\n\
             fullscreen = {}\n\
             fov_deg = {}\n\
             view_distance = {}\n\
             detail_levels = {}\n\
             mouse_sensitivity = {}\n\
             invert_y = {}\n\
             smooth_look = {}\n\
             head_bob = {}\n\
             screen_shake = {}\n\
             shake_strength = {}\n\
             fov_effects = {}\n\
             bob_amount = {}\n\
             slash_trail = {}\n\
             pickup_icons = {}\n\
             enchant_outline = {}\n\
             enchant_glint = {}\n\
             crisp_stop = {}\n\
             snappy_feel = {}\n\
             screen_flash = {}\n\
             combat_feel = {}\n\
             gui_scale = {}\n\
             master_volume = {}\n\
             music_volume = {}\n\
             effects_volume = {}\n\
             ui_volume = {}\n\
             ambient_volume = {}\n\
             check_updates = {}\n\
             leaf_quality = {}\n\
             cloud_quality = {}\n\
             smooth_lighting = {}\n\
             godrays = {}\n\
             sky_half = {}\n\
             ground_blend = {}\n\
             block_art = {}\n\
             gpu_timer = {}\n\
             seed_switch = {}\n\
             memory_mb = {}\n\
             worker_threads = {}\n\
             launch_args = {}\n\
             cheats = {}\n\
             update_channel = {}\n\
             auto_update = {}\n\
             game_folder = {}\n\
             close_on_play = {}\n\
             show_fps = {}\n\
             sound_prewarm = {}\n\
             minimap = {}\n\
             minimap_shape = {}\n\
             minimap_size = {}\n\
             minimap_span = {}\n\
             minimap_rotate = {}\n\
             info_side = {}\n\
             shift_bar = {}\n\
             frame_cap = {}\n\
             bg_frame_cap = {}\n\
             battery_saver = {}\n\
             auto_battery_saver = {}\n\
             roman_numerals = {}\n",
            self.vsync,
            self.fullscreen,
            self.fov_deg,
            self.view_distance,
            self.detail_levels,
            self.mouse_sensitivity,
            self.invert_y,
            self.smooth_look,
            self.head_bob,
            self.screen_shake,
            self.shake_strength,
            self.fov_effects,
            self.bob_amount,
            self.slash_trail,
            self.pickup_icons,
            self.enchant_outline,
            self.enchant_glint,
            self.crisp_stop,
            self.snappy_feel,
            self.screen_flash,
            self.combat_feel,
            self.gui_scale,
            self.master_volume,
            self.music_volume,
            self.effects_volume,
            self.ui_volume,
            self.ambient_volume,
            self.check_updates,
            self.leaf_quality,
            self.cloud_quality,
            self.smooth_lighting,
            self.godrays,
            self.sky_half,
            self.ground_blend,
            self.block_art,
            self.gpu_timer,
            self.seed_switch,
            self.memory_mb,
            self.worker_threads,
            self.launch_args,
            self.cheats,
            self.update_channel,
            self.auto_update,
            self.game_folder,
            self.close_on_play,
            self.show_fps,
            self.sound_prewarm,
            self.minimap,
            self.minimap_shape,
            self.minimap_size,
            self.minimap_span,
            self.minimap_rotate,
            self.info_side,
            self.shift_bar,
            self.frame_cap,
            self.bg_frame_cap,
            self.battery_saver,
            self.auto_battery_saver,
            self.roman_numerals,
        );
        for (action, key) in KEY_ACTIONS.iter().zip(&self.keys) {
            text.push_str(&format!("key_{action} = {key}\n"));
        }
        text
    }

    /// Whether the battery saver is active: on when the player turned it on, or when it is set to come on by
    /// itself and the machine is running on battery (`on_battery`, read by the app from the power source).
    pub fn saver_on(&self, on_battery: bool) -> bool {
        self.battery_saver || (self.auto_battery_saver && on_battery)
    }

    /// The frame cap in frames a second, or `None` for no cap. An active saver forces 30.
    ///
    /// `hz` is the monitor's refresh rate (for "Match monitor"); `background` is true while the window is unfocused
    /// or minimized, when the lower background cap applies if it is set.
    pub fn effective_frame_cap(&self, saver: bool, hz: f32, background: bool) -> Option<u32> {
        let fg = if saver {
            Some(30)
        } else {
            match self.frame_cap {
                1 => Some(30),
                2 => Some(60),
                3 => Some(75),
                4 => Some(90),
                5 => Some(120),
                6 => Some(144),
                7 => Some(165),
                8 => Some(240),
                9 => Some(hz.round().max(1.0) as u32),
                _ => None,
            }
        };
        if background {
            let bg = match self.bg_frame_cap {
                1 => Some(30),
                2 => Some(15),
                3 => Some(5),
                4 => Some(1),
                _ => None,
            };
            if let Some(b) = bg {
                return Some(fg.map_or(b, |f| f.min(b)));
            }
        }
        fg
    }

    /// Cloud quality with the saver active (`saver`): off while it is on.
    pub fn effective_cloud_quality(&self, saver: bool) -> u8 {
        if saver {
            0
        } else {
            self.cloud_quality
        }
    }

    /// Leaf quality with the saver active: at most Fast (1) while it is on.
    pub fn effective_leaf_quality(&self, saver: bool) -> u8 {
        if saver {
            self.leaf_quality.min(1)
        } else {
            self.leaf_quality
        }
    }

    /// The same settings with every value pulled into its range.
    pub fn clamped(mut self) -> Settings {
        self.frame_cap = self.frame_cap.min(9);
        self.bg_frame_cap = self.bg_frame_cap.min(4);
        self.fov_deg = finite_or(self.fov_deg, 60.0).clamp(40.0, 90.0);
        self.view_distance = self.view_distance.clamp(2, 12) & !1; // even: 2, 4, ... 12
        self.detail_levels = self.detail_levels.clamp(3, 6);
        self.mouse_sensitivity = finite_or(self.mouse_sensitivity, 1.0).clamp(0.25, 3.0);
        self.shake_strength = finite_or(self.shake_strength, 1.0).clamp(0.25, 1.5);
        self.bob_amount = finite_or(self.bob_amount, 1.0).clamp(0.25, 1.5);
        self.gui_scale = finite_or(self.gui_scale, 1.0).clamp(0.75, 1.5);
        self.master_volume = self.master_volume.min(100);
        self.music_volume = self.music_volume.min(100);
        self.effects_volume = self.effects_volume.min(100);
        self.ui_volume = self.ui_volume.min(100);
        self.ambient_volume = self.ambient_volume.min(100);
        self.leaf_quality = self.leaf_quality.min(3);
        self.seed_switch = self.seed_switch.min(1);
        self.cloud_quality = self.cloud_quality.min(2);
        self.godrays = self.godrays.min(2);
        self.gpu_timer = self.gpu_timer.min(2);
        self.minimap_shape = self.minimap_shape.min(5);
        self.minimap_size = self.minimap_size.clamp(120, 280);
        self.minimap_span = self.minimap_span.clamp(48, 512);
        // 0 means the Recommended value for this machine (resolved by the launcher).
        if self.memory_mb != 0 {
            self.memory_mb = self
                .memory_mb
                .clamp(crate::memory::MIN_MB, crate::memory::SETTING_MAX_MB);
        }
        self.worker_threads = self.worker_threads.min(64);
        self.launch_args = self.launch_args.replace(['\n', '\r'], " ");
        if self.update_channel != "stable" {
            self.update_channel = "main".into();
        }
        // A bind is letters, digits and '+' (for modifiers) only. Anything else falls back to that action's
        // default. The game's `keys` module checks the bind itself and falls back the same way.
        let keys = std::mem::take(&mut self.keys);
        self.keys = (0..DEFAULT_KEYS.len())
            .map(|i| {
                let plausible = keys.get(i).is_some_and(|k| {
                    !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '+')
                });
                if plausible {
                    keys[i].clone()
                } else {
                    DEFAULT_KEYS[i].to_string()
                }
            })
            .collect();
        self
    }

    /// The environment variables these settings stand for, as (name, value). The game sets each one that is not already
    /// set when it starts, so a variable on the command line still wins. Only the values that differ from the game's
    /// own default are listed, so a settings file that never touched them changes nothing.
    pub fn perf_env(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        match self.godrays {
            0 => out.push(("TERRANE_GODRAYS", "off".to_string())),
            1 => out.push(("TERRANE_GODRAYS", "low".to_string())),
            _ => {}
        }
        if self.sky_half {
            out.push(("TERRANE_SKY_HALF", "1".to_string()));
        }
        if !self.ground_blend {
            out.push(("TERRANE_BLEND", "0".to_string()));
        }
        if !self.block_art {
            out.push(("TERRANE_BLOCK_ART", "0".to_string()));
        }
        if self.worker_threads > 0 {
            out.push(("TERRANE_MESH_THREADS", self.worker_threads.to_string()));
        }
        match self.gpu_timer {
            1 => out.push(("TERRANE_GPU_TIME", "f3".to_string())),
            2 => out.push(("TERRANE_GPU_TIME", "1".to_string())),
            _ => {}
        }
        out
    }

    /// Field of view in radians, for the projection matrix.
    pub fn fov_rad(&self) -> f32 {
        self.fov_deg.to_radians()
    }

    /// Read the settings file. Any failure gives the defaults, so the game always starts.
    pub fn load() -> Settings {
        let s: Settings = path()
            .and_then(|p| fs::read_to_string(p).ok())
            .map(|text| Settings::from_text(&text))
            .unwrap_or_default();
        crate::numerals::set_roman(s.roman_numerals);
        s
    }

    /// Write the settings file, creating its folder if needed.
    pub fn save(&self) -> io::Result<()> {
        let path = path().ok_or_else(|| io::Error::other("no user config folder found"))?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        // Written whole or not at all: a crash mid-write must not reset every setting.
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.to_text())?;
        fs::rename(tmp, path)
    }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "on" | "1" | "yes" => Some(true),
        "false" | "off" | "0" | "no" => Some(false),
        _ => None,
    }
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        fallback
    }
}

/// The user's config folder for Orvale, created by nobody here; callers create it when they write.
/// Windows: `%APPDATA%\Orvale`. macOS: `~/Library/Application Support/Orvale`.
/// Elsewhere: `$XDG_CONFIG_HOME/orvale`, or `~/.config/orvale`.
/// `ORVALE_CONFIG_DIR`, when set and not empty, replaces all three (the launcher sets it for a graphics test).
pub fn config_dir() -> Option<PathBuf> {
    let var = |key: &str| {
        std::env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
    };
    // A benchmark run points the game at its own folder, so it never reads or writes the player's settings.
    if let Some(dir) = var("ORVALE_CONFIG_DIR") {
        return Some(dir);
    }
    if cfg!(windows) {
        Some(var("APPDATA")?.join("Orvale"))
    } else if cfg!(target_os = "macos") {
        Some(var("HOME")?.join("Library/Application Support/Orvale"))
    } else {
        Some(
            var("XDG_CONFIG_HOME")
                .or_else(|| var("HOME").map(|h| h.join(".config")))?
                .join("orvale"),
        )
    }
}

/// Where the settings file lives: `settings.txt` in the config folder.
pub fn path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_lines_keep_defaults() {
        assert_eq!(Settings::from_text(""), Settings::default());
    }

    #[test]
    fn the_fps_counter_is_on_by_default_and_round_trips() {
        assert!(Settings::default().show_fps);
        let off = Settings {
            show_fps: false,
            ..Settings::default()
        };
        assert!(!Settings::from_text(&off.to_text()).show_fps);
        assert!(Settings::from_text(&Settings::default().to_text()).show_fps);
    }

    #[test]
    fn minimap_settings_round_trip_and_clamp() {
        let s = Settings {
            minimap: false,
            minimap_shape: 3,
            minimap_size: 240,
            minimap_span: 96,
            minimap_rotate: true,
            ..Settings::default()
        };
        let back = Settings::from_text(&s.to_text());
        assert!(!back.minimap && back.minimap_rotate);
        assert_eq!(
            (back.minimap_shape, back.minimap_size, back.minimap_span),
            (3, 240, 96)
        );
        let wild =
            Settings::from_text("minimap_shape = 9\nminimap_size = 5\nminimap_span = 9000\n");
        assert_eq!(
            (wild.minimap_shape, wild.minimap_size, wild.minimap_span),
            (5, 120, 512)
        );
    }

    #[test]
    fn round_trips_through_text() {
        let s = Settings {
            vsync: false,
            fullscreen: true,
            fov_deg: 75.5,
            view_distance: 10,
            detail_levels: 4,
            mouse_sensitivity: 1.5,
            invert_y: true,
            gui_scale: 1.25,
            master_volume: 30,
            music_volume: 0,
            effects_volume: 100,
            keys: {
                let mut keys: Vec<String> = DEFAULT_KEYS.iter().map(|k| k.to_string()).collect();
                for (i, k) in [
                    "KeyI",
                    "KeyJ",
                    "KeyK",
                    "KeyL",
                    "Digit1",
                    "KeyN",
                    "ControlLeft",
                ]
                .iter()
                .enumerate()
                {
                    keys[i] = k.to_string();
                }
                keys
            },
            check_updates: false,
            leaf_quality: 3,
            ..Settings::default()
        };
        assert_eq!(Settings::from_text(&s.to_text()), s);
    }

    #[test]
    fn values_are_clamped_and_view_distance_is_even() {
        let s = Settings::from_text(
            "fov_deg = 300\nview_distance = 7\ndetail_levels = 9\nmouse_sensitivity = -2\n\
             gui_scale = 4\nmaster_volume = 250",
        );
        assert_eq!(s.fov_deg, 90.0);
        assert_eq!(s.view_distance, 6);
        assert_eq!(s.detail_levels, 6);
        assert_eq!(s.mouse_sensitivity, 0.25);
        assert_eq!(s.gui_scale, 1.5);
        assert_eq!(s.master_volume, 100);
        assert_eq!(Settings::from_text("view_distance = 1").view_distance, 2);
        assert_eq!(Settings::from_text("view_distance = 99").view_distance, 12);
    }

    #[test]
    fn bad_values_fall_back_and_unknown_keys_are_ignored() {
        let s = Settings::from_text("vsync = maybe\nfov_deg = nan\nsomething = 4\n# note\n");
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn booleans_accept_common_words() {
        assert!(Settings::from_text("fullscreen = ON").fullscreen);
        assert!(!Settings::from_text("vsync = 0").vsync);
        assert!(Settings::from_text("invert_y = yes").invert_y);
    }

    #[test]
    fn key_bindings_are_read_per_action_and_bad_names_fall_back() {
        let s = Settings::from_text("key_forward = ArrowUp\nkey_fly = Key-!\nkey_bogus = KeyZ");
        assert_eq!(s.keys[0], "ArrowUp");
        assert_eq!(
            s.keys[7], "KeyF",
            "a name with a symbol falls back to the default"
        );
        assert_eq!(
            s.keys[1], "KeyA",
            "actions not in the file keep their default"
        );
    }

    #[test]
    fn world_and_ui_levels_are_master_times_their_slider() {
        use crate::sound_category::Category;
        let mut s = Settings::default();
        assert!((s.world_gain() - 0.64).abs() < 1e-6);
        assert!((s.ui_gain() - 0.64).abs() < 1e-6);
        s.master_volume = 100;
        s.effects_volume = 50;
        assert!((s.world_gain() - 0.5).abs() < 1e-6);
        s.effects_volume = 0;
        assert_eq!(s.world_gain(), 0.0);
        s.effects_volume = 250;
        assert!((s.world_gain() - 1.0).abs() < 1e-6);
        s.ui_volume = 20;
        assert!((s.gain_for(Category::Ui) - 0.2).abs() < 1e-6);
        assert_eq!(s.gain_for(Category::World), s.world_gain());
        s.ambient_volume = 50;
        assert!((s.gain_for(Category::Ambient) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn battery_saver_caps_frames_and_lowers_detail_without_losing_the_saved_values() {
        let plain = Settings {
            frame_cap: 0,
            cloud_quality: 2,
            leaf_quality: 3,
            ..Settings::default()
        };
        assert_eq!(plain.effective_frame_cap(false, 60.0, false), None);
        assert_eq!(
            (
                plain.effective_cloud_quality(false),
                plain.effective_leaf_quality(false)
            ),
            (2, 3)
        );

        let saver = Settings {
            battery_saver: true,
            frame_cap: 2,
            ..plain.clone()
        };
        assert!(saver.saver_on(false));
        assert_eq!(saver.effective_frame_cap(true, 60.0, false), Some(30));
        assert_eq!(saver.effective_cloud_quality(true), 0);
        assert_eq!(saver.effective_leaf_quality(true), 1);
        // The stored values are untouched, so turning the saver off restores them.
        assert_eq!(
            (saver.cloud_quality, saver.leaf_quality, saver.frame_cap),
            (2, 3, 2)
        );
    }

    #[test]
    fn battery_saver_is_opt_in_by_default() {
        let d = Settings::default();
        assert!(!d.battery_saver && !d.auto_battery_saver);
        assert!(!d.saver_on(true));
    }

    #[test]
    fn auto_saver_follows_the_power_source_only_when_enabled() {
        let auto = Settings {
            auto_battery_saver: true,
            ..Settings::default()
        };
        assert!(auto.saver_on(true));
        assert!(!auto.saver_on(false));
        let manual_off = Settings {
            auto_battery_saver: false,
            ..Settings::default()
        };
        assert!(!manual_off.saver_on(true));
    }

    #[test]
    fn frame_cap_and_battery_saver_round_trip_and_clamp() {
        let s = Settings {
            frame_cap: 2,
            battery_saver: true,
            auto_battery_saver: false,
            ..Settings::default()
        };
        let back = Settings::from_text(&s.to_text());
        assert_eq!(
            (back.frame_cap, back.battery_saver, back.auto_battery_saver),
            (2, true, false)
        );
        assert_eq!(Settings::from_text("frame_cap = 9").clamped().frame_cap, 9);
    }

    #[test]
    fn snappy_feel_is_on_by_default_and_round_trips() {
        assert!(Settings::default().snappy_feel);
        let off = Settings {
            snappy_feel: false,
            ..Settings::default()
        };
        assert!(!Settings::from_text(&off.to_text()).snappy_feel);
    }

    #[test]
    fn crisp_stop_is_on_by_default_and_round_trips() {
        assert!(Settings::default().crisp_stop);
        let off = Settings {
            crisp_stop: false,
            ..Settings::default()
        };
        assert!(!Settings::from_text(&off.to_text()).crisp_stop);
    }

    #[test]
    fn enchant_look_is_on_by_default_and_round_trips() {
        let d = Settings::default();
        assert!(d.enchant_outline && d.enchant_glint);
        let off = Settings {
            enchant_outline: false,
            enchant_glint: true,
            ..Settings::default()
        };
        let back = Settings::from_text(&off.to_text());
        assert!(!back.enchant_outline && back.enchant_glint);
    }

    #[test]
    fn slash_trail_is_on_by_default_and_round_trips() {
        assert!(Settings::default().slash_trail);
        let off = Settings {
            slash_trail: false,
            ..Settings::default()
        };
        assert!(!Settings::from_text(&off.to_text()).slash_trail);
    }

    #[test]
    fn pickup_icons_round_trip_and_stay_in_range() {
        assert_eq!(Settings::default().pickup_icons, 64);
        let low = Settings {
            pickup_icons: 16,
            ..Settings::default()
        };
        assert_eq!(Settings::from_text(&low.to_text()).pickup_icons, 16);
        assert_eq!(Settings::from_text("pickup_icons = 200").pickup_icons, 64);
    }

    #[test]
    fn roman_numerals_are_on_by_default_and_round_trip() {
        assert!(Settings::default().roman_numerals);
        let off = Settings {
            roman_numerals: false,
            ..Settings::default()
        };
        assert!(!Settings::from_text(&off.to_text()).roman_numerals);
    }

    #[test]
    fn camera_feel_settings_round_trip_and_clamp() {
        let d = Settings::default();
        assert!(d.fov_effects && d.shake_strength == 1.0 && d.bob_amount == 1.0);
        let s = Settings {
            fov_effects: false,
            shake_strength: 0.5,
            bob_amount: 1.25,
            ..Settings::default()
        };
        let back = Settings::from_text(&s.to_text());
        assert!(!back.fov_effects && back.shake_strength == 0.5 && back.bob_amount == 1.25);
        let wild = Settings::from_text("shake_strength = 40\nbob_amount = -3\n");
        assert_eq!((wild.shake_strength, wild.bob_amount), (1.5, 0.25));
    }

    #[test]
    fn screen_shake_is_on_by_default_and_round_trips() {
        assert!(Settings::default().screen_shake);
        let off = Settings {
            screen_shake: false,
            ..Settings::default()
        };
        assert!(!Settings::from_text(&off.to_text()).screen_shake);
        assert!(Settings::from_text(&Settings::default().to_text()).screen_shake);
    }
}

#[cfg(test)]
mod perf_env_tests {
    use super::*;

    #[test]
    fn defaults_set_no_variables_and_each_switch_maps_to_one() {
        assert!(Settings::default().perf_env().is_empty());
        let s = Settings {
            godrays: 0,
            sky_half: true,
            ground_blend: false,
            block_art: false,
            gpu_timer: 2,
            worker_threads: 6,
            ..Settings::default()
        };
        let env = s.perf_env();
        for name in [
            "TERRANE_GODRAYS",
            "TERRANE_SKY_HALF",
            "TERRANE_BLEND",
            "TERRANE_BLOCK_ART",
            "TERRANE_GPU_TIME",
            "TERRANE_MESH_THREADS",
        ] {
            assert!(env.iter().any(|(n, _)| *n == name), "{name} missing");
        }
        let round = Settings::from_text(&s.to_text());
        assert_eq!(round.godrays, 0);
        assert!(round.sky_half && !round.ground_blend && !round.block_art);
        assert_eq!(round.gpu_timer, 2);
    }
}
