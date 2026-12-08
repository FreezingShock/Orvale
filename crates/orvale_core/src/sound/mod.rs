//! Sound for the world: what a block sounds like when it is placed, broken, walked on or landed on, and the clips
//! that make it. The clips are made in code (`synth`), so the game ships no sound files.
//!
//! This module holds no audio device. `terrane_app` plays the samples through rodio, and `limit` decides which
//! sounds may play at once. A sound never changes the game: a block is broken with or without its sound.
//!
//! A footstep or a landing takes its surface from the block under the feet: grass, dirt, stone, wood, sand, snow
//! or gravel. A footstep is quieter than a break, a sprint is louder than a walk, and a landing grows with the fall.
//! Every sound is made from a short list of parts (see `synth`), and each one is cached in `cache` in a few variants,
//! so repeated sounds do not repeat exactly. `events` maps game events to the interface sounds in `ui`.
pub mod cache;
pub mod events;
pub mod limit;
/// The output device. Real output with the `playback` feature; a silent stub without it.
pub mod playback;
mod synth;
mod ui;

use synth::{render, Part, Rng};
use terrane_core::block::BlockId;
use terrane_core::block::AIR;
use terrane_core::registry::Material;

pub use events::{sound_for, Event};
pub use synth::RATE;
pub use ui::Ui;

/// Which volume slider a sound follows: the interface's, or the world's (blocks, feet and the body).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Ui,
    World,
}

/// The ground under a footstep or a landing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Grass,
    Dirt,
    Stone,
    Wood,
    Sand,
    Snow,
    Gravel,
}

impl Surface {
    /// Every surface, in the order of their keys.
    pub const ALL: [Surface; 7] = [
        Surface::Grass,
        Surface::Dirt,
        Surface::Stone,
        Surface::Wood,
        Surface::Sand,
        Surface::Snow,
        Surface::Gravel,
    ];
}

/// One sound the game can make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    /// A block of this material is put down.
    Place(Material),
    /// A block of this material is broken.
    Break(Material),
    /// A footstep on `surface`. `loud` runs from 0 (a slow walk) to 1 (a full sprint).
    Step { surface: Surface, loud: f32 },
    /// A landing on `surface`. `force` runs from 0 (a short drop) to 1 (a long fall).
    Land { surface: Surface, force: f32 },
    /// A button press: a soft stone thunk under a chime pitched per button (0 to 5, `buttons::Skill::index`).
    Press(u8),
    /// A press the player could not pay for: a dull low knock, no chime.
    Refused,
    /// An interface sound from `ui`, usually reached through `events::sound_for`.
    Ui(Ui),
}

/// The chime of each button, low to high along the line: a major pentatonic run from A4.
const PRESS_HZ: [f32; 6] = [440.0, 493.9, 554.4, 659.3, 740.0, 880.0];

/// Largest multiplier on a sound's length (its decay) for each kind, before the random stretch of 15%.
const MAX_DECAY_K: f32 = 1.5;
/// The random stretch of a clip's length, up to 15% longer.
const SPREAD: f32 = 1.15;
/// A footstep's level before the sprint boost: well under a break's (1.0), so steps never drown out building.
const STEP_LEVEL: f32 = 0.4;

impl Sound {
    /// Which sound this is. Two sounds with the same key are the same sound, for the limits in `limit`.
    pub fn key(self) -> usize {
        match self {
            Sound::Place(m) => material_index(m),
            Sound::Break(m) => 16 + material_index(m),
            Sound::Step { surface, .. } => 32 + surface as usize,
            Sound::Land { surface, .. } => 48 + surface as usize,
            Sound::Press(i) => 64 + (i as usize).min(5),
            Sound::Refused => 70,
            Sound::Ui(u) => 80 + u.index(),
        }
    }

    /// Which volume slider this sound follows. Buttons and the interface are UI; blocks and the body are the world.
    pub fn category(self) -> Category {
        match self {
            Sound::Place(_) | Sound::Break(_) | Sound::Step { .. } | Sound::Land { .. } => {
                Category::World
            }
            Sound::Press(_) | Sound::Refused | Sound::Ui(_) => Category::Ui,
        }
    }

    /// The sound with its level and length snapped to the cache's buckets: a footstep or landing has four loudness
    /// steps, and every other sound has one. A cached clip is rendered from this form, so it is the same for every
    /// call that falls in the same bucket.
    pub fn quantized(self) -> Sound {
        let bucket =
            |x: f32| ((x.clamp(0.0, 1.0) * cache::BUCKETS as f32) as usize).min(cache::BUCKETS - 1);
        let centre = |b: usize| (b as f32 + 0.5) / cache::BUCKETS as f32;
        match self {
            Sound::Step { surface, loud } => Sound::Step {
                surface,
                loud: centre(bucket(loud)),
            },
            Sound::Land { surface, force } => Sound::Land {
                surface,
                force: centre(bucket(force)),
            },
            other => other,
        }
    }

    /// The cache bucket of this sound within its key: 0 for every sound but a footstep or landing.
    pub fn bucket(self) -> usize {
        let bucket =
            |x: f32| ((x.clamp(0.0, 1.0) * cache::BUCKETS as f32) as usize).min(cache::BUCKETS - 1);
        match self {
            Sound::Step { loud, .. } => bucket(loud),
            Sound::Land { force, .. } => bucket(force),
            _ => 0,
        }
    }

    /// About how long the clip lasts, in seconds. Never shorter than the clip, so a voice is not freed early.
    pub fn length(self) -> f32 {
        let decay_k = match self {
            Sound::Place(_) => 0.7,
            Sound::Break(_) | Sound::Step { .. } => 1.0,
            Sound::Land { .. } => MAX_DECAY_K,
            Sound::Press(_) | Sound::Refused | Sound::Ui(_) => 1.0,
        };
        synth::tail(&self.parts()) * decay_k * SPREAD
    }

    /// The parts that make this sound, before its level and length are set.
    fn parts(self) -> Vec<Part> {
        match self {
            Sound::Place(m) | Sound::Break(m) => block_parts(m),
            Sound::Step { surface, .. } => step_parts(surface),
            Sound::Land { surface, force } => {
                // A landing is the footstep on that surface, with a low thump under it that grows with the force.
                let mut parts = step_parts(surface);
                parts.push(Part::Tone {
                    hz: 55.0,
                    gain: 0.5 * force,
                    decay: 0.10 * (0.5 + force),
                });
                parts
            }
            Sound::Ui(u) => u.parts(),
            Sound::Press(i) => {
                let hz = PRESS_HZ[(i as usize).min(5)];
                vec![
                    Part::Noise {
                        gain: 0.35,
                        decay: 0.02,
                        cutoff: 900.0,
                        high: false,
                    },
                    Part::Tone {
                        hz: 110.0,
                        gain: 0.35,
                        decay: 0.03,
                    },
                    Part::Tone {
                        hz,
                        gain: 0.28,
                        decay: 0.09,
                    },
                    Part::Tone {
                        hz: hz * 1.5,
                        gain: 0.12,
                        decay: 0.07,
                    },
                ]
            }
            Sound::Refused => vec![
                Part::Tone {
                    hz: 92.0,
                    gain: 0.4,
                    decay: 0.05,
                },
                Part::Noise {
                    gain: 0.2,
                    decay: 0.03,
                    cutoff: 500.0,
                    high: false,
                },
            ],
        }
    }
}

/// One clip of `sound`, mono at `RATE`, in [-1, 1]. Different seeds give different clips of the same sound.
pub fn clip(sound: Sound, seed: u64) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    let parts = sound.parts();
    let (gain, decay) = match sound {
        Sound::Place(_) => (0.6, 0.7),
        Sound::Break(_) => (1.0, 1.0),
        Sound::Step { loud, .. } => (STEP_LEVEL * (0.7 + 0.3 * loud), 1.0),
        Sound::Land { force, .. } => (0.45 + 0.55 * force, 0.9 + 0.6 * force),
        Sound::Press(_) => (0.5, 1.0),
        Sound::Refused => (0.4, 1.0),
        Sound::Ui(_) => (0.8, 1.0),
    };
    render(&parts, &mut rng, gain, decay)
}

/// The sound of putting down `block`, or None for air and for an id the table does not have.
pub fn placed(block: BlockId) -> Option<Sound> {
    Some(Sound::Place(material_of(block)?))
}

/// The sound of breaking `block`, or None for air and for an id the table does not have.
pub fn broke(block: BlockId) -> Option<Sound> {
    Some(Sound::Break(material_of(block)?))
}

/// A footstep on `block` (the block under the feet), at `loud` from 0 (walk) to 1 (sprint). None for air, water and
/// unknown ids: nothing is heard stepping in water.
pub fn stepped(block: BlockId, loud: f32) -> Option<Sound> {
    Some(Sound::Step {
        surface: surface_of(block)?,
        loud: loud.clamp(0.0, 1.0),
    })
}

/// A landing on `block`, at `force` from 0 (a short drop) to 1 (a long fall). None as for `stepped`.
pub fn landed(block: BlockId, force: f32) -> Option<Sound> {
    Some(Sound::Land {
        surface: surface_of(block)?,
        force: force.clamp(0.0, 1.0),
    })
}

/// The surface a block gives under a foot. Named blocks take their own surface, and the rest follow their material.
/// Water gives none.
pub fn surface_of(block: BlockId) -> Option<Surface> {
    if block == AIR {
        return None;
    }
    let def = crate::blocks::def(block)?;
    Some(match def.name {
        "grass" | "forest_grass" | "forest_light" | "pine_grass" | "pine_light" | "worn_grass" => {
            Surface::Grass
        }
        "sand" => Surface::Sand,
        "snow" => Surface::Snow,
        "gravel" | "pebble" => Surface::Gravel,
        "tilled_dirt" | "wet_tilled_dirt" => Surface::Dirt,
        _ => match def.material {
            Material::Wood => Surface::Wood,
            Material::Stone | Material::Metal | Material::Glass => Surface::Stone,
            Material::Sand => Surface::Sand,
            Material::Leaf | Material::Plant => Surface::Grass,
            Material::Earth => Surface::Dirt,
            Material::Water => return None,
        },
    })
}

fn material_of(block: BlockId) -> Option<Material> {
    if block == AIR {
        return None;
    }
    crate::blocks::def(block).map(|d| d.material)
}

/// Each sound's catalogue name, by index: a block put down or broken, by material (the order of `material_index`),
/// and a footstep or landing, by surface (the order of `Surface::ALL`).
const PLACE_NAMES: [&str; 9] = [
    "place_stone",
    "place_wood",
    "place_earth",
    "place_sand",
    "place_leaf",
    "place_glass",
    "place_plant",
    "place_water",
    "place_metal",
];
const BREAK_NAMES: [&str; 9] = [
    "break_stone",
    "break_wood",
    "break_earth",
    "break_sand",
    "break_leaf",
    "break_glass",
    "break_plant",
    "break_water",
    "break_metal",
];
const STEP_NAMES: [&str; 7] = [
    "step_grass",
    "step_dirt",
    "step_stone",
    "step_wood",
    "step_sand",
    "step_snow",
    "step_gravel",
];
const LAND_NAMES: [&str; 7] = [
    "land_grass",
    "land_dirt",
    "land_stone",
    "land_wood",
    "land_sand",
    "land_snow",
    "land_gravel",
];

/// Button press chimes, in `buttons::Skill` order, then the refused knock.
const BUTTON_NAMES: [&str; 7] = [
    "press_general",
    "press_farming",
    "press_foraging",
    "press_mining",
    "press_combat",
    "press_fishing",
    "press_refused",
];

/// Every sound's catalogue name, in one list.
pub fn names() -> impl Iterator<Item = &'static str> {
    PLACE_NAMES
        .iter()
        .chain(&BREAK_NAMES)
        .chain(&STEP_NAMES)
        .chain(&LAND_NAMES)
        .chain(&BUTTON_NAMES)
        .copied()
        .chain(Ui::ALL.iter().map(|u| u.name()))
}

impl Sound {
    /// This sound's catalogue name, such as `place_stone` or `step_grass`.
    pub fn name(self) -> &'static str {
        match self {
            Sound::Place(m) => PLACE_NAMES[material_index(m)],
            Sound::Break(m) => BREAK_NAMES[material_index(m)],
            Sound::Step { surface, .. } => STEP_NAMES[surface as usize],
            Sound::Land { surface, .. } => LAND_NAMES[surface as usize],
            Sound::Press(i) => BUTTON_NAMES[(i as usize).min(5)],
            Sound::Refused => BUTTON_NAMES[6],
            Sound::Ui(u) => u.name(),
        }
    }
}

fn material_index(m: Material) -> usize {
    match m {
        Material::Stone => 0,
        Material::Wood => 1,
        Material::Earth => 2,
        Material::Sand => 3,
        Material::Leaf => 4,
        Material::Glass => 5,
        Material::Plant => 6,
        Material::Water => 7,
        Material::Metal => 8,
    }
}

/// A block going down or breaking: a few tones and noise bursts per material.
fn block_parts(m: Material) -> Vec<Part> {
    use Part::{Noise, Tone};
    match m {
        Material::Stone => vec![
            Noise {
                gain: 0.5,
                decay: 0.05,
                cutoff: 3500.0,
                high: false,
            },
            Tone {
                hz: 180.0,
                gain: 0.4,
                decay: 0.09,
            },
        ],
        Material::Wood => vec![
            Tone {
                hz: 320.0,
                gain: 0.5,
                decay: 0.10,
            },
            Tone {
                hz: 640.0,
                gain: 0.15,
                decay: 0.05,
            },
            Noise {
                gain: 0.15,
                decay: 0.02,
                cutoff: 6000.0,
                high: true,
            },
        ],
        Material::Earth => vec![Noise {
            gain: 0.6,
            decay: 0.12,
            cutoff: 700.0,
            high: false,
        }],
        Material::Sand => vec![Noise {
            gain: 0.35,
            decay: 0.10,
            cutoff: 2500.0,
            high: true,
        }],
        Material::Leaf | Material::Plant => vec![Noise {
            gain: 0.3,
            decay: 0.16,
            cutoff: 4000.0,
            high: true,
        }],
        Material::Glass => vec![
            Tone {
                hz: 2400.0,
                gain: 0.35,
                decay: 0.25,
            },
            Tone {
                hz: 3600.0,
                gain: 0.2,
                decay: 0.18,
            },
            Noise {
                gain: 0.1,
                decay: 0.01,
                cutoff: 8000.0,
                high: true,
            },
        ],
        Material::Metal => vec![
            Tone {
                hz: 880.0,
                gain: 0.35,
                decay: 0.35,
            },
            Tone {
                hz: 1320.0,
                gain: 0.2,
                decay: 0.25,
            },
            Tone {
                hz: 2110.0,
                gain: 0.1,
                decay: 0.12,
            },
        ],
        Material::Water => vec![
            Noise {
                gain: 0.5,
                decay: 0.22,
                cutoff: 2000.0,
                high: true,
            },
            Noise {
                gain: 0.3,
                decay: 0.3,
                cutoff: 500.0,
                high: false,
            },
        ],
    }
}

/// A footstep on each surface. Each one is made of its own mix: soft weight and rustle on grass, a dull thud on
/// dirt, a bright click on stone, a hollow knock on wood, a shush on sand, a squeak and crunch on snow, and a
/// scatter of pebble clicks on gravel.
fn step_parts(s: Surface) -> Vec<Part> {
    use Part::{Grains, Noise, Tone};
    match s {
        Surface::Grass => vec![
            Noise {
                gain: 0.35,
                decay: 0.10,
                cutoff: 3500.0,
                high: true,
            },
            Grains {
                count: 10,
                gain: 0.12,
                decay: 0.012,
                cutoff: 6000.0,
                window: 0.10,
            },
            Tone {
                hz: 110.0,
                gain: 0.12,
                decay: 0.05,
            },
        ],
        Surface::Dirt => vec![
            Tone {
                hz: 85.0,
                gain: 0.45,
                decay: 0.07,
            },
            Noise {
                gain: 0.35,
                decay: 0.05,
                cutoff: 700.0,
                high: false,
            },
        ],
        Surface::Stone => vec![
            Tone {
                hz: 340.0,
                gain: 0.25,
                decay: 0.035,
            },
            Tone {
                hz: 910.0,
                gain: 0.08,
                decay: 0.02,
            },
            Noise {
                gain: 0.25,
                decay: 0.012,
                cutoff: 5000.0,
                high: true,
            },
        ],
        Surface::Wood => vec![
            Tone {
                hz: 210.0,
                gain: 0.35,
                decay: 0.06,
            },
            Tone {
                hz: 430.0,
                gain: 0.12,
                decay: 0.035,
            },
            Noise {
                gain: 0.2,
                decay: 0.01,
                cutoff: 4000.0,
                high: true,
            },
        ],
        Surface::Sand => vec![
            Noise {
                gain: 0.45,
                decay: 0.11,
                cutoff: 2200.0,
                high: true,
            },
            Grains {
                count: 14,
                gain: 0.06,
                decay: 0.01,
                cutoff: 3000.0,
                window: 0.12,
            },
            Tone {
                hz: 120.0,
                gain: 0.10,
                decay: 0.05,
            },
        ],
        Surface::Snow => vec![
            Noise {
                gain: 0.4,
                decay: 0.06,
                cutoff: 2600.0,
                high: true,
            },
            Grains {
                count: 22,
                gain: 0.09,
                decay: 0.006,
                cutoff: 7000.0,
                window: 0.08,
            },
            Tone {
                hz: 95.0,
                gain: 0.10,
                decay: 0.05,
            },
        ],
        Surface::Gravel => vec![
            Grains {
                count: 30,
                gain: 0.14,
                decay: 0.01,
                cutoff: 3000.0,
                window: 0.16,
            },
            Noise {
                gain: 0.2,
                decay: 0.06,
                cutoff: 1500.0,
                high: true,
            },
            Tone {
                hz: 150.0,
                gain: 0.10,
                decay: 0.03,
            },
        ],
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn press_sounds_are_short_clean_and_distinct() {
        let mut keys = std::collections::HashSet::new();
        for i in 0..6u8 {
            let snd = Sound::Press(i);
            let c = clip(snd, 7);
            assert!(!c.is_empty() && c.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            assert!(snd.length() < 0.8, "a press must end before the next one");
            assert!(keys.insert(snd.key()));
        }
        assert!(keys.insert(Sound::Refused.key()));
        assert!(keys.iter().all(|&k| k < limit::KEYS));
        for u in Ui::ALL {
            assert!(keys.insert(Sound::Ui(u).key()), "{u:?} shares a key");
        }
        assert!(keys.iter().all(|&k| k < limit::KEYS));
    }

    #[test]
    fn sound_names_are_unique_and_cover_every_sound() {
        let all: Vec<&str> = super::names().collect();
        let mut sorted = all.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), all.len(), "a sound name is repeated");
        assert_eq!(all.len(), 9 + 9 + 7 + 7 + 7 + Ui::ALL.len());
    }

    use super::*;
    use crate::blocks::DEFS;

    const MATERIALS: [Material; 9] = [
        Material::Stone,
        Material::Wood,
        Material::Earth,
        Material::Sand,
        Material::Leaf,
        Material::Glass,
        Material::Plant,
        Material::Water,
        Material::Metal,
    ];

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|s| s * s).sum::<f32>() / v.len() as f32).sqrt()
    }

    /// The id of a block in the game's table, by its name.
    fn id(name: &str) -> BlockId {
        DEFS.iter()
            .position(|d| d.name == name)
            .expect("a block of this name") as BlockId
    }

    #[test]
    fn every_sound_makes_a_bounded_finite_clip() {
        for m in MATERIALS {
            for s in [Sound::Place(m), Sound::Break(m)] {
                let c = clip(s, 7);
                assert!(!c.is_empty(), "{s:?} is empty");
                assert!(c.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
                assert!(rms(&c) > 0.0, "{s:?} is silent");
            }
        }
        for surface in Surface::ALL {
            for (loud, force) in [(0.0, 0.0), (1.0, 1.0)] {
                for s in [
                    Sound::Step { surface, loud },
                    Sound::Land { surface, force },
                ] {
                    let c = clip(s, 7);
                    assert!(!c.is_empty(), "{s:?} is empty");
                    assert!(c.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
                    assert!(rms(&c) > 0.0, "{s:?} is silent");
                    assert!(c.len() as f32 / RATE as f32 <= s.length());
                }
            }
        }
    }

    #[test]
    fn the_same_seed_repeats_and_another_seed_differs() {
        let step = Sound::Step {
            surface: Surface::Gravel,
            loud: 0.5,
        };
        assert_eq!(clip(step, 3), clip(step, 3));
        assert_ne!(clip(step, 3), clip(step, 4));
    }

    #[test]
    fn a_footstep_is_quieter_than_a_break_on_any_surface() {
        let brk = rms(&clip(Sound::Break(Material::Stone), 1));
        for surface in Surface::ALL {
            for seed in 1..6 {
                let step = rms(&clip(Sound::Step { surface, loud: 1.0 }, seed));
                assert!(
                    step < brk,
                    "{surface:?} step {step} is not under break {brk}"
                );
            }
        }
    }

    #[test]
    fn a_sprint_step_is_louder_than_a_walk_step_and_a_hard_landing_than_a_short_one() {
        let walk = rms(&clip(
            Sound::Step {
                surface: Surface::Dirt,
                loud: 0.0,
            },
            2,
        ));
        let sprint = rms(&clip(
            Sound::Step {
                surface: Surface::Dirt,
                loud: 1.0,
            },
            2,
        ));
        assert!(sprint > walk);
        let short = rms(&clip(
            Sound::Land {
                surface: Surface::Dirt,
                force: 0.1,
            },
            2,
        ));
        let hard = rms(&clip(
            Sound::Land {
                surface: Surface::Dirt,
                force: 1.0,
            },
            2,
        ));
        assert!(
            hard > short * 2.0,
            "hard {hard} is not much louder than short {short}"
        );
    }

    #[test]
    fn surfaces_come_from_their_blocks() {
        assert_eq!(surface_of(id("grass")), Some(Surface::Grass));
        assert_eq!(surface_of(id("dirt")), Some(Surface::Dirt));
        assert_eq!(surface_of(id("stone")), Some(Surface::Stone));
        assert_eq!(surface_of(id("plank")), Some(Surface::Wood));
        assert_eq!(surface_of(id("sand")), Some(Surface::Sand));
        assert_eq!(surface_of(id("snow")), Some(Surface::Snow));
        assert_eq!(surface_of(id("gravel")), Some(Surface::Gravel));
        assert_eq!(surface_of(id("water")), None);
        assert_eq!(surface_of(AIR), None);
    }

    #[test]
    fn air_makes_no_sound() {
        assert_eq!(placed(AIR), None);
        assert_eq!(broke(AIR), None);
        assert_eq!(stepped(AIR, 0.0), None);
        assert_eq!(landed(AIR, 0.0), None);
        assert!(stepped(id("grass"), 0.5).is_some());
    }
}
