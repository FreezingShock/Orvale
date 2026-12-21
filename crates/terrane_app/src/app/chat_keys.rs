//! The chat's keys and commands: T and / open the box, the keys edit the line, Enter runs it, and the
//! commands act on the world. The drawing is in `crate::chat`; the rules are in `terrane_core`.
use super::{pins_for, weather, App};
use crate::chat::Chat;
use crate::menu::plate;
use glam::Vec3;
use orvale_core::{
    commands::{self, Action},
    theme,
};
use terrane_core::chat::Kind;

/// Seconds between samples of the top right readout: four a second.
const READOUT_INTERVAL: f32 = 0.25;
use terrane_core::command;
use terrane_core::coord;
use terrane_core::player::EYE_HEIGHT;
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

/// A saved feet position as the f64 numbers `terrane_core::coord` works in.
fn f32s(p: [f32; 3]) -> [f64; 3] {
    [p[0] as f64, p[1] as f64, p[2] as f64]
}

/// A position as the chat shows it: three whole-ish numbers.
fn spot(p: [f32; 3]) -> String {
    let [x, y, z] = f32s(p);
    format!("{} {} {}", coord::tidy(x), coord::tidy(y), coord::tidy(z))
}

/// A glam vector as the plain numbers `terrane_core::coord` works in.
fn plain(v: Vec3) -> [f64; 3] {
    [v.x as f64, v.y as f64, v.z as f64]
}

/// Every overlay drawn in the chat frame's egui pass: the corner readouts, the time panel, the buttons, the minimap,
/// the chat box, the toasts, the biome entry card, the hotbar and the Pack. They all sit in that one pass, which
/// `chat_frame` returns from before drawing when this is false. A clean capture (TERRANE_CAPTURE_CLEAN) never draws
/// them, and neither does an open game menu.
#[cfg(test)]
pub(crate) const OVERLAY_LAYERS: [&str; 10] = [
    "readout",
    "time panel",
    "buttons",
    "minimap",
    "chat",
    "toasts",
    "biome card",
    "hotbar",
    "pack",
    "sidebar",
];

/// True when the overlay pass runs this frame.
pub(crate) fn overlays_shown(menu_open: bool, clean: bool) -> bool {
    !menu_open && !clean
}

#[cfg(test)]
mod overlay_tests {
    use super::*;

    #[test]
    fn a_clean_capture_draws_no_overlay_layer() {
        for menu_open in [false, true] {
            assert!(
                !overlays_shown(menu_open, true),
                "clean capture drew an overlay (menu_open={menu_open})"
            );
        }
        assert_eq!(
            OVERLAY_LAYERS.len(),
            10,
            "a new overlay layer must be listed here and gated in the same pass"
        );
    }

    #[test]
    fn an_ordinary_frame_draws_the_overlays_unless_a_menu_is_open() {
        assert!(overlays_shown(false, false));
        assert!(!overlays_shown(true, false));
    }
}

impl App {
    /// The chat gets each key press before the game does. Returns true when the chat took it, so the game
    /// must not. Releases always go to the game, so a key held when the box opened is let go properly.
    pub(super) fn chat_key(&mut self, event: &KeyEvent) -> bool {
        if event.state != ElementState::Pressed {
            return false;
        }
        // A capture run is a fixed shot. Keys pressed at the machine during it (the window can take focus
        // while hidden) must not reach the box or the game, or the shot changes. Take them and do nothing.
        if self.capture.is_some() {
            return true;
        }
        if !self.chat.open {
            // T starts an empty line; / starts one with the slash already in it. Not while the menus are open,
            // and not on the held-key repeat.
            if self.game.menu_open() || event.repeat {
                return false;
            }
            // The chat binds (T and / by default) are read from the settings, by physical key.
            let PhysicalKey::Code(code) = event.physical_key else {
                return false;
            };
            let mods = crate::keys::Mods::from_keys(&self.input.keys);
            return match self.input.map.key_action(code, mods) {
                Some(crate::keys::Action::Chat) => {
                    self.open_chat("");
                    true
                }
                Some(crate::keys::Action::ChatCommand) => {
                    self.open_chat("/");
                    true
                }
                _ => false,
            };
        }
        match event.physical_key {
            PhysicalKey::Code(KeyCode::Escape) => self.close_chat(),
            PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => self.send_chat(),
            PhysicalKey::Code(KeyCode::Tab) => {
                let suggestions = self.chat.suggestions();
                if let Some(s) = suggestions.get(self.chat.typing.selected) {
                    let insert = s.insert.clone();
                    self.chat.typing.accept(&insert);
                }
            }
            PhysicalKey::Code(KeyCode::ArrowUp) => {
                let rows = self.chat.suggestions().len();
                if rows == 0 {
                    self.chat.typing.history_up();
                } else {
                    self.chat.typing.move_selection(-1, rows);
                }
            }
            PhysicalKey::Code(KeyCode::ArrowDown) => {
                let rows = self.chat.suggestions().len();
                if rows == 0 {
                    self.chat.typing.history_down();
                } else {
                    self.chat.typing.move_selection(1, rows);
                }
            }
            PhysicalKey::Code(KeyCode::Backspace) => self.chat.typing.backspace(),
            _ => {
                // Typed characters. Control characters (Enter, Tab, Escape) are dropped by the box.
                if let Some(text) = event.text.as_deref() {
                    self.chat.typing.type_text(text);
                }
            }
        }
        true
    }

    /// Open the box with `prefill` in it, and let go of the mouse so it can be used.
    pub(super) fn open_chat(&mut self, prefill: &str) {
        self.chat.open = true;
        self.chat.typing.open(prefill);
        self.grab(false);
        self.play_event(orvale_core::sound::Event::ChatOpen);
    }

    /// Close the box without running anything, and take the mouse back for looking around.
    pub(super) fn close_chat(&mut self) {
        self.chat.open = false;
        if !self.game.menu_open() {
            self.grab(true);
        }
    }

    /// Enter: run the line and close the box.
    pub(super) fn send_chat(&mut self) {
        let line = self.chat.typing.submit();
        self.close_chat();
        if let Some(line) = line {
            self.run_chat_line(&line);
        }
    }

    /// Run one line the player sent. A plain line is said as the player's own. A line with a slash is a
    /// command: it is echoed, then either acted on or answered with the error.
    fn run_chat_line(&mut self, line: &str) {
        let now = self.wave_clock();
        if !line.starts_with('/') {
            self.chat.log.push(Kind::Player, line, now);
            return;
        }
        let parsed = commands::parse_line(line);
        if matches!(parsed, Err(command::Error::Empty)) {
            // A bare slash is not a command to answer. The box just closes.
            return;
        }
        self.chat.log.push(Kind::Command, line, now);
        match parsed {
            Ok(action) if action.needs_cheats() && !self.settings.cheats => {
                self.chat.log.push(Kind::Error, commands::CHEATS_OFF, now);
                self.play_event(orvale_core::sound::Event::CommandError);
            }
            Ok(action) => {
                self.run_action(action, now);
                self.play_event(orvale_core::sound::Event::CommandOk);
            }
            Err(e) => {
                self.chat.log.push(Kind::Error, e.message(), now);
                self.play_event(orvale_core::sound::Event::CommandError);
            }
        }
    }

    /// Makes `feet` this world's home point: saved with the world (not when headless or read-only), and said in chat.
    fn set_home(&mut self, feet: [f32; 3], now: f32) {
        // A capture or a scripted run writes nothing, and neither does a world a newer Orvale saved.
        let written = if self.headless() || !self.save.writable() {
            Ok(())
        } else {
            orvale_core::save::home::write(crate::seed::saves_dir(), self.seed, feet)
        };
        self.home = Some(feet);
        self.refresh_builtin_waypoints();
        match written {
            Ok(()) => self.say(now, format!("Home set at {}.", spot(feet))),
            Err(e) => self.chat.log.push(
                Kind::Error,
                format!("Home is set for this visit, but could not be saved ({e})."),
                now,
            ),
        }
    }

    /// Acts on a pick from the fullscreen map's right-click menu. A teleport lands on the map's surface there.
    fn map_pick(&mut self, pick: crate::map::draw::MapPick, now: f32) {
        use crate::map::draw::MapPick;
        use terrane_core::coord::Coord;
        match pick {
            MapPick::Teleport([x, z]) => {
                let (bx, bz) = (x.floor() as i32, z.floor() as i32);
                let feet_y = self.player.body.feet[1];
                let y = self
                    .map
                    .surface_at(bx, bz)
                    .map_or(feet_y, |s| (s + 1) as f32);
                self.run_action(
                    Action::Teleport([
                        Coord::Absolute(f64::from(bx) + 0.5),
                        Coord::Absolute(f64::from(y)),
                        Coord::Absolute(f64::from(bz) + 0.5),
                    ]),
                    now,
                );
            }
            MapPick::SetHome([x, z]) => {
                let (bx, bz) = (x.floor() as i32, z.floor() as i32);
                let feet_y = self.player.body.feet[1];
                let y = self
                    .map
                    .surface_at(bx, bz)
                    .map_or(feet_y, |s| (s + 1) as f32);
                self.set_home([bx as f32 + 0.5, y, bz as f32 + 0.5], now);
            }
        }
    }

    fn run_action(&mut self, action: Action, now: f32) {
        match action {
            Action::GameMode(mode) => {
                // The change is written to the chat by `chat_frame`, which reads the mode's change log, so
                // the switcher's changes and this command's share one line format.
                if self.mode.mode() == mode {
                    self.say(now, format!("Already in {} mode.", mode.name()));
                } else {
                    self.set_mode(mode);
                }
            }
            Action::Teleport(coords) => {
                // Minecraft's rule: the target is where the feet go. Plain numbers and `~` count from the
                // feet, and `^` reads along the view from the feet too (Minecraft's default anchor).
                let (forward, right, up) = self.player.basis();
                let feet = self.player.body.feet;
                let [x, y, z] = coord::resolve(
                    coords,
                    [feet[0] as f64, feet[1] as f64, feet[2] as f64],
                    plain(forward),
                    plain(right),
                    plain(up),
                );
                // The world border stops a teleport at its edge, and the message says where the player landed.
                // Only a target past the edge is changed, so an inside target keeps its exact numbers.
                let [cx, cz] = crate::worker::world_limit().clamp_xz(x as f32, z as f32);
                let edge = cx != x as f32 || cz != z as f32;
                let (lx, lz) = if edge {
                    (f64::from(cx), f64::from(cz))
                } else {
                    (x, z)
                };
                self.move_feet([lx, y, lz]);
                self.say(
                    now,
                    format!(
                        "Teleported to {} {} {}.{}",
                        coord::tidy(lx),
                        coord::tidy(y),
                        coord::tidy(lz),
                        if edge {
                            " The world border stopped you there."
                        } else {
                            ""
                        }
                    ),
                );
            }
            Action::Home => match self.home {
                Some(home) => {
                    self.move_feet(f32s(home));
                    self.say(now, format!("Home, at {}.", spot(home)));
                }
                None => self.say(
                    now,
                    "No home is set in this world yet. Stand where you want it and type /sethome.",
                ),
            },
            Action::SetHome => {
                let feet = self.player.body.feet;
                self.set_home(feet, now);
            }
            Action::Back => match self.back {
                Some(target) => {
                    // Moving sets `back` to where the player was, so a second /back returns again.
                    self.move_feet(f32s(target));
                    self.say(now, format!("Back at {}.", spot(target)));
                }
                None => self.say(now, "Nowhere to go back to yet."),
            },
            Action::Spawn => {
                let ground = self.terrain.plan.landmarks[0].ground;
                let at = orvale_core::village::plaza_centre(&self.terrain.plan);
                let (eye, yaw, pitch) = orvale_core::village::spawn_view(at, ground);
                self.back = Some(self.player.body.feet);
                self.player.yaw = yaw;
                self.player.pitch = pitch;
                self.place_eye(Vec3::new(eye[0], eye[1], eye[2]));
                self.say(now, "Teleported to the spawn.");
            }
            Action::Give {
                item,
                count,
                prefix,
            } => {
                let given = match prefix {
                    Some(p) => self.give_prefixed(&item, count, &p),
                    None => self.give_material(&item, count),
                };
                match given {
                    Ok(name) => self.say(now, format!("Gave {count} {name}.")),
                    Err(e) => self.chat.log.push(Kind::Error, e, now),
                }
            }
            Action::Enchant { enchant, level } => match self.enchant_held(&enchant, level) {
                Ok(line) => self.say(now, line),
                Err(e) => self.chat.log.push(Kind::Error, e, now),
            },
            Action::Structure { name, verb } => self.structure_command(&name, verb, now),
            Action::ClearEnchants => match self.enchant_held("", Some(0)) {
                Ok(line) => self.say(now, line),
                Err(e) => self.chat.log.push(Kind::Error, e, now),
            },
            Action::Attribute { op, stat, amount } => {
                let line = orvale_core::cheats::attribute(&mut self.profile, op, stat, amount);
                self.say(now, line);
            }
            Action::AttributeList => {
                for line in orvale_core::cheats::attribute_list(&self.profile) {
                    self.say(now, line);
                }
            }
            Action::Skill { op, skill, amount } => {
                match orvale_core::cheats::skill(&mut self.profile, op, &skill, amount) {
                    Ok(line) => self.say(now, line),
                    Err(e) => self.chat.log.push(Kind::Error, e, now),
                }
            }
            Action::Level { op, amount } => {
                let line = orvale_core::cheats::level(&mut self.profile, op, amount);
                self.say(now, line);
            }
            Action::XpLevel(level) => {
                self.profile.xp.total = orvale_core::gameplay::xp::total_for(level);
                self.say(now, format!("XP level set to {level}."));
            }
            Action::SacksLevel(level) => {
                self.profile.sacks.set_boost(level);
                self.say(
                    now,
                    if level == 0 {
                        "Sacks back to their earned levels.".to_string()
                    } else {
                        format!("Every sack is now at least level {level}.")
                    },
                );
            }
            Action::Summon { kind, count, level } => {
                match self.summon_creatures(&kind, count, level) {
                    Ok(n) => self.say(now, format!("Summoned {n} {kind}.")),
                    Err(e) => self.chat.log.push(Kind::Error, e, now),
                }
            }
            Action::Speed(None) => {
                let s = coord::tidy(f64::from(self.cheat_speed));
                self.say(now, format!("Running speed is {s}x."));
            }
            Action::Speed(Some(m)) => {
                self.cheat_speed = m as f32;
                self.say(now, format!("Running speed set to {}x.", coord::tidy(m)));
            }
            Action::Clear => {
                let n = self.profile.inventory.clear_all();
                self.say(now, format!("Cleared {n} items from your inventory."));
            }
            Action::ShowSeed => {
                let seed = self.seed;
                self.say(now, format!("The world seed is {seed}."));
            }
            Action::SetSeed(seed) => {
                self.set_seed(seed);
                self.say(
                    now,
                    format!("Seed set to {seed}. You are back at the spawn."),
                );
            }
            Action::Say(lines) => {
                for line in lines {
                    self.say(now, line);
                }
            }
            Action::Highlight { crop, rgb } => {
                let (on, _) = orvale_core::highlight::toggle(&crop, rgb);
                crate::highlight::set(orvale_core::highlight::props(
                    &orvale_core::highlight::combined(),
                ));
                let line = match on {
                    None => format!("No crop called {crop}."),
                    Some(_) if crop == "off" => "Highlights off.".to_string(),
                    Some(true) => format!("Highlighting {crop}."),
                    Some(false) => format!("{crop} highlight off."),
                };
                self.say(now, line);
            }
            Action::ShowTime => {
                let r = self.time_reading();
                self.say(now, format!("It is {r}."));
            }
            Action::SkipToHour(hour) => {
                self.sky.time.skip_to_hour(hour);
                let r = self.time_reading();
                self.say(now, format!("Time set: {r}."));
            }
            Action::SkipDay => {
                self.sky.time.days += 1.0;
                let r = self.time_reading();
                self.say(now, format!("A day passes: {r}."));
            }
            Action::Season { season, day } => {
                let cal = self.sky.cal;
                self.sky.time.set_season_day(&cal, season, day);
                let r = self.time_reading();
                self.say(now, format!("Season set: {r}."));
            }
            Action::Weather { kind, hours } => {
                let until = hours.map(|h| self.sky.time.days + h as f64 / 24.0);
                match kind.as_deref() {
                    None => {}
                    Some("auto") => self.weather.forced = None,
                    Some(w) => {
                        self.weather.forced = weather::Forced::from_word(w).map(|f| (f, until));
                    }
                }
                let r = self.weather.reading();
                self.say(now, format!("{r}."));
            }
        }
    }

    /// Moves the player so its feet stand at `feet`, and remembers where it was for `/back`.
    fn move_feet(&mut self, feet: [f64; 3]) {
        self.back = Some(self.player.body.feet);
        let eye = Vec3::new(feet[0] as f32, feet[1] as f32 + EYE_HEIGHT, feet[2] as f32);
        self.place_eye(eye);
    }

    /// Puts the eye at `eye` and tells the world where the camera is now, so the chunks around it load first.
    fn place_eye(&mut self, eye: Vec3) {
        // The world border holds teleports too: a target past it lands on the edge.
        let [x, z] = crate::worker::world_limit().clamp_xz(eye.x, eye.z);
        let eye = Vec3::new(x, eye.y, z);
        self.player.set_eye(eye);
        self.spawn_settle = false;
        self.sent_centre = [i32::MAX; 3];
        let _ = self.to_world.send(crate::worker::Cmd::Camera([
            eye.x.floor() as i32,
            eye.y.floor() as i32,
            eye.z.floor() as i32,
        ]));
    }

    /// `/admin structure <name> [visit|save|reset]`.
    fn structure_command(
        &mut self,
        name: &str,
        verb: orvale_core::commands::StructureVerb,
        now: f32,
    ) {
        use orvale_core::commands::StructureVerb;
        use orvale_core::{character_hall as hall, structure};
        if name != hall::NAME {
            self.chat
                .log
                .push(Kind::Error, format!("No structure called {name}."), now);
            return;
        }
        match verb {
            StructureVerb::Visit => {
                // Creative mode and flight: the structure is edited with the ordinary block tools.
                self.set_mode(orvale_core::mode::GameMode::Creative);
                if !self.player.flying() {
                    self.player.toggle_fly();
                }
                let at = hall::visit_spot();
                self.move_feet([f64::from(at[0]), f64::from(at[1]), f64::from(at[2])]);
                self.say(
                    now,
                    "In the character hall (creative, flying). Build with the normal tools, then /admin structure character_select export. /back returns. Changes here are never kept in your world.",
                );
            }
            StructureVerb::Export => {
                let (extras, what) = structure::encode_extras(
                    hall::bounds(),
                    &self.sign_texts,
                    &self.hud.banner_designs,
                    &self.hud.containers,
                );
                let _ = self
                    .to_world
                    .send(crate::worker::Cmd::SaveStructure(name.to_string(), extras));
                self.say(now, format!("Exporting the hall with {what}…"));
            }
            StructureVerb::Folder => {
                if let Some(file) = structure::find(crate::seed::saves_dir(), name) {
                    reveal(&file);
                    self.say(now, "Showing the exported hall in your file manager.");
                } else {
                    self.chat.log.push(
                        Kind::Error,
                        "No exported hall yet. Run /admin structure character_select export first.",
                        now,
                    );
                }
            }
            StructureVerb::Reset => {
                // Both names go, so an old export cannot come back after the reset.
                let _ =
                    std::fs::remove_file(structure::legacy_path(crate::seed::saves_dir(), name));
                let file = structure::path(crate::seed::saves_dir(), name);
                match std::fs::remove_file(&file) {
                    Ok(()) => self.say(
                        now,
                        "Deleted the exported hall. The built-in hall is used from the next launch.",
                    ),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        self.say(now, "No exported hall; the built-in one is already in use.")
                    }
                    Err(e) => self.chat.log.push(
                        Kind::Error,
                        format!("Could not delete {}: {e}", file.display()),
                        now,
                    ),
                }
            }
        }
    }

    pub(super) fn say(&mut self, now: f32, text: impl Into<String>) {
        self.chat.log.push(Kind::System, text, now);
    }

    /// The chat's frame: draw it over the world when the menus are closed. The menus draw their own frame.
    /// One sample of the top right readout, read from the app's state: where the player is, what the aim meets,
    /// and how the frame and the renderer went. Called about four times a second (see `readout_shown`).
    fn sample_readout(&self) -> crate::hud::readout::Info {
        use crate::hud::readout::{self, Target};
        let (draws, chunks_drawn) = self
            .gpu
            .as_ref()
            .map_or((0, 0), |g| (g.calls, g.pool.chunks.len()));
        let target = self.aimed.as_ref().map(|a| Target {
            cell: a.block,
            id: a.id,
            // The catalogue gives the namespaced id and the kind, such as "orvale:gold_leaf (block)".
            name: orvale_core::blocks::def(a.id).map_or_else(
                || format!("unknown (id {})", a.id),
                |d| {
                    orvale_core::catalog::describe(d.name)
                        .unwrap_or_else(|| format!("{} (id {})", d.name, a.id))
                },
            ),
        });
        readout::Info {
            feet: self.player.body.feet,
            vel: self.player.body.vel,
            yaw: self.player.yaw,
            pitch: self.player.pitch,
            state: readout::state(
                self.player.body.fly,
                self.player.body.in_water,
                self.player.body.on_ground,
            ),
            mode: self.mode.mode().name(),
            season: orvale_core::seasons::season_name(&self.sky.time),
            clock: {
                let (clock, ampm) = orvale_core::seasons::clock(self.sky.time.hour());
                format!("{clock} {ampm}")
            },
            seed: self.seed,
            target,
            draws,
            chunks_drawn,
            triangles_m: self.triangles as f32 / 1e6,
            view_chunks: self.settings.view_distance,
            worker_threads: self.settings.worker_threads,
            version: orvale_core::version::label(),
            biome: self.world_stats.biome.map(orvale_core::biome_names::name),
            memory: self.world_stats.memory,
            queued: self.world_stats.queued,
            ram: self.world_stats.ram,
            budget_mb: crate::memory::memory_mb_from_env(),
            gpu_timer: self.gpu.as_ref().is_some_and(|g| g.timer.is_some()),
            gpu_ms: self
                .gpu
                .as_ref()
                .and_then(|g| g.timer.as_ref())
                .and_then(|t| t.last_ms()),
            daylight: self.sky.time.daylight(&self.sky.cal),
            chunks_loaded: self.world_stats.chunks,
            cores: std::thread::available_parallelism().map_or(0, |n| n.get()),
            mesh_threads: crate::mesher::threads(),
            adapter: crate::startup::adapter(),
            backend: crate::startup::backend(),
        }
    }

    pub(super) fn chat_frame(&mut self) {
        let __pre = std::time::Instant::now();
        let now = self.wave_clock();
        // Mode changes from any source (/gamemode, the G switcher) become system lines, in order.
        for change in self.take_mode_events() {
            self.say(now, change.message());
        }
        // A clean capture (the launcher's panorama bake) draws no overlay at all. See `overlays_shown`.
        if !overlays_shown(self.game.menu_open(), self.capture_clean()) {
            return;
        }
        // Capture runs show the settled box, with no open motion.
        let instant = self.capture.is_some();
        let scale = self.settings.gui_scale;
        // The G mode switcher draws in the same egui frame (see `switcher::show`).
        let switcher = self.switcher.view(self.mode.mode(), self.switcher_force());
        let fps_on = self.fps_shown();
        // The top right readout is sampled four times a second. The text is laid out from the last sample.
        // A capture samples every frame, so the picture shows the frame it was taken from.
        if self.capture.is_some() || now >= self.readout_next {
            self.readout_next = now + READOUT_INTERVAL;
            self.readout_shown = self.sample_readout();
            self.fps.refresh_stats();
            self.readout_layout
                .build(self.fps.preset, &self.readout_shown, &self.fps);
        } else if self.fps.expanded() && self.readout_layout.built_for != self.fps.preset {
            // F3 was pressed between samples: build the new preset's rows now, so it opens at once.
            self.fps.refresh_stats();
            self.readout_layout
                .build(self.fps.preset, &self.readout_shown, &self.fps);
        }
        let readout = &self.readout_shown;
        self.fps.animate(now);
        self.readout_layout
            .step(now, self.fps.reveal.linear() == 0.0, instant);
        // The block info panel reads the aim only while the world has the screen: no menu, Pack, chat or F1.
        let free =
            !self.game.menu_open() && !self.hud.pack_open && !self.chat.open && !self.hud.hidden;
        let aimed = self.aimed.filter(|_| free).map(|a| (a.id, a.name));
        let held = orvale_core::breaking::held(
            self.profile.hotbar.selected_stack(&self.profile.inventory),
        );
        if self.capture.is_none() {
            self.game.block_aimed(aimed, (held.class, held.tier), now);
        }
        let sign_box = self.sign_box();
        let garden_locked = self.garden_locked();
        let Some(gpu) = self.gpu.as_mut() else { return };
        let chat: &Chat = &self.chat;
        let glass = gpu.glass_ok;
        // The toasts share this egui pass: a second `run` in one frame sends its font uploads to the wrong pass.
        let toasts = &self.toasts;
        // Toasts never cover an open menu, the Pack or an unlock card: they wait out of sight (the chat keeps the
        // details) and show again once the screen is clear.
        let toasts_hidden = self.game.menu_open() || self.hud.pack_open;
        // The gateway wheel, the walk-through wash and the snap's flash share this pass too.
        let gate = &self.gateway;
        let gate_slots = if gate.shown > 0.01 {
            Self::gateway_slots(self.travel.inside.is_some(), garden_locked)
        } else {
            Vec::new()
        };
        let gate_wash = gate
            .wash
            .map(|(_, rgb)| (rgb, gate.wash_alpha()))
            .unwrap_or(([0; 3], 0.0));
        let gate_flash = gate.flash();
        let gate_look = crate::radial_wheel::Look {
            plate: theme::NIGHT,
            rule: theme::STROKE,
            text: theme::CREAM,
            muted: theme::MUTED,
            accent: theme::EMBER,
        };
        let fps = &self.fps;
        let layout = &self.readout_layout;
        let title = &self.item_title;
        let gain_now = self.started.elapsed().as_secs_f32();
        let gain_rows: Vec<(_, _, u32, f32, f32)> = self
            .hud
            .gains
            .show(gain_now)
            .into_iter()
            .filter_map(|(g, strength)| {
                let key = orvale_core::gameplay::sack::static_key(&g.key)?;
                let stack = orvale_core::gameplay::inventory::Stack::Material { key, count: 1 };
                let rarity = orvale_core::gameplay::rarity::of(&stack).colour();
                Some((
                    stack,
                    rarity,
                    g.shown(gain_now),
                    strength,
                    (1.0 - (gain_now - g.last) / 0.18).clamp(0.0, 1.0),
                ))
            })
            .collect();
        let gain_look = crate::hud::gain_feed::Look { size: 18.0 };
        let title_look = crate::hud::item_title::Look {
            text: theme::CREAM,
            accent: theme::GLOW,
            size: 18.0,
        };
        // The FPS counter's colours and type sizes, from the game's look (the counter itself names none).
        let fps_look = crate::hud::fps::Look {
            numeral: theme::GLOW,
            accent: theme::EMBER,
            muted: theme::MUTED,
            faint: theme::FAINT,
            // The graph's bars: a moss green, the sunset gold, and a warm red that stays clear of the sky's colours.
            good: theme::RARITY_UNCOMMON,
            slow: theme::EMBER,
            hitch: [0xE2, 0x6B, 0x5C],
            numeral_size: 16.0,
            label_size: 15.0,
        };
        let sky = &mut self.sky;
        // What the info sidebar reads from the sky and the weather (see `Game::info_side_ui`).
        let side_feed = {
            let (sun_up, turn_minutes) = sky.sun_turn();
            crate::game::HudFeed {
                season: sky.time.season(&sky.cal),
                sun_up,
                turn_minutes,
                rain: self.weather.rain(),
                snow: self.weather.snow(),
                overcast: self.weather.overcast(),
                wind: self.weather.wind().1,
                // A dimension is no biome of the world: the row stays empty there.
                biome: self
                    .world_stats
                    .biome
                    .filter(|_| self.travel.inside.is_none()),
                moon_phase: sky.time.moon_phase(&sky.cal) as f32,
                season_days_left: sky
                    .cal
                    .season_days
                    .saturating_sub(sky.time.day_of_season(&sky.cal)),
                place: {
                    let f = self.player.body.feet;
                    self.waypoints
                        .all()
                        .iter()
                        .map(|w| (w, (w.at[0] - f[0]).hypot(w.at[2] - f[2])))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(w, _)| crate::game::HudPlace {
                            name: w.name.clone(),
                            dx: w.at[0] - f[0],
                            dz: w.at[2] - f[2],
                        })
                },
                bed_blocks: self.bed_spawn.map(|b| {
                    let f = self.player.body.feet;
                    let d = [b.feet[0] - f[0], b.feet[1] - f[1], b.feet[2] - f[2]];
                    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
                }),
            }
        };
        let mut side_col = egui::Rect::NOTHING;
        let bind_text = |action| {
            self.input
                .map
                .bind(action)
                .map_or_else(|| "no key".to_string(), |b| b.label())
        };
        let map_key = bind_text(crate::keys::Action::Map);
        let hub_key = bind_text(crate::keys::Action::Hub);
        let pack_key = bind_text(crate::keys::Action::Pack);
        let mode_key = bind_text(crate::keys::Action::Mode);
        let conjure_key = bind_text(crate::keys::Action::Gateway);
        let mode_glyph = orvale_core::glyphs::mode_code(self.mode.mode().key());
        self.hud.hub_key.clone_from(&hub_key);
        self.hud.pack_key.clone_from(&pack_key);
        // The HUD (hotbar, Pack, crafting) joins this pass too, so a second `run` never happens in one frame.
        // Spectator has no hotbar: the bar is hidden, and only the Pack (closed there) would draw its own row.
        let hud_on = !self.hud.hidden && self.mode.mode().shows_body();
        let creative_mode = self.mode.mode().is_creative();
        // While the Pack is open the hotbar is drawn under the glass, so the blur takes it with the world. The
        // under layer is laid out here and painted before the glass pass (see `Gpu::draw`).
        let under =
            glass && self.hud.pack_open && !self.hud.hidden && self.mode.mode().shows_body();
        self.hud.under_glass = under;
        if under {
            let size = [gpu.config.width, gpu.config.height];
            let ppp = gpu.window.scale_factor() as f32;
            let profile = &self.profile;
            gpu.under.run(size, ppp, |ctx| {
                ctx.set_zoom_factor(scale);
                crate::hud::hotbar_under(ctx, profile);
            });
        } else {
            gpu.under.clear();
        }
        // With the Pack open, the hotbar sits inside the Pack's bottom row, so the item title would land on the
        // Pack's edge. The Pack already marks the selected slot, so the title is held back while it is open.
        let title_on = !self.hud.pack_open;
        let hud = &mut self.hud;
        let profile = &mut self.profile;
        let game = &*self.game;
        let line = &self.buttons;
        let crowd_overlay = &self.crowd_overlay;
        let villager_bubbles = &self.villager_bubbles;
        let sign_draws = &self.sign_draws;
        let line_t = crate::app::clock_at(self.started, self.sim_clock);
        let ui_shown = self.ui_shown.linear();
        let line_show = hud_on || self.capture.is_some();
        let mut hud_click = None;
        // The world map: the player's place and facing, the light of the hour, and the words on its bars.
        let map = &mut self.map;
        let map_style = map_style();
        let forward = self.player.forward();
        let feet = self.player.body.feet;
        let map_pins = pins_for(&self.waypoints);
        let map_markers = [crate::map::draw::Marker {
            x: feet[0],
            z: feet[2],
            heading: crate::map::draw::heading(forward.x, forward.z),
            kind: crate::map::draw::MarkerKind::Player,
            color: plate::col(theme::EMBER, 1.0),
        }];
        let sun = sky.time.sun_dir(&sky.cal)[1];
        let map_light = terrane_core::map::daylight(
            sun,
            terrane_core::noise::smoothstep(-0.1, 0.05, sun)
                * (1.0 - terrane_core::noise::smoothstep(0.05, 0.35, sun)),
        );
        let map_biome = readout.biome.unwrap_or("Unknown");
        let mut map_out = crate::map::draw::FullOut::default();
        // The minimap: with the HUD, but not under the Pack or the fullscreen map.
        let mini_on = hud_on && self.settings.minimap && title_on;
        let side_on = hud_on && self.settings.info_side && title_on;
        let mini_frame = crate::map::draw::Frame::from_index(self.settings.minimap_shape);
        let (mini_size, mini_span, mini_rotate) = (
            f32::from(self.settings.minimap_size),
            f32::from(self.settings.minimap_span),
            self.settings.minimap_rotate,
        );
        crate::gpu_ab::record_ui("p pre", __pre.elapsed().as_secs_f32() * 1e3);
        let hud_t = std::time::Instant::now();
        let mut closure_ms = 0.0f32;
        let mut chat_link: Option<String> = None;
        self.hud_panels = gpu.ui.run(&gpu.window, |ctx| {
            let __c = std::time::Instant::now();
            ctx.set_zoom_factor(scale);
            {
                let __t = std::time::Instant::now();
                map.pump(ctx);
                crate::gpu_ab::record_ui("p map pump", __t.elapsed().as_secs_f32() * 1e3);
            }
            // The map's glass (the right-click menu) is recorded on its own and drawn with the other panels.
            crate::menu::liquid::begin(ctx, glass);
            crate::menu::liquid::clear_layer(ctx);
            let dt = ctx.input(|i| i.stable_dt).min(0.1);
            let mini_grow = map.step_mini(dt, mini_on && !map.full.open);
            if map.full.open || map.full.anim > 0.0 {
                let explored = map.explored();
                let info = crate::map::draw::FullInfo {
                    player: feet,
                    biome: map_biome,
                    explored,
                    key: &map_key,
                    light: map_light,
                    pins: &map_pins,
                };
                map_out = crate::map::draw::fullscreen(ctx, map, &map_style, &info, &map_markers);
            } else if mini_grow > 0.0 {
                let info = crate::map::draw::MiniInfo {
                    player: feet,
                    biome: map_biome,
                    light: map_light,
                    frame: mini_frame,
                    size: (mini_size * terrane_ui::motion::out_cubic(mini_grow)).max(1.0),
                    span: mini_span,
                    rotate: mini_rotate,
                    pins: &map_pins,
                };
                // The minimap's glass slides up with its plate on the hide move.
                crate::menu::liquid::set_slide(
                    ctx,
                    crate::hud::hide::glass_offset(
                        ctx.content_rect(),
                        egui::vec2(0.0, -1.0),
                        ui_shown,
                    ),
                );
                side_col = crate::map::draw::minimap(ctx, map, &map_style, &info, &map_markers);
                crate::menu::liquid::set_slide(ctx, egui::Vec2::ZERO);
                hud.map_rect = side_col.is_positive().then_some(side_col);
            } else {
                map.hide(0);
                hud.map_rect = None;
            }
            let map_panels = crate::menu::liquid::end(ctx);
            {
                let __t = std::time::Instant::now();
                chat_link = crate::chat::show(ctx, chat, now, instant);
                crate::gpu_ab::record_ui("p chat", __t.elapsed().as_secs_f32() * 1e3);
            }
            {
                let __t = std::time::Instant::now();
                // The walk-through wash and the snap's flash sit under the toasts, so the Thinway's toast reads.
                crate::radial_wheel::wash(ctx, [255, 246, 228], 0.3 * gate_flash);
                crate::radial_wheel::wash(ctx, gate_wash.0, 0.8 * gate_wash.1);
                if !toasts_hidden && !game.tier_card_showing(now) {
                    crate::toast::show(ctx, toasts, now);
                }
                if !gate_slots.is_empty() {
                    crate::radial_wheel::show(
                        ctx,
                        &crate::radial_wheel::View {
                            slots: &gate_slots,
                            shown: gate.shown,
                            hover: gate.wheel.hover,
                            pointer: gate.wheel.pointer,
                            look: gate_look,
                            radius: super::character::WHEEL_RADIUS,
                        },
                    );
                }
                crate::gpu_ab::record_ui("p toast", __t.elapsed().as_secs_f32() * 1e3);
            }
            {
                let __t = std::time::Instant::now();
                game.biome_card_ui(ctx, now);
                crate::gpu_ab::record_ui("p biome card", __t.elapsed().as_secs_f32() * 1e3);
            }
            if side_on && !map.full.open {
                // Without the minimap the sidebar takes the minimap's corner.
                let column = if side_col.is_positive() {
                    side_col
                } else {
                    let screen = ctx.content_rect();
                    egui::Rect::from_min_size(
                        egui::pos2(screen.right() - 16.0 - 200.0, screen.top() + 2.0),
                        egui::vec2(200.0, 0.0),
                    )
                };
                {
                    let __t = std::time::Instant::now();
                    game.info_side_ui(ctx, profile, &side_feed, column, now);
                    crate::gpu_ab::record_ui("p sidebar", __t.elapsed().as_secs_f32() * 1e3);
                }
            }
            {
                let __t = std::time::Instant::now();
                game.block_info_ui(ctx, now);
                crate::gpu_ab::record_ui("p block info", __t.elapsed().as_secs_f32() * 1e3);
            }
            if hud_on && hud.talk.is_some() {
                game.talk_ui(ctx, &*hud);
            }
            {
                let __t = std::time::Instant::now();
                game.tier_card_ui(ctx, now, &hub_key, &*profile);
                crate::gpu_ab::record_ui("p tier card", __t.elapsed().as_secs_f32() * 1e3);
            }
            // The fullscreen map covers the screen, so the corner readouts and the date wait under it.
            let map_open = map.full.open;
            if fps_on && !map_open {
                {
                    let __t = std::time::Instant::now();
                    crate::hud::readout::show(ctx, fps, layout, &fps_look, readout);
                    crate::gpu_ab::record_ui("p readout", __t.elapsed().as_secs_f32() * 1e3);
                }
            } else {
                crate::hud::readout::clear_bottom(ctx);
            }
            // The date and time label and the time panel share the chat's egui pass (one pass per frame).
            if !map_open {
                {
                    let __t = std::time::Instant::now();
                    App::sky_ui(ctx, sky);
                    crate::gpu_ab::record_ui("p sky ui", __t.elapsed().as_secs_f32() * 1e3);
                }
            }
            hud_click = game.hud_buttons(
                ctx,
                hud_on,
                [
                    &map_key,
                    &hub_key,
                    &pack_key,
                    "Esc",
                    &mode_key,
                    &conjure_key,
                    "",
                ],
                mode_glyph,
            );
            if line_show {
                super::character::buttons_ui(ctx, line, &profile.buttons, line_t);
            }
            {
                let __t = std::time::Instant::now();
                crate::crowd::overlay_ui(ctx, line.view_proj, &crowd_overlay.0, &crowd_overlay.1);
                crate::crowd::bubbles_ui(ctx, line.view_proj, villager_bubbles);
                crate::gpu_ab::record_ui("p crowd", __t.elapsed().as_secs_f32() * 1e3);
            }
            {
                let __t = std::time::Instant::now();
                crate::sign_view::world_ui(ctx, line.view_proj, sign_draws);
                crate::gpu_ab::record_ui("p signs", __t.elapsed().as_secs_f32() * 1e3);
            }
            let mut sign_panels = Vec::new();
            if let Some((lines, live, title)) = &sign_box {
                sign_panels = crate::sign_view::editor_ui(ctx, lines, *live, title, line_t, glass);
            }
            // A crit's or a level up's glow at the screen edges, shown even with the HUD hidden.
            if hud.edge_flash > 0.0 {
                crate::hud::edge_glow(
                    ctx,
                    ctx.content_rect(),
                    hud.edge_rgb,
                    hud.edge_flash,
                    hud.edge_add,
                );
            }
            // The HUD's glass (the Pack's sheets and its clear cutout) is recorded on its own, before the switcher
            // starts its own record, and drawn first, so the switcher's panels still come last.
            let mut panels = map_panels;
            if hud_on {
                crate::menu::liquid::begin(ctx, glass);
                crate::menu::liquid::clear_layer(ctx);
                hud.creative_mode = creative_mode;
                hud.shift_held = crate::keys::Mods::from_keys(&self.input.keys).shift;
                // The bottom group (the hotbar and its glass) slides down with the hide move.
                crate::menu::liquid::set_slide(
                    ctx,
                    crate::hud::hide::glass_offset(
                        ctx.content_rect(),
                        egui::vec2(0.0, 1.0),
                        ui_shown,
                    ),
                );
                let hud_show_t = std::time::Instant::now();
                crate::hud::show(
                    ctx,
                    hud,
                    profile,
                    &|ctx, frame, hud, profile| {
                        let t = std::time::Instant::now();
                        let r = game.book(ctx, frame, hud, profile);
                        crate::gpu_ab::record_ui("face book", t.elapsed().as_secs_f32() * 1e3);
                        r
                    },
                    &|ctx, frame, hud, profile| {
                        let t = std::time::Instant::now();
                        let r = game.creative(ctx, frame, hud, profile);
                        crate::gpu_ab::record_ui("face creative", t.elapsed().as_secs_f32() * 1e3);
                        r
                    },
                );
                crate::gpu_ab::record_ui("hud show", hud_show_t.elapsed().as_secs_f32() * 1e3);
                crate::menu::liquid::set_slide(
                    ctx,
                    crate::hud::hide::glass_offset(
                        ctx.content_rect(),
                        egui::vec2(1.0, 0.0),
                        ui_shown,
                    ),
                );
                super::character::buttons_sidebar(ctx, line, &profile.buttons, line_t);
                crate::menu::liquid::set_slide(ctx, egui::Vec2::ZERO);
                if title_on {
                    crate::hud::item_title::show(ctx, title, &title_look);
                    let gain_lines: Vec<crate::hud::gain_feed::Line> = gain_rows
                        .iter()
                        .map(|(stack, rarity, count, strength, fresh)| {
                            crate::hud::gain_feed::Line {
                                icon: crate::hud::model::texture(ctx, stack),
                                rarity: *rarity,
                                count: *count,
                                strength: *strength,
                                fresh: *fresh,
                            }
                        })
                        .collect();
                    crate::hud::gain_feed::show(ctx, &gain_lines, &gain_look);
                }
                if crate::hud::fly_in::enabled() {
                    let screen = ctx.content_rect();
                    hud.fly.show(
                        ctx,
                        gain_now,
                        screen.center(),
                        crate::hud::hotbar_rect(screen),
                        |ctx, stack| crate::hud::model::texture(ctx, stack),
                    );
                }
                panels = crate::menu::liquid::end(ctx);
            } else if line_show {
                // Without the HUD (most capture presets), the sidebar still records its own glass.
                crate::menu::liquid::begin(ctx, glass);
                crate::menu::liquid::clear_layer(ctx);
                super::character::buttons_sidebar(ctx, line, &profile.buttons, line_t);
                panels = crate::menu::liquid::end(ctx);
            }
            // The F1 hide move: the HUD pieces slide toward their own edges (see `hud::hide`).
            crate::hud::hide::apply(ctx, ui_shown);
            panels.extend(super::switcher::show(ctx, &switcher, glass));
            panels.extend(sign_panels);
            closure_ms = __c.elapsed().as_secs_f32() * 1e3;
            panels
        });
        if let Some(path) = chat_link {
            if let Some(key) = path.strip_prefix("recipe:") {
                // A recipe link in a notice: close the chat and turn the Recipe Book to that item.
                if let Some(r) = orvale_core::gameplay::recipe::by_key(key) {
                    self.chat.open = false;
                    self.hud.book_jump = Some(r.key);
                    self.hud.set_book_open(true);
                }
            } else {
                reveal(std::path::Path::new(&path));
            }
        }
        crate::gpu_ab::record_ui("p closure", closure_ms);
        if crate::gpu_ab::ui_timing() {
            let t = gpu.ui.times();
            crate::gpu_ab::record_ui("run input", t.input);
            crate::gpu_ab::record_ui("run pass", t.pass);
            crate::gpu_ab::record_ui("run platform", t.platform);
            crate::gpu_ab::record_ui("run sense", t.sense);
            crate::gpu_ab::record_ui("run tessellate", t.tessellate);
        }
        crate::gpu_ab::record_ui(
            if self.hud.pack_open {
                "hud run pack"
            } else {
                "hud run"
            },
            hud_t.elapsed().as_secs_f32() * 1e3,
        );
        match self.hud.book_act.take() {
            Some(crate::game::BookAct::Options) => {
                self.close_pack();
                self.game.open_options();
                self.grab(false);
            }
            Some(crate::game::BookAct::Close) => self.close_pack(),
            Some(crate::game::BookAct::Map) => {
                self.hud.shut_pack();
                self.open_map();
            }
            _ => {}
        }
        if let Some(act) = hud_click {
            self.hud_clicked(act);
        }
        if let Some(pick) = map_out.pick {
            self.map_pick(pick, now);
            self.close_map();
        }
        if map_out.close {
            self.close_map();
        }
    }

    /// Capture presets for the chat. `chat_lines` shows the log alone; `chat_box` opens the box on the
    /// command list; `chat_tp` opens it on `/tp ` to show the coordinate examples. `chat_give` opens `/give `
    /// (the item list, longer than the window, so it shows the scroll bar); `chat_give_later` types a line to
    /// the third argument, whose rows show the whole command; `chat_give_scrolled` is `chat_give` with the
    /// highlight moved down the list. All put a few lines in the log first, written a couple of seconds before
    /// the shot. `hud_chat_box` is `chat_box` over the HUD:
    /// only the `hud_*` presets draw the hotbar, so the chat's place beside it can be checked.
    pub(super) fn chat_preset(&mut self, name: &str) {
        let base = name.split('+').next().unwrap_or(name);
        let base = base.strip_prefix("hud_").unwrap_or(base);
        // Every pose starts with the box closed and an empty log, as a run of that pose alone would. Without this, a
        // chat pose (chat_box leaves the box open on /gamemode) leaks its box and lines into the poses after it.
        const CHAT_POSES: [&str; 7] = [
            "chat_notices",
            "chat_lines",
            "chat_box",
            "chat_tp",
            "chat_give",
            "chat_give_later",
            "chat_give_scrolled",
        ];
        if !CHAT_POSES.contains(&base) {
            self.chat.open = false;
            self.chat.typing.text.clear();
            self.chat.log = Default::default();
            return;
        }
        let now = self.wave_clock();
        self.chat.log = Default::default();
        if base == "chat_notices" {
            // Every notice in the chat, rich: a skill level-up, a Hearth level-up and a collection tier.
            use orvale_core::tier_card::Unlock;
            let cards = [
                Unlock::for_skill(orvale_core::hub::skills::HubSkill::Mining, 5),
                Unlock::for_hearth(10),
                Unlock::for_tier("cobble", 2),
            ];
            for u in cards.into_iter().flatten() {
                self.chat
                    .log
                    .push(Kind::System, u.chat_lines().join("\n"), now - 1.0);
            }
            self.chat
                .log
                .push(Kind::System, "&aFirst cairn built", now - 1.0);
            return;
        }
        self.chat.log.push(
            Kind::System,
            "Welcome to the world. T chats, / starts a command.",
            now - 9.0,
        );
        self.chat.log.push(Kind::Command, "/seed 2026", now - 3.0);
        self.chat.log.push(
            Kind::System,
            "Seed set to 2026. Nearby chunks reload.",
            now - 2.9,
        );
        self.chat
            .log
            .push(Kind::System, "Teleported to 0 47 0.", now - 2.8);
        self.chat.log.push(
            Kind::Error,
            "Unknown command /gamemod. Did you mean /gamemode?",
            now - 2.7,
        );
        if base == "chat_box" {
            self.open_chat("/gamemode ");
        } else if base == "chat_tp" {
            self.open_chat("/tp ");
        } else if base == "chat_give" {
            self.open_chat("/give ");
        } else if base == "chat_give_later" {
            self.open_chat("/give oak_log 16 ");
        } else if base == "chat_give_scrolled" {
            self.open_chat("/give ");
            self.chat.typing.selected = 14;
        } else {
            self.chat.open = false;
            self.chat.typing.text.clear();
        }
    }
}

/// The world map's colours and type, from the game's palette and fonts (the map's drawing names none).
fn map_style() -> crate::map::draw::Style {
    let c = |rgb| plate::col(rgb, 1.0);
    crate::map::draw::Style {
        night: c(theme::NIGHT),
        panel: c(theme::PANEL),
        shade: plate::col(theme::SHADE, 0.6),
        stroke: c(theme::STROKE),
        rule: c(theme::RULE),
        ember: c(theme::EMBER),
        cream: c(theme::CREAM),
        muted: c(theme::MUTED),
        cloud: c(crate::worker::MAP_LOOK.cloud[1]),
        title: crate::menu::look::display_font,
        body: crate::menu::look::body_font,
    }
}

// ---- signs: the box a sign is written in, and what is drawn on the boards -----------------------------------------------
use orvale_core::signs_text;
use terrane_core::block::BlockId;

/// Signs farther than this are not drawn on (blocks); the writing fades over the last 4.
const SIGN_FAR: f32 = 14.0;
/// Banners farther than this show a plain cloth.
const BANNER_FAR: f32 = 40.0;

impl App {
    /// A text box has the keyboard: the chat, or a sign being written.
    pub(super) fn text_box_open(&self) -> bool {
        self.chat.open || self.sign_edit.is_some()
    }

    /// A right-click on a sign opens its box (crouching with a block in hand builds on it instead). True when it did.
    pub(super) fn use_sign(&mut self) -> bool {
        if !self.mode.mode().can_interact() || self.crouching_with_block() {
            return false;
        }
        let Some((id, cell)) = self.aimed.map(|a| (a.id, a.block)) else {
            return false;
        };
        if !orvale_core::signs::is_sign(id) {
            return false;
        }
        self.open_sign_editor(id, cell);
        true
    }

    /// Opens the box on the sign `id` at `cell`.
    pub(super) fn open_sign_editor(&mut self, id: BlockId, cell: [i32; 3]) {
        let Some(name) = orvale_core::blocks::def(id).map(|d| d.name) else {
            return;
        };
        self.sign_edit = Some(orvale_core::signs_text::SignEdit::new(
            cell,
            name,
            self.sign_texts.get(&cell),
        ));
        self.grab(false);
        self.play_event(orvale_core::sound::Event::ChatOpen);
    }

    /// Keeps the writing and closes the box, taking the mouse back for looking around.
    pub(super) fn close_sign_editor(&mut self) {
        if let Some(edit) = self.sign_edit.take() {
            orvale_core::signs_text::set(&mut self.sign_texts, edit.cell, edit.text);
        }
        if !self.game.menu_open() {
            self.grab(true);
        }
    }

    /// A key press while a sign is being written. Returns true when the box took it. Releases are never taken, so a
    /// key held as the box opened is let go properly.
    pub(super) fn sign_key(&mut self, event: &KeyEvent) -> bool {
        if self.sign_edit.is_none() || event.state != ElementState::Pressed {
            return false;
        }
        match event.physical_key {
            PhysicalKey::Code(KeyCode::Escape) => self.close_sign_editor(),
            PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                if self
                    .sign_edit
                    .as_mut()
                    .is_some_and(orvale_core::signs_text::SignEdit::enter)
                {
                    self.close_sign_editor();
                }
            }
            _ => {
                let Some(edit) = self.sign_edit.as_mut() else {
                    return true;
                };
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Backspace) => edit.backspace(),
                    PhysicalKey::Code(KeyCode::ArrowUp) => edit.up(),
                    PhysicalKey::Code(KeyCode::ArrowDown | KeyCode::Tab) => edit.down(),
                    _ => {
                        if let Some(text) = event.text.as_deref() {
                            edit.type_text(text);
                        }
                    }
                }
            }
        }
        true
    }

    /// Writes `signs.dat` when the writing changed since the last write.
    pub(super) fn save_signs(&mut self) {
        let folder = self.world_folder();
        if let Err(e) = self.sign_saver.save(&folder, &self.sign_texts) {
            eprintln!("signs not saved: {e}");
        }
    }

    /// The signs near the eye with something written (what is being typed shows live), for the HUD's egui pass. A sign
    /// is left out when the eye is behind its face, too far, or a block stands between.
    pub(super) fn sign_overlay(&self) -> Vec<crate::sign_view::SignDraw> {
        // While the box is open the world is blurred behind it, so no board writing is drawn over the glass.
        if self.title_showing()
            || self.capture_clean()
            || self.hud.hidden
            || self.sign_edit.is_some()
        {
            return Vec::new();
        }
        let eye = self.camera_eye();
        let editing = self.sign_edit.as_ref();
        let mut out = Vec::new();
        let live = editing.map(|e| (e.cell, &e.text));
        let all = self
            .sign_texts
            .iter()
            .filter(|(c, _)| live.is_none_or(|(l, _)| l != **c))
            .map(|(c, t)| (*c, t))
            .chain(live);
        for (cell, text) in all {
            let centre = Vec3::new(
                cell[0] as f32 + 0.5,
                cell[1] as f32 + 0.5,
                cell[2] as f32 + 0.5,
            );
            let dist = (centre - eye).length();
            if dist > SIGN_FAR || text.is_blank() {
                continue;
            }
            let Some((wood, sign)) = orvale_core::blocks::REGISTRY
                .id_of(&text.block)
                .and_then(orvale_core::signs::sign_of)
            else {
                continue;
            };
            let corners = sign.text_face().map(|f| {
                Vec3::new(
                    cell[0] as f32 + f[0],
                    cell[1] as f32 + f[1],
                    cell[2] as f32 + f[2],
                )
            });
            let step = sign.facing().step();
            let normal = Vec3::new(step[0] as f32, 0.0, step[1] as f32);
            let face_mid = (corners[0] + corners[2]) * 0.5;
            let to_eye = eye - face_mid;
            if to_eye.dot(normal) < 0.15 || self.blocked_between(eye, face_mid + normal * 0.1, cell)
            {
                continue;
            }
            out.push(crate::sign_view::SignDraw {
                corners,
                lines: text.lines.clone(),
                ink: crate::sign_view::ink_for(orvale_core::signs::field_colour(wood)),
                alpha: ((SIGN_FAR - dist) / 4.0).clamp(0.0, 1.0),
            });
        }
        out
    }

    /// A right-click on block `id` at `cell`: a banner opens its menu, kept by its lower cell (the aim knows its
    /// other half). `None` when it is no banner; otherwise what `Hud::use_block` returns.
    pub(super) fn banner_menu(&mut self, id: BlockId, cell: [i32; 3]) -> Option<Option<bool>> {
        if !orvale_core::banners::is_banner(id) {
            return None;
        }
        let lower = self
            .aimed
            .and_then(|a| a.other)
            .filter(|o| o[1] < cell[1])
            .unwrap_or(cell);
        Some(self.hud.open_banner(id, lower))
    }

    /// Creative pick of a painted banner: the stack's key carries the painting
    /// (`orvale_core::banner_designs::item_key`). False when `aimed` is no painted banner.
    pub(super) fn pick_painted(&mut self, aimed: crate::worker::Aimed) -> bool {
        if !orvale_core::banners::is_banner(aimed.id) {
            return false;
        }
        let lower = aimed
            .other
            .filter(|o| o[1] < aimed.block[1])
            .unwrap_or(aimed.block);
        let base = orvale_core::gameplay::inventory::pick_key(aimed.id);
        let (Some(design), Some(base)) = (self.hud.banner_designs.get(&lower), base) else {
            return false;
        };
        let key = orvale_core::banner_designs::item_key(base, design);
        self.profile.pick_key(key)
    }

    /// The painted banners near the eye, for the HUD's egui pass: the glyph on each cloth that faces the eye with
    /// nothing solid between. The banner whose menu is open shows its live design.
    /// The paint is part of the world (drawn as depth-tested boxes, `sign_view::decal_boxes`), so it shows with the
    /// HUD hidden too.
    pub(super) fn banner_overlay(&self) -> Vec<crate::sign_view::DecalDraw> {
        if self.title_showing() {
            return Vec::new();
        }
        let eye = self.camera_eye();
        let mut out = Vec::new();
        for (cell, design) in &self.hud.banner_designs {
            let centre = Vec3::new(
                cell[0] as f32 + 0.5,
                cell[1] as f32 + 1.0,
                cell[2] as f32 + 0.5,
            );
            let dist = (centre - eye).length();
            if dist > BANNER_FAR {
                continue;
            }
            let banner = orvale_core::banners::Banner::from_index(design.state.min(7));
            let corners = banner.glyph_face().map(|f| {
                Vec3::new(
                    cell[0] as f32 + f[0],
                    cell[1] as f32 + f[1],
                    cell[2] as f32 + f[2],
                )
            });
            // Seen from behind, the cloth hides it; only skip what faces away, to keep the boxes few.
            let step = banner.facing().step();
            let normal = Vec3::new(step[0] as f32, 0.0, step[1] as f32);
            if (eye - (corners[0] + corners[2]) * 0.5).dot(normal) < 0.0 {
                continue;
            }
            out.push(crate::sign_view::DecalDraw {
                corners,
                rows: orvale_core::glyphs::glyph(design.glyph),
                rgb: design.rgb(),
                alpha: 1.0,
                depth: orvale_core::banners::GLYPH_DEPTH,
            });
        }
        out
    }

    /// Whether a solid block (other than `own`, the sign's cell) stands on the line from `a` to `b`.
    fn blocked_between(&self, a: Vec3, b: Vec3, own: [i32; 3]) -> bool {
        let span = b - a;
        let steps = (span.length() / 0.2).ceil().max(1.0) as i32;
        (1..steps).any(|i| {
            let p = a + span * (i as f32 / steps as f32);
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            c != own && self.collision.solid_at(c[0], c[1], c[2])
        })
    }

    /// The box's lines and the live one, for the HUD's egui pass.
    pub(super) fn sign_box(&self) -> Option<([String; 4], usize, String)> {
        self.sign_edit.as_ref().map(|e| {
            // "dark_oak_sign" reads "Dark Oak Sign" in the box's title.
            let title = e
                .text
                .block
                .split('_')
                .filter(|w| !w.chars().all(|c| c.is_ascii_digit()))
                .map(|w| {
                    let mut c = w.chars();
                    c.next().map_or(String::new(), |f| {
                        f.to_uppercase().collect::<String>() + c.as_str()
                    })
                })
                .collect::<Vec<_>>()
                .join(" ");
            (e.text.lines.clone(), e.line, title)
        })
    }
}

/// Shows a file in the system's file manager, selected where the manager can: Explorer on Windows, Finder on Mac,
/// the folder on other systems. A failure to start it is ignored: the chat line still shows the path.
fn reveal(file: &std::path::Path) {
    use std::process::Command;
    #[cfg(target_os = "windows")]
    let _ = Command::new("explorer")
        .arg(format!("/select,{}", file.display()))
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg("-R").arg(file).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let _ = Command::new("xdg-open")
        .arg(file.parent().unwrap_or(file))
        .spawn();
}
