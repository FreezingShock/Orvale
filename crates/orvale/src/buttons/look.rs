//! How each button looks and moves. Each button is one shrine: a dais the player stands on, two posts and a
//! lintel in the skill's material, an arm reaching over the dais with a glowing sigil, and the skill's model
//! floating under it. Models are fine-voxel boxes (on a 1/10 block grid) in block units, centred on x and z,
//! standing on y 0 (their base). The window draws them each frame with `pose` applied.
//!
//! Idle: the model bobs and sways, each skill at its own pace, and turns to face a nearby player.
//! Press: the dais sinks, the model squashes down and springs back, and the rim flashes in the skill colour.
//! Refused: the model shakes and the rim dims to the shade colour.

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

/// Models are drawn this many times their listed size, so each stands about two and a half blocks tall.
pub const SCALE: f32 = 1.2;

/// The lowest a model's base goes below its rest height (bob trough plus the deepest squash), blocks.
pub const LOWEST_LIFT: f32 = IDLE_LIFT - IDLE_BOB - SQUASH_DROP;
const IDLE_LIFT: f32 = 0.12;
const IDLE_BOB: f32 = 0.06;
const SQUASH_DROP: f32 = 0.08;
/// How far the model sways either side of facing, radians (about 12 degrees).
const SWAY: f32 = 0.21;
/// The refused shake's length, seconds.
pub const REFUSE_ANIM: f32 = 0.2;

/// A model's motion this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Height above the model's rest point, blocks.
    pub lift: f32,
    /// Sideways shake (refused press), blocks, along the model's own x.
    pub shake: f32,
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
/// long ago); `refused` the same for its last refused press; `held` whether something keeps it pressed (a player
/// on the plate); `face` the yaw the model turns towards (eased by the caller), 0 facing south.
pub fn pose(
    s: Skill,
    t: f32,
    since: Option<f32>,
    refused: Option<f32>,
    held: bool,
    face: f32,
) -> Pose {
    let k = s.index() as f32;
    let lift = IDLE_LIFT + IDLE_BOB * (t * (1.1 + 0.13 * k) + k * 1.7).sin();
    let yaw = face + SWAY * (t * (0.5 + 0.07 * k) + k).sin();
    let shake = refused
        .filter(|&x| (0.0..REFUSE_ANIM).contains(&x))
        .map_or(0.0, |x| {
            let p = x / REFUSE_ANIM;
            0.08 * (1.0 - p) * (p * 6.0 * std::f32::consts::PI).sin()
        });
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
    let sink = 0.06 * if held { 1.0 } else { pushed };
    Pose {
        lift: lift - SQUASH_DROP * ((1.0 - squash) / 0.25).min(1.0),
        shake,
        yaw,
        squash,
        flash,
        sink,
    }
}

/// The skill's frame material colour (posts and lintel), after the block it stood on in the first line.
pub const fn frame_rgb(s: Skill) -> [u8; 3] {
    match s {
        Skill::General => [226, 218, 212],
        Skill::Farming => [206, 168, 92],
        Skill::Foraging => [116, 82, 64],
        Skill::Mining => [92, 86, 110],
        Skill::Combat => [178, 92, 72],
        Skill::Fishing => [222, 210, 188],
    }
}

/// What the shrine around a model shows this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShrineState {
    /// 0..1 progress to the skill's next level: the rim light fills left to right.
    pub progress: f32,
    /// How far the dais is pushed in, blocks (`Pose::sink`).
    pub sink: f32,
    /// 0..1 press flash.
    pub flash: f32,
    /// 0..1 the refused dim.
    pub refused: f32,
    /// 0..1 the standing pulse (the press rate), shown on the rim.
    pub pulse: f32,
}

/// The shrine around a model: boxes in blocks, x and z from the dais centre, y up from the paving top.
pub fn shrine(s: Skill, st: ShrineState) -> Vec<Part> {
    let p = |x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32, rgb: [u8; 3], glow: bool| Part {
        min: [x0, y0, z0],
        max: [x1, y1, z1],
        rgb,
        glow,
    };
    let frame = frame_rgb(s);
    let dark = mix(frame, STONE_D, 0.45);
    let c = colour(s);
    let shade = [110, 100, 150];
    let top = (0.14 - st.sink).max(0.04);
    let post_top = super::layout::LINTEL_Y - 1.0;
    let mut v = vec![
        // Base ring and dais.
        p(-1.5, 0.0, -1.5, 1.5, 0.05, 1.5, [92, 84, 112], false),
        p(
            -1.4,
            0.0,
            -1.4,
            1.4,
            top,
            1.4,
            plate_rgb(s, st.flash),
            st.flash > 0.05,
        ),
        // Posts at the back corners, with footings and gold caps.
        p(-1.5, 0.0, -1.5, -1.15, 0.3, -1.15, dark, false),
        p(1.15, 0.0, -1.5, 1.5, 0.3, -1.15, dark, false),
        p(-1.45, 0.3, -1.45, -1.2, post_top, -1.2, frame, false),
        p(1.2, 0.3, -1.45, 1.45, post_top, -1.2, frame, false),
        // Lintel, its cap, and the arm reaching over the dais.
        p(
            -1.65,
            post_top,
            -1.5,
            1.65,
            post_top + 0.35,
            -1.15,
            frame,
            false,
        ),
        p(
            -1.75,
            post_top + 0.35,
            -1.55,
            1.75,
            post_top + 0.45,
            -1.1,
            GOLD_D,
            false,
        ),
        p(
            -0.12,
            post_top + 0.1,
            -1.15,
            0.12,
            post_top + 0.3,
            0.0,
            dark,
            false,
        ),
        p(
            -0.2,
            post_top - 0.05,
            -0.2,
            0.2,
            post_top + 0.1,
            0.2,
            GOLD,
            false,
        ),
        // The sigil: a glowing gem under the arm's end, shining down on the model, and one on the lintel.
        p(
            -0.1,
            post_top - 0.25,
            -0.1,
            0.1,
            post_top - 0.05,
            0.1,
            c,
            true,
        ),
        p(
            -0.15,
            post_top + 0.05,
            -1.12,
            0.15,
            post_top + 0.3,
            -1.08,
            c,
            true,
        ),
    ];
    // The rim light along the front edge: lit up to the level progress, dim after.
    let fill = st.progress.clamp(0.0, 1.0);
    let lit = if st.refused > 0.0 {
        mix(c, shade, st.refused)
    } else {
        mix(c, [255, 244, 220], st.flash.max(0.4 * st.pulse))
    };
    let x_mid = -1.4 + 2.8 * fill;
    if fill > 0.0 {
        v.push(p(-1.4, 0.0, 1.4, x_mid, 0.09, 1.5, lit, true));
    }
    if fill < 1.0 {
        v.push(p(
            x_mid,
            0.0,
            1.4,
            1.4,
            0.07,
            1.5,
            mix(c, STONE_D, 0.75),
            false,
        ));
    }
    v
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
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
        assert_eq!(pose(s, 1.0, None, None, false, 0.0).squash, 1.0);
        assert!(pose(s, 1.0, Some(0.06), None, false, 0.0).squash < 0.85);
        assert!(pose(s, 1.0, Some(0.06), None, false, 0.0).flash > 0.5);
        assert_eq!(pose(s, 1.0, Some(1.0), None, false, 0.0).squash, 1.0);
        assert!(
            pose(s, 1.0, None, None, true, 0.0).sink > 0.0,
            "standing keeps the plate down"
        );
    }

    #[test]
    fn the_lift_never_goes_below_the_lowest() {
        for s in Skill::ALL {
            for k in 0..400 {
                let t = k as f32 * 0.037;
                for since in [None, Some(0.02), Some(0.06), Some(0.1), Some(0.2)] {
                    let p = pose(s, t, since, None, false, 0.0);
                    assert!(p.lift >= LOWEST_LIFT - 1e-4, "{} lift {}", s.name(), p.lift);
                }
            }
        }
    }

    #[test]
    fn a_refused_press_shakes_then_stops_and_the_model_faces_the_player() {
        let s = Skill::Combat;
        let shaken = (1..10).any(|k| {
            pose(s, 0.0, None, Some(k as f32 * 0.02), false, 0.0)
                .shake
                .abs()
                > 0.02
        });
        assert!(shaken);
        assert_eq!(pose(s, 0.0, None, Some(0.5), false, 0.0).shake, 0.0);
        let y = pose(s, 3.0, None, None, false, 1.2).yaw;
        assert!((y - 1.2).abs() <= SWAY + 1e-4, "sways around the facing");
    }

    #[test]
    fn the_shrine_rim_fills_with_progress() {
        let st = |progress| ShrineState {
            progress,
            sink: 0.0,
            flash: 0.0,
            refused: 0.0,
            pulse: 0.0,
        };
        let lit = |v: Vec<Part>| {
            v.iter()
                .filter(|p| p.glow && p.min[2] >= 1.4)
                .map(|p| p.max[0] - p.min[0])
                .sum::<f32>()
        };
        assert!(lit(shrine(Skill::Mining, st(0.0))) < 1e-4);
        assert!((lit(shrine(Skill::Mining, st(0.5))) - 1.4).abs() < 1e-3);
        assert!((lit(shrine(Skill::Mining, st(1.0))) - 2.8).abs() < 1e-3);
        for s in Skill::ALL {
            for p in shrine(s, st(0.3)) {
                assert!(p.min[0] >= -1.8 && p.max[0] <= 1.8, "inside the slot");
                assert!(
                    p.max[1] <= super::super::layout::LINTEL_Y,
                    "under the lintel cap"
                );
            }
        }
    }
}
