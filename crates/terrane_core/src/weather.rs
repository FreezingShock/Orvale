//! Weather: what the sky is doing at a moment of the world clock. Pure and deterministic: the same seed and the
//! same time always give the same weather, wherever the player is and whatever has loaded.
//!
//! The clock is cut into slots of `Climate::slot_hours` game hours. Each slot draws one `Kind` from the seed and
//! the slot number, weighted by the season the slot falls in. Neighbouring slots that draw the same kind join into
//! one longer spell. Across each slot boundary the weather hands over smoothly: the clouds gather first, then the
//! rain or snow follows, and after it stops the clouds break up last. Inside a spell the rain ebbs and swells on a
//! slow noise, so a long rain has showers and lulls.
//!
//! Whether falling water is rain or snow is the place's business: `form` takes how cold the season is and what
//! the local climate allows (a dry place, a place that never snows, a place that always does).

use crate::sky::{Calendar, WorldTime};

/// The sky's mood for one slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Clear,
    Cloudy,
    Rain,
    Storm,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Clear, Kind::Cloudy, Kind::Rain, Kind::Storm];

    /// The word used by commands and saves.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Clear => "clear",
            Kind::Cloudy => "cloudy",
            Kind::Rain => "rain",
            Kind::Storm => "storm",
        }
    }

    pub fn from_word(w: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word() == w)
    }

    /// The pure shape of each kind: (precipitation, overcast, wind, storm).
    pub fn shape(self) -> [f32; 4] {
        match self {
            Kind::Clear => [0.0, 0.0, 0.22, 0.0],
            Kind::Cloudy => [0.0, 0.55, 0.42, 0.0],
            Kind::Rain => [0.75, 0.85, 0.55, 0.0],
            Kind::Storm => [1.0, 1.0, 0.95, 1.0],
        }
    }
}

/// How often each kind comes in each season, and how long the weather holds. The game chooses these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    /// Relative chance of `[clear, cloudy, rain, storm]`, per season (spring, summer, autumn, winter).
    pub chances: [[f32; 4]; 4],
    /// How cold each season is, 0 warm to 1 freezing. Falling water is snow at 0.5 and over.
    pub cold: [f32; 4],
    /// Game hours in one weather slot.
    pub slot_hours: f64,
    /// Game hours the hand-over between two slots takes.
    pub blend_hours: f64,
    /// Chance that a morning (the dawn before each day) brings fog banks, per season (spring, summer, autumn, winter).
    pub fog_chance: [f32; 4],
}

impl Default for Climate {
    fn default() -> Self {
        Self {
            chances: [
                [0.35, 0.25, 0.30, 0.10],
                [0.60, 0.20, 0.10, 0.10],
                [0.35, 0.30, 0.25, 0.10],
                [0.30, 0.30, 0.35, 0.05],
            ],
            cold: [0.15, 0.0, 0.25, 1.0],
            slot_hours: 7.0,
            blend_hours: 1.6,
            fog_chance: [0.30, 0.12, 0.40, 0.25],
        }
    }
}

/// The weather at one moment, before the place has its say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// The kind of the slot the moment is in.
    pub kind: Kind,
    /// How hard it is raining or snowing, 0 to 1.
    pub precip: f32,
    /// How much cloud covers the sky, 0 to 1.
    pub overcast: f32,
    /// Wind strength, 0 calm to 1 a gale (before gusts).
    pub wind: f32,
    /// Where the wind blows toward, a unit vector in x and z.
    pub wind_dir: [f32; 2],
    /// How stormy it is, 0 to 1: lightning and thunder follow this.
    pub storm: f32,
    /// How cold the season is, 0 to 1 (see `Climate::cold`).
    pub cold: f32,
    /// How thick the morning fog banks lie, 0 (none) to 1 (thick). Banks form before dawn, hold, and burn off by
    /// late morning; rain and gales clear them. Where they lie is the renderer's business (low and patchy).
    pub fog: f32,
}

fn mix_u64(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// A number in [0, 1) from the seed, a salt and a slot.
fn unit(seed: u64, salt: u64, i: i64) -> f32 {
    (mix_u64(
        seed ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (i as u64).wrapping_mul(0xa24b_aed4_963e_e407),
    ) >> 40) as f32
        / (1u64 << 24) as f32
}

/// Smooth 1D value noise over `t`, 0 to 1.
fn noise1(seed: u64, salt: u64, t: f64) -> f32 {
    let i = t.floor();
    let f = (t - i) as f32;
    let f = f * f * (3.0 - 2.0 * f);
    let a = unit(seed, salt, i as i64);
    let b = unit(seed, salt, i as i64 + 1);
    a + (b - a) * f
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The kind drawn for slot `i`, weighted by the season weights at the slot's middle.
pub fn slot_kind(climate: &Climate, cal: &Calendar, seed: u64, i: i64) -> Kind {
    let mid = WorldTime {
        days: (i as f64 + 0.5) * climate.slot_hours / 24.0,
    };
    let w = mid.season_weights(cal);
    let mut c = [0.0f32; 4];
    for (s, ws) in w.iter().enumerate() {
        for (k, ck) in c.iter_mut().enumerate() {
            *ck += ws * climate.chances[s][k].max(0.0);
        }
    }
    let total: f32 = c.iter().sum();
    if total <= 0.0 {
        return Kind::Clear;
    }
    let mut r = unit(seed, 0x57ea_7e01, i) * total;
    for (k, ck) in c.iter().enumerate() {
        if r < *ck {
            return Kind::ALL[k];
        }
        r -= ck;
    }
    Kind::Clear
}

/// The slot holding `t` and how far through it, 0 to 1.
pub fn slot_of(climate: &Climate, t: WorldTime) -> (i64, f64) {
    let h = t.days * 24.0 / climate.slot_hours.max(0.01);
    let i = h.floor();
    (i as i64, h - i)
}

/// The weather at `t`.
pub fn sample(climate: &Climate, cal: &Calendar, seed: u64, t: WorldTime) -> Sample {
    let (i, f) = slot_of(climate, t);
    let here = slot_kind(climate, cal, seed, i);
    let blend = (climate.blend_hours / climate.slot_hours).clamp(0.01, 0.9);
    // Which neighbour the moment is handing over with, and how far: 0 at the edge of the blend window, 0.5 on the
    // boundary itself, so both sides of a boundary agree.
    let (other, t_other) = if f < blend * 0.5 {
        (slot_kind(climate, cal, seed, i - 1), 0.5 - f / blend)
    } else if f > 1.0 - blend * 0.5 {
        (
            slot_kind(climate, cal, seed, i + 1),
            0.5 - (1.0 - f) / blend,
        )
    } else {
        (here, 0.0)
    };
    let a = here.shape();
    let b = other.shape();
    let k = t_other as f32;
    // Clouds lead and linger: overcast takes the cloudier side early, the rain only follows once over the middle.
    let cloud_k = |x: f32, y: f32| -> f32 {
        let lead = smooth(0.0, 0.5, k);
        x.max(y * lead) * (1.0 - k) + y.max(x * lead) * k
    };
    let lerp = |x: f32, y: f32| x + (y - x) * smooth(0.0, 1.0, k);
    let overcast = cloud_k(a[1], b[1]).min(1.0);
    let rain_k = smooth(0.25, 0.75, k);
    let mut precip = a[0] + (b[0] - a[0]) * rain_k;
    // Showers and lulls inside a spell, over about an hour of game time.
    let hours = t.days * 24.0;
    let ebb = 0.55 + 0.45 * noise1(seed, 0xeb, hours * 0.9);
    precip *= ebb;
    let storm = a[3] + (b[3] - a[3]) * rain_k;
    let gust_free = lerp(a[2], b[2]);
    // The wind turns slowly over the days.
    let ang = noise1(seed, 0x0d1, t.days * 0.7) * std::f32::consts::TAU * 2.0;
    let cold_w = t.season_weights(cal);
    let cold = (0..4).map(|s| cold_w[s] * climate.cold[s]).sum::<f32>();
    let fog = fog_at(climate, cal, seed, t, precip, gust_free);
    Sample {
        kind: here,
        precip: precip.clamp(0.0, 1.0),
        overcast,
        wind: gust_free.clamp(0.0, 1.0),
        wind_dir: [ang.cos(), ang.sin()],
        storm: storm.clamp(0.0, 1.0),
        cold: cold.clamp(0.0, 1.0),
        fog,
    }
}

/// Morning fog: each day draws whether the dawn brings banks (more likely in the damp seasons) and how thick. The
/// banks gather from about 3:30, are thickest round 6:00 to 8:30 and are gone by 11:30. Rain and gales keep them away.
pub fn fog_at(
    climate: &Climate,
    cal: &Calendar,
    seed: u64,
    t: WorldTime,
    precip: f32,
    wind: f32,
) -> f32 {
    let day = t.days.floor();
    let hour = ((t.days - day) * 24.0) as f32;
    let dawn = smooth(3.5, 6.0, hour) * (1.0 - smooth(8.5, 11.5, hour));
    if dawn <= 0.0 {
        return 0.0;
    }
    let w = WorldTime { days: day + 0.25 }.season_weights(cal);
    let chance: f32 = (0..4).map(|s| w[s] * climate.fog_chance[s].max(0.0)).sum();
    let d = day as i64;
    if unit(seed, 0xf09_ba2c, d) >= chance {
        return 0.0;
    }
    let thick = 0.45 + 0.55 * unit(seed, 0xf09_7b1c, d);
    let calm = 1.0 - smooth(0.45, 0.85, wind);
    let dry = 1.0 - smooth(0.05, 0.5, precip);
    (thick * dawn * calm * dry).clamp(0.0, 1.0)
}

/// What a place allows to fall.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Local {
    /// How much of the sky's precipitation reaches the ground here, 0 (dry) to 1.
    pub wet: f32,
    /// It never snows here: snow falls as rain (or not at all where it is dry).
    pub never_snow: bool,
    /// It always snows here when anything falls.
    pub always_snow: bool,
}

/// Splits the precipitation into (rain, snow) for a place.
pub fn form(s: &Sample, place: Local) -> (f32, f32) {
    let p = s.precip * place.wet.clamp(0.0, 1.0);
    let snow_k = if place.never_snow {
        0.0
    } else if place.always_snow {
        1.0
    } else {
        smooth(0.42, 0.58, s.cold)
    };
    (p * (1.0 - snow_k), p * snow_k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cal() -> Calendar {
        Calendar {
            day_seconds: 1440.0,
            season_days: 24,
            ..Calendar::default()
        }
    }

    #[test]
    fn fog_comes_at_dawn_only_on_some_days() {
        let (c, cal) = (Climate::default(), cal());
        let (mut foggy, mut clear) = (0, 0);
        for d in 0..200 {
            let at = |h: f64| {
                fog_at(
                    &c,
                    &cal,
                    5,
                    WorldTime {
                        days: d as f64 + h / 24.0,
                    },
                    0.0,
                    0.2,
                )
            };
            assert_eq!(at(1.0), 0.0, "no fog at night");
            assert_eq!(at(13.0), 0.0, "no fog in the afternoon");
            assert_eq!(at(18.0), 0.0);
            if at(7.0) > 0.2 {
                foggy += 1;
            } else {
                clear += 1;
            }
        }
        assert!(foggy > 15 && clear > 60, "foggy {foggy}, clear {clear}");
    }

    #[test]
    fn rain_and_gales_clear_the_fog() {
        let (c, cal) = (Climate::default(), cal());
        for d in 0..100 {
            let t = WorldTime {
                days: d as f64 + 7.0 / 24.0,
            };
            if fog_at(&c, &cal, 5, t, 0.0, 0.2) > 0.3 {
                assert_eq!(fog_at(&c, &cal, 5, t, 0.6, 0.2), 0.0);
                assert_eq!(fog_at(&c, &cal, 5, t, 0.0, 0.95), 0.0);
                return;
            }
        }
        panic!("no foggy morning in 100 days");
    }

    #[test]
    fn same_seed_same_weather() {
        let (c, cal) = (Climate::default(), cal());
        for d in 0..200 {
            let t = WorldTime {
                days: d as f64 * 0.37,
            };
            assert_eq!(sample(&c, &cal, 7, t), sample(&c, &cal, 7, t));
        }
    }

    #[test]
    fn hands_over_without_jumps() {
        let (c, cal) = (Climate::default(), cal());
        let step = 1.0 / (24.0 * 60.0); // one game minute
        let mut last = sample(&c, &cal, 2026, WorldTime { days: 0.0 });
        for n in 1..(24 * 60 * 20) {
            let s = sample(
                &c,
                &cal,
                2026,
                WorldTime {
                    days: n as f64 * step,
                },
            );
            assert!(
                (s.overcast - last.overcast).abs() < 0.05,
                "overcast jumped at {n}"
            );
            assert!(
                (s.precip - last.precip).abs() < 0.05,
                "precip jumped at {n}"
            );
            assert!((s.wind - last.wind).abs() < 0.05, "wind jumped at {n}");
            last = s;
        }
    }

    #[test]
    fn rain_comes_under_cloud() {
        let (c, cal) = (Climate::default(), cal());
        for n in 0..5000 {
            let s = sample(
                &c,
                &cal,
                99,
                WorldTime {
                    days: n as f64 * 0.013,
                },
            );
            if s.precip > 0.2 {
                assert!(s.overcast >= 0.5, "rain from a clear sky at {n}: {s:?}");
            }
        }
    }

    #[test]
    fn every_kind_comes_and_winter_is_cold() {
        let (c, cal) = (Climate::default(), cal());
        let mut seen = std::collections::HashSet::new();
        for i in 0..400 {
            seen.insert(slot_kind(&c, &cal, 5, i));
        }
        assert_eq!(seen.len(), 4);
        let winter = WorldTime::at(&cal, 3, 12, 12.0);
        let summer = WorldTime::at(&cal, 1, 12, 12.0);
        assert!(sample(&c, &cal, 5, winter).cold > 0.6);
        assert!(sample(&c, &cal, 5, summer).cold < 0.2);
    }

    #[test]
    fn places_decide_the_form() {
        let s = Sample {
            kind: Kind::Rain,
            precip: 0.8,
            overcast: 1.0,
            wind: 0.5,
            wind_dir: [1.0, 0.0],
            storm: 0.0,
            cold: 1.0,
            fog: 0.0,
        };
        let open = Local {
            wet: 1.0,
            ..Local::default()
        };
        assert_eq!(form(&s, open).0, 0.0);
        assert!(form(&s, open).1 > 0.7);
        let steppe = Local {
            wet: 1.0,
            never_snow: true,
            always_snow: false,
        };
        assert!(form(&s, steppe).0 > 0.7);
        assert_eq!(form(&s, steppe).1, 0.0);
        let desert = Local {
            wet: 0.0,
            never_snow: true,
            always_snow: false,
        };
        assert_eq!(form(&s, desert), (0.0, 0.0));
    }
}
