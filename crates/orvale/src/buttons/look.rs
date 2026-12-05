//! How each button looks and moves. Models are fine-voxel boxes (on a 1/10 block grid) in block units, centred
//! on x and z, standing on y 0 (the plinth top). The window draws them each frame with `pose` applied.
//!
//! Idle: the model bobs and turns slowly, each skill at its own pace, and its gem pulses.
//! Press: the plate sinks, the model squashes down and springs back, and the glow flashes in the skill colour.

use super::Skill;

/// One box of a model: corners in blocks, colour, and whether it glows (drawn unlit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub rgb: [u8; 3],
    pub glow: bool,
}

/// A box from tenths of a block: x and z centred on the model, y up from the plinth top.
const fn t(x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, rgb: [u8; 3]) -> Part {
    Part {
        min: [x0 as f32 / 10.0, y0 as f32 / 10.0, z0 as f32 / 10.0],
        max: [x1 as f32 / 10.0, y1 as f32 / 10.0, z1 as f32 / 10.0],
        rgb,
        glow: false,
    }
}

const fn g(x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, rgb: [u8; 3]) -> Part {
    let mut p = t(x0, y0, z0, x1, y1, z1, rgb);
    p.glow = true;
    p
}

/// The skill's colour: the plate's glow, the flash and the popup text.
pub const fn colour(s: Skill) -> [u8; 3] {
    match s {
        Skill::General => [236, 196, 120],
        Skill::Farming => [232, 186, 74],
        Skill::Foraging => [214, 112, 58],
        Skill::Mining => [120, 170, 214],
        Skill::Combat => [214, 70, 78],
        Skill::Fishing => [90, 196, 196],
    }
}

// Palette: warm sunset tones, shade leans blue-purple, never black.
const STONE: [u8; 3] = [150, 140, 150];
const STONE_D: [u8; 3] = [112, 102, 124];
const STONE_L: [u8; 3] = [184, 176, 178];
const WOOD: [u8; 3] = [132, 88, 60];
const WOOD_D: [u8; 3] = [96, 62, 58];
const GOLD: [u8; 3] = [236, 190, 92];
const GOLD_D: [u8; 3] = [196, 142, 66];
const STRAW: [u8; 3] = [226, 196, 120];
const LEAF: [u8; 3] = [212, 110, 52];
const LEAF_L: [u8; 3] = [236, 150, 70];
const LEAF_D: [u8; 3] = [168, 76, 56];
const STEEL: [u8; 3] = [196, 202, 214];
const STEEL_D: [u8; 3] = [140, 146, 172];
const RUBY: [u8; 3] = [222, 60, 84];
const SAPPHIRE: [u8; 3] = [90, 130, 230];
const ORE: [u8; 3] = [110, 190, 230];
const FISH: [u8; 3] = [110, 176, 196];
const FISH_D: [u8; 3] = [74, 120, 160];
const FISH_L: [u8; 3] = [196, 226, 222];
const PEARL: [u8; 3] = [240, 232, 236];
const RED: [u8; 3] = [214, 76, 64];
const EYE: [u8; 3] = [52, 42, 74];
const LAMP: [u8; 3] = [255, 214, 140];

const GENERAL: &[Part] = &[
    // A small cairn: three stacked stones, a sapphire on top.
    t(-7, 0, -6, 7, 3, 6, STONE_D),
    t(-6, 3, -5, 6, 6, 5, STONE),
    t(-5, 6, -4, 4, 8, 4, STONE_L),
    t(-4, 8, -3, 3, 10, 3, STONE),
    t(-3, 10, -3, 3, 12, 3, STONE_L),
    t(-2, 12, -2, 2, 13, 2, GOLD_D),
    g(-1, 13, -1, 1, 17, 1, SAPPHIRE),
    g(-2, 14, -1, 2, 16, 1, SAPPHIRE),
    g(-1, 14, -2, 1, 16, 2, SAPPHIRE),
    // Moss and a lantern hook at the side.
    t(-7, 3, -6, -4, 4, 6, [134, 140, 96]),
    t(5, 5, -1, 7, 6, 1, WOOD_D),
    g(6, 3, -1, 8, 5, 1, LAMP),
];

const FARMING: &[Part] = &[
    // A wheat sheaf: a bound bundle of stalks, ears fanning out at the top, on a hay base.
    t(-7, 0, -7, 7, 2, 7, STRAW),
    t(-6, 2, -6, 6, 3, 6, GOLD_D),
    t(-2, 3, -2, 2, 12, 2, GOLD_D),
    t(-3, 3, -1, -2, 11, 1, STRAW),
    t(2, 3, -1, 3, 11, 1, STRAW),
    t(-1, 3, -3, 1, 11, -2, STRAW),
    t(-1, 3, 2, 1, 11, 3, STRAW),
    // The band.
    t(-3, 6, -3, 3, 8, 3, RED),
    // Ears.
    t(-1, 12, -1, 1, 16, 1, GOLD),
    t(-4, 11, -1, -2, 15, 1, GOLD),
    t(2, 11, -1, 4, 15, 1, GOLD),
    t(-1, 11, -4, 1, 15, -2, GOLD),
    t(-1, 11, 2, 1, 15, 4, GOLD),
    t(-5, 10, -3, -3, 13, -1, GOLD),
    t(3, 10, 1, 5, 13, 3, GOLD),
    g(-1, 16, -1, 1, 17, 1, [255, 226, 140]),
];

const FORAGING: &[Part] = &[
    // An autumn sapling in a stump: trunk, canopy layers, a fallen leaf.
    t(-5, 0, -5, 5, 3, 5, WOOD_D),
    t(-4, 3, -4, 4, 4, 4, WOOD),
    t(-1, 4, -1, 1, 10, 1, WOOD),
    t(1, 7, -1, 3, 8, 1, WOOD),
    t(-6, 9, -6, 6, 12, 6, LEAF_D),
    t(-5, 12, -5, 5, 15, 5, LEAF),
    t(-3, 15, -3, 3, 17, 3, LEAF_L),
    t(-7, 10, -2, -6, 12, 3, LEAF),
    t(6, 10, -3, 7, 13, 1, LEAF_L),
    t(-2, 10, 6, 2, 12, 7, LEAF),
    g(-1, 17, -1, 1, 18, 1, [255, 196, 110]),
    t(4, 4, 2, 6, 5, 4, LEAF_L),
];

const MINING: &[Part] = &[
    // An ore boulder with blue ore pips, and a pickaxe sunk into it.
    t(-6, 0, -6, 6, 7, 6, STONE_D),
    t(-5, 7, -5, 5, 10, 5, STONE),
    t(-3, 10, -3, 3, 11, 3, STONE_L),
    g(-6, 3, -2, -5, 5, 0, ORE),
    g(5, 2, 1, 6, 4, 3, ORE),
    g(-2, 5, 5, 1, 7, 6, ORE),
    g(1, 8, -5, 3, 9, -4, ORE),
    // Pickaxe: handle leaning, iron head.
    t(-1, 10, -1, 1, 19, 1, WOOD),
    t(-5, 18, -1, 5, 20, 1, STEEL),
    t(-6, 17, -1, -4, 18, 1, STEEL_D),
    t(4, 17, -1, 6, 18, 1, STEEL_D),
];

const COMBAT: &[Part] = &[
    // A sword stood point-down in a stone, ruby in the pommel.
    t(-5, 0, -5, 5, 4, 5, STONE_D),
    t(-4, 4, -4, 4, 5, 4, STONE),
    t(-1, 5, -1, 1, 14, 0, STEEL),
    t(-1, 5, 0, 1, 14, 1, STEEL_D),
    t(-4, 14, -1, 4, 15, 1, GOLD_D),
    t(-5, 14, -1, -4, 16, 1, GOLD),
    t(4, 14, -1, 5, 16, 1, GOLD),
    t(-1, 15, -1, 1, 18, 1, WOOD_D),
    g(-1, 18, -1, 1, 20, 1, RUBY),
    // A small shield leaning on the stone.
    t(4, 1, -3, 5, 6, 3, WOOD),
    t(5, 2, -2, 6, 5, 2, RED),
];

const FISHING: &[Part] = &[
    // A leaping fish over a little pool rim, a pearl in a shell.
    t(-6, 0, -6, 6, 2, 6, STONE),
    g(-5, 2, -5, 5, 3, 5, [100, 170, 200]),
    // Fish body (arched), tail and fins.
    t(-4, 7, -1, 4, 10, 1, FISH),
    t(-3, 10, -1, 3, 11, 1, FISH_D),
    t(-3, 6, -1, 3, 7, 1, FISH_L),
    t(4, 8, -1, 5, 10, 1, FISH),
    t(-6, 9, 0, -4, 12, 0, FISH_D),
    t(-6, 9, -1, -4, 12, 1, FISH_D),
    t(-7, 11, -1, -5, 13, 1, FISH_D),
    t(-7, 5, -1, -5, 8, 1, FISH_D),
    t(-1, 11, -1, 1, 13, 1, FISH_D),
    t(3, 9, -2, 4, 10, -1, EYE),
    t(3, 9, 1, 4, 10, 2, EYE),
    // Shell and pearl.
    t(2, 3, -4, 5, 4, -1, [226, 170, 160]),
    g(3, 4, -3, 4, 5, -2, PEARL),
    // Splash.
    g(-2, 3, 2, -1, 5, 3, [170, 226, 236]),
    g(1, 3, -1, 2, 4, 0, [170, 226, 236]),
];

/// The model for a skill.
pub fn model(s: Skill) -> &'static [Part] {
    match s {
        Skill::General => GENERAL,
        Skill::Farming => FARMING,
        Skill::Foraging => FORAGING,
        Skill::Mining => MINING,
        Skill::Combat => COMBAT,
        Skill::Fishing => FISHING,
    }
}

/// Models are drawn this many times their listed size, so each stands about three blocks tall.
pub const SCALE: f32 = 1.6;

/// A model's motion this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Height above the plinth top, blocks.
    pub lift: f32,
    /// Turn about the up axis, radians.
    pub yaw: f32,
    /// Vertical scale (1 at rest, below 1 while squashed). x and z scale by `1 / sqrt(squash)` to keep volume.
    pub squash: f32,
    /// 0..1: how strongly the press flash shows.
    pub flash: f32,
    /// How far the plate is pushed in, blocks.
    pub sink: f32,
}

/// The press response's length, seconds. Shorter than the cooldown, so each press reads on its own.
pub const PRESS_ANIM: f32 = 0.22;

/// `t` is the world clock in seconds; `since` the seconds since this button's last press (None if never, or
/// long ago); `held` whether something keeps it pressed (a player on the plate).
pub fn pose(s: Skill, t: f32, since: Option<f32>, held: bool) -> Pose {
    let k = s.index() as f32;
    let lift = 0.18 + 0.07 * (t * (1.1 + 0.13 * k) + k * 1.7).sin();
    let yaw = t * (0.35 + 0.05 * k) + k;
    let p = since
        .filter(|&x| (0.0..PRESS_ANIM).contains(&x))
        .map(|x| x / PRESS_ANIM);
    // Squash in for the first third, spring back with a small overshoot.
    let squash = match p {
        Some(p) if p < 0.3 => 1.0 - 0.25 * (p / 0.3),
        Some(p) => {
            let q = (p - 0.3) / 0.7;
            1.0 - 0.25 * (1.0 - q) + 0.06 * (q * std::f32::consts::PI).sin()
        }
        None => 1.0,
    };
    let flash = p.map_or(0.0, |p| 1.0 - p);
    let pushed = p.map_or(0.0, |p| 1.0 - p);
    let sink = 0.08 * if held { 1.0 } else { pushed };
    Pose {
        lift: lift - 0.08 * (1.0 - squash) * 4.0,
        yaw,
        squash,
        flash,
        sink,
    }
}

/// The plate's colour: the skill colour mixed with the paving, brighter while it flashes.
pub fn plate_rgb(s: Skill, flash: f32) -> [u8; 3] {
    let c = colour(s);
    let base = [124u8, 116, 128];
    let m = 0.45 + 0.55 * flash.clamp(0.0, 1.0);
    std::array::from_fn(|i| (base[i] as f32 + (c[i] as f32 - base[i] as f32) * m) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_detailed_and_fits_its_slot() {
        for s in Skill::ALL {
            let m = model(s);
            assert!(m.len() >= 10, "{} has {} parts", s.name(), m.len());
            assert!(
                m.iter().any(|p| p.glow),
                "{} needs a glowing part",
                s.name()
            );
            for p in m {
                for a in 0..3 {
                    assert!(p.min[a] <= p.max[a]);
                }
                assert!(p.min[0] >= -0.8 && p.max[0] <= 0.8, "{} too wide", s.name());
                assert!(p.min[2] >= -0.8 && p.max[2] <= 0.8, "{} too deep", s.name());
                assert!(p.min[1] >= 0.0 && p.max[1] <= 2.0, "{} too tall", s.name());
            }
        }
    }

    #[test]
    fn a_press_squashes_then_settles() {
        let s = Skill::Mining;
        assert_eq!(pose(s, 1.0, None, false).squash, 1.0);
        assert!(pose(s, 1.0, Some(0.06), false).squash < 0.85);
        assert!(pose(s, 1.0, Some(0.06), false).flash > 0.5);
        assert_eq!(pose(s, 1.0, Some(1.0), false).squash, 1.0);
        assert!(
            pose(s, 1.0, None, true).sink > 0.0,
            "standing keeps the plate down"
        );
    }
}
