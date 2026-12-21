//! The day, the night and the seasons in the app: the world clock and how it moves, what the sky shader is
//! told each frame, which light casts the shadows (the sun by day, the moon by night), the time panel (Y),
//! the date and time label, and the `/time` and `/season` commands. The clock is the engine's
//! (`terrane_core::sky`); Orvale's calendar and season names come from `orvale_core::seasons`.
use super::App;
use egui::{
    epaint::Mesh, Align2, Color32, Context, CornerRadius, FontFamily, FontId, Id, LayerId, Order,
    Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use glam::Vec3;
use orvale_core::{seasons, theme, theme::Rgb};
use terrane_core::sky::{Calendar, WorldTime};

/// Seconds between looks at the biome under the camera (it changes slowly).
const BIOME_EVERY: f32 = 0.5;
/// The shadow map is redrawn when the light turns by more than about 1 / LIGHT_STEPS radian.
const LIGHT_STEPS: f32 = 150.0;
/// The lowest the light may stand for shadows. A lower sun would stretch shadows across the whole map; the
/// light's colour still follows the true sun, so the evening looks right.
const MIN_LIGHT_Y: f32 = 0.14;

/// The clock and everything the sky needs from the app.
pub(crate) struct Sky {
    pub(crate) time: WorldTime,
    pub(crate) cal: Calendar,
    /// Clock speed: 1 is normal.
    pub(crate) speed: f64,
    /// The time panel is open (Y). It frees the mouse.
    pub(crate) panel: bool,
    /// The biome tint, eased toward the biome under the camera.
    tint: [f32; 4],
    tint_target: [f32; 4],
    biome_in: f32,
    /// Real seconds, wrapped, for twinkle, wind and aurora ripples.
    clock: f32,
    /// The quantised light direction the shadow map was last drawn for.
    pub(super) light_step: Option<[i32; 3]>,
    /// Capture runs hold a fixed time and a fixed wind, so a shot is the same picture on every run.
    pub(crate) frozen: bool,
    /// The seed whose saved time `time` belongs to, and real seconds since the time was last written.
    saved_for: Option<u64>,
    since_save: f32,
    /// A place with a sky of its own (a dimension's cloud sea), or `None` for the world's day and night.
    pub(crate) realm: Option<orvale_core::sky_look::RealmSky>,
    /// The dimension the player is in (top bar tab), `None` at home.
    pub(crate) dimension: Option<u32>,
    /// A picked time of day the clock is sweeping to: the day count it left, the one it lands on, and its progress.
    glide: Option<(f64, f64, f32)>,
}

/// Seconds the sky takes to sweep to a time picked in the pause menu.
const GLIDE_SECS: f32 = 0.9;

/// How often the world time is written to its save, in real seconds.
const SAVE_EVERY: f32 = 10.0;

/// The world time's save file, next to the world's region files.
fn time_file(seed: u64) -> std::path::PathBuf {
    orvale_core::save::store::world_dir(crate::seed::saves_dir(), seed).join("time.txt")
}

impl Sky {
    /// Writes the time for the seed it belongs to. Errors are printed, never fatal.
    fn save_time(&mut self) {
        let Some(seed) = self.saved_for else { return };
        let path = time_file(seed);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // Written whole or not at all: the launcher reads this clock for its worlds panel.
        if let Err(e) =
            orvale_core::save::store::write_atomic(&path, self.time.to_text().as_bytes())
        {
            eprintln!("world time not saved: {e}");
        }
        self.since_save = 0.0;
    }
    /// Follows the world's seed: saves the old world's time, then loads the new one's (a new world starts on
    /// the calendar's first morning). Every `SAVE_EVERY` seconds the time is written again.
    fn keep_saved(&mut self, seed: u64, dt: f32) {
        if self.frozen {
            return;
        }
        if self.saved_for != Some(seed) {
            self.save_time();
            self.saved_for = Some(seed);
            self.time = std::fs::read_to_string(time_file(seed))
                .ok()
                .and_then(|t| WorldTime::from_text(&t))
                .unwrap_or_else(seasons::start);
            self.since_save = 0.0;
        }
        self.since_save += dt;
        if self.since_save >= SAVE_EVERY {
            self.save_time();
        }
    }
}

impl Drop for Sky {
    fn drop(&mut self) {
        if !self.frozen {
            self.save_time();
        }
    }
}

impl Default for Sky {
    fn default() -> Self {
        Sky {
            time: seasons::start(),
            cal: seasons::calendar(),
            speed: 1.0,
            panel: false,
            tint: [1.0; 4],
            tint_target: [1.0; 4],
            biome_in: 0.0,
            clock: 0.0,
            light_step: None,
            frozen: false,
            saved_for: None,
            since_save: 0.0,
            realm: None,
            dimension: None,
            glide: None,
        }
    }
}

/// What the shaders get for this frame (see atmosphere.wgsl for the meaning of each).
pub(crate) struct SkyUniforms {
    /// Direction the shadows and direct light come from (normalised) and that light's strength.
    pub(crate) light: Vec3,
    pub(crate) light_strength: f32,
    /// The moon's own light, 0 to 1: its phase (new 0.3, full 1) times how high it stands. Night ambient follows it.
    pub(crate) moon_light: f32,
    pub(crate) sky_sun: [f32; 4],
    pub(crate) sky_time: [f32; 4],
    pub(crate) season: [f32; 4],
    pub(crate) moon: [f32; 4],
    pub(crate) tint: [f32; 4],
    /// 1 inside a realm with its own sky (cloud sea), else 0; and the height of its cloud tops.
    pub(crate) realm: f32,
    pub(crate) cloud_top: f32,
    /// True when the light turned enough that the shadow map must be redrawn.
    pub(crate) light_moved: bool,
}

impl Sky {
    /// Moves the clock on. `running` is false while the game is paused.
    pub(crate) fn step(&mut self, dt: f32, running: bool) {
        if self.frozen {
            self.clock = 40.0;
        } else {
            self.clock = (self.clock + dt) % 10_000.0;
        }
        if running && !self.frozen {
            self.time.advance(&self.cal, dt as f64, self.speed);
        }
        if let Some((from, to, p)) = self.glide {
            let p = p + dt / GLIDE_SECS;
            if p >= 1.0 {
                self.land();
            } else {
                self.time.days = from + (to - from) * f64::from(terrane_ui::motion::smooth(p));
                self.glide = Some((from, to, p));
            }
        }
        let ease = 1.0 - (-dt * 0.8).exp();
        for i in 0..4 {
            self.tint[i] +=
                (self.tint_target[i] - self.tint[i]) * if self.frozen { 1.0 } else { ease };
        }
    }

    /// Sweeps the clock to `hour` of the same day, so the sun is seen to move there. A new pick carries on from
    /// wherever the sweep has got to.
    pub(crate) fn glide_to_hour(&mut self, hour: f64) {
        let mut to = self.aimed_time();
        to.set_hour(hour);
        self.glide = Some((self.time.days, to.days, 0.0));
    }

    /// The time the clock is heading for: the sweep's end, or the time itself.
    pub(crate) fn aimed_time(&self) -> WorldTime {
        let mut t = self.time;
        if let Some((_, to, _)) = self.glide {
            t.days = to;
        }
        t
    }

    /// The named time of day nearest the clock (see `aimed_time`).
    pub(crate) fn time_word(&self) -> &'static str {
        seasons::choice(self.aimed_time().hour())
    }

    /// Ends a sweep at once, at its end.
    pub(crate) fn land(&mut self) {
        self.time = self.aimed_time();
        self.glide = None;
    }

    /// Puts the sky tint at `to` at once (a realm's sky is there on arrival, not eased in).
    pub(crate) fn snap_tint(&mut self, to: [f32; 4]) {
        self.tint = to;
        self.tint_target = to;
    }

    /// Looks at the biome under the camera now and then, and eases the sky tint toward it.
    /// Returns the biome it looked at, when it looked (every `BIOME_EVERY` seconds, or every frame when frozen).
    pub(crate) fn watch_biome(
        &mut self,
        dt: f32,
        at: impl FnOnce() -> terrane_core::terrain::Biome,
    ) -> Option<terrane_core::terrain::Biome> {
        self.biome_in -= dt;
        if self.biome_in <= 0.0 || self.frozen {
            self.biome_in = BIOME_EVERY;
            let biome = at();
            self.tint_target = self
                .realm
                .map_or_else(|| orvale_core::sky_look::tint(biome), |r| r.tint);
            return Some(biome);
        }
        None
    }

    /// This frame's sky values. `quality` is the cloud quality, `seed` the world seed (the stars and the
    /// weather are placed from it).
    pub(crate) fn uniforms(&mut self, quality: u8, seed: u64) -> SkyUniforms {
        // A realm holds a golden-hour sun by day: fixed in the sky while the world's sun is up, then sinking through
        // the realm's own sunset as the world's sun sets, so night, the moon and the stars come as everywhere.
        let real_sun = Vec3::from_array(self.time.sun_dir(&self.cal));
        let real_hour = self.time.hour() as f32;
        let moon = Vec3::from_array(self.time.moon_dir(&self.cal));
        let (sun, hour) = match self.realm {
            Some(r) => {
                let k = smooth(-0.15, 0.25, real_sun.y);
                let e = -0.40 + (r.sun[1] + 0.40) * k;
                let flat = Vec3::new(r.sun[0], 0.0, r.sun[2]).normalize_or(Vec3::X);
                let sun = (flat * (1.0 - e * e).sqrt() + Vec3::Y * e).normalize();
                (sun, if real_sun.y > 0.25 { r.hour } else { real_hour })
            }
            None => (real_sun, real_hour),
        };
        let phase = self.time.moon_phase(&self.cal) as f32;
        let sun_light = smooth(-0.02, 0.10, sun.y);
        let moon_bright = 0.3 + 0.7 * (1.0 - (phase - 0.5).abs() * 2.0);
        let moon_light = smooth(0.0, 0.15, moon.y) * (1.0 - sun_light) * 0.9 * moon_bright;
        // The light hands over from the sun to the moon where the two are equally strong. Its strength is
        // the difference between them, so it fades to nothing at the hand-over and the jump in direction (and
        // in the shadows) happens while there is no direct light to show it.
        let moon_light = if moon.y <= 0.0 { 0.0 } else { moon_light };
        let (src, strength) = if sun_light >= moon_light {
            (sun, sun_light - moon_light)
        } else {
            (moon, moon_light - sun_light)
        };
        // Keep the shadow light above MIN_LIGHT_Y, turning about the vertical so it still comes from the
        // body's side of the sky.
        let flat = Vec3::new(src.x, 0.0, src.z).normalize_or(Vec3::X);
        let y = src.y.max(MIN_LIGHT_Y);
        let smooth_light = (flat * (1.0 - y * y).sqrt() + Vec3::Y * y).normalize();
        let scaled = smooth_light * LIGHT_STEPS;
        // Up rounds up, so the stepped light never sinks below the floor.
        let step = Vec3::new(scaled.x.round(), scaled.y.ceil() + 1.0, scaled.z.round())
            .as_ivec3()
            .to_array();
        // The shadow map is redrawn only when this step changes, so the light the frame uses must be the
        // stepped one too. With the smooth light, the shadow matrix moved every frame against a depth map
        // drawn for an older light, and shadows crept longer, then snapped back at each redraw.
        let light =
            (Vec3::new(step[0] as f32, step[1] as f32, step[2] as f32)).normalize_or(smooth_light);
        let light_moved = self.light_step != Some(step);
        self.light_step = Some(step);
        // Days wrap at a whole number of years so the f32 keeps its precision; the year is what the sky uses.
        let year = self.cal.year_days() as f64;
        let days = (self.time.days % (year * 50.0)) as f32;
        let seed_off = ((seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) % 997) as f32;
        SkyUniforms {
            light,
            light_strength: strength,
            moon_light: smooth(0.0, 0.25, moon.y) * moon_bright,
            sky_sun: [sun.x, sun.y, sun.z, quality.min(2) as f32],
            sky_time: [hour, days, self.clock, seed_off],
            season: self.time.season_weights(&self.cal),
            moon: [moon.x, moon.y, moon.z, phase],
            tint: self.tint,
            realm: if self.realm.is_some() { 1.0 } else { 0.0 },
            cloud_top: self.realm.map_or(0.0, |r| r.cloud_top),
            light_moved,
        }
    }

    /// Season (0-3) and day (0-based) shown on the panel.
    /// Whether the sun is up, and the real minutes until it next crosses the horizon. Scans the next day in
    /// twelve-minute steps of world time, so the answer is good to a fraction of a real minute at normal speed.
    /// Infinite while the clock is held.
    pub(crate) fn sun_turn(&self) -> (bool, f32) {
        let up = self.time.sun_dir(&self.cal)[1] > 0.0;
        if self.speed <= 0.0 {
            return (up, f32::INFINITY);
        }
        const STEP_HOURS: f64 = 0.2;
        for i in 1..=120 {
            let t = WorldTime {
                days: self.time.days + f64::from(i) * STEP_HOURS / 24.0,
            };
            if (t.sun_dir(&self.cal)[1] > 0.0) != up {
                let day_fraction = f64::from(i) * STEP_HOURS / 24.0;
                let minutes = day_fraction * self.cal.day_seconds / self.speed / 60.0;
                return (up, minutes as f32);
            }
        }
        (up, f32::INFINITY)
    }

    fn date(&self) -> (u32, u32) {
        (
            self.time.season(&self.cal),
            self.time.day_of_season(&self.cal),
        )
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl App {
    /// Y: open or close the time panel. It frees the mouse while open.
    pub(super) fn toggle_time_panel(&mut self) {
        self.sky.panel = !self.sky.panel;
        let open = self.sky.panel;
        self.grab(!open);
    }

    /// The world clock's frame step: the game time stands still while the menus are open.
    pub(super) fn sky_step(&mut self, dt: f32) {
        let running = !self.game.menu_open();
        // A dimension may have a sky of its own. It snaps on arrival and on the way home (the swap hides it).
        self.sky.dimension = self.travel_dimension();
        let tab = self
            .sky
            .dimension
            .and_then(orvale_core::thinway::hold_of_dimension)
            .is_some();
        orvale_core::thinway::set_bar_extra(if tab { 18.0 } else { 0.0 });
        let want = self
            .travel_dimension()
            .and_then(orvale_core::sky_look::realm);
        if want != self.sky.realm {
            self.sky.realm = want;
            if let Some(r) = want {
                self.sky.snap_tint(r.tint);
            }
        }
        // Capture runs set `frozen` before the first frame, so they never read or write the save.
        if self.capture.is_none() {
            self.sky.keep_saved(self.seed, dt);
        }
        self.sky.step(dt, running);
        let terrain = &self.terrain;
        let p = self.player.pos;
        if let Some(biome) = self
            .sky
            .watch_biome(dt, || terrain.column(p.x as i32, p.z as i32, 0).biome)
        {
            // A dimension's ground is authored: the terrain's biome there means nothing, so no card and no change.
            if self.travel_dimension().is_none() {
                self.weather.set_biome(biome);
                self.observe_biome(biome);
            }
        }
        let sun_y = self.sky.time.sun_dir(&self.sky.cal)[1];
        // A realm with a sky of its own has weather of its own: gentle showers that water the crops.
        self.weather.set_realm(self.sky.realm.is_some());
        orvale_core::garden_rules::set_showers(self.weather.realm_showers());
        self.weather
            .step(dt, &self.sky.cal, self.seed, self.sky.time, sun_y, running);
        // The weather drives the one wind field the plants, leaves and rain all read. A capture holds its own wind.
        if let (Some((heading, strength)), true) =
            (self.weather.wind_field(), self.capture.is_none())
        {
            self.wind.set_heading(heading);
            self.wind.set_strength(strength);
        }
        self.weather_fx(dt);
        // Snow weather lays and thaws layer blocks near the player, a burst at a time.
        if let Some((snow, cold, n)) = self.weather.snow_bursts(dt) {
            let eye = self.player.pos;
            for _ in 0..n {
                let seed = self.weather.snow_seed();
                let _ = self.to_world.send(crate::worker::Cmd::Snowfall {
                    eye: [eye.x, eye.y, eye.z],
                    snow,
                    cold,
                    local: self.weather.local_fn(),
                    seed,
                });
            }
        }
    }

    /// Capture presets for the sky. Each sets the clock before its shot; `+h=<hour>` and `+d=<day of year>`
    /// override the preset's own time, so any view can be taken at any time:
    ///   sky_dawn, sky_noon, sky_golden, sky_dusk, sky_night, sky_aurora, sky_clouds, sky_rays,
    ///   season_spring, season_summer, season_autumn, season_winter, time_panel, plants_night, plants_winter
    pub(super) fn sky_preset(&mut self, name: &str) {
        let mut parts = name.split('+');
        let base = parts.next().unwrap_or(name);
        // (season, day, hour). Autumn days 0-23 are days 48-71 of the year.
        let preset = match base {
            "sky_dawn" => Some((2, 12, 6.9)),
            "sky_noon" | "sky_clouds" | "noon_village" => Some((1, 6, 12.5)),
            "sky_golden" | "sky_rays" => Some((2, 12, 15.4)),
            "sky_dusk" => Some((2, 12, 17.6)),
            "sky_night"
            | "night_village"
            | "night_seam"
            | "night_indoor_block"
            | "night_door_block"
            | "village_tavern_night"
            | "village_lamppost_night"
            | "village_market_night" => Some((2, 4, 23.0)),
            "sky_aurora" | "night_sky_up" => Some((3, 12, 1.0)),
            "season_spring" => Some((0, 12, 13.0)),
            "season_summer" => Some((1, 12, 13.0)),
            "season_autumn" => Some((2, 12, 13.0)),
            "season_winter" | "plants_winter" => Some((3, 12, 13.0)),
            "plants_night" => Some((2, 4, 23.0)),
            "time_panel" => Some((2, 12, 16.8)),
            // Ambient life: a summer morning, a summer night, and a summer forest morning.
            "ambient_day" => Some((1, 12, 10.5)),
            "ambient_night" => Some((1, 12, 22.0)),
            "ambient_forest_day" => Some((1, 12, 10.0)),
            "weather_rain" | "weather_storm" | "weather_roof" | "weather_door" | "weather_tree"
            | "weather_wet" | "weather_cloudy" => Some((0, 12, 14.0)),
            "weather_snow" => Some((3, 12, 13.0)),
            "weather_rainbow" => Some((0, 12, 16.5)),
            "weather_fog" | "weather_fog_low" => Some((2, 12, 7.0)),
            "weather_puddles" => Some((0, 12, 10.0)),
            "weather_bolt" => Some((1, 12, 19.6)),
            _ => None,
        };
        // Every capture holds its clock still; the default is the start of a new world. The weather holds clear
        // unless the preset asks (`+wx=rain`, `storm`, `snow`, `cloudy`, `rainbow`, `wet`, or a `weather_*` preset).
        self.sky.frozen = true;
        self.weather.set_preset(match base {
            "weather_rain" | "weather_roof" | "weather_door" | "weather_tree" => "rain",
            "weather_storm" => "storm",
            "weather_snow" => "snow",
            "weather_rainbow" => "rainbow",
            "weather_wet" => "wet",
            "weather_cloudy" => "cloudy",
            "weather_fog" | "weather_fog_low" => "fog",
            "weather_puddles" => "puddles",
            "weather_bolt" => "bolt",
            _ => "clear",
        });
        self.sky.time = seasons::start();
        if let Some((s, d, h)) = preset {
            self.sky.time = WorldTime::at(&self.sky.cal, s, d, h);
        }
        for part in parts {
            // `+night` is 23:00 of the same night as the night presets, whatever the base preset is.
            if part == "night" {
                self.sky.time = WorldTime::at(&self.sky.cal, 2, 4, 23.0);
            }
            if let Some(w) = part.strip_prefix("wx=") {
                self.weather.set_preset(w);
            }
            if let Some(h) = part.strip_prefix("h=").and_then(|v| v.parse::<f64>().ok()) {
                self.sky.time.set_hour(h);
            }
            if let Some(d) = part.strip_prefix("d=").and_then(|v| v.parse::<f64>().ok()) {
                let hour = self.sky.time.hour();
                self.sky.time.days = d.floor() + hour / 24.0;
            }
        }
        // Wind and touch for a shot: `+wind=<strength>`, `+wt=<wind clock>`, `+push=x_y_z` (a body on the plants) and
        // `+rattle=x_y_z` (a hit on a tree there). The clock is held, so the shot repeats.
        self.wind_preview.clear();
        self.wind_aim = false;
        let (mut strength, mut clock) = (self.wind.strength(), 12.0);
        let mut rattle = None;
        // `+hl=<family>[_rrggbb]` highlights a family of props (orvale_core::highlight), e.g. `+hl=wheat`; several
        // `+hl=` parts add up. A preset without one clears the highlight, so a batch does not carry it over.
        let mut hl = Vec::new();
        for part in name.split('+').skip(1) {
            if let Some(f) = part
                .strip_prefix("hl=")
                .and_then(orvale_core::highlight::parse_spec)
            {
                hl.push(f);
            }
            let xyz = |v: &str| -> Option<[f32; 3]> {
                let n: Vec<f32> = v.split('_').filter_map(|s| s.parse().ok()).collect();
                (n.len() == 3).then(|| [n[0], n[1], n[2]])
            };
            if let Some(v) = part
                .strip_prefix("wind=")
                .and_then(|v| v.parse::<f32>().ok())
            {
                strength = v;
            }
            if let Some(v) = part.strip_prefix("wt=").and_then(|v| v.parse::<f32>().ok()) {
                clock = v;
            }
            if let Some(p) = part.strip_prefix("push=").and_then(xyz) {
                self.wind_preview.push(p);
            }
            if part == "pushaim" {
                self.wind_aim = true;
            }
            if let Some(p) = part.strip_prefix("rattle=").and_then(xyz) {
                rattle = Some(p);
            }
        }
        // The quests' crops stay lit through a preset: a script's shots must not clear them.
        let mut all = orvale_core::highlight::combined();
        all.extend(hl);
        crate::highlight::set(orvale_core::highlight::props(&all));
        self.wind.freeze(strength, clock);
        if let Some(p) = rattle {
            self.wind.rattle(p, [74, 140, 52], 1.0);
        }
        self.sky.panel = base == "time_panel";
        // `+face_sun` turns the camera toward the sun at the shot's hour (for god rays and backlit leaves at any time),
        // with the sun a little above the middle of the picture; `+face_sun=<radians>` sets that lift.
        for part in name.split('+').skip(1) {
            let lift = match part.strip_prefix("face_sun") {
                Some("") => Some(0.12),
                Some(v) => v.strip_prefix('=').and_then(|v| v.parse::<f32>().ok()),
                None => None,
            };
            if let Some(lift) = lift {
                let sun = Vec3::from_array(self.sky.time.sun_dir(&self.sky.cal));
                self.player.yaw = sun.z.atan2(sun.x);
                self.player.pitch = sun.y.clamp(-1.0, 1.0).asin() - lift;
                self.player.look = self.player.forward();
            }
        }
    }

    /// Lines for the chat after a time or season change.
    pub(super) fn time_reading(&self) -> String {
        seasons::reading(&self.sky.time)
    }

    /// The date and time label (top right) and, when open, the time panel. Runs inside the chat's egui pass.
    pub(super) fn sky_ui(ctx: &Context, sky: &mut Sky) {
        hud(ctx, sky);
        if sky.panel {
            panel(ctx, sky);
        }
    }
}

// ---------------------------------------------------------------- drawing

fn col(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
fn col_a(c: Rgb, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8)
}
fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// The little pill in the top right: season icon, season, day and time.
fn hud(ctx: &Context, sky: &Sky) {
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("sky-hud")));
    let screen = ctx.content_rect();
    let (season, day) = sky.date();
    let (clock, ampm) = seasons::clock(sky.time.hour());
    let name = seasons::NAMES[season as usize];
    let rest = format!("Day {}  ·  {clock} {ampm}", day + 1);
    // The season's colour, shared with the pause menu's season chip (`seasons::COLOURS`).
    let season_colour = seasons::COLOURS[season as usize];
    let name_g = painter.layout_no_wrap(name.to_string(), display(16.0), col(season_colour));
    let rest_g = painter.layout_no_wrap(rest, body(15.0), col(theme::CREAM));
    let w = 16.0 + 18.0 + 8.0 + name_g.size().x + 12.0 + rest_g.size().x + 16.0;
    let h = 34.0;
    let r = Rect::from_min_size(
        Pos2::new(screen.center().x - w * 0.5, screen.top() + 16.0),
        Vec2::new(w, h),
    );
    // The sharp plate style, the same panel the FPS counter wears (menu/plate.rs).
    crate::menu::plate::panel(&painter, r, 1.0);
    let icon = Rect::from_center_size(
        Pos2::new(r.left() + 16.0 + 9.0, r.center().y),
        Vec2::splat(18.0),
    );
    season_icon(&painter, icon, season, col(season_colour));
    let x = icon.right() + 8.0;
    painter.galley(
        Pos2::new(x, r.center().y - name_g.size().y / 2.0),
        name_g.clone(),
        col(season_colour),
    );
    painter.galley(
        Pos2::new(
            x + name_g.size().x + 12.0,
            r.center().y - rest_g.size().y / 2.0,
        ),
        rest_g,
        col(theme::CREAM),
    );
    if let Some(h) = sky
        .dimension
        .and_then(orvale_core::thinway::hold_of_dimension)
    {
        dimension_tab(&painter, r, h);
    }
}

/// The tab that hangs under the pill inside a dimension: the Hold's glyph and name in its own colour, on the same
/// bevelled plate and lined border as the pill, tinted toward the Hold. Drawn before the pill's seam is covered, so
/// the two read as one piece.
fn dimension_tab(painter: &egui::Painter, pill: Rect, h: &orvale_core::thinway::Hold) {
    let font = FontId::new(14.0, FontFamily::Name("tip-bold".into()));
    let g = painter.layout_no_wrap(h.name.to_string(), font, col(h.rim));
    const H: f32 = 24.0;
    const GLYPH: f32 = 14.0;
    let w = 12.0 + GLYPH + 7.0 + g.size().x + 12.0;
    let tab = Rect::from_min_size(
        Pos2::new(pill.center().x - w * 0.5, pill.bottom() - 1.0),
        Vec2::new(w, H),
    );
    let cut = 5.0;
    // Trapezoid: full width at the seam, bevelled lower corners.
    let pts = vec![
        tab.left_top(),
        tab.right_top(),
        Pos2::new(tab.right(), tab.bottom() - cut),
        Pos2::new(tab.right() - cut, tab.bottom()),
        Pos2::new(tab.left() + cut, tab.bottom()),
        Pos2::new(tab.left(), tab.bottom() - cut),
    ];
    let mix = |a: Rgb, b: Rgb, t: f32| -> Rgb {
        [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
    };
    painter.add(Shape::convex_polygon(
        pts.clone(),
        col(mix(theme::PANEL, h.rim, 0.14)),
        Stroke::NONE,
    ));
    // The lined border inside, in the Hold's colour at low strength, as the pill's inner rule.
    let inner = tab.shrink2(Vec2::new(3.0, 3.0));
    painter.line_segment(
        [
            Pos2::new(inner.left(), inner.bottom()),
            Pos2::new(inner.right(), inner.bottom()),
        ],
        Stroke::new(1.0_f32, col(mix(theme::RULE, h.rim, 0.45))),
    );
    // The outline: down the sides and along the bottom, open at the seam so it joins the pill's edge.
    let outline = col(mix(theme::STROKE, h.rim, 0.55));
    painter.add(Shape::line(
        pts[1..]
            .iter()
            .chain(&pts[..1])
            .copied()
            .take(5)
            .collect::<Vec<_>>(),
        Stroke::new(1.0_f32, outline),
    ));
    painter.line_segment([pts[5], pts[0]], Stroke::new(1.0_f32, outline));
    let y = tab.center().y;
    crate::menu::sprite::draw_mono_centred(
        painter,
        orvale_core::glyphs::glyph(h.glyph),
        h.rim,
        Pos2::new(tab.left() + 12.0 + GLYPH * 0.5, y),
        1.0,
    );
    painter.galley(
        Pos2::new(tab.left() + 12.0 + GLYPH + 7.0, y - g.size().y / 2.0),
        g,
        col(h.rim),
    );
}

/// The time panel: a big clock, five quick buttons, the day slider, the seasons and the days.
fn panel(ctx: &Context, sky: &mut Sky) {
    const W: f32 = 340.0;
    egui::Area::new(Id::unique("time-panel"))
        .order(Order::Foreground)
        .anchor(Align2::LEFT_BOTTOM, Vec2::new(16.0, -16.0))
        .show(ctx, |ui| {
            let frame = egui::Frame::new()
                .fill(col_a(theme::PANEL, 0.94))
                .stroke(Stroke::new(1.0_f32, col(theme::STROKE)))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::same(14));
            frame.show(ui, |ui| {
                ui.set_width(W - 28.0);
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 10.0);
                clock_row(ui, sky);
                quick_row(ui, sky);
                day_slider(ui, sky);
                season_row(ui, sky);
                day_grid(ui, sky);
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
                ui.painter().text(
                    r.left_center(),
                    Align2::LEFT_CENTER,
                    "Y closes  ·  /time and /season work in chat",
                    body(13.0),
                    col(theme::FAINT),
                );
            });
        });
}

fn clock_row(ui: &mut egui::Ui, sky: &Sky) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let p = ui.painter();
    let (clock, ampm) = seasons::clock(sky.time.hour());
    let g = p.layout_no_wrap(clock, display(40.0), col(theme::CREAM));
    let gw = g.size().x;
    p.galley(
        Pos2::new(r.left(), r.bottom() - g.size().y),
        g,
        col(theme::CREAM),
    );
    p.text(
        Pos2::new(r.left() + gw + 6.0, r.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        ampm,
        display(16.0),
        col(theme::EMBER),
    );
    p.text(
        Pos2::new(r.right(), r.bottom() - 6.0),
        Align2::RIGHT_BOTTOM,
        seasons::date(&sky.time),
        body(15.0),
        col(theme::MUTED),
    );
}

/// A square-ish button with a painted icon. Returns true when clicked.
fn icon_button(
    ui: &mut egui::Ui,
    size: Vec2,
    on: bool,
    tip: &str,
    draw: impl FnOnce(&egui::Painter, Rect, Color32),
) -> bool {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let fill = if on {
        col(theme::EMBER)
    } else if resp.is_pointer_button_down_on() {
        col(theme::EMBER_PRESSED)
    } else if resp.hovered() {
        col(theme::HAZE)
    } else {
        col(theme::DUSK)
    };
    let ink = if on || resp.is_pointer_button_down_on() {
        col(theme::NIGHT)
    } else {
        col(theme::CREAM)
    };
    p.rect(
        r,
        CornerRadius::same(10),
        fill,
        Stroke::new(1.0_f32, col(theme::STROKE)),
        StrokeKind::Inside,
    );
    draw(p, r, ink);
    let clicked = resp.clicked();
    resp.on_hover_text(tip);
    clicked
}

fn quick_row(ui: &mut egui::Ui, sky: &mut Sky) {
    let w = (ui.available_width() - 4.0 * 6.0) / 5.0;
    ui.horizontal(|ui| {
        for (i, &(name, hour)) in seasons::QUICK.iter().enumerate() {
            let tip = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
            if icon_button(ui, Vec2::new(w, 44.0), false, &tip, |p, r, c| {
                quick_icon(p, r, i, c)
            }) {
                sky.time.skip_to_hour(hour);
            }
        }
        if icon_button(ui, Vec2::new(w, 44.0), false, "Skip to tomorrow", skip_icon) {
            sky.time.days += 1.0;
        }
    });
}

/// The time slider: a track painted with the day's own colours, and a sun or moon thumb.
fn day_slider(ui: &mut egui::Ui, sky: &mut Sky) {
    let (outer, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 40.0),
        Sense::click_and_drag(),
    );
    let track = outer.shrink2(Vec2::new(18.0, 5.0));
    if let Some(pos) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            let h = ((pos.x - track.left()) / track.width()).clamp(0.0, 0.9999) * 24.0;
            sky.time.set_hour(h as f64);
        }
    }
    let p = ui.painter();
    // Colour stops across the day: night, dawn, day, golden hour, dusk, night.
    let stops: [(f32, Rgb); 9] = [
        (0.0, [0x1B, 0x1E, 0x3A]),
        (0.20, [0x2C, 0x2A, 0x55]),
        (0.26, [0xE5, 0x8A, 0x5A]),
        (0.34, [0x9B, 0xC0, 0xEA]),
        (0.50, [0x7F, 0xB0, 0xEC]),
        (0.66, [0x9B, 0xC0, 0xEA]),
        (0.73, [0xF5, 0x9A, 0x55]),
        (0.80, [0x3B, 0x2E, 0x5E]),
        (1.0, [0x1B, 0x1E, 0x3A]),
    ];
    let inner = track.shrink(1.0);
    let mut mesh = Mesh::default();
    for (t, c) in stops {
        let x = inner.left() + inner.width() * t;
        mesh.colored_vertex(Pos2::new(x, inner.top()), col(c));
        mesh.colored_vertex(Pos2::new(x, inner.bottom()), col(c));
    }
    for i in 0..(stops.len() as u32 - 1) {
        let a = i * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    p.add(Shape::mesh(mesh));
    p.rect_stroke(
        track,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, col(theme::STROKE)),
        StrokeKind::Outside,
    );
    // Hour ticks every six hours.
    for k in 1..4 {
        let x = track.left() + track.width() * k as f32 / 4.0;
        p.line_segment(
            [
                Pos2::new(x, track.bottom() - 5.0),
                Pos2::new(x, track.bottom() - 1.0),
            ],
            Stroke::new(1.0_f32, col_a(theme::CREAM, 0.5)),
        );
    }
    let hour = sky.time.hour() as f32;
    let c = Pos2::new(track.left() + track.width() * hour / 24.0, track.center().y);
    p.circle(
        c,
        17.0,
        col(theme::CREAM),
        Stroke::new(2.0_f32, col(theme::NIGHT)),
    );
    let icon = Rect::from_center_size(c, Vec2::splat(20.0));
    if (5.5..19.0).contains(&hour) {
        sun_icon(p, icon, col(theme::EMBER_PRESSED));
    } else {
        moon_icon(p, icon, col(theme::EMBER_PRESSED));
    }
    resp.on_hover_text("Drag to set the time");
}

fn season_row(ui: &mut egui::Ui, sky: &mut Sky) {
    let (season, day) = sky.date();
    let w = (ui.available_width() - 3.0 * 6.0) / 4.0;
    ui.horizontal(|ui| {
        for (i, name) in seasons::NAMES.iter().enumerate() {
            let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 54.0), Sense::click());
            let on = i as u32 == season;
            let p = ui.painter();
            let fill = if on {
                col(theme::EMBER)
            } else if resp.hovered() {
                col(theme::HAZE)
            } else {
                col(theme::DUSK)
            };
            let ink = if on {
                col(theme::NIGHT)
            } else {
                col(theme::CREAM)
            };
            p.rect(
                r,
                CornerRadius::same(10),
                fill,
                Stroke::new(1.0_f32, col(theme::STROKE)),
                StrokeKind::Inside,
            );
            season_icon(
                p,
                Rect::from_center_size(r.center() - Vec2::new(0.0, 9.0), Vec2::splat(20.0)),
                i as u32,
                ink,
            );
            p.text(
                r.center() + Vec2::new(0.0, 13.0),
                Align2::CENTER_CENTER,
                *name,
                body(13.0),
                ink,
            );
            if resp.clicked() {
                sky.time.set_season_day(&sky.cal, i as u32, day);
            }
        }
    });
}

fn day_grid(ui: &mut egui::Ui, sky: &mut Sky) {
    let (season, day) = sky.date();
    let n = sky.cal.season_days;
    let cols = 12;
    let gap = 4.0;
    let w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
    let rows = n.div_ceil(cols);
    for row in 0..rows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for c in 0..cols {
                let d = row * cols + c;
                if d >= n {
                    break;
                }
                let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click());
                let on = d == day;
                let p = ui.painter();
                let fill = if on {
                    col(theme::EMBER)
                } else if resp.hovered() {
                    col(theme::HAZE)
                } else {
                    col_a(theme::DUSK, 0.6)
                };
                p.rect(
                    r,
                    CornerRadius::same(5),
                    fill,
                    Stroke::new(1.0_f32, col_a(theme::STROKE, 0.7)),
                    StrokeKind::Inside,
                );
                p.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    format!("{}", d + 1),
                    body(11.5),
                    if on {
                        col(theme::NIGHT)
                    } else {
                        col(theme::MUTED)
                    },
                );
                if resp.clicked() {
                    sky.time.set_season_day(&sky.cal, season, d);
                }
            }
        });
    }
}

// ---------------------------------------------------------------- icons (drawn, no images)

fn sun_icon(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    let s = r.width() / 24.0;
    p.circle_filled(ctr, 4.2 * s, c);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        let d = Vec2::new(a.cos(), a.sin());
        p.line_segment(
            [ctr + d * 7.0 * s, ctr + d * 10.0 * s],
            Stroke::new(2.0 * s, c),
        );
    }
}

fn moon_icon(p: &egui::Painter, r: Rect, c: Color32) {
    // A crescent: the lit disc, then a disc of the background shape cut by drawing the outline as a path.
    let ctr = r.center();
    let s = r.width() / 24.0;
    let mut pts = Vec::new();
    let (r1, r2) = (8.0 * s, 6.5 * s);
    let off = Vec2::new(4.0 * s, -3.0 * s);
    for i in 0..=24 {
        let a = std::f32::consts::FRAC_PI_4 * 0.2 + i as f32 / 24.0 * (std::f32::consts::TAU - 0.9);
        let a = a + 0.9;
        pts.push(ctr + Vec2::new(a.cos(), a.sin()) * r1);
    }
    for i in (0..=24).rev() {
        let a = 0.9
            + std::f32::consts::FRAC_PI_4 * 0.2
            + i as f32 / 24.0 * (std::f32::consts::TAU - 0.9);
        pts.push(ctr + off + Vec2::new(a.cos(), a.sin()) * r2);
    }
    p.add(Shape::line(pts, Stroke::new(2.0 * s, c)));
}

fn horizon_icon(p: &egui::Painter, r: Rect, c: Color32, up: bool) {
    let s = r.width() / 24.0;
    let ctr = r.center() + Vec2::new(0.0, 3.0 * s);
    let st = Stroke::new(2.0 * s, c);
    p.line_segment(
        [
            ctr + Vec2::new(-9.0, 4.0) * s,
            ctr + Vec2::new(9.0, 4.0) * s,
        ],
        st,
    );
    let mut arc = Vec::new();
    for i in 0..=12 {
        let a = std::f32::consts::PI + i as f32 / 12.0 * std::f32::consts::PI;
        arc.push(
            ctr + Vec2::new(4.0, 0.0) * s + Vec2::new(a.cos(), a.sin()) * 5.0 * s
                - Vec2::new(4.0, -4.0) * s,
        );
    }
    p.add(Shape::line(arc, st));
    let (a, b) = if up { (-3.0, -10.0) } else { (-10.0, -3.0) };
    p.line_segment(
        [ctr + Vec2::new(0.0, a) * s, ctr + Vec2::new(0.0, b) * s],
        st,
    );
    let tip = ctr + Vec2::new(0.0, b) * s;
    let dir = if up { 1.0 } else { -1.0 };
    p.line_segment([tip, tip + Vec2::new(-2.5, 2.5 * dir) * s], st);
    p.line_segment([tip, tip + Vec2::new(2.5, 2.5 * dir) * s], st);
}

fn quick_icon(p: &egui::Painter, r: Rect, i: usize, c: Color32) {
    let r = Rect::from_center_size(r.center(), Vec2::splat(22.0));
    match i {
        0 => horizon_icon(p, r, c, true),
        1 => sun_icon(p, r, c),
        2 => horizon_icon(p, r, c, false),
        _ => moon_icon(p, r, c),
    }
}

fn skip_icon(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    for dx in [-5.0, 4.0] {
        let x = ctr.x + dx;
        p.add(Shape::convex_polygon(
            vec![
                Pos2::new(x - 4.0, ctr.y - 7.0),
                Pos2::new(x + 5.0, ctr.y),
                Pos2::new(x - 4.0, ctr.y + 7.0),
            ],
            c,
            Stroke::NONE,
        ));
    }
}

/// Sprout, sun, maple leaf, snowflake.
fn season_icon(p: &egui::Painter, r: Rect, season: u32, c: Color32) {
    let ctr = r.center();
    let s = r.width() / 24.0;
    let st = Stroke::new(1.8 * s, c);
    match season {
        0 => {
            p.line_segment(
                [
                    ctr + Vec2::new(0.0, 9.0) * s,
                    ctr + Vec2::new(0.0, -1.0) * s,
                ],
                st,
            );
            p.add(Shape::convex_polygon(
                vec![
                    ctr + Vec2::new(0.0, -1.0) * s,
                    ctr + Vec2::new(4.0, -8.0) * s,
                    ctr + Vec2::new(9.0, -8.0) * s,
                    ctr + Vec2::new(6.0, -2.0) * s,
                ],
                c,
                Stroke::NONE,
            ));
            p.add(Shape::convex_polygon(
                vec![
                    ctr + Vec2::new(0.0, 2.0) * s,
                    ctr + Vec2::new(-6.0, 1.0) * s,
                    ctr + Vec2::new(-8.0, -4.0) * s,
                    ctr + Vec2::new(-3.0, -3.0) * s,
                ],
                c,
                Stroke::NONE,
            ));
        }
        1 => sun_icon(p, r, c),
        2 => {
            // A sharp five-point star: straight edges and a small inner radius, to match the sharp plate.
            let mut pts = Vec::new();
            for k in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / 10.0;
                let rad = if k % 2 == 0 { 9.5 } else { 3.6 };
                pts.push(ctr + Vec2::new(a.cos(), a.sin()) * rad * s);
            }
            // The star is concave, so it is filled as triangles from its centre.
            for k in 0..10 {
                p.add(Shape::convex_polygon(
                    vec![ctr, pts[k], pts[(k + 1) % 10]],
                    c,
                    Stroke::NONE,
                ));
            }
        }
        _ => {
            for k in 0..3 {
                let a = k as f32 * std::f32::consts::PI / 3.0 + std::f32::consts::FRAC_PI_2;
                let d = Vec2::new(a.cos(), a.sin()) * 10.0 * s;
                p.line_segment([ctr - d, ctr + d], st);
                for end in [d, -d] {
                    let tip = ctr + end * 0.65;
                    let n = Vec2::new(-end.y, end.x).normalized() * 3.0 * s;
                    let back = -end.normalized() * 3.0 * s;
                    p.line_segment([tip, tip + back + n], st);
                    p.line_segment([tip, tip + back - n], st);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globals_match_the_shader_struct() {
        // atmosphere.wgsl's Globals: two mat4 (128 bytes), 12 ring vec4 (192), 16 lamps (256), 11 vec4 (176),
        // then the lantern
        // occupancy: 256 vec4<u32> (4096), the grid corner (16), then the wind (16) and the touch bodies and shake
        // (5 vec4, 80); the weather's four vec4 (64, with wx2), the rain grid's 288 vec4<u32> (4608) and the look (16).
        assert_eq!(std::mem::size_of::<crate::render::Globals>(), 9648);
    }

    #[test]
    fn direct_light_fades_through_the_sun_to_moon_hand_over() {
        // Walk two moon months minute by minute: wherever the light's direction jumps (the hand-over), its
        // strength must be close to zero, so the jump cannot be seen.
        let mut sky = Sky::default();
        let mut last: Option<(Vec3, f32)> = None;
        for m in 0..(16 * 24 * 60) {
            sky.time.days = m as f64 / (24.0 * 60.0);
            let u = sky.uniforms(1, 7);
            if let Some((dir, s)) = last {
                if dir.dot(u.light) < 0.95 {
                    assert!(
                        s.max(u.light_strength) < 0.05,
                        "jump at day {} with strength {s}",
                        sky.time.days
                    );
                }
            }
            last = Some((u.light, u.light_strength));
        }
    }

    #[test]
    fn the_light_never_drops_below_the_shadow_floor() {
        let mut sky = Sky::default();
        for i in 0..200 {
            sky.time.days = i as f64 * 0.13;
            let u = sky.uniforms(2, 7);
            assert!(u.light.y >= MIN_LIGHT_Y - 1e-4);
            assert!((u.light.length() - 1.0).abs() < 1e-4);
            assert!((0.0..=1.0).contains(&u.light_strength));
        }
    }

    #[test]
    fn night_light_is_the_moon() {
        let mut sky = Sky::default();
        // Full moon at midnight: the moon is up and the sun is down.
        sky.time.days = 4.0;
        let u = sky.uniforms(2, 7);
        assert!(u.sky_sun[1] < 0.0);
        assert!(u.light_strength > 0.2);
    }
}
