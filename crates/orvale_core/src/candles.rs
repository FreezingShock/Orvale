//! Candles (17 Dec 2026): small wax pillars that stack one to four in a block and burn with a flicker of flame.
//!
//! Decisions:
//! - Seventeen waxes: natural beeswax (`candle`, a warm cream) and one per dye colour, in `dyes::COLOURS` order. A
//!   dyed candle is a natural candle and a dye. Each wax is eight block ids: one to four candles, unlit then lit
//!   (`CANDLES`). The one unlit candle is the item and what every state of its wax drops.
//! - Using a candle on a candle of the same wax adds one, up to four (`thicken`), as carpets and snow layers stack;
//!   the cell keeps its flame. Breaking takes one candle off and drops it (`peel`); the last breaks as usual.
//! - A flint and steel lights an unlit cell (`lit`); a right click with an empty hand snuffs a lit one (`snuffed`).
//! - Each candle is a fine-voxel model on the 16 grid (`voxels`): a two-by-two wax pillar with a lighter melted rim, a
//!   paler stripe down one corner, a darker foot, a drip down the side and a little pool at the foot of the first
//!   candle, a charred wick and, when lit, a two-voxel flame (gold core, orange tip). Heights differ so a group reads
//!   as hand-set, not stamped. Shade is blue-purple, never black.
//! - The flame's tip of every lit candle is a flame point for the engine (`terrane_core::flames`), where the app
//!   throws the flicker, the rising embers and the thin smoke (`terrane_app::flame_fx`).
//! - Light: lit states are light sources; more candles burn brighter (`light_level`: 6, 8, 10, 12; a lantern is 14).
use crate::models::Canvas;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];

/// The flint and steel's item key: it lights a candle.
pub const FLINT_AND_STEEL: &str = "orvale:flint_and_steel";

/// Most candles one block holds.
pub const MAX: u8 = 4;

/// The waxes: colour name and the eight states (one to four candles unlit, then one to four lit). The first state is
/// the item.
pub const CANDLES: [(&str, [&str; 8]); 17] = [
    (
        "natural",
        [
            "candle",
            "candle_2",
            "candle_3",
            "candle_4",
            "candle_lit",
            "candle_2_lit",
            "candle_3_lit",
            "candle_4_lit",
        ],
    ),
    (
        "white",
        [
            "white_candle",
            "white_candle_2",
            "white_candle_3",
            "white_candle_4",
            "white_candle_lit",
            "white_candle_2_lit",
            "white_candle_3_lit",
            "white_candle_4_lit",
        ],
    ),
    (
        "light_gray",
        [
            "light_gray_candle",
            "light_gray_candle_2",
            "light_gray_candle_3",
            "light_gray_candle_4",
            "light_gray_candle_lit",
            "light_gray_candle_2_lit",
            "light_gray_candle_3_lit",
            "light_gray_candle_4_lit",
        ],
    ),
    (
        "gray",
        [
            "gray_candle",
            "gray_candle_2",
            "gray_candle_3",
            "gray_candle_4",
            "gray_candle_lit",
            "gray_candle_2_lit",
            "gray_candle_3_lit",
            "gray_candle_4_lit",
        ],
    ),
    (
        "black",
        [
            "black_candle",
            "black_candle_2",
            "black_candle_3",
            "black_candle_4",
            "black_candle_lit",
            "black_candle_2_lit",
            "black_candle_3_lit",
            "black_candle_4_lit",
        ],
    ),
    (
        "brown",
        [
            "brown_candle",
            "brown_candle_2",
            "brown_candle_3",
            "brown_candle_4",
            "brown_candle_lit",
            "brown_candle_2_lit",
            "brown_candle_3_lit",
            "brown_candle_4_lit",
        ],
    ),
    (
        "red",
        [
            "red_candle",
            "red_candle_2",
            "red_candle_3",
            "red_candle_4",
            "red_candle_lit",
            "red_candle_2_lit",
            "red_candle_3_lit",
            "red_candle_4_lit",
        ],
    ),
    (
        "orange",
        [
            "orange_candle",
            "orange_candle_2",
            "orange_candle_3",
            "orange_candle_4",
            "orange_candle_lit",
            "orange_candle_2_lit",
            "orange_candle_3_lit",
            "orange_candle_4_lit",
        ],
    ),
    (
        "yellow",
        [
            "yellow_candle",
            "yellow_candle_2",
            "yellow_candle_3",
            "yellow_candle_4",
            "yellow_candle_lit",
            "yellow_candle_2_lit",
            "yellow_candle_3_lit",
            "yellow_candle_4_lit",
        ],
    ),
    (
        "lime",
        [
            "lime_candle",
            "lime_candle_2",
            "lime_candle_3",
            "lime_candle_4",
            "lime_candle_lit",
            "lime_candle_2_lit",
            "lime_candle_3_lit",
            "lime_candle_4_lit",
        ],
    ),
    (
        "green",
        [
            "green_candle",
            "green_candle_2",
            "green_candle_3",
            "green_candle_4",
            "green_candle_lit",
            "green_candle_2_lit",
            "green_candle_3_lit",
            "green_candle_4_lit",
        ],
    ),
    (
        "cyan",
        [
            "cyan_candle",
            "cyan_candle_2",
            "cyan_candle_3",
            "cyan_candle_4",
            "cyan_candle_lit",
            "cyan_candle_2_lit",
            "cyan_candle_3_lit",
            "cyan_candle_4_lit",
        ],
    ),
    (
        "light_blue",
        [
            "light_blue_candle",
            "light_blue_candle_2",
            "light_blue_candle_3",
            "light_blue_candle_4",
            "light_blue_candle_lit",
            "light_blue_candle_2_lit",
            "light_blue_candle_3_lit",
            "light_blue_candle_4_lit",
        ],
    ),
    (
        "blue",
        [
            "blue_candle",
            "blue_candle_2",
            "blue_candle_3",
            "blue_candle_4",
            "blue_candle_lit",
            "blue_candle_2_lit",
            "blue_candle_3_lit",
            "blue_candle_4_lit",
        ],
    ),
    (
        "purple",
        [
            "purple_candle",
            "purple_candle_2",
            "purple_candle_3",
            "purple_candle_4",
            "purple_candle_lit",
            "purple_candle_2_lit",
            "purple_candle_3_lit",
            "purple_candle_4_lit",
        ],
    ),
    (
        "magenta",
        [
            "magenta_candle",
            "magenta_candle_2",
            "magenta_candle_3",
            "magenta_candle_4",
            "magenta_candle_lit",
            "magenta_candle_2_lit",
            "magenta_candle_3_lit",
            "magenta_candle_4_lit",
        ],
    ),
    (
        "pink",
        [
            "pink_candle",
            "pink_candle_2",
            "pink_candle_3",
            "pink_candle_4",
            "pink_candle_lit",
            "pink_candle_2_lit",
            "pink_candle_3_lit",
            "pink_candle_4_lit",
        ],
    ),
];

/// Natural beeswax: a warm cream, the rim paler, the foot a toasted tan.
const NATURAL: Rgb = [0xE6, 0xD3, 0xA6];

/// Blue-purple shade that every candle's darker voxels lean toward (never black).
const SHADE: Rgb = [0x3A, 0x2E, 0x5A];
/// Warm light the melted rim and the highlight stripe lean toward.
const GLEAM: Rgb = [0xFF, 0xF4, 0xDC];
/// The wick: charred, deep blue-purple; lit, its tip glows.
const WICK: Rgb = [0x34, 0x2C, 0x46];
const WICK_HOT: Rgb = [0x4E, 0x34, 0x42];
/// The flame: a pale-gold core and an orange tip.
const FLAME_CORE: Rgb = [0xFF, 0xE8, 0x9A];
const FLAME_TIP: Rgb = [0xF4, 0x96, 0x34];

/// Where each candle stands for a block of `n` candles: (x, z, height) on the 16 grid, the pillar filling x..x+1 and
/// z..z+1. The first is the tallest and carries the drip and the pool.
const LAYOUTS: [&[(i32, i32, i32)]; 4] = [
    &[(7, 7, 7)],
    &[(5, 6, 7), (9, 8, 5)],
    &[(5, 5, 7), (9, 6, 5), (7, 10, 4)],
    &[(5, 5, 8), (9, 5, 6), (4, 9, 5), (9, 10, 4)],
];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    terrane_core::color::mix_rgb(a, b, t)
}

/// The wax colour of wax `w` (0 natural, then the dye colours).
pub fn wax(w: usize) -> Rgb {
    if w == 0 {
        NATURAL
    } else {
        crate::dyes::rgb(w - 1)
    }
}

/// What a block id is: (wax, candles 1 to 4, lit). `None` for any other block.
pub fn state_of(id: BlockId) -> Option<(usize, u8, bool)> {
    static TABLE: OnceLock<Vec<(BlockId, usize, u8, bool)>> = OnceLock::new();
    let t = TABLE.get_or_init(|| {
        let mut t = Vec::with_capacity(CANDLES.len() * 8);
        for (w, (_, names)) in CANDLES.iter().enumerate() {
            for (s, n) in names.iter().enumerate() {
                let id = crate::blocks::REGISTRY.id_of(n).expect("candle block");
                t.push((id, w, (s % 4) as u8 + 1, s >= 4));
            }
        }
        t.sort_by_key(|e| e.0);
        t
    });
    let i = t.binary_search_by_key(&id, |e| e.0).ok()?;
    let (_, w, n, lit) = t[i];
    Some((w, n, lit))
}

/// The block of wax `wax` with `n` candles (1 to 4), lit or not.
pub fn block(wax: usize, n: u8, lit: bool) -> Option<BlockId> {
    if !(1..=MAX).contains(&n) {
        return None;
    }
    let name = CANDLES.get(wax)?.1[(n as usize - 1) + 4 * lit as usize];
    crate::blocks::REGISTRY.id_of(name)
}

/// Whether `id` is any candle state.
pub fn is_candle(id: BlockId) -> bool {
    state_of(id).is_some()
}

/// Whether `id` is a lit candle state.
pub fn is_lit(id: BlockId) -> bool {
    state_of(id).is_some_and(|s| s.2)
}

/// The item of a candle state: its wax's single unlit candle.
pub fn item_of(id: BlockId) -> Option<BlockId> {
    let (w, _, _) = state_of(id)?;
    block(w, 1, false)
}

/// The item name of a candle state's name (`red_candle_3_lit` -> `red_candle`), for the family lists.
pub fn base_name(name: &str) -> Option<&'static str> {
    CANDLES
        .iter()
        .find(|(_, names)| names.contains(&name))
        .map(|(_, names)| names[0])
}

/// The level of light a candle state gives: 0 unlit, else 6, 8, 10 or 12 for one to four candles.
pub fn light_level(id: BlockId) -> u8 {
    match state_of(id) {
        Some((_, n, true)) => 4 + 2 * n,
        _ => 0,
    }
}

/// Using the held block `held` on the candle cell `there`: one more candle of the same wax, keeping the flame.
/// `None` when either is not a candle, the waxes differ, or the cell already holds four.
pub fn thicken(there: BlockId, held: BlockId) -> Option<BlockId> {
    let (hw, _, _) = state_of(held)?;
    let (w, n, lit) = state_of(there)?;
    if hw != w || n >= MAX {
        return None;
    }
    block(w, n + 1, lit)
}

/// What a break leaves of a cell of two or more candles: one fewer, with the single candle it drops. `None` for one
/// candle or another block (those break as usual).
pub fn peel(was: BlockId) -> Option<(BlockId, BlockId)> {
    let (w, n, lit) = state_of(was)?;
    if n < 2 {
        return None;
    }
    Some((block(w, n - 1, lit)?, block(w, 1, false)?))
}

/// The cell lit by a flint and steel: `None` when it is not an unlit candle.
pub fn lit(id: BlockId) -> Option<BlockId> {
    match state_of(id)? {
        (w, n, false) => block(w, n, true),
        _ => None,
    }
}

/// The cell snuffed out by hand: `None` when it is not a lit candle.
pub fn snuffed(id: BlockId) -> Option<BlockId> {
    match state_of(id)? {
        (w, n, true) => block(w, n, false),
        _ => None,
    }
}

/// The model of `n` candles of wax `w`, lit or not.
fn model(w: usize, n: u8, lit: bool) -> Canvas {
    let body = wax(w);
    // A pale wax needs a deeper step for its foot to read; a dark wax a stronger gleam for its rim.
    let luma = (body[0] as f32 * 0.3 + body[1] as f32 * 0.59 + body[2] as f32 * 0.11) / 255.0;
    let rim = mix(body, GLEAM, 0.30 + 0.25 * (1.0 - luma));
    let stripe = mix(body, GLEAM, 0.14 + 0.16 * (1.0 - luma));
    let foot = mix(body, SHADE, 0.16 + 0.10 * luma);
    let lower = mix(body, SHADE, 0.07 + 0.05 * luma);
    let mut c = Canvas::default();
    for (i, &(x, z, h)) in LAYOUTS[n as usize - 1].iter().enumerate() {
        for y in 0..h {
            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let rgb = if y == h - 1 {
                    rim
                } else if y == 0 {
                    foot
                } else if (dx, dz) == (0, 0) {
                    stripe
                } else if y < 2 || (y < 3 && h > 5) {
                    lower
                } else {
                    body
                };
                c.set(x + dx, y, z + dz, rgb);
            }
        }
        // The wick on the back corner of the rim, and its flame above it.
        let (wx, wz) = (x + 1, z + 1);
        c.set(wx, h, wz, if lit { WICK_HOT } else { WICK });
        if lit {
            c.set(wx, h + 1, wz, FLAME_CORE);
            c.set(wx, h + 2, wz, FLAME_TIP);
        }
        if i == 0 {
            // A drip run down the open side from the rim, and a little pool of wax set at the foot.
            c.set(x - 1, h - 2, z + 1, rim);
            c.set(x - 1, h - 3, z + 1, stripe);
            c.set(x + 2, 0, z, lower);
        }
    }
    c
}

/// The sprite names, in `CANDLES` order (wax by wax, state by state): `wax_` and the block's name, so a sprite never
/// shares a name with a block.
fn sprite_names() -> &'static [&'static str] {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        CANDLES
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| &*Box::leak(format!("wax_{n}").into_boxed_str()))
            .collect()
    })
}

/// The model of one candle state, by sprite name.
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let i = sprite_names().iter().position(|n| *n == sprite)?;
    let (w, s) = (i / 8, i % 8);
    Some(model(w, (s % 4) as u8 + 1, s >= 4).done())
}

/// Every candle sprite, for the sprite table (`models::sprites`).
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    sprite_names()
        .iter()
        .map(|&n| (n, voxels(n).expect("candle sprite")))
        .collect()
}

/// The sprite a candle block is drawn with, by block name.
pub fn sprite(block_name: &str) -> Option<&'static str> {
    let i = CANDLES
        .iter()
        .flat_map(|(_, names)| names.iter())
        .position(|n| *n == block_name)?;
    Some(sprite_names()[i])
}

/// The flame points of a block of `n` candles, in block units from the cell's corner: just above each flame's tip.
pub fn flame_points(n: u8) -> Vec<[f32; 3]> {
    let g = crate::models::GRID as f32;
    LAYOUTS[n as usize - 1]
        .iter()
        .map(|&(x, z, h)| {
            [
                (x as f32 + 1.5) / g,
                (h as f32 + 3.0) / g,
                (z as f32 + 1.5) / g,
            ]
        })
        .collect()
}

/// Tells the engine about candles: each state is a one-state model group standing on a floor (its base the single
/// unlit candle, so a break drops it), every lit state is a light source, and each lit sprite's flame points go to
/// `terrane_core::flames`. Called from `models::register`.
pub fn groups() -> Vec<Vec<terrane_core::model::StateDef>> {
    use terrane_core::model::{Attach, StateDef};
    let mut out = Vec::new();
    for (w, (_, names)) in CANDLES.iter().enumerate() {
        let base = block(w, 1, false).expect("candle");
        for (s, n) in names.iter().enumerate() {
            let id = crate::blocks::REGISTRY.id_of(n).expect("candle block");
            let v = voxels(sprite(n).expect("candle sprite")).expect("candle model");
            out.push(vec![StateDef {
                base_override: (id != base).then_some(base),
                ..StateDef::held(id, Attach::Floor, crate::models::bounds_pub(&v))
            }]);
            if s >= 4 {
                // Lit: a light source at its own level, brighter with more candles (6, 8, 10, 12).
                terrane_core::block::mark_light(id, light_level(id));
            }
        }
    }
    out
}

/// The flame points of every lit candle sprite, by prop id, for `terrane_core::flames::register`.
pub fn flames() -> Vec<(u32, Vec<[f32; 3]>)> {
    let mut out = Vec::new();
    for (_, names) in CANDLES.iter() {
        for (s, n) in names.iter().enumerate().skip(4) {
            let name = sprite(n).expect("candle sprite");
            if let Some(prop) = crate::ground::sprites().get(name, None, 1) {
                out.push((prop, flame_points(s as u8 - 3)));
            }
        }
    }
    out
}

/// The candle lab (`TERRANE_CANDLE_LAB`): a dark stone floor with a plank table. Along the table every wax as four
/// lit candles; in front, the natural wax at one, two, three and four candles, lit and unlit; and a dense lit block of
/// every wax in rows behind (the many-flames case), and a row of every dyed wax at mixed counts. Cells relative to `LAB_BASE`.
pub const LAB_BASE: [i32; 3] = [1536, 180, 1536];

pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect(n);
    let (floor, plank) = (id("cobble"), id("plank"));
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -2..=19 {
        for z in -6..=10 {
            out.push((at(x, 0, z), floor));
        }
    }
    // The table: a plank top on the floor's row 0, every wax lit four times.
    for (w, x) in (0..CANDLES.len()).zip(1..) {
        out.push((at(x, 1, 0), plank));
        out.push((at(x, 2, 0), block(w, 4, true).expect("candle")));
    }
    // The stages: the natural wax one to four, unlit (z 3) and lit (z 4), on the floor.
    for n in 1..=MAX {
        let x = 2 * n as i32;
        out.push((at(x, 1, 3), block(0, n, false).expect("candle")));
        out.push((at(x, 1, 4), block(0, n, true).expect("candle")));
    }
    // Every dyed wax on the floor in a row, at mixed counts, most lit, some not.
    for (w, x) in (1..CANDLES.len()).zip(10..) {
        let (n, burning) = ((w % 4) as u8 + 1, w % 3 != 0);
        out.push((at(x - 8, 1, 6), block(w, n, burning).expect("candle")));
    }
    // A small stone room away from the rest, lit only by its own candles: three on a plank table and two on the floor,
    // the cozy case (a door gap on its south side to look in through).
    let (stone, cobble) = (id("stone"), floor);
    for x in 30..=36 {
        for z in -1..=5 {
            out.push((at(x, 0, z), plank));
            let wall = x == 30 || x == 36 || z == -1 || z == 5;
            let door = z == 5 && x == 33;
            for y in 1..=3 {
                if wall && !(door && y <= 2) {
                    out.push((at(x, y, z), if y == 3 { cobble } else { stone }));
                }
            }
            out.push((at(x, 4, z), plank));
        }
    }
    out.push((at(33, 1, 1), plank));
    out.push((at(32, 1, 1), plank));
    out.push((at(33, 2, 1), block(0, 3, true).expect("candle")));
    out.push((at(32, 2, 1), block(6, 1, true).expect("candle")));
    out.push((at(31, 1, 0), block(13, 2, true).expect("candle")));
    out.push((at(35, 1, 4), block(8, 4, true).expect("candle")));
    // The crowd: three rows of seventeen lit fours behind the table (204 flames).
    for row in 0..3 {
        for (w, x) in (0..CANDLES.len()).zip(1..) {
            out.push((at(x, 1, -2 - 2 * row), block(w, 4, true).expect("candle")));
        }
    }
    out
}

/// The lab's capture views: name, eye, yaw and pitch (`yaw = atan2(dz, dx)`). Night comes from the preset's hour
/// (`candle_lab+h=22`), day from `candle_lab+h=12`.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let p = |x: f32, y: f32, z: f32| [bx as f32 + x, by as f32 + y, bz as f32 + z];
    let north = -std::f32::consts::FRAC_PI_2;
    vec![
        ("candle_lab_table", p(9.0, 3.6, 5.5), north, -0.22),
        ("candle_lab_stages", p(5.0, 2.2, 7.5), north, -0.30),
        ("candle_lab_close", p(3.0, 2.9, 1.8), north, -0.50),
        ("candle_lab_dyes", p(5.0, 2.4, 9.5), north, -0.32),
        ("candle_lab_crowd", p(9.0, 6.5, 8.0), north, -0.55),
        ("candle_lab_room", p(33.5, 2.6, 4.4), north, -0.32),
        ("candle_lab_room_close", p(33.0, 2.9, 2.6), north, -0.55),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_is_a_block_and_reads_back() {
        for w in 0..CANDLES.len() {
            for n in 1..=MAX {
                for lit in [false, true] {
                    let id = block(w, n, lit).expect("candle block");
                    assert_eq!(state_of(id), Some((w, n, lit)));
                    assert_eq!(item_of(id), block(w, 1, false));
                }
            }
        }
        assert!(!is_candle(crate::blocks::REGISTRY.id_of("stone").unwrap()));
    }

    #[test]
    fn the_dyed_waxes_follow_the_dye_colours() {
        for (i, c) in crate::dyes::COLOURS.iter().enumerate() {
            assert_eq!(CANDLES[i + 1].0, c.name);
            assert_eq!(CANDLES[i + 1].1[0], format!("{}_candle", c.name));
        }
    }

    #[test]
    fn models_fit_the_grid_and_never_overlap_between_candles() {
        for (_, names) in CANDLES.iter() {
            for n in names {
                let v = voxels(sprite(n).unwrap()).expect("sprite");
                assert!(v.iter().all(|p| p.x < 16 && p.y < 16 && p.z < 16), "{n}");
            }
        }
        for (k, layout) in LAYOUTS.iter().enumerate() {
            assert_eq!(layout.len(), k + 1);
            for (i, a) in layout.iter().enumerate() {
                for b in &layout[i + 1..] {
                    let apart = (a.0 - b.0).abs() >= 3 || (a.1 - b.1).abs() >= 3;
                    assert!(apart, "layout {k}: {a:?} and {b:?} touch");
                }
            }
        }
    }

    #[test]
    fn lit_models_have_a_flame_and_unlit_do_not() {
        let has_flame = |n: &str| {
            let v = voxels(sprite(n).unwrap()).unwrap();
            v.iter().any(|v| v.rgb == FLAME_CORE)
        };
        assert!(has_flame("red_candle_3_lit"));
        assert!(!has_flame("red_candle_3"));
        assert_eq!(flame_points(3).len(), 3);
    }

    #[test]
    fn stacking_lighting_and_breaking() {
        let b = |w, n, lit| block(w, n, lit).unwrap();
        // Same wax adds one and keeps the flame; another wax or a full cell does not.
        assert_eq!(thicken(b(3, 1, true), b(3, 1, false)), Some(b(3, 2, true)));
        assert_eq!(thicken(b(3, 4, false), b(3, 1, false)), None);
        assert_eq!(thicken(b(3, 1, false), b(4, 1, false)), None);
        // Flint and steel lights; a hand snuffs.
        assert_eq!(lit(b(0, 2, false)), Some(b(0, 2, true)));
        assert_eq!(lit(b(0, 2, true)), None);
        assert_eq!(snuffed(b(0, 2, true)), Some(b(0, 2, false)));
        // A break peels one and drops the single unlit candle.
        assert_eq!(peel(b(5, 3, true)), Some((b(5, 2, true), b(5, 1, false))));
        assert_eq!(peel(b(5, 1, true)), None);
        // More candles, more light; unlit gives none.
        assert_eq!(light_level(b(0, 1, true)), 6);
        assert_eq!(light_level(b(0, 4, true)), 12);
        assert_eq!(light_level(b(0, 4, false)), 0);
    }

    #[test]
    fn names_map_to_their_item() {
        assert_eq!(
            base_name("light_gray_candle_4_lit"),
            Some("light_gray_candle")
        );
        assert_eq!(base_name("candle_2"), Some("candle"));
        assert_eq!(base_name("chain"), None);
    }
}
