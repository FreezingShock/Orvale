//! Sound for the world: what a block sounds like when it is placed, mined, broken, walked on or landed on, and the
//! clips that make it. The clips are made in code (`synth`, recipes in `voices`), so the game ships no sound files.
//!
//! This module holds no audio device. `terrane_app` plays the samples through rodio, and `limit` decides which
//! sounds may play at once. A sound never changes the game: a block is broken with or without its sound.
//!
//! A footstep takes its surface from the block under the feet (eleven surfaces), and `steps` decides when feet fall:
//! heel and toe, left and right, a step up a stair, a scuff when stopping, a push-off on a jump. Plants at the legs,
//! water at the feet and worn armour each add a layer on top (`Brush`, `Wade`, `Jingle`). Every sound is cached in
//! `cache` in a few variants, and playback never picks the same variant twice running, so nothing repeats exactly.
//! `events` maps game events to the interface sounds in `ui`, and `ambient` plays the place: wind, leaves, water and
//! cave air under everything, with birds, crickets, frogs and drips by biome, hour and season.
pub mod actions;
pub mod ambient;
pub mod cache;
pub mod creatures;
pub mod events;
pub mod limit;
/// The output device. Real output with the `playback` feature; a silent stub without it.
pub mod playback;
pub mod steps;
mod synth;
mod ui;
mod voices;

use synth::{render, Part, Rng};
use terrane_core::block::BlockId;
use terrane_core::block::AIR;
use terrane_core::registry::Material;
use voices::Touch;

pub use actions::Act;
pub use ambient::{scan, Ambience, Bed, Scene, Spot, Surround, WeatherScene};
pub use creatures::Creature;
pub use events::{craft_event, sound_for, Event};
pub use steps::{Cue, Footsteps, Gait};
pub use synth::RATE;
pub use ui::Ui;

pub use orvale_shell::sound_category::Category;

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
    /// Leaf blocks, thatch and the forest floor: a dry crackle.
    Leaves,
    Metal,
    Glass,
    /// Wool, beds and carpet: a muffled pad.
    Cloth,
}

impl Surface {
    /// Every surface, in the order of their keys.
    pub const ALL: [Surface; 11] = [
        Surface::Grass,
        Surface::Dirt,
        Surface::Stone,
        Surface::Wood,
        Surface::Sand,
        Surface::Snow,
        Surface::Gravel,
        Surface::Leaves,
        Surface::Metal,
        Surface::Glass,
        Surface::Cloth,
    ];

    /// The catalogue word for this surface, as in `step_grass`.
    pub fn word(self) -> &'static str {
        match self {
            Surface::Grass => "grass",
            Surface::Dirt => "dirt",
            Surface::Stone => "stone",
            Surface::Wood => "wood",
            Surface::Sand => "sand",
            Surface::Snow => "snow",
            Surface::Gravel => "gravel",
            Surface::Leaves => "leaves",
            Surface::Metal => "metal",
            Surface::Glass => "glass",
            Surface::Cloth => "cloth",
        }
    }
}

/// What a block sounds like when it is put down, struck or broken. Finer than the block's `Material`: a grass block is
/// turf (earth with a rustle), an ore is stone with a glint, and gravel, snow and wool have their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matter {
    Stone,
    Ore,
    Wood,
    Earth,
    Turf,
    Sand,
    Gravel,
    Snow,
    Leaf,
    Plant,
    Glass,
    Metal,
    Cloth,
    Water,
    /// Sugarcane and reeds: hollow stalks that snap crisply and knock together.
    Reed,
}

impl Matter {
    /// Every matter, in the order of their keys.
    pub const ALL: [Matter; 15] = [
        Matter::Stone,
        Matter::Ore,
        Matter::Wood,
        Matter::Earth,
        Matter::Turf,
        Matter::Sand,
        Matter::Gravel,
        Matter::Snow,
        Matter::Leaf,
        Matter::Plant,
        Matter::Glass,
        Matter::Metal,
        Matter::Cloth,
        Matter::Water,
        Matter::Reed,
    ];

    /// The catalogue word for this matter, as in `break_stone`.
    pub fn word(self) -> &'static str {
        match self {
            Matter::Stone => "stone",
            Matter::Ore => "ore",
            Matter::Wood => "wood",
            Matter::Earth => "earth",
            Matter::Turf => "turf",
            Matter::Sand => "sand",
            Matter::Gravel => "gravel",
            Matter::Snow => "snow",
            Matter::Leaf => "leaf",
            Matter::Plant => "plant",
            Matter::Glass => "glass",
            Matter::Metal => "metal",
            Matter::Cloth => "cloth",
            Matter::Water => "water",
            Matter::Reed => "reed",
        }
    }
}

/// One sound the game can make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    /// A block of this matter is put down.
    Place(Matter),
    /// One strike of mining on a block of this matter (each crack stage).
    Hit(Matter),
    /// A block of this matter is broken.
    Break(Matter),
    /// A footstep on `surface`. `loud` runs from 0 (a crouch) through about 0.4 (a walk) to 1 (a full sprint).
    Step { surface: Surface, loud: f32 },
    /// A landing on `surface`. `force` runs from 0 (a short drop) to 1 (a long fall).
    Land { surface: Surface, force: f32 },
    /// A slide along `surface`.
    Slide(Surface),
    /// Legs pushing through plants.
    Brush,
    /// A foot through fallen leaf litter: dry and crisp.
    Litter,
    /// A foot through fallen blossom petals: a faint silk hush.
    Petals,
    /// A foot moving through shallow water.
    Wade,
    /// Legs pushing through sugarcane or reeds: stiff stalks knocking hollowly, and their leaves.
    Reeds,
    /// A foot landing in a rain puddle: a light, flat slap and a few drops, smaller than wading.
    Puddle,
    /// Flowing water landing after a drop: `force` 0 for a spill off a ledge, 1 for a tall fall.
    Splash { force: f32 },
    /// Worn armour moving with a step or a landing.
    Jingle,
    /// Air past the body: a jump in mid-air.
    Whoosh,
    /// A bed of the place's sound (wind, leaves, water, cave air), from `ambient`.
    Bed(Bed),
    /// A spot sound of the place (a bird, a cricket, a drip), from `ambient`.
    Spot(Spot),
    /// A button press: a soft stone thunk under a chime pitched per button (0 to 5, `buttons::Skill::index`).
    Press(u8),
    /// A press the player could not pay for: a dull low knock, no chime.
    Refused,
    /// An interface sound from `ui`, usually reached through `events::sound_for`.
    Ui(Ui),
    /// A creature's call, hurt or death, or a bow and arrow, from `creatures`. Played where the creature is.
    Creature(Creature),
    /// A cut crop: its rustle and snap. `0..8` is the plant family times two, plus one when ripe (`crop_cut`).
    Crop(u8),
    /// Something done by hand (farming, water, fire, eating, fishing, gates, plates, breath), from `actions`.
    Act(Act),
}

/// The chime of each button, low to high along the line: a major pentatonic run from A4.
const PRESS_HZ: [f32; 6] = [440.0, 493.9, 554.4, 659.3, 740.0, 880.0];

/// Largest multiplier on a sound's length (its decay) for each kind, before the random stretch of 15%.
const MAX_DECAY_K: f32 = 1.5;
/// The random stretch of a clip's length, up to 15% longer.
const SPREAD: f32 = 1.15;
/// A footstep's level at a full sprint. Well under a break's (1.5), so steps never drown out building, and a walk is
/// about half of this.
const STEP_LEVEL: f32 = 0.8;

/// Where each kind of sound starts in the key space (`Sound::key`).
const K_PLACE: usize = 0;
const K_HIT: usize = 16;
const K_BREAK: usize = 32;
const K_STEP: usize = 48;
const K_LAND: usize = 64;
const K_SLIDE: usize = 80;
const K_PRESS: usize = 96;
const K_REFUSED: usize = 102;
const K_BRUSH: usize = 103;
const K_WADE: usize = 104;
const K_JINGLE: usize = 105;
const K_WHOOSH: usize = 106;
const K_SPLASH: usize = 107;
const K_LITTER: usize = 108;
const K_PETALS: usize = 109;
const K_PUDDLE: usize = 110;
const K_REEDS: usize = 111;
const K_UI: usize = 112;
const K_BED: usize = 160;
const K_SPOT: usize = 172;
const K_CREATURE: usize = 188;
/// The interface sounds past the 48 that fit before `K_BED` (the Thinway's, 14 Dec) continue after the creatures, so no
/// older sound's key (and so its clip's seed) moves.
const K_UI_MORE: usize = 216;
/// The creature sounds added after the spear's (chickens and pigs, 15 Dec) continue past the interface's, for the same
/// reason: no older key moves.
const K_CREATURE_MORE: usize = 224;
/// The cut-crop sounds (19 Dec): eight keys after the last of the above.
const K_CROP: usize = 244;
/// The hand actions (21 Dec) follow the cut crops.
const K_ACT: usize = K_CROP + 8;
const CREATURE_FIRST_MORE: usize = Creature::SpearHit as usize + 1;
const UI_FIRST: usize = K_BED - K_UI;

impl Sound {
    /// Which sound this is. Two sounds with the same key are the same sound, for the limits in `limit`.
    pub fn key(self) -> usize {
        match self {
            Sound::Place(m) => K_PLACE + m as usize,
            Sound::Hit(m) => K_HIT + m as usize,
            Sound::Break(m) => K_BREAK + m as usize,
            Sound::Step { surface, .. } => K_STEP + surface as usize,
            Sound::Land { surface, .. } => K_LAND + surface as usize,
            Sound::Slide(s) => K_SLIDE + s as usize,
            Sound::Press(i) => K_PRESS + (i as usize).min(5),
            Sound::Refused => K_REFUSED,
            Sound::Brush => K_BRUSH,
            Sound::Litter => K_LITTER,
            Sound::Petals => K_PETALS,
            Sound::Puddle => K_PUDDLE,
            Sound::Reeds => K_REEDS,
            Sound::Wade => K_WADE,
            Sound::Jingle => K_JINGLE,
            Sound::Whoosh => K_WHOOSH,
            Sound::Splash { .. } => K_SPLASH,
            Sound::Ui(u) => match u.index() {
                i if i < UI_FIRST => K_UI + i,
                i => K_UI_MORE + i - UI_FIRST,
            },
            Sound::Bed(b) => K_BED + b as usize,
            Sound::Spot(sp) => K_SPOT + sp as usize,
            Sound::Creature(c) if c as usize >= CREATURE_FIRST_MORE => {
                K_CREATURE_MORE + c as usize - CREATURE_FIRST_MORE
            }
            Sound::Creature(c) => K_CREATURE + c as usize,
            Sound::Crop(i) => K_CROP + (i as usize).min(7),
            Sound::Act(a) => K_ACT + a as usize,
        }
    }

    /// Which volume slider this sound follows. Buttons and the interface are UI; blocks and the body are the world.
    pub fn category(self) -> Category {
        match self {
            Sound::Ui(Ui::FurnaceCrackle) => Category::World,
            Sound::Press(_) | Sound::Refused | Sound::Ui(_) => Category::Ui,
            _ => Category::World,
        }
    }

    /// The sound with its level and length snapped to the cache's buckets: a footstep or landing has four loudness
    /// steps, and every other sound has one. A cached clip is rendered from this form, so it is the same for every
    /// call that falls in the same bucket.
    pub fn quantized(self) -> Sound {
        let centre = |b: usize| (b as f32 + 0.5) / cache::BUCKETS as f32;
        match self {
            Sound::Step { surface, loud } => Sound::Step {
                surface,
                loud: centre(bucket_of(loud)),
            },
            Sound::Land { surface, force } => Sound::Land {
                surface,
                force: centre(bucket_of(force)),
            },
            Sound::Splash { force } => Sound::Splash {
                force: centre(bucket_of(force)),
            },
            other => other,
        }
    }

    /// The cache bucket of this sound within its key: 0 for every sound but a footstep or landing.
    pub fn bucket(self) -> usize {
        match self {
            Sound::Step { loud, .. } => bucket_of(loud),
            Sound::Land { force, .. } => bucket_of(force),
            Sound::Splash { force } => bucket_of(force),
            _ => 0,
        }
    }

    /// About how long the clip lasts, in seconds. Never shorter than the clip, so a voice is not freed early.
    pub fn length(self) -> f32 {
        let decay_k = match self {
            Sound::Land { .. } => MAX_DECAY_K,
            _ => 1.0,
        };
        synth::tail(&self.parts()) * decay_k * SPREAD
    }

    /// The parts that make this sound, before its level and length are set.
    fn parts(self) -> Vec<Part> {
        match self {
            Sound::Place(m) => voices::block(m, Touch::Place),
            Sound::Hit(m) => voices::block(m, Touch::Hit),
            Sound::Break(m) => voices::block(m, Touch::Break),
            Sound::Step { surface, .. } => voices::step(surface),
            Sound::Land { surface, force } => voices::land(surface, force),
            Sound::Slide(s) => voices::slide(s),
            Sound::Crop(i) => voices::crop(i >> 1, i & 1 == 1),
            Sound::Brush => voices::brush(),
            Sound::Litter => voices::litter(),
            Sound::Petals => voices::petals(),
            Sound::Puddle => voices::puddle(),
            Sound::Reeds => voices::reeds(),
            Sound::Wade => voices::wade(),
            Sound::Splash { force } => voices::splash(force),
            Sound::Jingle => voices::jingle(),
            Sound::Whoosh => voices::whoosh(),
            Sound::Bed(b) => ambient::bed_parts(b),
            Sound::Spot(sp) => ambient::spot_parts(sp),
            Sound::Ui(u) => u.parts(),
            Sound::Creature(c) => c.parts(),
            Sound::Act(a) => a.parts(),
            Sound::Press(i) => {
                let hz = PRESS_HZ[(i as usize).min(5)];
                vec![
                    Part::Thump {
                        at: 0.0,
                        from: 180.0,
                        to: 100.0,
                        gain: 0.30,
                        decay: 0.03,
                    },
                    Part::Band {
                        at: 0.0,
                        hz: 1200.0,
                        q: 1.5,
                        gain: 0.10,
                        rise: 0.0005,
                        decay: 0.01,
                    },
                    Part::Tone {
                        hz,
                        gain: 0.22,
                        decay: 0.09,
                    },
                    Part::Tone {
                        hz: hz * 2.0,
                        gain: 0.06,
                        decay: 0.05,
                    },
                ]
            }
            Sound::Refused => vec![
                Part::Thump {
                    at: 0.0,
                    from: 140.0,
                    to: 85.0,
                    gain: 0.35,
                    decay: 0.05,
                },
                Part::Band {
                    at: 0.0,
                    hz: 400.0,
                    q: 1.0,
                    gain: 0.10,
                    rise: 0.001,
                    decay: 0.03,
                },
            ],
        }
    }
}

fn bucket_of(x: f32) -> usize {
    ((x.clamp(0.0, 1.0) * cache::BUCKETS as f32) as usize).min(cache::BUCKETS - 1)
}

/// One clip of `sound`, mono at `RATE`, in [-1, 1]. Different seeds give different clips of the same sound.
pub fn clip(sound: Sound, seed: u64) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    let parts = sound.parts();
    let (gain, decay) = match sound {
        Sound::Place(_) => (1.1, 1.0),
        Sound::Hit(_) => (0.8, 1.0),
        Sound::Break(_) => (1.5, 1.0),
        // A crouch is a quarter of a sprint and a walk about half; a heavier foot rings a little longer.
        Sound::Step { surface, loud } => (
            STEP_LEVEL * voices::step_trim(surface) * (0.25 + 0.75 * loud),
            0.85 + 0.3 * loud,
        ),
        Sound::Land { surface, force } => (
            voices::step_trim(surface) * (0.55 + 0.55 * force),
            0.9 + 0.6 * force,
        ),
        Sound::Slide(_) => (0.7, 1.0),
        Sound::Brush => (0.85, 1.0),
        Sound::Litter => (0.8, 1.0),
        Sound::Petals => (0.7, 1.0),
        Sound::Puddle => (0.7, 1.0),
        Sound::Reeds => (0.8, 1.0),
        Sound::Wade => (0.6, 1.0),
        Sound::Jingle => (0.7, 1.0),
        Sound::Whoosh => (0.7, 1.0),
        Sound::Splash { force } => (0.6 + 0.5 * force, 0.9 + 0.5 * force),
        Sound::Bed(_) | Sound::Spot(_) => (1.0, 1.0),
        Sound::Press(_) => (0.5, 1.0),
        Sound::Refused => (0.4, 1.0),
        Sound::Ui(_) => (0.9, 1.0),
        Sound::Creature(c) => (creatures::level_trim(c), 1.0),
        Sound::Act(a) => (a.level(), 1.0),
        // Softer than a block's break: a field is cut thousands of times, a ripe crop a little fuller.
        Sound::Crop(i) => (if i & 1 == 1 { 1.0 } else { 0.8 }, 1.0),
    };
    render(&parts, &mut rng, gain, decay)
}

/// The sound of putting down `block`, or None for air and for an id the table does not have.
pub fn placed(block: BlockId) -> Option<Sound> {
    Some(Sound::Place(matter_of(block)?))
}

/// The sound of one mining strike on `block`, or None as for `placed`.
pub fn hit(block: BlockId) -> Option<Sound> {
    Some(Sound::Hit(matter_of(block)?))
}

/// The sound of breaking `block`, or None for air and for an id the table does not have.
pub fn broke(block: BlockId) -> Option<Sound> {
    Some(Sound::Break(matter_of(block)?))
}

/// The sound of cutting the crop or cherry bush `block`: a rustle and a snap that differ by plant family (grain, root
/// crop, tall corn, bush) and run fuller when ripe. None for any other block.
pub fn crop_cut(block: BlockId) -> Option<Sound> {
    use crate::crops::Crop;
    let (family, ripe) = if let Some((crop, stage)) = crate::farming::crop_of(block) {
        let family = match crop {
            Crop::Wheat | Crop::Barley | Crop::Rice => 0,
            Crop::Carrot | Crop::Potato | Crop::Onion => 1,
            Crop::Corn => 2,
        };
        (family, stage >= crate::crops::RIPE)
    } else {
        let stage = crate::cherry_bush::stage_of(block)?;
        (3, stage >= crate::cherry_bush::RIPE)
    };
    Some(Sound::Crop(family * 2 + u8::from(ripe)))
}

/// A footstep on `block` (the block under the feet), at `loud` from 0 (crouch) to 1 (sprint). None for air, water and
/// unknown ids.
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

/// A block's name without its shape: `grass_slab_top` is `grass`, `oak_plank_stair_east` is `oak_plank`.
fn base_name(name: &str) -> &str {
    let cut = ["_slab", "_stair_", "_fence", "_door", "_pane"]
        .iter()
        .filter_map(|tag| name.find(tag))
        .min()
        .unwrap_or(name.len());
    &name[..cut]
}

/// True for a block that is grass on top: any `*grass*` name and the light grass variants of the biomes.
fn is_turf(name: &str) -> bool {
    name.contains("grass") || matches!(name, "forest_light" | "olive_light" | "pine_light")
}

/// True for sugarcane and reeds, by name.
fn is_reed(name: &str) -> bool {
    name.contains("cane") || name.contains("reed")
}

/// True when `block` is a sugarcane or reed stalk the legs push through: its step layer is `Reeds`, not `Brush`.
pub fn is_reeds(block: BlockId) -> bool {
    block != AIR && crate::blocks::def(block).is_some_and(|d| is_reed(base_name(d.name)))
}

/// True for wool, beds and carpet. Matched by name so the wool and bed blocks need no sound code of their own.
fn is_cloth(name: &str) -> bool {
    name.contains("wool")
        || name.contains("bed")
        || name.contains("carpet")
        || name.contains("banner")
}

/// The surface a block gives under a foot. Named blocks take their own surface, and the rest follow their material.
/// Water gives none.
pub fn surface_of(block: BlockId) -> Option<Surface> {
    if block == AIR {
        return None;
    }
    let def = crate::blocks::def(block)?;
    let name = base_name(def.name);
    if def.material == Material::Water {
        return None;
    }
    if is_cloth(name) {
        return Some(Surface::Cloth);
    }
    Some(match name {
        n if n.contains("snow") => Surface::Snow,
        n if n.contains("gravel") || n == "pebble" => Surface::Gravel,
        n if n.starts_with("sand") && !n.starts_with("sandstone") => Surface::Sand,
        "forest_floor" | "thatch" => Surface::Leaves,
        n if is_turf(n) => Surface::Grass,
        _ => match def.material {
            Material::Wood => Surface::Wood,
            Material::Stone => Surface::Stone,
            Material::Metal => Surface::Metal,
            Material::Glass => Surface::Glass,
            Material::Sand => Surface::Sand,
            Material::Leaf => Surface::Leaves,
            Material::Plant => Surface::Grass,
            Material::Earth => Surface::Dirt,
            Material::Water => return None,
        },
    })
}

/// What a block sounds like when it is put down, struck or broken. None for air and unknown ids.
pub fn matter_of(block: BlockId) -> Option<Matter> {
    if block == AIR {
        return None;
    }
    let def = crate::blocks::def(block)?;
    let name = base_name(def.name);
    if is_cloth(name) {
        return Some(Matter::Cloth);
    }
    Some(match name {
        n if n.ends_with("_ore") => Matter::Ore,
        n if is_reed(n) => Matter::Reed,
        n if n.contains("snow") => Matter::Snow,
        n if n.contains("gravel") || n == "pebble" => Matter::Gravel,
        "thatch" => Matter::Leaf,
        n if is_turf(n) && def.material == Material::Earth => Matter::Turf,
        _ => match def.material {
            Material::Stone => Matter::Stone,
            Material::Wood => Matter::Wood,
            Material::Earth => Matter::Earth,
            Material::Sand => Matter::Sand,
            Material::Leaf => Matter::Leaf,
            Material::Plant => Matter::Plant,
            Material::Glass => Matter::Glass,
            Material::Metal => Matter::Metal,
            Material::Water => Matter::Water,
        },
    })
}

/// True when `block` is a plant the legs push through (tall grass, flowers, crops, bushes): it adds `Brush` to a step.
pub fn brushes(block: BlockId) -> bool {
    block != AIR
        && crate::blocks::def(block)
            .is_some_and(|d| d.material == Material::Plant && d.name != "pebble")
}

/// True for fallen maple leaves lying on the ground.
pub fn is_litter(block: BlockId) -> bool {
    block != AIR
        && crate::blocks::def(block).is_some_and(|d| d.name.starts_with("maple_leaf_litter"))
}

/// True for cherry petals lying on the ground.
pub fn is_petals(block: BlockId) -> bool {
    block != AIR && crate::blocks::def(block).is_some_and(|d| d.name.starts_with("cherry_petals"))
}

/// True when `block` is water, still or flowing: a step there wades.
pub fn is_water(block: BlockId) -> bool {
    block != AIR && crate::blocks::def(block).is_some_and(|d| d.material == Material::Water)
}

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

/// The body's own sounds, by catalogue name.
/// The cut-crop sounds by catalogue name: grain, root, tall and bush, each young then ripe.
const CROP_NAMES: [&str; 8] = [
    "crop_grain",
    "crop_grain_ripe",
    "crop_root",
    "crop_root_ripe",
    "crop_tall",
    "crop_tall_ripe",
    "crop_bush",
    "crop_bush_ripe",
];

const BODY_NAMES: [&str; 9] = [
    "body_brush",
    "body_wade",
    "body_jingle",
    "body_whoosh",
    "water_splash",
    "body_litter",
    "body_petals",
    "body_puddle",
    "body_reeds",
];

/// The ambience, by catalogue name: beds in `Bed::ALL` order, then spots in `Spot::ALL` order.
const BED_NAMES: [&str; 11] = [
    "ambient_wind",
    "ambient_gale",
    "ambient_leaves",
    "ambient_water",
    "ambient_cave",
    "ambient_underwater",
    "ambient_falls",
    "ambient_rain",
    "ambient_rain_roof",
    "ambient_rain_leaves",
    "ambient_fog",
];
const SPOT_NAMES: [&str; 16] = [
    "ambient_trill",
    "ambient_whistle",
    "ambient_song",
    "ambient_cricket",
    "ambient_owl",
    "ambient_frog",
    "ambient_woodpecker",
    "ambient_gull",
    "ambient_drip",
    "ambient_eave_drip",
    "ambient_thunder",
    "ambient_thunder_crack",
    "ambient_hawk",
    "ambient_surf",
    "ambient_cicada",
    "ambient_ice",
];

/// Every catalogue name of a kind that is `prefix_` and a word, for each word.
fn named(prefix: &'static str, words: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    // Leaked once per name: the catalogue keeps `&'static str`, and this runs a fixed, small number of times.
    words
        .map(|w| &*Box::leak(format!("{prefix}_{w}").into_boxed_str()))
        .collect()
}

/// The names of each kind, built once.
struct Names {
    place: Vec<&'static str>,
    hit: Vec<&'static str>,
    brk: Vec<&'static str>,
    step: Vec<&'static str>,
    land: Vec<&'static str>,
    slide: Vec<&'static str>,
}

fn names_table() -> &'static Names {
    static NAMES: std::sync::OnceLock<Names> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        let m = || Matter::ALL.iter().map(|m| m.word());
        let s = || Surface::ALL.iter().map(|s| s.word());
        Names {
            place: named("place", m()),
            hit: named("hit", m()),
            brk: named("break", m()),
            step: named("step", s()),
            land: named("land", s()),
            slide: named("slide", s()),
        }
    })
}

/// Every sound's catalogue name, in one list.
pub fn names() -> impl Iterator<Item = &'static str> {
    let n = names_table();
    n.place
        .iter()
        .chain(&n.hit)
        .chain(&n.brk)
        .chain(&n.step)
        .chain(&n.land)
        .chain(&n.slide)
        .chain(&BUTTON_NAMES)
        .chain(&BODY_NAMES)
        .chain(&CROP_NAMES)
        .chain(&BED_NAMES)
        .chain(&SPOT_NAMES)
        .copied()
        .chain(Ui::ALL.iter().map(|u| u.name()))
        .chain(Creature::ALL.iter().map(|c| c.name()))
        .chain(Act::ALL.iter().map(|a| a.name()))
}

impl Sound {
    /// This sound's catalogue name, such as `place_stone` or `step_grass`.
    pub fn name(self) -> &'static str {
        let n = names_table();
        match self {
            Sound::Place(m) => n.place[m as usize],
            Sound::Hit(m) => n.hit[m as usize],
            Sound::Break(m) => n.brk[m as usize],
            Sound::Step { surface, .. } => n.step[surface as usize],
            Sound::Land { surface, .. } => n.land[surface as usize],
            Sound::Slide(s) => n.slide[s as usize],
            Sound::Press(i) => BUTTON_NAMES[(i as usize).min(5)],
            Sound::Refused => BUTTON_NAMES[6],
            Sound::Brush => BODY_NAMES[0],
            Sound::Litter => BODY_NAMES[5],
            Sound::Petals => BODY_NAMES[6],
            Sound::Puddle => BODY_NAMES[7],
            Sound::Reeds => BODY_NAMES[8],
            Sound::Wade => BODY_NAMES[1],
            Sound::Jingle => BODY_NAMES[2],
            Sound::Whoosh => BODY_NAMES[3],
            Sound::Splash { .. } => BODY_NAMES[4],
            Sound::Bed(b) => BED_NAMES[b as usize],
            Sound::Spot(sp) => SPOT_NAMES[sp as usize],
            Sound::Ui(u) => u.name(),
            Sound::Creature(c) => c.name(),
            Sound::Act(a) => a.name(),
            Sound::Crop(i) => CROP_NAMES[(i as usize).min(7)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::DEFS;

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|s| s * s).sum::<f32>() / v.len() as f32).sqrt()
    }

    fn peak(v: &[f32]) -> f32 {
        v.iter().fold(0.0_f32, |m, x| m.max(x.abs()))
    }

    /// The id of a block in the game's table, by its name.
    fn id(name: &str) -> BlockId {
        DEFS.iter()
            .position(|d| d.name == name)
            .expect("a block of this name") as BlockId
    }

    fn sane(s: Sound, c: &[f32]) {
        assert!(!c.is_empty(), "{s:?} is empty");
        assert!(
            c.iter().all(|x| x.is_finite() && x.abs() <= 1.0),
            "{s:?} is out of range"
        );
        assert!(rms(c) > 1e-4, "{s:?} is silent");
        assert!(
            c.len() as f32 / RATE as f32 <= s.length() + 1e-3,
            "{s:?} outlasts its length"
        );
    }

    #[test]
    fn press_sounds_are_short_clean_and_distinct() {
        let mut keys = std::collections::HashSet::new();
        for i in 0..6u8 {
            let snd = Sound::Press(i);
            sane(snd, &clip(snd, 7));
            assert!(snd.length() < 0.8, "a press must end before the next one");
            assert!(keys.insert(snd.key()));
        }
        assert!(keys.insert(Sound::Refused.key()));
        for u in Ui::ALL {
            assert!(keys.insert(Sound::Ui(u).key()), "{u:?} shares a key");
        }
        assert!(keys.iter().all(|&k| k < limit::KEYS));
    }

    #[test]
    fn every_sound_has_its_own_key_under_the_limit() {
        let mut keys = std::collections::HashSet::new();
        for s in cache::every() {
            if s.bucket() == 0 {
                assert!(keys.insert(s.key()), "{s:?} shares a key");
            }
            assert!(s.key() < limit::KEYS, "{s:?} key {} is past KEYS", s.key());
        }
    }

    #[test]
    fn sound_names_are_unique_and_cover_every_sound() {
        let all: Vec<&str> = super::names().collect();
        let mut sorted = all.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), all.len(), "a sound name is repeated");
        for s in cache::every() {
            assert!(all.contains(&s.name()), "{s:?} has no listed name");
        }
    }

    #[test]
    fn every_sound_makes_a_bounded_finite_clip() {
        for s in cache::every() {
            for seed in [1, 7] {
                sane(s, &clip(s, seed));
            }
        }
    }

    #[test]
    fn no_sound_is_too_loud_and_none_clips_hard() {
        for s in cache::every() {
            let p = peak(&clip(s, 3));
            assert!(p < 0.95, "{s:?} peaks at {p}");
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
        let brk = rms(&clip(Sound::Break(Matter::Stone), 1));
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
    fn footsteps_sit_in_a_narrow_band_of_loudness() {
        // No surface should jump out of the others: the loudest walking step is within 2.5x of the quietest.
        let level = |surface| {
            (1..5)
                .map(|seed| peak(&clip(Sound::Step { surface, loud: 0.4 }, seed)))
                .sum::<f32>()
                / 4.0
        };
        let all: Vec<f32> = Surface::ALL.iter().map(|&s| level(s)).collect();
        let lo = all.iter().cloned().fold(f32::MAX, f32::min);
        let hi = all.iter().cloned().fold(0.0, f32::max);
        assert!(hi < lo * 2.5, "step peaks run {lo} to {hi}: {all:?}");
    }

    #[test]
    fn a_sprint_is_louder_than_a_walk_a_crouch_quieter_and_a_hard_landing_than_a_short_one() {
        let step = |loud| {
            rms(&clip(
                Sound::Step {
                    surface: Surface::Dirt,
                    loud,
                },
                2,
            ))
        };
        assert!(step(1.0) > step(0.4) && step(0.4) > step(0.0));
        let land = |force| {
            rms(&clip(
                Sound::Land {
                    surface: Surface::Dirt,
                    force,
                },
                2,
            ))
        };
        assert!(
            land(1.0) > land(0.1) * 1.5,
            "hard {} short {}",
            land(1.0),
            land(0.1)
        );
    }

    #[test]
    fn a_mining_hit_is_quieter_than_a_break() {
        for m in Matter::ALL {
            let hit = rms(&clip(Sound::Hit(m), 1));
            let brk = rms(&clip(Sound::Break(m), 1));
            assert!(hit < brk, "{m:?} hit {hit} break {brk}");
        }
    }

    #[test]
    fn surfaces_come_from_their_blocks() {
        assert_eq!(surface_of(id("grass")), Some(Surface::Grass));
        assert_eq!(surface_of(id("grass_slab_top")), Some(Surface::Grass));
        assert_eq!(surface_of(id("forest_light")), Some(Surface::Grass));
        assert_eq!(surface_of(id("dirt")), Some(Surface::Dirt));
        assert_eq!(surface_of(id("path")), Some(Surface::Dirt));
        assert_eq!(surface_of(id("stone")), Some(Surface::Stone));
        assert_eq!(surface_of(id("sandstone")), Some(Surface::Stone));
        assert_eq!(surface_of(id("plank")), Some(Surface::Wood));
        assert_eq!(surface_of(id("oak_door")), Some(Surface::Wood));
        assert_eq!(surface_of(id("sand_slab")), Some(Surface::Sand));
        assert_eq!(surface_of(id("snow_slab")), Some(Surface::Snow));
        assert_eq!(surface_of(id("gravel")), Some(Surface::Gravel));
        assert_eq!(surface_of(id("leaf")), Some(Surface::Leaves));
        assert_eq!(surface_of(id("forest_floor")), Some(Surface::Leaves));
        assert_eq!(surface_of(id("lantern")), Some(Surface::Metal));
        assert_eq!(surface_of(id("glass")), Some(Surface::Glass));
        assert_eq!(surface_of(id("water")), None);
        assert_eq!(surface_of(id("flowing_water_3")), None);
        assert_eq!(surface_of(AIR), None);
    }

    #[test]
    fn matter_comes_from_its_blocks() {
        assert_eq!(matter_of(id("grass")), Some(Matter::Turf));
        assert_eq!(matter_of(id("dirt")), Some(Matter::Earth));
        assert_eq!(matter_of(id("iron_ore")), Some(Matter::Ore));
        assert_eq!(matter_of(id("cobble_stair_east")), Some(Matter::Stone));
        assert_eq!(matter_of(id("gravel")), Some(Matter::Gravel));
        assert_eq!(matter_of(id("snow")), Some(Matter::Snow));
        assert_eq!(matter_of(id("tall_grass")), Some(Matter::Plant));
        assert_eq!(matter_of(id("thatch")), Some(Matter::Leaf));
        assert_eq!(matter_of(id("glass_pane")), Some(Matter::Glass));
        assert_eq!(matter_of(AIR), None);
        assert!(brushes(id("tall_grass")) && brushes(id("wheat_crop")) && !brushes(id("pebble")));
        assert!(is_water(id("flowing_water_2")) && !is_water(AIR));
    }

    #[test]
    fn air_makes_no_sound() {
        assert_eq!(placed(AIR), None);
        assert_eq!(hit(AIR), None);
        assert_eq!(broke(AIR), None);
        assert_eq!(stepped(AIR, 0.0), None);
        assert_eq!(landed(AIR, 0.0), None);
        assert!(stepped(id("grass"), 0.5).is_some());
    }

    #[test]
    fn litter_and_petals_are_their_own_sounds() {
        assert!(is_litter(id("maple_leaf_litter")));
        assert!(is_petals(id("cherry_petals_2")));
        assert!(!is_litter(id("cherry_petals")) && !is_petals(id("maple_leaf_litter")));
        assert_ne!(Sound::Litter.key(), Sound::Petals.key());
        assert_eq!(Sound::Litter.name(), "body_litter");
        assert_eq!(Sound::Petals.name(), "body_petals");
    }
}

#[cfg(test)]
mod crop_cut_tests {
    use super::*;

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn crops_make_their_own_cut_sound_and_ripe_is_fuller() {
        let ripe =
            crate::farming::crop_block(crate::crops::Crop::Wheat, crate::crops::RIPE).unwrap();
        let young = crate::farming::crop_block(crate::crops::Crop::Wheat, 1).unwrap();
        let (r, y) = (crop_cut(ripe).unwrap(), crop_cut(young).unwrap());
        assert_ne!(r, y);
        assert!(rms(&clip(r, 5)) > rms(&clip(y, 5)));
        let corn =
            crate::farming::crop_block(crate::crops::Crop::Corn, crate::crops::RIPE).unwrap();
        assert_ne!(crop_cut(corn), Some(r));
        assert_eq!(crop_cut(0), None);
    }
}
