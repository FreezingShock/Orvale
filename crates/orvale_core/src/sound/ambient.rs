//! The sound of the place: beds of wind, leaves, water and cave air under everything, and spot sounds (birds,
//! crickets, frogs, an owl, a woodpecker, gulls, cave drips) dropped in at random. What plays follows the biome, the
//! hour, the season, the height of the eye, how open the sky is above it, and how much water and foliage is near.
//!
//! This is client-side and changes nothing in the world. Like `steps`, it is pure: the app feeds one `Scene` a frame
//! and plays the cues it answers. Its only randomness is its own seeded generator, so a run is repeatable.
//!
//! A bed is a 3 s clip under a sine window (`synth::Part::Bed`), started every 1.5 s, so two copies always overlap
//! and add to a steady level; each copy takes the bed's level of the moment, so a change of place fades over a few
//! seconds with no loops to cut. Wind gusts within each clip. Levels ease towards their targets over about 2 s.
use super::steps::Cue;
use super::synth::{
    Part::{self, Bed as BedPart, Crackle, Pulses, Warble},
    Rng,
};
use super::Sound;
use terrane_core::terrain::Biome;

/// A bed of sound under everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bed {
    /// Wind on open ground.
    Wind,
    /// High, exposed wind with a thin whistle: mountains, highland, snow.
    Gale,
    /// Leaves moving in the wind, near trees.
    Leaves,
    /// Water lapping at a shore or a river bank.
    Water,
    /// The low hum of air in an enclosed space: a cave, a deep pit, a sealed house.
    Cave,
    /// The muffled rumble under water.
    Underwater,
    /// The rush of falling water: a waterfall, a river stepping down, a spill the player made. Louder the nearer and
    /// taller the fall.
    Falls,
    /// Rain on open ground: a soft wide wash with a fine patter of drops in it, no hiss.
    Rain,
    /// Rain on the roof over the eye: a low, warm drumming, the coziest sound of a rainy day.
    RainRoof,
    /// Rain on leaves: a brighter pitter with the odd fat drop falling through.
    RainLeaves,
    /// A fog bank: a damp, close hush with the odd faint drip, the world gone soft and near.
    Fog,
}

impl Bed {
    pub const ALL: [Bed; 11] = [
        Bed::Wind,
        Bed::Gale,
        Bed::Leaves,
        Bed::Water,
        Bed::Cave,
        Bed::Underwater,
        Bed::Falls,
        Bed::Rain,
        Bed::RainRoof,
        Bed::RainLeaves,
        Bed::Fog,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Bed::Wind => "wind",
            Bed::Gale => "gale",
            Bed::Leaves => "leaves",
            Bed::Water => "water",
            Bed::Cave => "cave",
            Bed::Underwater => "underwater",
            Bed::Falls => "falls",
            Bed::Rain => "rain",
            Bed::RainRoof => "rain_roof",
            Bed::RainLeaves => "rain_leaves",
            Bed::Fog => "fog",
        }
    }
}

/// A sound dropped into the bed now and then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// A quick rising trill.
    Trill,
    /// A two-note whistle, up then down.
    Whistle,
    /// A short warbling song.
    Song,
    Cricket,
    Owl,
    Frog,
    Woodpecker,
    Gull,
    Drip,
    /// A drop off an eave or a branch into a puddle: a soft rounded plink.
    EaveDrip,
    /// Thunder far off: a long low roll with no crack. Played by the weather, never at random.
    Thunder,
    /// Thunder close by (under a second's delay): a sharp tearing crack, then a heavy roll. Played by the weather.
    ThunderCrack,
    /// A hawk's thin falling cry over high and dry country.
    Hawk,
    /// A wave running up the shore and drawing back.
    Surf,
    /// A cicada's rising buzz in the midday heat.
    Cicada,
    /// Snow settling and old ice ticking in the cold.
    Ice,
}

impl Spot {
    pub const ALL: [Spot; 16] = [
        Spot::Trill,
        Spot::Whistle,
        Spot::Song,
        Spot::Cricket,
        Spot::Owl,
        Spot::Frog,
        Spot::Woodpecker,
        Spot::Gull,
        Spot::Drip,
        Spot::EaveDrip,
        Spot::Thunder,
        Spot::ThunderCrack,
        Spot::Hawk,
        Spot::Surf,
        Spot::Cicada,
        Spot::Ice,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Spot::Trill => "trill",
            Spot::Whistle => "whistle",
            Spot::Song => "song",
            Spot::Cricket => "cricket",
            Spot::Owl => "owl",
            Spot::Frog => "frog",
            Spot::Woodpecker => "woodpecker",
            Spot::Gull => "gull",
            Spot::Drip => "drip",
            Spot::EaveDrip => "eave_drip",
            Spot::Thunder => "thunder",
            Spot::ThunderCrack => "thunder_crack",
            Spot::Hawk => "hawk",
            Spot::Surf => "surf",
            Spot::Cicada => "cicada",
            Spot::Ice => "ice",
        }
    }
}

/// Seconds of one bed clip, and how often a copy starts (half of it, so copies always overlap).
pub const BED_LENGTH: f32 = 3.0;
const BED_EVERY: f32 = BED_LENGTH * 0.5;

fn bed(hz: f32, q: f32, gain: f32, rate: f32, depth: f32) -> Part {
    BedPart {
        hz,
        q,
        gain,
        length: BED_LENGTH,
        rate,
        depth,
    }
}

#[allow(clippy::too_many_arguments)]
fn warble(
    at: f32,
    from: f32,
    to: f32,
    glide: f32,
    rate: f32,
    wobble: f32,
    gain: f32,
    decay: f32,
) -> Part {
    Warble {
        at,
        from,
        to,
        glide,
        rate,
        wobble,
        gain,
        rise: (decay * 0.3).min(0.02),
        decay,
    }
}

fn pulses(at: f32, hz: f32, gain: f32, decay: f32, count: u32, rate: f32, tail: f32) -> Part {
    Pulses {
        at,
        hz,
        gain,
        decay,
        count,
        rate,
        tail,
    }
}

/// What a bed is made of.
pub fn bed_parts(b: Bed) -> Vec<Part> {
    match b {
        // Wind breathes: slow, deep swells and a soft whistle on top, so it never reads as the steady rush of water.
        Bed::Wind => vec![
            bed(320.0, 0.9, 0.09, 0.13, 0.95),
            bed(1100.0, 2.2, 0.03, 0.29, 0.95),
        ],
        Bed::Gale => vec![
            bed(250.0, 0.7, 0.10, 0.17, 0.7),
            bed(1400.0, 3.0, 0.05, 0.31, 0.9),
        ],
        Bed::Leaves => vec![
            bed(3200.0, 0.8, 0.06, 0.4, 0.9),
            Crackle {
                at: 0.0,
                count: 60,
                hz: 4500.0,
                q: 1.8,
                gain: 0.02,
                decay: 0.004,
                window: BED_LENGTH - 0.1,
            },
        ],
        Bed::Water => vec![
            bed(500.0, 0.7, 0.10, 0.35, 0.95),
            bed(1600.0, 0.8, 0.04, 0.35, 0.95),
            Crackle {
                at: 0.0,
                count: 25,
                hz: 2600.0,
                q: 6.0,
                gain: 0.02,
                decay: 0.01,
                window: BED_LENGTH - 0.15,
            },
        ],
        Bed::Cave => vec![
            bed(110.0, 1.2, 0.09, 0.08, 0.4),
            bed(420.0, 2.0, 0.03, 0.11, 0.6),
        ],
        Bed::Underwater => vec![bed(180.0, 0.8, 0.14, 0.15, 0.5)],
        // A damp hush: a soft, low-mid breath that barely moves, and a few faint drips far apart.
        Bed::Fog => vec![
            bed(260.0, 0.9, 0.035, 0.05, 0.25),
            bed(900.0, 1.2, 0.01, 0.07, 0.3),
            Crackle {
                at: 0.3,
                count: 3,
                hz: 1600.0,
                q: 8.0,
                gain: 0.02,
                decay: 0.02,
                window: BED_LENGTH - 0.8,
            },
        ],
        // A broad low roar with a bright hiss of spray over it and a steady patter of drops, breathing slowly.
        Bed::Falls => vec![
            bed(240.0, 0.5, 0.12, 0.31, 0.35),
            bed(1100.0, 0.6, 0.07, 0.43, 0.4),
            bed(3600.0, 1.2, 0.03, 0.53, 0.5),
            Crackle {
                at: 0.0,
                count: 70,
                hz: 2200.0,
                q: 3.0,
                gain: 0.018,
                decay: 0.008,
                window: BED_LENGTH - 0.15,
            },
        ],
        // Rain is built to sit under everything for an hour without tiring the ear: the wash is low and broad (no
        // bright hiss), it breathes slowly, and the drops are soft, wide-band grains rather than clicks.
        Bed::Rain => vec![
            bed(650.0, 0.6, 0.05, 0.11, 0.25),
            bed(1900.0, 0.7, 0.012, 0.17, 0.3),
            Crackle {
                at: 0.0,
                count: 110,
                hz: 1700.0,
                q: 1.1,
                gain: 0.007,
                decay: 0.006,
                window: BED_LENGTH - 0.1,
            },
            Crackle {
                at: 0.0,
                count: 22,
                hz: 900.0,
                q: 2.0,
                gain: 0.010,
                decay: 0.012,
                window: BED_LENGTH - 0.1,
            },
        ],
        Bed::RainRoof => vec![
            bed(260.0, 0.7, 0.07, 0.09, 0.2),
            bed(850.0, 0.9, 0.018, 0.13, 0.3),
            Crackle {
                at: 0.0,
                count: 150,
                hz: 600.0,
                q: 1.4,
                gain: 0.009,
                decay: 0.014,
                window: BED_LENGTH - 0.1,
            },
        ],
        Bed::RainLeaves => vec![
            bed(1500.0, 0.8, 0.032, 0.21, 0.4),
            Crackle {
                at: 0.0,
                count: 110,
                hz: 2700.0,
                q: 2.4,
                gain: 0.009,
                decay: 0.005,
                window: BED_LENGTH - 0.1,
            },
            Crackle {
                at: 0.0,
                count: 12,
                hz: 1150.0,
                q: 3.0,
                gain: 0.02,
                decay: 0.02,
                window: BED_LENGTH - 0.2,
            },
        ],
    }
}

/// What a spot sound is made of.
pub fn spot_parts(s: Spot) -> Vec<Part> {
    match s {
        Spot::Hawk => vec![
            warble(0.0, 2900.0, 2100.0, 0.5, 22.0, 0.03, 0.045, 0.14),
            warble(0.0, 5800.0, 4200.0, 0.5, 22.0, 0.03, 0.008, 0.1),
        ],
        // The wash swells up, breaks into foam, then hisses back out.
        Spot::Surf => vec![
            Part::Band {
                at: 0.0,
                hz: 420.0,
                q: 0.5,
                gain: 0.06,
                rise: 0.9,
                decay: 0.35,
            },
            Part::Band {
                at: 0.7,
                hz: 1800.0,
                q: 0.6,
                gain: 0.03,
                rise: 0.35,
                decay: 0.45,
            },
            Part::Crackle {
                at: 1.0,
                count: 40,
                hz: 3000.0,
                q: 2.0,
                gain: 0.006,
                decay: 0.008,
                window: 0.9,
            },
        ],
        Spot::Cicada => vec![
            Part::Band {
                at: 0.0,
                hz: 5200.0,
                q: 9.0,
                gain: 0.05,
                rise: 0.5,
                decay: 0.25,
            },
            pulses(0.1, 5200.0, 0.012, 0.004, 90, 70.0, 0.5),
        ],
        Spot::Ice => vec![
            Part::Crackle {
                at: 0.0,
                count: 5,
                hz: 3400.0,
                q: 7.0,
                gain: 0.07,
                decay: 0.006,
                window: 0.3,
            },
            Part::Thump {
                at: 0.12,
                from: 220.0,
                to: 130.0,
                gain: 0.05,
                decay: 0.05,
            },
        ],
        Spot::Trill => (0..4)
            .map(|k| {
                warble(
                    k as f32 * 0.09,
                    3200.0,
                    4200.0,
                    0.05,
                    30.0,
                    0.03,
                    0.06,
                    0.02,
                )
            })
            .collect(),
        Spot::Whistle => vec![
            warble(0.0, 2600.0, 3300.0, 0.12, 6.0, 0.01, 0.07, 0.05),
            warble(0.28, 3000.0, 2200.0, 0.2, 6.0, 0.01, 0.06, 0.07),
        ],
        Spot::Song => [2800.0, 3600.0, 3100.0, 4200.0, 3400.0, 2600.0]
            .iter()
            .enumerate()
            .map(|(k, &hz)| {
                warble(
                    k as f32 * 0.075,
                    hz,
                    hz * 1.12,
                    0.04,
                    40.0,
                    0.05,
                    0.05,
                    0.02,
                )
            })
            .collect(),
        Spot::Cricket => vec![
            pulses(0.0, 4400.0, 0.03, 0.004, 4, 28.0, 0.8),
            pulses(0.35, 4400.0, 0.03, 0.004, 4, 28.0, 0.8),
        ],
        Spot::Owl => vec![
            warble(0.0, 420.0, 380.0, 0.3, 5.0, 0.02, 0.07, 0.08),
            warble(0.45, 440.0, 370.0, 0.4, 5.0, 0.02, 0.06, 0.14),
        ],
        Spot::Frog => vec![
            pulses(0.0, 330.0, 0.07, 0.012, 12, 32.0, 0.6),
            pulses(0.0, 660.0, 0.02, 0.008, 12, 32.0, 0.6),
        ],
        Spot::Woodpecker => vec![pulses(0.0, 1100.0, 0.07, 0.003, 14, 18.0, 0.5)],
        Spot::Gull => vec![
            warble(0.0, 1800.0, 1300.0, 0.25, 12.0, 0.04, 0.05, 0.08),
            warble(0.35, 1900.0, 1350.0, 0.2, 12.0, 0.04, 0.045, 0.07),
        ],
        Spot::Drip => vec![warble(0.0, 1500.0, 2600.0, 0.02, 0.0, 0.0, 0.06, 0.03)],
        Spot::EaveDrip => vec![
            warble(0.0, 720.0, 1250.0, 0.03, 0.0, 0.0, 0.045, 0.05),
            warble(0.012, 1900.0, 2400.0, 0.02, 0.0, 0.0, 0.012, 0.025),
        ],
        // The crack: a burst of bright, ragged clicks and a hard broadband snap, then the roll comes in under it
        // quicker and heavier than far thunder.
        Spot::ThunderCrack => vec![
            Part::Crackle {
                at: 0.0,
                count: 40,
                hz: 2600.0,
                q: 1.5,
                gain: 0.16,
                decay: 0.006,
                window: 0.18,
            },
            Part::Band {
                at: 0.0,
                hz: 1400.0,
                q: 0.5,
                gain: 0.22,
                rise: 0.002,
                decay: 0.05,
            },
            Part::Thump {
                at: 0.01,
                from: 120.0,
                to: 45.0,
                gain: 0.35,
                decay: 0.18,
            },
            Part::Band {
                at: 0.08,
                hz: 90.0,
                q: 0.8,
                gain: 0.28,
                rise: 0.12,
                decay: 0.9,
            },
            Part::Band {
                at: 0.6,
                hz: 60.0,
                q: 0.7,
                gain: 0.16,
                rise: 0.4,
                decay: 1.1,
            },
        ],
        // No crack, only the roll: a deep swell, a second wave and a long tail, all low.
        Spot::Thunder => vec![
            Part::Band {
                at: 0.0,
                hz: 75.0,
                q: 0.8,
                gain: 0.24,
                rise: 0.25,
                decay: 1.0,
            },
            Part::Band {
                at: 0.35,
                hz: 150.0,
                q: 0.9,
                gain: 0.10,
                rise: 0.35,
                decay: 0.8,
            },
            Part::Band {
                at: 1.1,
                hz: 55.0,
                q: 0.7,
                gain: 0.14,
                rise: 0.5,
                decay: 1.2,
            },
        ],
    }
}

/// One frame of the place, as the ambience needs it.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub dt: f32,
    /// The biome under the eye.
    pub biome: Biome,
    /// The hour of the day, 0 to 24.
    pub hour: f32,
    /// The season, 0 spring, 1 summer, 2 autumn, 3 winter.
    pub season: u32,
    /// The eye's height in blocks.
    pub eye_y: f32,
    /// How open the sky is above the eye, 0 (sealed in) to 1 (nothing overhead).
    pub open: f32,
    /// How much water is near, 0 to 1.
    pub water: f32,
    /// How much foliage is near, 0 to 1.
    pub leaves: f32,
    /// The eye is under water.
    pub underwater: bool,
    /// How loud falling water is here, 0 to 1: the falls near the eye, by height and distance (`falls_level`).
    pub falls: f32,
    /// The weather around the eye.
    pub weather: WeatherScene,
}

/// The weather, as the ambience hears it. All 0 to 1; the default is a dry, calm day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeatherScene {
    /// How hard it is raining (snow is silent and needs no bed).
    pub rain: f32,
    /// How hard it is snowing: snow hushes the birds and softens the wind.
    pub snow: f32,
    /// The wind's strength.
    pub wind: f32,
    /// A roof (not leaves) stops the rain over the eye.
    pub roof: bool,
    /// Leaves stop the rain over the eye.
    pub under_leaves: bool,
    /// Share of the ground within six blocks where rain falls past the eye's height.
    pub open: f32,
    /// Share of the tops within six blocks that are leaves.
    pub leaves: f32,
    /// How wet the open ground still is: drips go on a while after the rain.
    pub wet: f32,
    /// How thick the fog bank is around the eye, 0 (none) to 1 (thick).
    pub fog: f32,
}

/// How loud the falls near the eye are, 0 to 1, from each fall's distance and height in blocks. A ten-block fall reads
/// nearly full at 4 blocks, half at about 12 and is gone by 36. A river's two-block step is a riffle, a third as loud as its size
/// says, so a stepped river murmurs rather than roars. The loudest counts in full and the rest a quarter each, so a
/// row of feet along one wide step is not ten falls.
pub fn falls_level(falls: impl IntoIterator<Item = (f32, f32)>) -> f32 {
    let (mut sum, mut top) = (0.0f32, 0.0f32);
    for (dist, height) in falls {
        let size = (height / 10.0).clamp(0.1, 1.0).sqrt();
        let riffle = if height <= 2.0 { 0.35 } else { 1.0 };
        // Falls are a sound of their own spot: a big one carries about 30 blocks, a riffle under 25.
        let near = 1.0 / (1.0 + (dist / (4.0 + 8.0 * size)).powi(2));
        let reach = if height <= 2.0 { 14.0 } else { 26.0 };
        let l = riffle * size * near * (1.0 - smooth(reach, reach + 10.0, dist));
        sum += l;
        top = top.max(l);
    }
    (top + 0.25 * (sum - top)).min(1.0)
}

/// The overall level of the ambience against the World slider: well under footsteps and blocks.
pub const LEVEL: f32 = 0.32;
/// Seconds for the rain beds to move about two thirds of the way to a new level.
const RAIN_EASE: f32 = 4.0;
/// The open rain bed's level in a downpour, against 1 for the other beds (Nate, 12 Dec: rain was too heavy and loud).
const RAIN_TOP: f32 = 0.6;

/// The ambience state.
pub struct Ambience {
    /// Each bed's eased level, in `Bed::ALL` order.
    levels: [f32; 11],
    /// Seconds until the next copy of the beds starts.
    next_bed: f32,
    /// Which side the next bed copy leans to.
    left: bool,
    /// The first frame has set the levels straight to their targets (a world opens with its sound already there).
    primed: bool,
    rng: Rng,
    /// Seconds since the last spot of each kind, so one kind never stacks.
    since: [f32; 16],
}

impl Default for Ambience {
    fn default() -> Self {
        Self::new()
    }
}

/// 0 below `a`, 1 above `b`, a smooth curve between.
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Ambience {
    pub fn new() -> Self {
        Self {
            levels: [0.0; 11],
            next_bed: 0.0,
            left: false,
            primed: false,
            rng: Rng::new(0xA3B1_E7C0),
            since: [100.0; 16],
        }
    }

    /// The level each bed is heading for in `s`, in `Bed::ALL` order.
    pub fn targets(s: &Scene) -> [f32; 11] {
        if s.underwater {
            // A fall close by still carries through the water, as a dull rumble (the muffle takes its top off).
            let mut t = [0.0; 11];
            t[5] = 1.0;
            t[6] = 0.5 * s.falls.clamp(0.0, 1.0);
            // Heavy rain on the surface reaches down as a faint hush.
            t[7] = 0.15 * s.weather.rain.clamp(0.0, 1.0);
            return t;
        }
        // Higher is windier: from the sea up to about 60 blocks above it.
        let height = smooth(48.0, 110.0, s.eye_y);
        let exposed: f32 = match s.biome {
            Biome::Highland | Biome::Snow => 1.0,
            Biome::Desert | Biome::Steppe | Biome::Beach | Biome::Ocean => 0.8,
            Biome::Meadow | Biome::Marsh | Biome::Autumn => 0.6,
            Biome::Forest | Biome::PineForest | Biome::MapleSpruce | Biome::OldGrowth => 0.4,
            Biome::Cherry => 0.6,
        };
        let open = s.open.clamp(0.0, 1.0);
        let w = s.weather;
        // The weather's wind lifts the wind beds (a calm day is 0.2-0.35), and falling snow softens them.
        // A calm day (wind 0.2-0.35) keeps the wind bed under half its old level; a storm brings it up past it.
        let gusty =
            (0.45 + 0.75 * smooth(0.25, 0.9, w.wind)) * (1.0 - 0.35 * w.snow.clamp(0.0, 1.0));
        let wind = open * (0.35 + 0.65 * exposed.max(height)) * (1.0 - 0.4 * s.leaves) * gusty;
        let gale = open * smooth(0.5, 1.0, exposed * 0.5 + height + (w.wind - 0.6).max(0.0));
        let leaves = s.leaves.clamp(0.0, 1.0) * (0.4 + 0.6 * open) * (0.6 + 0.4 * exposed);
        let water = s.water.clamp(0.0, 1.0) * (0.3 + 0.7 * open);
        let cave = smooth(0.25, 0.0, open);
        // Falls are a sound of their own place, not of the sky: open or under a ledge they roar the same.
        let falls = s.falls.clamp(0.0, 1.0);
        // Fog is heard where it is seen: out in the open, fading under cover. It is a hush, so it stays low.
        let fog = 0.7 * w.fog.clamp(0.0, 1.0) * (0.3 + 0.7 * open);
        // Rain: what is overhead decides the voice. Under a roof the drumming leads and the open patter comes in
        // through doors and windows as far as the ground outside is near; under a tree the leaves patter.
        // Loudness grows slower than the rain itself, so a storm is fuller but never a wall of noise: full rain
        // sits at RAIN_TOP of the bed's level. Indoors the open rain drops to a far-off hush behind the roof's
        // drumming, which is itself softer than standing out in it; under a tree the canopy takes most of the open
        // rain and the leaf patter leads.
        let rain = w.rain.clamp(0.0, 1.0);
        let loud = RAIN_TOP * rain * (0.55 + 0.45 * rain);
        let r_open = w.open.clamp(0.0, 1.0);
        let roof = if w.roof { 1.0 } else { 0.0 };
        let under = if w.under_leaves { 1.0 } else { 0.0 };
        let rain_open = loud * r_open * (1.0 - 0.8 * roof) * (1.0 - 0.7 * under);
        let rain_roof = loud * roof * (0.42 + 0.13 * (1.0 - r_open));
        let rain_leaves =
            loud * (w.leaves.clamp(0.0, 1.0) * 0.4 + 0.4 * under).min(0.7) * (1.0 - 0.7 * roof);
        // In rain the wind and gale step back so a storm reads as rain and distance, not a roaring wall, and a
        // roof's drumming replaces the room's hollow tone.
        [
            wind * (1.0 - 0.35 * rain),
            gale * (1.0 - 0.5 * rain),
            leaves * (1.0 - 0.7 * rain),
            water * (1.0 - 0.5 * falls),
            cave * (1.0 - 0.85 * roof * rain),
            0.0,
            falls,
            rain_open,
            rain_roof,
            rain_leaves,
            fog,
        ]
    }

    /// How often each spot comes, a second, in `Spot::ALL` order. Zero where it does not belong.
    pub fn rates(s: &Scene) -> [f32; 16] {
        if s.underwater {
            return [0.0; 16];
        }
        let h = s.hour;
        let day = smooth(5.0, 7.0, h) * (1.0 - smooth(18.5, 20.5, h));
        let night = 1.0 - day;
        // Dusk and the first hours of night, when frogs call most.
        let dusk = smooth(18.0, 20.0, h) * (1.0 - smooth(23.5, 24.0, h))
            + (1.0 - smooth(0.0, 2.0, h)) * 0.6;
        let winter = s.season == 3;
        let open = s.open.clamp(0.0, 1.0);
        let birdy = match s.biome {
            Biome::Forest | Biome::Autumn | Biome::Meadow | Biome::Cherry => 1.0,
            Biome::MapleSpruce => 0.8,
            Biome::OldGrowth => 0.6,
            Biome::PineForest | Biome::Marsh => 0.7,
            Biome::Steppe | Biome::Beach => 0.3,
            Biome::Highland => 0.15,
            Biome::Desert | Biome::Snow | Biome::Ocean => 0.0,
        };
        let grassy = match s.biome {
            Biome::Meadow | Biome::Steppe | Biome::Autumn | Biome::Marsh => 1.0,
            Biome::Forest | Biome::PineForest | Biome::Beach => 0.5,
            _ => 0.0,
        };
        let season_k = if winter { 0.25 } else { 1.0 };
        let w = s.weather;
        // Birds go quiet in rain and snow; frogs love the rain.
        let hush = (1.0 - w.rain.clamp(0.0, 1.0))
            * (1.0 - 0.8 * w.snow.clamp(0.0, 1.0))
            * (1.0 - 0.7 * w.fog.clamp(0.0, 1.0));
        let birds = day * birdy * season_k * open * (0.4 + 0.6 * s.leaves) * hush;
        // Drips at an edge: under cover with open ground near (a porch, a doorway, the rim of a tree), while it rains
        // and for a while after.
        let covered = w.roof || w.under_leaves;
        let edge = if covered {
            smooth(0.02, 0.2, w.open) * (1.0 - smooth(0.7, 1.0, w.open))
        } else {
            0.25 * w.leaves.clamp(0.0, 1.0)
        };
        let drips = edge * (0.9 * w.rain.clamp(0.0, 1.0) + 0.5 * smooth(0.3, 1.0, w.wet));
        let woods = matches!(
            s.biome,
            Biome::Forest
                | Biome::PineForest
                | Biome::Autumn
                | Biome::MapleSpruce
                | Biome::OldGrowth
        ) as u8 as f32;
        // High and dry country has a hawk; the hot flats have cicadas around midday in the warm seasons.
        let raptor = match s.biome {
            Biome::Highland => 1.0,
            Biome::Desert => 0.7,
            Biome::Steppe => 0.5,
            _ => 0.0,
        };
        let hot = matches!(s.biome, Biome::Desert | Biome::Steppe) && s.season < 3;
        let noon = smooth(9.0, 12.0, h) * (1.0 - smooth(15.0, 18.0, h));
        let snowy = (s.biome == Biome::Snow) as u8 as f32;
        let marsh = (s.biome == Biome::Marsh) as u8 as f32;
        let shore = matches!(s.biome, Biome::Beach | Biome::Ocean) as u8 as f32;
        [
            0.10 * birds,
            0.06 * birds,
            0.05 * birds,
            if winter {
                0.0
            } else {
                0.9 * night * grassy * open * hush
            },
            0.02 * night * woods * open,
            if winter {
                0.0
            } else {
                0.35 * dusk
                    * (marsh + s.water).min(1.0)
                    * open
                    * (1.0 + 1.5 * w.rain.clamp(0.0, 1.0))
            },
            0.02 * day * woods * season_k * open,
            0.05 * day * shore * open,
            0.25 * smooth(0.2, 0.0, open),
            1.4 * drips,
            // Thunder comes from the weather (`thunder`, `thunder_crack`), never at random.
            0.0,
            0.0,
            0.03 * day * raptor * open * hush,
            0.16 * shore * open,
            if hot { 0.07 * noon * open * hush } else { 0.0 },
            0.05 * snowy * open,
        ]
    }

    /// Thunder the weather heard: `near` 0 (far, soft) to 1 (close), from the side given by `pan` (-1 left to 1
    /// right; where the bolt struck). Softened under a roof, never loud enough to startle.
    pub fn thunder(&mut self, near: f32, pan: f32, s: &Scene, out: &mut Vec<Cue>) {
        if s.underwater {
            return;
        }
        let roof = if s.weather.roof { 0.55 } else { 1.0 };
        out.push(Cue {
            sound: Sound::Spot(Spot::Thunder),
            gain: LEVEL * (0.22 + 0.33 * near.clamp(0.0, 1.0)) * roof,
            pan: pan.clamp(-1.0, 1.0),
        });
    }

    /// A close strike (the weather's `near` above about 0.7, under a second's delay): the crack and its heavy roll,
    /// from the side given by `pan` (-1 left to 1 right). Play this instead of `thunder` for that strike. Softened
    /// under a roof; loud but kept under a break's level so it lands without startling.
    pub fn thunder_crack(&mut self, near: f32, pan: f32, s: &Scene, out: &mut Vec<Cue>) {
        if s.underwater {
            return;
        }
        let roof = if s.weather.roof { 0.5 } else { 1.0 };
        out.push(Cue {
            sound: Sound::Spot(Spot::ThunderCrack),
            gain: LEVEL * (0.45 + 0.35 * near.clamp(0.0, 1.0)) * roof,
            pan: pan.clamp(-1.0, 1.0),
        });
    }

    /// Reads one frame and pushes the sounds it starts onto `out`.
    pub fn update(&mut self, s: &Scene, out: &mut Vec<Cue>) {
        let targets = Self::targets(s);
        // Ease towards the targets with a time constant of about 2 s.
        let k = |secs: f32| {
            if self.primed {
                1.0 - (-s.dt / secs).exp()
            } else {
                1.0
            }
        };
        let (fast, slow) = (k(2.0), k(RAIN_EASE));
        self.primed = true;
        for (i, (l, t)) in self.levels.iter_mut().zip(targets).enumerate() {
            // The rain beds swell and fade over several seconds, so stepping under a roof or a tree turns the sound
            // round gently and rain never starts or stops with a jolt.
            let k = if i >= 7 { slow } else { fast };
            *l += (t - *l) * k;
        }
        self.next_bed -= s.dt;
        if self.next_bed <= 0.0 {
            self.next_bed += BED_EVERY;
            self.left = !self.left;
            for (i, &b) in Bed::ALL.iter().enumerate() {
                let level = self.levels[i];
                if level > 0.02 {
                    let lean = 0.15 + 0.15 * self.rng.unit();
                    out.push(Cue {
                        sound: Sound::Bed(b),
                        gain: LEVEL * level,
                        pan: if self.left { -lean } else { lean },
                    });
                }
            }
        }
        let rates = Self::rates(s);
        for (i, &spot) in Spot::ALL.iter().enumerate() {
            self.since[i] += s.dt;
            // A kind never plays twice within 0.6 s, so a cricket chorus stays a scatter, not a buzz.
            if self.since[i] > 0.6 && self.rng.unit() < rates[i] * s.dt {
                self.since[i] = 0.0;
                // Near or far: the level and the pan are drawn together, so far calls are quiet and spread wide.
                let near = self.rng.unit();
                out.push(Cue {
                    sound: Sound::Spot(spot),
                    gain: LEVEL * (0.25 + 0.75 * near * near),
                    pan: self.rng.bipolar() * (0.9 - 0.5 * near),
                });
            }
        }
    }
}

/// What a look around the eye found: how open the sky is, how much water and foliage is near, and whether the eye is
/// under water. All 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Surround {
    pub open: f32,
    pub water: f32,
    pub leaves: f32,
    pub underwater: bool,
}

/// Looks around the eye through `get` (the world's block at a cell), about 750 lookups. Meant for the world thread
/// a couple of times a second, not every frame.
///
/// - Open sky: nine columns in a 3 by 3 around the eye, 4 blocks apart, each looked up 24 blocks; a column is open if
///   nothing but air, water or plants is above. Leaves count as cover, so a canopy dulls the wind.
/// - Foliage and water: 25 columns 4 blocks apart around the eye, from 12 above to 8 below. A column with any leaf
///   counts as leafy; one whose first solid thing below the eye is water counts as water.
pub fn scan(
    mut get: impl FnMut(i32, i32, i32) -> terrane_core::block::BlockId,
    eye: [f32; 3],
) -> Surround {
    use terrane_core::block::AIR;
    let (ex, ey, ez) = (
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    );
    let underwater = super::is_water(get(ex, ey, ez));
    let mut open = 0;
    for dx in [-4, 0, 4] {
        for dz in [-4, 0, 4] {
            let covered = (1..=24).any(|dy| {
                let b = get(ex + dx, ey + dy, ez + dz);
                b != AIR && !super::is_water(b) && !super::brushes(b)
            });
            open += (!covered) as u32;
        }
    }
    // Each of 25 columns, from 12 above the eye down to 8 below: does it hold leaves, and is the first thing under the
    // eye's height water (a lake or a river surface)?
    let (mut water, mut leaves) = (0.0f32, 0u32);
    for dx in (-8..=8).step_by(4) {
        for dz in (-8..=8).step_by(4) {
            // Water right by the eye counts fully, water at the edge of the look (8 blocks out) a quarter, so the lap
            // of a shore fades in as you walk up to it instead of starting at full strength 8 blocks away.
            let ring = i32::abs(dx).max(i32::abs(dz));
            let weight = match ring {
                0 => 1.6,
                4 => 1.0,
                _ => 0.25,
            };
            let (mut leafy, mut surface) = (false, None);
            for dy in (-8..=12).rev() {
                let b = get(ex + dx, ey + dy, ez + dz);
                leafy |= is_leaf(b);
                if dy <= 0 && surface.is_none() && b != AIR && !super::brushes(b) {
                    surface = Some(b);
                }
            }
            if surface.is_some_and(super::is_water) {
                water += weight;
            }
            leaves += leafy as u32;
        }
    }
    Surround {
        open: open as f32 / 9.0,
        // About six columns' worth of near water reads as a full shore (eight around the eye and the eye's own).
        water: (water / 6.0).min(1.0),
        // Leaves in ten of the 25 columns read as a full wood.
        leaves: (leaves as f32 / 10.0).min(1.0),
        underwater,
    }
}

fn is_leaf(b: terrane_core::block::BlockId) -> bool {
    b != terrane_core::block::AIR
        && crate::blocks::def(b)
            .is_some_and(|d| d.material == terrane_core::registry::Material::Leaf)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(biome: Biome, hour: f32) -> Scene {
        Scene {
            dt: 1.0 / 60.0,
            biome,
            hour,
            season: 1,
            eye_y: 70.0,
            open: 1.0,
            water: 0.0,
            leaves: 0.3,
            underwater: false,
            falls: 0.0,
            weather: WeatherScene::default(),
        }
    }

    fn run(s: Scene, secs: f32) -> Vec<Cue> {
        let mut a = Ambience::new();
        let mut out = Vec::new();
        for _ in 0..(secs / s.dt) as usize {
            a.update(&s, &mut out);
        }
        out
    }

    fn count(cues: &[Cue], f: impl Fn(Sound) -> bool) -> usize {
        cues.iter().filter(|c| f(c.sound)).count()
    }

    #[test]
    fn every_biome_has_a_bed_by_day_and_by_night() {
        for b in [
            Biome::Ocean,
            Biome::Beach,
            Biome::Meadow,
            Biome::Forest,
            Biome::PineForest,
            Biome::Autumn,
            Biome::Desert,
            Biome::Snow,
            Biome::Highland,
            Biome::Marsh,
            Biome::Steppe,
        ] {
            for hour in [12.0, 0.0] {
                let cues = run(scene(b, hour), 10.0);
                assert!(
                    count(&cues, |s| matches!(s, Sound::Bed(_))) > 0,
                    "{b:?} at {hour}"
                );
            }
        }
    }

    #[test]
    fn birds_sing_by_day_in_woods_and_crickets_at_night_in_grass() {
        let day = run(scene(Biome::Forest, 12.0), 120.0);
        let night = run(scene(Biome::Meadow, 1.0), 120.0);
        let bird = |s| matches!(s, Sound::Spot(Spot::Trill | Spot::Whistle | Spot::Song));
        let cricket = |s| s == Sound::Spot(Spot::Cricket);
        assert!(count(&day, bird) > 5 && count(&day, cricket) == 0);
        assert!(count(&night, cricket) > 20 && count(&night, bird) == 0);
        assert_eq!(count(&run(scene(Biome::Desert, 12.0), 120.0), bird), 0);
    }

    #[test]
    fn falls_are_louder_near_and_tall_and_a_riffle_row_stays_a_murmur() {
        let tall_near = falls_level([(4.0, 10.0)]);
        let tall_far = falls_level([(24.0, 10.0)]);
        let spill = falls_level([(4.0, 1.0)]);
        assert!(tall_near > 0.8, "{tall_near}");
        assert!(tall_far < tall_near * 0.6 && tall_far > 0.1, "{tall_far}");
        assert!(spill < tall_near * 0.5, "{spill}");
        assert_eq!(falls_level([(50.0, 20.0)]), 0.0);
        let riffles = falls_level((0..10).map(|i| (5.0 + i as f32 * 0.5, 2.0)));
        assert!(riffles < 0.4, "a row of river steps: {riffles}");
        let mut s = scene(Biome::Meadow, 12.0);
        s.falls = 1.0;
        assert!(Ambience::targets(&s)[6] > 0.9);
    }

    #[test]
    fn a_cave_hums_and_drips_and_under_water_is_only_a_rumble() {
        let mut cave = scene(Biome::Meadow, 12.0);
        cave.open = 0.0;
        let cues = run(cave, 30.0);
        assert!(count(&cues, |s| s == Sound::Bed(Bed::Cave)) > 0);
        assert_eq!(count(&cues, |s| s == Sound::Bed(Bed::Wind)), 0);
        let mut wet = scene(Biome::Meadow, 12.0);
        wet.underwater = true;
        let cues = run(wet, 30.0);
        assert!(cues.iter().all(|c| c.sound == Sound::Bed(Bed::Underwater)));
    }

    #[test]
    fn beds_start_every_one_and_a_half_seconds_and_spread_left_and_right() {
        let cues = run(scene(Biome::Highland, 12.0), 9.0);
        let wind: Vec<&Cue> = cues
            .iter()
            .filter(|c| c.sound == Sound::Bed(Bed::Wind))
            .collect();
        assert!(
            (5..=7).contains(&wind.len()),
            "{} wind copies in 9 s",
            wind.len()
        );
        assert!(wind.iter().any(|c| c.pan < 0.0) && wind.iter().any(|c| c.pan > 0.0));
    }

    #[test]
    fn a_scan_reads_open_sky_water_and_leaves() {
        use crate::blocks::DEFS;
        use terrane_core::block::{BlockId, AIR};
        let id = |n: &str| DEFS.iter().position(|d| d.name == n).unwrap() as BlockId;
        let (stone, water, leaf) = (id("stone"), id("water"), id("leaf"));
        // A flat field: stone below y 60, air above.
        let field = scan(|_, y, _| if y < 60 { stone } else { AIR }, [0.5, 61.6, 0.5]);
        assert_eq!(field.open, 1.0);
        assert_eq!(field.water, 0.0);
        // A cave: stone everywhere but the eye's cell.
        let cave = scan(
            |x, y, z| if (x, y, z) == (0, 61, 0) { AIR } else { stone },
            [0.5, 61.6, 0.5],
        );
        assert_eq!(cave.open, 0.0);
        // A lake shore and a canopy overhead.
        let shore = scan(
            |x, y, _| match y {
                ..=59 => stone,
                60 if x > 0 => water,
                66..=70 => leaf,
                _ => AIR,
            },
            [0.5, 61.6, 0.5],
        );
        assert!(
            shore.water > 0.5 && shore.leaves > 0.5 && shore.open == 0.0,
            "{shore:?}"
        );
        assert!(scan(|_, _, _| water, [0.5, 40.0, 0.5]).underwater);
    }

    #[test]
    fn ambience_stays_under_footsteps() {
        for c in run(scene(Biome::Forest, 20.0), 60.0) {
            assert!(c.gain <= LEVEL + 1e-6, "{c:?}");
        }
    }

    #[test]
    fn bare_biomes_have_a_voice_of_their_own() {
        for (biome, hour, spot) in [
            (Biome::Desert, 12.0, Spot::Cicada),
            (Biome::Highland, 12.0, Spot::Hawk),
            (Biome::Beach, 0.0, Spot::Surf),
            (Biome::Snow, 0.0, Spot::Ice),
            (Biome::OldGrowth, 0.0, Spot::Owl),
        ] {
            let cues = run(scene(biome, hour), 600.0);
            assert!(
                count(&cues, |s| s == Sound::Spot(spot)) > 0,
                "{biome:?} {spot:?}"
            );
        }
        let meadow = run(scene(Biome::Meadow, 12.0), 600.0);
        assert_eq!(
            count(&meadow, |s| matches!(
                s,
                Sound::Spot(Spot::Surf | Spot::Ice)
            )),
            0
        );
    }

    #[test]
    fn fog_brings_its_bed_and_hushes_the_birds() {
        let clear = scene(Biome::Forest, 9.0);
        let mut foggy = clear;
        foggy.weather.fog = 1.0;
        assert_eq!(Ambience::targets(&clear)[10], 0.0);
        assert!(Ambience::targets(&foggy)[10] > 0.4);
        assert!(Ambience::rates(&foggy)[0] < Ambience::rates(&clear)[0] * 0.5);
    }

    #[test]
    fn a_close_strike_cracks_from_its_side_and_is_softer_indoors() {
        let mut a = Ambience::new();
        let mut s = scene(Biome::Meadow, 15.0);
        let mut out = Vec::new();
        a.thunder_crack(1.0, -0.8, &s, &mut out);
        assert_eq!(out[0].sound, Sound::Spot(Spot::ThunderCrack));
        assert_eq!(out[0].pan, -0.8);
        s.weather.roof = true;
        a.thunder_crack(1.0, 0.0, &s, &mut out);
        assert!(out[1].gain < out[0].gain);
        assert!(out[0].gain <= LEVEL + 1e-6);
    }
}
