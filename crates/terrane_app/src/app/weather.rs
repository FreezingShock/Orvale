//! The weather in the app: the engine's weather model (`terrane_core::weather`) eased into what the eye sees.
//!
//! The model says what the sky should be doing at this moment of the world clock; this file follows it slowly, so
//! a change of weather or of place always fades. The clouds gather before the rain starts and break after it stops.
//! Ground gets wet under rain and dries after; snow settles on the tops of things in winter and melts after. A
//! rainbow may follow a rain in sunlight. Storms throw the odd lightning flash, and its thunder follows the flash.
//!
//! `/weather <clear|cloudy|rain|storm|snow> [hours]` holds a kind for a while, `/weather auto` gives the sky back.
//! `TERRANE_WEATHER=off` keeps every sky clear and draws no rain or snow.
//!
//! The wind is shared: `Weather::wind` (direction and strength, gusts included) feeds the sky, the rain's slant
//! and, through the globals' `wind` slot, every world shader that sways.
use glam::Vec2;
use terrane_core::sky::{Calendar, WorldTime};
use terrane_core::terrain::Biome;
use terrane_core::weather::{self, Climate, Kind, Local};

/// Whether weather runs at all (`TERRANE_WEATHER=off` turns it off, for benching and for A/B shots).
pub(crate) fn weather_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_WEATHER").as_deref() != Ok("off"))
}

/// Real seconds for each eased value to move about two thirds of the way to its target.
const OVERCAST_SECS: f32 = 25.0;
/// How much faster the sky turns right after a pick in the pause menu, and for how many real seconds.
const HURRY: f32 = 16.0;
const HURRY_SECS: f32 = 6.0;
const PRECIP_SECS: f32 = 14.0;
const WIND_SECS: f32 = 8.0;
/// Real seconds for open ground to soak through in full rain, and to dry under a clear sky.
const SOAK_SECS: f32 = 45.0;
const DRY_SECS: f32 = 200.0;
/// Toggles for snow on the ground. `TERRANE_SNOW_LAYERS=off`: weather lays no snow layer blocks and the shader's flat
/// settled cover is used alone, as before. `TERRANE_SNOW_SHADER=on` keeps that flat cover on top of the layers too.
pub(crate) fn snow_layers_on() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *C.get_or_init(|| std::env::var("TERRANE_SNOW_LAYERS").as_deref() != Ok("off"))
}
pub(crate) fn snow_shader_on() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *C.get_or_init(|| {
        !snow_layers_on() || std::env::var("TERRANE_SNOW_SHADER").as_deref() == Ok("on")
    })
}
/// Seconds between snow bursts (`Weather::snow_bursts`), and how many a capture lays at once.
const SNOW_BURST_SECS: f32 = 2.4;
const SNOW_CAPTURE_BURSTS: u32 = 600;

/// Real seconds for snow to settle fully, and to melt once it is no longer winter-cold.
const SETTLE_SECS: f32 = 120.0;
const MELT_SECS: f32 = 240.0;
/// Seconds for settled snow to clear where it never snows.
const NEVER_SNOW_MELT_SECS: f32 = 20.0;
/// How long a rainbow stays, in real seconds, and how long it takes to fade in and out.
const RAINBOW_SECS: f32 = 150.0;
const RAINBOW_FADE: f32 = 20.0;

/// Toggles (each `=off`): `TERRANE_FOG_BANKS` (no morning fog banks), `TERRANE_LIGHTNING` (storms flash the sky but
/// draw no bolt), `TERRANE_PUDDLES` (rain leaves the ground wet but no standing puddles).
fn env_on(name: &str, cell: &'static std::sync::OnceLock<bool>) -> bool {
    *cell.get_or_init(|| std::env::var(name).as_deref() != Ok("off"))
}
pub(crate) fn fog_banks_on() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    env_on("TERRANE_FOG_BANKS", &C)
}
pub(crate) fn lightning_on() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    env_on("TERRANE_LIGHTNING", &C)
}
pub(crate) fn puddles_on() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    env_on("TERRANE_PUDDLES", &C)
}

/// Real seconds for fog banks to gather or lift (about two thirds of the way), for a puddle to fill in full rain,
/// and for puddles to dry on a clear day (they outlast the wet look of the ground).
const FOG_SECS: f32 = 40.0;
const PUDDLE_FILL_SECS: f32 = 70.0;
const PUDDLE_DRY_SECS: f32 = 700.0;

/// One thunderclap on its way: seconds until it is heard, how loud (0 far, 1 close), and where the bolt struck
/// (radians, world azimuth).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Thunder {
    pub(crate) wait: f32,
    pub(crate) near: f32,
    pub(crate) azimuth: f32,
}

/// Whether the ground at world (x, z) holds a puddle at this level (0 to 1). The same shape the surface shader draws
/// (`puddle` in shader.wgsl: two scales of value noise on the 1/16 grid), computed on the CPU for footsteps. Pass the
/// level already reduced by settled snow.
pub(crate) fn puddle_at(level: f32, x: f32, z: f32) -> bool {
    if level <= 0.01 {
        return false;
    }
    let (px, pz) = ((x * 16.0).floor() / 16.0, (z * 16.0).floor() / 16.0);
    let shape = value_noise(px * 0.23 + 3.7, pz * 0.23 + 3.7) * 0.8
        + value_noise(px * 1.1 + 11.3, pz * 1.1 + 11.3) * 0.2;
    shape >= 0.80 - 0.30 * level
}

/// The shader's integer hash (atmosphere.wgsl `apcg`, `ah21`) and its smooth value noise `avn`.
fn pcg(v: u32) -> u32 {
    let s = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}
fn corner(x: f32, y: f32) -> f32 {
    let bits = |v: f32| {
        if v.to_bits() == 0x8000_0000 {
            0
        } else {
            v.to_bits()
        }
    };
    let h = pcg(bits(x) ^ pcg(bits(y).wrapping_add(0x9e37_79b9)));
    (h >> 8) as f32 / 16_777_216.0
}
fn value_noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = corner(ix, iy) + (corner(ix + 1.0, iy) - corner(ix, iy)) * fx;
    let b = corner(ix, iy + 1.0) + (corner(ix + 1.0, iy + 1.0) - corner(ix, iy + 1.0)) * fx;
    a + (b - a) * fy
}

/// What a forced kind becomes: snow is rain that the place lets fall as snow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Forced {
    Kind(Kind),
    Snow,
}

impl Forced {
    pub(crate) fn from_word(w: &str) -> Option<Forced> {
        if w == "snow" {
            return Some(Forced::Snow);
        }
        Kind::from_word(w).map(Forced::Kind)
    }
}

pub(crate) struct Weather {
    pub(crate) climate: Climate,
    /// What each biome lets fall (the game's table).
    local: fn(Biome) -> Local,
    /// A kind held by `/weather` (or a capture), and the world day it ends at (None: until changed).
    pub(crate) forced: Option<(Forced, Option<f64>)>,
    /// Captures snap every value to its target, so a shot is the same on every run.
    pub(crate) frozen: bool,
    /// The biome under the eye, set by the sky's biome watch.
    biome: Biome,
    /// In a place with weather of its own (a dimension): its own seed, only gentle showers, never snow, storm or
    /// weather carried over from home.
    realm: bool,
    // Eased state.
    rain: f32,
    snow: f32,
    overcast: f32,
    storm: f32,
    wind: f32,
    wind_dir: Vec2,
    wet: f32,
    snow_cover: f32,
    rainbow: f32,
    rainbow_left: f32,
    /// Rain recently strong enough for a rainbow to follow it, counting down in real seconds.
    rained: f32,
    flash: f32,
    /// A capture asked for soaked ground (`set_preset("wet")`).
    held_wet: bool,
    next_flash: f32,
    /// Thunder waiting to be heard.
    thunder: Vec<Thunder>,
    /// Fog banks eased in (0 none, 1 thick), standing water in puddles (0 none, 1 full), a capture holding either.
    fog: f32,
    puddle: f32,
    held_fog: Option<f32>,
    held_puddle: bool,
    /// The latest bolt: world azimuth, a seed for its shape (0 when the last flash was only cloud light), and the
    /// seconds left before its second stroke.
    bolt_az: f32,
    bolt_seed: f32,
    restrike: f32,
    restrike_peak: f32,
    /// A capture holds the lightning flash on (`set_preset("bolt")`).
    held_flash: bool,
    gust_clock: f32,
    rng: u64,
    /// Real seconds left in which the sky eases to a weather picked in the pause menu, many times faster than weather
    /// turns by itself and with the game paused, so the pick is seen.
    hurry: f32,
    primed: bool,
    /// Whether the season is cold enough for snow to lie (the model's `cold` past one half), as of the last step.
    cold: bool,
    /// Seconds to the next snow burst, and a count that makes each burst's dice differ.
    snow_wait: f32,
    snow_nonce: u64,
    /// A capture's snow has been laid.
    snow_laid: bool,
}

impl Weather {
    pub(crate) fn new(climate: Climate, local: fn(Biome) -> Local) -> Self {
        Weather {
            climate,
            local,
            forced: None,
            frozen: false,
            biome: Biome::Meadow,
            realm: false,
            rain: 0.0,
            snow: 0.0,
            overcast: 0.0,
            storm: 0.0,
            wind: 0.2,
            wind_dir: Vec2::X,
            wet: 0.0,
            snow_cover: 0.0,
            rainbow: 0.0,
            rainbow_left: 0.0,
            rained: 0.0,
            flash: 0.0,
            held_wet: false,
            next_flash: 12.0,
            thunder: Vec::new(),
            fog: 0.0,
            puddle: 0.0,
            held_fog: None,
            held_puddle: false,
            bolt_az: 0.0,
            bolt_seed: 0.0,
            restrike: 0.0,
            restrike_peak: 0.0,
            held_flash: false,
            gust_clock: 0.0,
            rng: 0x9e37_79b9_7f4a_7c15,
            hurry: 0.0,
            primed: false,
            cold: false,
            snow_wait: 0.0,
            snow_nonce: 0,
            snow_laid: false,
        }
    }

    /// What each biome lets fall, for the world thread's snow bursts.
    pub(crate) fn local_fn(&self) -> fn(Biome) -> Local {
        self.local
    }

    /// Enters or leaves a place with its own weather. The eased values snap to the new place's sky at once (the
    /// swap hides it), so nothing carries over. `TERRANE_REALM_WEATHER=off` keeps a realm's sky clear.
    pub(crate) fn set_realm(&mut self, on: bool) {
        if self.realm != on {
            self.realm = on;
            self.primed = false;
            self.forced = None;
            self.rained = 0.0;
            self.rainbow = 0.0;
            self.rainbow_left = 0.0;
            self.flash = 0.0;
            self.thunder.clear();
        }
    }

    /// Whether the realm's showers are falling hard enough to water crops.
    pub(crate) fn realm_showers(&self) -> bool {
        self.realm && self.rain > 0.25
    }

    /// Holds the weather `word` names from now on, or lets the climate decide again (None), and turns the sky to it
    /// in a few seconds.
    pub(crate) fn pick(&mut self, word: Option<&str>) {
        self.forced = word.and_then(Forced::from_word).map(|f| (f, None));
        self.hurry = HURRY_SECS;
    }

    /// The held weather as its `/weather` word, or None while the climate decides.
    pub(crate) fn held_word(&self) -> Option<&'static str> {
        self.forced.map(|(f, _)| match f {
            Forced::Kind(k) => k.word(),
            Forced::Snow => "snow",
        })
    }

    /// What the sky is doing now, in one word for a label.
    pub(crate) fn word(&self) -> &'static str {
        if self.storm > 0.4 {
            "Storm"
        } else if self.snow > 0.1 {
            "Snow"
        } else if self.rain > 0.1 {
            "Rain"
        } else if self.overcast > 0.45 {
            "Cloudy"
        } else {
            "Clear"
        }
    }

    pub(crate) fn set_biome(&mut self, b: Biome) {
        self.biome = b;
    }

    fn unit(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// The model's weather at `t`, with any forced kind put over it.
    fn target(&self, cal: &Calendar, seed: u64, t: WorldTime) -> (weather::Sample, Local) {
        if self.realm && self.forced.is_none() {
            return realm_target(&self.climate, cal, seed, t);
        }
        let mut s = weather::sample(&self.climate, cal, seed, t);
        let mut place = (self.local)(self.biome);
        if let Some((f, _)) = self.forced {
            let kind = match f {
                Forced::Kind(k) => k,
                Forced::Snow => Kind::Rain,
            };
            let [p, o, w, st] = kind.shape();
            s.kind = kind;
            s.precip = p;
            s.overcast = o;
            s.wind = w;
            s.storm = st;
            if f == Forced::Snow {
                // Snow on demand falls anywhere it may snow at all.
                s.cold = 1.0;
                place.wet = place.wet.max(0.6);
            } else if s.precip > 0.0 && !place.always_snow {
                s.cold = s.cold.min(0.3);
            }
        }
        (s, place)
    }

    /// One frame. `sun_y` is the true sun's height (rainbows need a sun). `running` is false while the game is
    /// paused: nothing moves then.
    pub(crate) fn step(
        &mut self,
        dt: f32,
        cal: &Calendar,
        seed: u64,
        t: WorldTime,
        sun_y: f32,
        running: bool,
    ) {
        if !weather_on() {
            return;
        }
        if let Some((_, Some(until))) = self.forced {
            if t.days >= until {
                self.forced = None;
            }
        }
        let (s, place) = self.target(cal, seed, t);
        self.cold = s.cold > 0.5;
        let (rain_t, snow_t) = weather::form(&s, place);
        let snap = self.frozen || !self.primed;
        self.primed = true;
        // Just picked in the pause menu: the sky itself turns quickly, paused or not. The ground (wet, snow, puddles)
        // keeps the game's own time.
        let sky_dt = if self.hurry > 0.0 {
            self.hurry -= dt;
            dt * HURRY
        } else if running {
            dt
        } else {
            0.0
        };
        let dt = if running { dt } else { 0.0 };
        let ease = |v: &mut f32, to: f32, secs: f32| {
            *v += (to - *v)
                * if snap {
                    1.0
                } else {
                    1.0 - (-sky_dt / secs).exp()
                };
        };
        ease(&mut self.overcast, s.overcast, OVERCAST_SECS);
        // Rain only falls from a sky that has clouded over, so the clouds always come first.
        let gate = smooth(0.35, 0.75, self.overcast);
        ease(&mut self.rain, rain_t * gate, PRECIP_SECS);
        ease(&mut self.snow, snow_t * gate, PRECIP_SECS * 1.5);
        ease(&mut self.storm, s.storm * gate, PRECIP_SECS);
        ease(&mut self.wind, s.wind, WIND_SECS);
        let k = if snap {
            1.0
        } else {
            1.0 - (-dt / WIND_SECS).exp()
        };
        self.wind_dir = (self.wind_dir + (Vec2::from_array(s.wind_dir) - self.wind_dir) * k)
            .normalize_or(Vec2::X);
        // Wet ground: soaks under rain, dries after, faster in sunshine.
        if snap {
            self.wet = if self.held_wet {
                1.0
            } else {
                (self.rain * 1.6).min(1.0)
            };
            self.snow_cover = if s.cold > 0.5 || place.always_snow {
                (self.snow * 2.0).min(1.0)
            } else {
                0.0
            };
        } else {
            if self.rain > 0.05 {
                self.wet = (self.wet + dt * self.rain / SOAK_SECS * 1.6).min(1.0);
            } else {
                let sun = 1.0 + 2.0 * smooth(0.0, 0.4, sun_y) * (1.0 - self.overcast);
                self.wet = (self.wet - dt * sun / DRY_SECS).max(0.0);
            }
            if self.snow > 0.05 {
                self.snow_cover = (self.snow_cover + dt * self.snow / SETTLE_SECS * 1.5).min(1.0);
            } else if place.never_snow {
                // Where it never snows (desert, steppe) settled snow is a leftover from elsewhere, and cold does not
                // keep it: it clears fast, whatever the season. (14 Dec: in a winter desert the cover held at full
                // and painted every top face flat white.)
                self.snow_cover = (self.snow_cover - dt / NEVER_SNOW_MELT_SECS).max(0.0);
            } else if s.cold < 0.45 && !place.always_snow {
                self.snow_cover = (self.snow_cover - dt / MELT_SECS).max(0.0);
            }
        }
        // Fog banks: the model's morning fog, eased so banks gather and lift slowly (a capture holds its own).
        let fog_t = match self.held_fog {
            _ if !fog_banks_on() => 0.0,
            Some(f) => f,
            None => s.fog,
        };
        // A realm's showers leave a soft mist over the wet ground, thin enough to stay cosy.
        let fog_t = if self.realm && fog_banks_on() && self.held_fog.is_none() {
            fog_t.max(0.4 * self.wet)
        } else {
            fog_t
        };
        ease(&mut self.fog, fog_t, FOG_SECS);
        // Puddles fill while it rains hard on soaked ground, and outlast the wet look: they take ~12 minutes to go.
        if !puddles_on() {
            self.puddle = 0.0;
        } else if snap && (self.held_puddle || self.frozen) {
            self.puddle = if self.held_puddle {
                1.0
            } else {
                (self.rain * 1.4).min(1.0)
            };
        } else if self.rain > 0.2 && self.wet > 0.8 {
            self.puddle = (self.puddle + dt * self.rain / PUDDLE_FILL_SECS).min(1.0);
        } else if self.rain < 0.05 {
            let sun = 1.0 + 2.0 * smooth(0.0, 0.4, sun_y) * (1.0 - self.overcast);
            self.puddle = (self.puddle - dt * sun / PUDDLE_DRY_SECS).max(0.0);
        }
        if self.snow_cover > 0.2 {
            self.puddle = (self.puddle - dt / 20.0).max(0.0);
        }
        // A rainbow: the rain was strong a little while ago, it has nearly stopped, and the sun is out and not high.
        if self.rain > 0.35 {
            self.rained = 90.0;
        } else {
            self.rained = (self.rained - dt).max(0.0);
        }
        let sun_ok = sun_y > 0.03 && sun_y < 0.75;
        if self.rained > 0.0
            && self.rain < 0.12
            && self.rain > 0.0
            && sun_ok
            && self.rainbow_left <= 0.0
        {
            self.rainbow_left = RAINBOW_SECS;
        }
        self.rainbow_left = (self.rainbow_left - dt).max(0.0);
        let shown = if sun_ok && self.rain < 0.3 {
            smooth(0.0, RAINBOW_FADE, self.rainbow_left).min(1.0)
        } else {
            0.0
        };
        if !self.frozen {
            ease(&mut self.rainbow, shown, 4.0);
        }
        // Lightning: storms only, every 8 to 30 s, a double flicker; its thunder after one to five seconds.
        self.flash = (self.flash - dt * 4.0).max(0.0);
        if self.frozen && self.held_flash {
            // A capture of a bolt holds the flash.
            self.flash = 0.95;
        }
        if !self.frozen && self.storm > 0.4 && running {
            self.next_flash -= dt;
            if self.next_flash <= 0.0 {
                self.next_flash = 8.0 + 22.0 * self.unit();
                let near = self.unit();
                self.flash = 0.5 + 0.5 * near;
                // A bolt shows only when the strike is near enough to see under the cloud; the rest is cloud light.
                let az = self.unit() * std::f32::consts::TAU;
                if lightning_on() && near > 0.25 {
                    self.bolt_az = az;
                    self.bolt_seed = 1.0 + self.unit() * 97.0;
                } else {
                    self.bolt_seed = 0.0;
                }
                // The strike flickers once more a moment later.
                self.restrike = 0.10 + 0.08 * self.unit();
                self.restrike_peak = self.flash * 0.8;
                // Light is instant, sound is not: a close strike cracks within a second, a far one rolls in after 4.
                let delay = 0.3 + 4.2 * (1.0 - near).powf(1.2);
                self.thunder.push(Thunder {
                    wait: delay,
                    near: 0.35 + 0.65 * near,
                    azimuth: az,
                });
            }
        }
        if self.restrike > 0.0 {
            self.restrike -= dt;
            if self.restrike <= 0.0 {
                self.flash = self.flash.max(self.restrike_peak);
            }
        }
        for th in self.thunder.iter_mut() {
            th.wait -= dt;
        }
        self.gust_clock = (self.gust_clock + dt) % 10_000.0;
    }

    /// Thunder whose time has come: loudness 0 to 1 (the near ones louder) and where the bolt struck. The sound
    /// plays it.
    pub(crate) fn take_thunder(&mut self) -> Vec<Thunder> {
        let due: Vec<Thunder> = self
            .thunder
            .iter()
            .filter(|t| t.wait <= 0.0)
            .copied()
            .collect();
        self.thunder.retain(|t| t.wait > 0.0);
        due
    }

    /// The wind: where it blows toward (unit, in x and z) and how hard, 0 to 1, gusts included.
    pub(crate) fn wind(&self) -> (Vec2, f32) {
        let c = self.gust_clock;
        let gust = 0.5 + 0.5 * ((c * 0.37).sin() * 0.6 + (c * 0.91 + 1.3).sin() * 0.4);
        let s = if weather_on() { self.wind } else { 0.2 };
        (self.wind_dir, (s * (0.75 + 0.45 * gust)).clamp(0.0, 1.0))
    }

    pub(crate) fn rain(&self) -> f32 {
        self.rain
    }
    pub(crate) fn snow(&self) -> f32 {
        self.snow
    }

    /// The snow bursts due this frame, as `(how hard it snows, whether it is cold enough to lie, burst count)`, or
    /// `None` when nothing is due. A burst is a few random tries in one chunk near the player (`Cmd::Snowfall`): it
    /// lays layers while it snows and thaws them in a warm spell. A capture lays its whole fall at once, once.
    pub(crate) fn snow_bursts(&mut self, dt: f32) -> Option<(f32, bool, u32)> {
        if !weather_on() || !snow_layers_on() {
            return None;
        }
        if self.frozen {
            if self.snow < 0.3 || self.snow_laid {
                return None;
            }
            self.snow_laid = true;
            return Some((self.snow, self.cold, SNOW_CAPTURE_BURSTS));
        }
        self.snow_wait -= dt;
        if self.snow_wait > 0.0 {
            return None;
        }
        // Heavier snow comes more often.
        self.snow_wait = SNOW_BURST_SECS / (0.4 + self.snow.min(1.0));
        let laying = self.snow > 0.05;
        (laying || !self.cold).then_some((self.snow, self.cold, 1))
    }

    /// A number that differs for each burst, to seed its dice.
    pub(crate) fn snow_seed(&mut self) -> u64 {
        self.snow_nonce = self.snow_nonce.wrapping_add(1);
        self.snow_nonce.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ self.rng
    }
    pub(crate) fn overcast(&self) -> f32 {
        self.overcast
    }
    pub(crate) fn wet(&self) -> f32 {
        self.wet
    }
    /// How thick the fog bank is now, 0 to 1 (eased; 0 with `TERRANE_FOG_BANKS=off`).
    pub(crate) fn fog(&self) -> f32 {
        self.fog
    }
    /// Standing water at world (x, z) from the sky's side: the puddle level less settled snow. The caller checks
    /// that the sky reaches the spot (no roof) and that the ground is dry land.
    pub(crate) fn puddle_at(&self, x: f32, z: f32) -> bool {
        weather_on() && puddle_at(self.puddle * (1.0 - self.snow_cover), x, z)
    }

    /// The globals' weather slots: `weather` (rain, snow, overcast, wet), `wind` (x, z direction, strength, gust
    /// clock), `wx` (rainbow, snow cover, lightning flash, storm) and `wx2` (bolt azimuth, bolt seed, fog banks,
    /// puddles). See atmosphere.wgsl.
    pub(crate) fn uniforms(&self) -> [[f32; 4]; 3] {
        if !weather_on() {
            return [[0.0; 4]; 3];
        }
        [
            [self.rain, self.snow, self.overcast, self.wet],
            // The flat settled cover is the old look; the snow layer blocks replace it (`snow_shader_on`).
            [
                self.rainbow,
                if snow_shader_on() {
                    self.snow_cover
                } else {
                    0.0
                },
                self.flash,
                self.storm,
            ],
            // `wx2`: the last bolt's azimuth and shape seed (0 none), fog bank thickness, puddle level.
            [
                self.bolt_az,
                if self.flash > 0.12 {
                    self.bolt_seed
                } else {
                    0.0
                },
                self.fog,
                self.puddle,
            ],
        ]
    }

    /// What the one wind field (`crate::wind::Wind`) should blow: its heading in radians and its strength on that
    /// field's 0 to 1.5 scale. A clear day gives about the field's calm breeze (0.35), a storm about 1.4. The field
    /// adds its own gusts in the shaders, so this is the eased weather wind without the sound's gust.
    pub(crate) fn wind_field(&self) -> Option<(f32, f32)> {
        if !weather_on() {
            return None;
        }
        Some((
            self.wind_dir.y.atan2(self.wind_dir.x),
            (self.wind * 1.55).clamp(0.0, 1.5),
        ))
    }

    /// A capture asks for weather: `rain`, `storm`, `snow`, `cloudy`, `clear` hold that kind, `rainbow` a clear sky
    /// with a rainbow just after rain, `wet` a clear sky over soaked ground.
    pub(crate) fn set_preset(&mut self, word: &str) {
        self.frozen = true;
        self.primed = false;
        self.held_wet = word == "wet" || word == "puddles";
        self.held_puddle = self.held_wet;
        self.held_fog = (word == "fog").then_some(1.0);
        self.rainbow = 0.0;
        self.fog = 0.0;
        // Nothing carries over from the preset before (a bolt held for one shot must not light the next).
        self.flash = 0.0;
        self.held_flash = false;
        self.bolt_seed = 0.0;
        self.restrike = 0.0;
        self.thunder.clear();
        match word {
            "fog" => {
                self.forced = Some((Forced::Kind(Kind::Clear), None));
            }
            "puddles" => {
                // The ground after a long rain: sun is out, clouds are breaking, the puddles stay.
                self.forced = Some((Forced::Kind(Kind::Cloudy), None));
            }
            "bolt" => {
                self.forced = Some((Forced::Kind(Kind::Storm), None));
                self.held_flash = true;
                self.flash = 0.95;
                self.bolt_az = 0.0;
                // `TERRANE_LIGHTNING=off` keeps the sky flash and draws no bolt.
                self.bolt_seed = if lightning_on() { 31.0 } else { 0.0 };
            }
            "rainbow" => {
                self.forced = Some((Forced::Kind(Kind::Cloudy), None));
                self.rainbow = 1.0;
                self.rainbow_left = RAINBOW_SECS;
            }
            "wet" => {
                self.forced = Some((Forced::Kind(Kind::Clear), None));
            }
            w => self.forced = Forced::from_word(w).map(|f| (f, None)),
        }
    }

    /// The `/weather` line: what the sky is doing now.
    pub(crate) fn reading(&self) -> String {
        let what = if self.storm > 0.4 {
            "a storm"
        } else if self.snow > 0.1 {
            "snow"
        } else if self.rain > 0.1 {
            "rain"
        } else if self.overcast > 0.45 {
            "cloud"
        } else {
            "clear skies"
        };
        let held = match self.forced {
            Some((_, Some(_))) => " (held)",
            Some((_, None)) => " (held until /weather auto)",
            None => "",
        };
        format!("Weather: {what}{held}")
    }
}

/// Splashes a second within `SPLASH_RADIUS` blocks of the eye in full rain, and drips under trees.
const SPLASHES: f32 = 55.0;
const SPLASH_RADIUS: f32 = 9.0;
const DRIPS: f32 = 7.0;

impl super::App {
    /// The rain's touch on the world near the eye: little splashes where drops land on open ground, rings where they
    /// land on water, and slow drops falling from the leaves under a tree. Off with `TERRANE_RAIN_FX=off`.
    pub(super) fn weather_fx(&mut self, dt: f32) {
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let off = *OFF.get_or_init(|| std::env::var("TERRANE_RAIN_FX").as_deref() == Ok("off"));
        let rain = self.weather.rain;
        if off || !weather_on() || rain < 0.03 || self.game.menu_open() {
            return;
        }
        let eye = self.player.pos;
        let n = SPLASHES * rain * dt + self.weather.unit() * 0.999;
        for _ in 0..n as u32 {
            let (a, r) = (
                self.weather.unit() * std::f32::consts::TAU,
                SPLASH_RADIUS * self.weather.unit().sqrt(),
            );
            let (x, z) = (eye.x + a.cos() * r, eye.z + a.sin() * r);
            let Some((top, water)) = self.rain.top(x.floor() as i32, z.floor() as i32) else {
                continue;
            };
            if top <= 0.0 || (top - eye.y).abs() > 14.0 {
                continue;
            }
            let at = [x, top + 0.02, z];
            let pool = &mut self.character.particles;
            if water && crate::water::rain_rings_on() {
                // The water surface draws its own rain rings (water.wgsl).
                continue;
            }
            if water {
                // A ring of four tiny beads skating out flat: reads as a ripple on the water.
                for k in 0..4 {
                    let ang = a + k as f32 * std::f32::consts::FRAC_PI_2;
                    pool.add(
                        terrane_core::particles::Particle::new(
                            at,
                            [ang.cos() * 0.7, 0.25, ang.sin() * 0.7],
                            0.32,
                            0.035,
                            [196, 214, 236],
                        )
                        .gravity(2.0)
                        .drag(5.0)
                        .opacity(0.55)
                        .curve(terrane_core::particles::Curve::Hold),
                    );
                }
            } else {
                // Two or three droplets bounce up and fall back.
                for k in 0..(2 + (self.weather.unit() * 1.99) as u32) {
                    let ang = a + k as f32 * 2.3;
                    let up = 1.2 + self.weather.unit() * 1.0;
                    pool.add(
                        terrane_core::particles::Particle::new(
                            at,
                            [ang.cos() * 0.6, up, ang.sin() * 0.6],
                            0.28,
                            0.04,
                            [206, 214, 240],
                        )
                        .fade_to([170, 180, 220])
                        .gravity(16.0)
                        .drag(1.5)
                        .opacity(0.6),
                    );
                }
            }
        }
        // Under a tree: now and then a fat drop falls from the leaves above.
        let cover = self.rain.cover(eye);
        let nd = DRIPS * rain * cover.leaves * dt + self.weather.unit() * 0.999;
        for _ in 0..nd as u32 {
            let (a, r) = (
                self.weather.unit() * std::f32::consts::TAU,
                6.0 * self.weather.unit().sqrt(),
            );
            let (x, z) = (eye.x + a.cos() * r, eye.z + a.sin() * r);
            let Some(h) = self.rain.height(x.floor() as i32, z.floor() as i32) else {
                continue;
            };
            if h & crate::rain_grid::H_LEAF == 0 {
                continue;
            }
            // The drop starts under the canopy's top and falls a few blocks, about where the leaves hang.
            let top = (h & 0x3fff) as f32;
            if top < eye.y - 2.0 || top > eye.y + 12.0 {
                continue;
            }
            let at = [x, top - 1.2 - self.weather.unit() * 1.5, z];
            self.character.particles.add(
                terrane_core::particles::Particle::new(
                    at,
                    [0.0, -2.0, 0.0],
                    0.9,
                    0.05,
                    [200, 212, 238],
                )
                .gravity(12.0)
                .streak(0.03)
                .opacity(0.7),
            );
        }
    }
}

/// Whether a realm has weather of its own (`TERRANE_REALM_WEATHER=off`: clear skies there).
fn realm_weather_on() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *C.get_or_init(|| std::env::var("TERRANE_REALM_WEATHER").as_deref() != Ok("off"))
}

/// A realm's weather: the same model on a seed of its own, so it never matches home, softened to gentle showers.
/// No snow, no storm, no lightning, calmer wind; mornings still mist.
fn realm_target(
    climate: &Climate,
    cal: &Calendar,
    seed: u64,
    t: WorldTime,
) -> (weather::Sample, Local) {
    let mut s = weather::sample(climate, cal, seed ^ 0x6172_6465_6e5f_7778, t);
    if !realm_weather_on() {
        s.precip = 0.0;
        s.overcast = 0.0;
    }
    s.cold = 0.0;
    s.storm = 0.0;
    s.precip = (s.precip * 0.6).min(0.55);
    s.overcast = s.overcast.min(0.7);
    s.wind *= 0.5;
    (
        s,
        Local {
            wet: 1.0,
            never_snow: true,
            always_snow: false,
        },
    )
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(_: Biome) -> Local {
        Local {
            wet: 1.0,
            never_snow: false,
            always_snow: false,
        }
    }

    fn cal() -> Calendar {
        Calendar {
            day_seconds: 1440.0,
            season_days: 24,
            ..Calendar::default()
        }
    }

    #[test]
    fn rain_follows_the_clouds() {
        let mut w = Weather::new(Climate::default(), local);
        let cal = cal();
        let t = WorldTime::at(&cal, 0, 3, 12.0);
        w.step(0.016, &cal, 1, t, 0.5, true);
        w.forced = Some((Forced::Kind(Kind::Rain), None));
        let mut first_rain_overcast = None;
        for _ in 0..(60 * 60) {
            w.step(1.0 / 60.0, &cal, 1, t, 0.5, true);
            if w.rain > 0.05 && first_rain_overcast.is_none() {
                first_rain_overcast = Some(w.overcast);
            }
        }
        assert!(first_rain_overcast.unwrap() > 0.3, "rain before the clouds");
        assert!(w.rain > 0.5);
        assert!(w.wet > 0.3);
    }

    #[test]
    fn a_pick_turns_the_sky_while_the_game_is_paused_and_nothing_else() {
        let mut w = Weather::new(Climate::default(), local);
        let cal = cal();
        let t = WorldTime::at(&cal, 1, 0, 12.0);
        w.pick(Some("clear"));
        w.step(0.016, &cal, 1, t, 0.5, true);
        w.pick(Some("storm"));
        assert_eq!(w.held_word(), Some("storm"));
        for _ in 0..(60 * 6) {
            w.step(1.0 / 60.0, &cal, 1, t, 0.5, false);
        }
        assert!(w.rain > 0.5 && w.word() == "Storm", "rain {}", w.rain);
        assert!(w.wet < 0.05, "the ground waits for the game");
        w.pick(None);
        assert_eq!(w.held_word(), None);
    }

    #[test]
    fn forced_snow_snows_and_settles() {
        let mut w = Weather::new(Climate::default(), local);
        let cal = cal();
        let t = WorldTime::at(&cal, 1, 3, 12.0);
        w.forced = Some((Forced::Snow, None));
        for _ in 0..(60 * 120) {
            w.step(1.0 / 60.0, &cal, 1, t, 0.5, true);
        }
        assert!(w.snow > 0.5 && w.rain < 0.05);
        assert!(w.snow_cover > 0.5);
    }

    #[test]
    fn snow_clears_where_it_never_snows_even_in_winter() {
        let mut w = Weather::new(Climate::default(), |_| Local {
            wet: 0.12,
            never_snow: true,
            always_snow: false,
        });
        let cal = cal();
        let t = WorldTime::at(&cal, 3, 3, 12.0);
        w.step(0.016, &cal, 1, t, 0.5, true);
        w.snow_cover = 1.0;
        for _ in 0..(60 * 30) {
            w.step(1.0 / 60.0, &cal, 1, t, 0.5, true);
        }
        assert!(w.snow_cover < 0.01, "cover {}", w.snow_cover);
    }

    #[test]
    fn puddles_spread_with_the_level_and_vanish_when_dry() {
        let count = |lvl: f32| {
            (0..4000)
                .filter(|i| {
                    puddle_at(
                        lvl,
                        (i % 80) as f32 * 0.7 - 20.0,
                        (i / 80) as f32 * 0.7 + 3.0,
                    )
                })
                .count()
        };
        assert_eq!(count(0.0), 0);
        let (small, full) = (count(0.3), count(1.0));
        assert!(small > 0 && full > small * 2, "small {small}, full {full}");
        assert!(
            full < 2600,
            "puddles must not cover everything: {full} of 4000"
        );
    }

    #[test]
    fn storms_flash_and_thunder_follows() {
        let mut w = Weather::new(Climate::default(), local);
        let cal = cal();
        let t = WorldTime::at(&cal, 1, 3, 12.0);
        w.forced = Some((Forced::Kind(Kind::Storm), None));
        let mut heard = 0;
        for _ in 0..(60 * 180) {
            w.step(1.0 / 60.0, &cal, 1, t, 0.5, true);
            heard += w.take_thunder().len();
        }
        assert!(
            heard >= 3,
            "only {heard} thunders in three minutes of storm"
        );
    }

    #[test]
    fn wind_stays_in_range() {
        let mut w = Weather::new(Climate::default(), local);
        let cal = cal();
        for n in 0..5000 {
            let t = WorldTime {
                days: n as f64 * 0.01,
            };
            w.step(0.1, &cal, 3, t, 0.5, true);
            let (d, s) = w.wind();
            assert!((d.length() - 1.0).abs() < 1e-3);
            assert!((0.0..=1.0).contains(&s));
        }
    }
}
