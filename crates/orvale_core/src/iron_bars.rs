//! Iron bars (17 Dec 2026): a grate of square iron rods that joins its neighbours, built from Nate's Blockbench
//! multipart model (`iron_bars.json` with `iron_bars_post`, `iron_bars_side` and `iron_bars_side_alt`), with the
//! cross-links inside each cell picked high or low from the world position, so a run never repeats and the same cell
//! always looks the same however its chunk loads.
//!
//! The block is `iron_bars_block` (nine `orvale:iron_bars` pack into one and it breaks back into nine, as before). It
//! is a prop block: the prop layer draws it from fine-voxel pieces on the 16 grid, and its collision comes from a
//! shape rule (the post and an arm toward each joined side, full height, like a pane) that the mesher does not draw
//! (`terrane_core::block::mark_undrawn_shape`).
//!
//! The pieces, as in Nate's model (voxels on the 16 grid, rods two voxels square):
//!
//! - the post: a rod in the middle of the cell (7 to 8), always drawn, so a lone block is a single rod;
//! - for each side that joins (more iron bars, or a whole solid cube, east, west, south or north): a rod near that
//!   edge (2 to 3 on the low side, 12 to 13 on the high side), a link from that rod to the post, and half of the link
//!   that crosses into the next cell, at rows 7 and 8. Two cells that join both draw their half, so the crossing link
//!   is whole.
//!
//! Nate's model puts the inner link low (rows 2 and 3) on the north and west halves and high (rows 12 and 13) on the
//! south and east halves, which makes the zig-zag. Here each cell picks that pattern or its mirror, and now and then a
//! half takes the other height or both, from a hash of the cell (`inner_links`).
use crate::blocks;
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::{mark_shaped, mark_undrawn_shape, BlockId, Boxes, MAX_BOXES};
use terrane_core::fine::{Place, Prop, Voxel};
use terrane_core::model::{Attach, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The block's name in `blocks::STORAGE`.
pub const NAME: &str = "iron_bars_block";

/// Wrought iron: a cool grey with a lilac cast, lit edges and blue-purple shade (never black).
const IRON: Rgb = [0x9C, 0xA2, 0xBA];
const IRON_L: Rgb = [0xAE, 0xB4, 0xCA];
const IRON_D: Rgb = [0x88, 0x8D, 0xA8];

/// The middle of the cell (the post), and where the side rods stand: the low voxel of each two-voxel rod.
const MID: i32 = 7;
const ROD_LO: i32 = 2;
const ROD_HI: i32 = 12;
/// The rows of the links: the inner link low or high, and the crossing link at the middle.
const LOW: i32 = 2;
const HIGH: i32 = 12;
const CROSS: i32 = 7;

/// Sprite names: the post, then for east, west, south and north a rod, an inner link and a crossing link half.
const POST_SPRITE: &str = "model_bars_post";
const ROD_SPRITES: [&str; 4] = [
    "model_bars_rod_e",
    "model_bars_rod_w",
    "model_bars_rod_s",
    "model_bars_rod_n",
];
const LINK_SPRITES: [&str; 4] = [
    "model_bars_link_e",
    "model_bars_link_w",
    "model_bars_link_s",
    "model_bars_link_n",
];
const EDGE_SPRITES: [&str; 4] = [
    "model_bars_edge_e",
    "model_bars_edge_w",
    "model_bars_edge_s",
    "model_bars_edge_n",
];

/// The block id, if the table has it.
fn bars_id() -> Option<BlockId> {
    static ID: OnceLock<Option<BlockId>> = OnceLock::new();
    *ID.get_or_init(|| blocks::REGISTRY.id_of(NAME))
}

/// Whether a block is iron bars.
#[inline]
pub fn is_bars(id: BlockId) -> bool {
    bars_id() == Some(id)
}

/// What a side of a cell holds: nothing to join, more bars, or a solid cube the bars run into.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Open,
    Bars,
    Wall,
}

fn side(id: BlockId) -> Side {
    if is_bars(id) {
        Side::Bars
    } else if crate::carpentry::is_joinable_cube(id) {
        Side::Wall
    } else {
        Side::Open
    }
}

/// The four sides of a cell: east, west, south, north.
const DIRS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

fn sides(near: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> [Side; 4] {
    DIRS.map(|[dx, dz]| side(near(dx, 0, dz)))
}

// ---- Collision -------------------------------------------------------------------------------------------------

/// The middle rod's collision box, full height (the rods and links all lie in the middle two voxels of the cell).
const POST: [f32; 6] = [0.4375, 0.0, 0.4375, 0.5625, 1.0, 0.5625];
/// An arm toward each side, east, west, south, north, full height.
const ARMS: [[f32; 6]; 4] = [
    [0.5625, 0.0, 0.4375, 1.0, 1.0, 0.5625],
    [0.0, 0.0, 0.4375, 0.4375, 1.0, 0.5625],
    [0.4375, 0.0, 0.5625, 0.5625, 1.0, 1.0],
    [0.4375, 0.0, 0.0, 0.5625, 1.0, 0.4375],
];

fn boxes(near: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> Boxes {
    let mut out = Boxes {
        boxes: [[0.0; 6]; MAX_BOXES],
        n: 1,
    };
    out.boxes[0] = POST;
    for (s, arm) in sides(near).into_iter().zip(ARMS) {
        if s != Side::Open {
            out.boxes[out.n] = arm;
            out.n += 1;
        }
    }
    out
}

fn rule(b: BlockId, near: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> Option<Boxes> {
    is_bars(b).then(|| boxes(near))
}

/// Tells the engine the bars collide by their shape rule and are drawn by the prop layer only. Called with the models
/// (`models::register`).
pub fn register_shapes() {
    let Some(id) = bars_id() else {
        return;
    };
    mark_shaped(id);
    mark_undrawn_shape(id);
    terrane_core::block::set_shape_rule(rule);
}

/// The bars' model group: one state that stands anywhere, drawn by the prop layer, aimed at by its middle rod and its
/// arms (`joins`). It walks through nothing: the shape rule above is its collision.
pub fn group() -> Vec<StateDef> {
    let Some(id) = bars_id() else {
        return Vec::new();
    };
    vec![StateDef {
        id,
        attach: Attach::Floor,
        bounds: POST,
        collide: None,
        free: true,
        prop: true,
        joins: true,
        base_override: None,
    }]
}

// ---- The links' heights ----------------------------------------------------------------------------------------

fn hash(a: i32, b: i32, c: i32, d: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ (c as u32).wrapping_mul(0xC2B2_AE3D)
        ^ (d as u32).wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// The rows of the inner link on each side (east, west, south, north) of the cell (`x`, `y`, `z`): one or two of
/// `LOW` and `HIGH`. Nate's pattern (low west and north, high east and south) or its mirror, picked per cell; then
/// each side keeps it, takes the other height (one in eight) or takes both (one in eight).
fn inner_links(x: i32, y: i32, z: i32) -> [([i32; 2], usize); 4] {
    let cell = hash(x, y, z, 91);
    let mirror = cell & 1 == 1;
    std::array::from_fn(|d| {
        let high_side = d % 2 == 0; // east and south are the high sides in Nate's model
        let default_high = high_side != mirror;
        let h = hash(x, y, z, 7 + d as i32) % 8;
        match h {
            0 => ([LOW, HIGH], 2),
            1 => ([if default_high { LOW } else { HIGH }, 0], 1),
            _ => ([if default_high { HIGH } else { LOW }, 0], 1),
        }
    })
}

/// The pieces a placed iron bars block draws, as sprite names and lifts in voxels, from what its four sides hold
/// (east, west, south, north), at cell (`x`, `y`, `z`).
fn pieces(x: i32, y: i32, z: i32, s: [Side; 4]) -> Vec<(&'static str, i32)> {
    let mut out = vec![(POST_SPRITE, 0)];
    let inner = inner_links(x, y, z);
    for d in 0..4 {
        if s[d] == Side::Open {
            continue;
        }
        out.push((ROD_SPRITES[d], 0));
        let (rows, k) = inner[d];
        for &r in &rows[..k] {
            out.push((LINK_SPRITES[d], r));
        }
        out.push((EDGE_SPRITES[d], CROSS));
    }
    out
}

/// Every prop a placed iron bars block draws at (`x`, `y`, `z`): its rods and its links, each lifted to its height.
/// `near` reads the neighbours. Empty for any other block.
pub fn props(
    block: BlockId,
    x: i32,
    y: i32,
    z: i32,
    near: &dyn Fn(i32, i32, i32) -> BlockId,
) -> Vec<Prop> {
    if !is_bars(block) {
        return Vec::new();
    }
    let s = DIRS.map(|[dx, dz]| side(near(dx, 0, dz)));
    let index = crate::ground::sprites();
    pieces(x, y, z, s)
        .into_iter()
        .filter_map(|(name, dy)| {
            let id = index.get(name, None, 1)?;
            let place = if dy == 0 {
                Place::IDENTITY
            } else {
                Place {
                    dy: dy as f32 / G as f32,
                    ..Place::IDENTITY
                }
            };
            Some(Prop {
                place,
                ..Prop::at(x, y, z, id)
            })
        })
        .collect()
}

// ---- Art -------------------------------------------------------------------------------------------------------

/// The colour of one voxel of iron: mostly the base, with faint streaks of lit and shaded metal that run three voxels tall,
/// so a rod reads as forged and not as a flat bar.
fn iron_at(x: i32, y: i32, z: i32, salt: i32) -> Rgb {
    let h = hash(x * 3 + z, y / 3, salt, 5) % 16;
    match h {
        0 | 1 => IRON_D,
        2 => IRON_L,
        _ => IRON,
    }
}

fn put(out: &mut Vec<Voxel>, x: i32, y: i32, z: i32, salt: i32) {
    if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
        out.push(Voxel {
            x: x as u8,
            y: y as u8,
            z: z as u8,
            rgb: iron_at(x, y, z, salt),
        });
    }
}

/// A rod: two voxels square, the full height of the cell, its low corner at (`x0`, `z0`).
fn rod(x0: i32, z0: i32) -> Vec<Voxel> {
    let mut v = Vec::new();
    for y in 0..G {
        for x in x0..x0 + 2 {
            for z in z0..z0 + 2 {
                put(&mut v, x, y, z, 1);
            }
        }
    }
    v
}

/// A link two voxels tall in the middle plane, from `a` to `b` (inclusive) along x (`along_x`) or z, at the bottom of
/// its sprite (the prop's `dy` lifts it to its row).
fn link(along_x: bool, a: i32, b: i32) -> Vec<Voxel> {
    let mut v = Vec::new();
    for t in a..=b {
        for y in 0..2 {
            for c in MID..MID + 2 {
                let (x, z) = if along_x { (t, c) } else { (c, t) };
                put(&mut v, x, y, z, 2);
            }
        }
    }
    v
}

/// The side pieces toward east, west, south, north: whether the side runs along x, and its rod, inner link span and
/// crossing link span along that axis.
type SidePieces = (bool, i32, (i32, i32), (i32, i32));
const SIDES: [SidePieces; 4] = [
    (true, ROD_HI, (MID + 2, ROD_HI - 1), (ROD_HI + 2, G - 1)),
    (true, ROD_LO, (ROD_LO + 2, MID - 1), (0, ROD_LO - 1)),
    (false, ROD_HI, (MID + 2, ROD_HI - 1), (ROD_HI + 2, G - 1)),
    (false, ROD_LO, (ROD_LO + 2, MID - 1), (0, ROD_LO - 1)),
];

/// The bars' sprites, for the sprite library.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = vec![(POST_SPRITE, rod(MID, MID))];
    for (d, &(along_x, r, inner, edge)) in SIDES.iter().enumerate() {
        let rod_v = if along_x { rod(r, MID) } else { rod(MID, r) };
        out.push((ROD_SPRITES[d], rod_v));
        out.push((LINK_SPRITES[d], link(along_x, inner.0, inner.1)));
        out.push((EDGE_SPRITES[d], link(along_x, edge.0, edge.1)));
    }
    out
}

/// How many sprites the bars add to the library.
pub const SPRITES: usize = 1 + ROD_SPRITES.len() + LINK_SPRITES.len() + EDGE_SPRITES.len();

/// The bars as an item shows them: Nate's model joined east and west (three rods, the west link low, the east link
/// high, and the crossing links' halves at both ends), on the 16 grid.
pub fn item_voxels() -> Vec<Voxel> {
    let mut v = rod(MID, MID);
    for (d, lift) in [(0usize, HIGH), (1, LOW)] {
        let (_, r, inner, edge) = SIDES[d];
        v.extend(rod(r, MID));
        for (span, row) in [(inner, lift), (edge, CROSS)] {
            v.extend(link(true, span.0, span.1).into_iter().map(|mut p| {
                p.y += row as u8;
                p
            }));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> BlockId {
        bars_id().expect("bars block")
    }

    fn reader(cells: &'static [(i32, i32, i32)], b: BlockId) -> impl Fn(i32, i32, i32) -> BlockId {
        move |dx, dy, dz| if cells.contains(&(dx, dy, dz)) { b } else { 0 }
    }

    #[test]
    fn inner_links_follow_nates_zig_zag_mostly_and_sometimes_break_it() {
        let (mut nate, mut both, mut n) = (0, 0, 0);
        for x in 0..40 {
            for y in 60..70 {
                let l = inner_links(x, y, 3);
                for (d, &(rows, k)) in l.iter().enumerate() {
                    n += 1;
                    if k == 2 {
                        both += 1;
                        continue;
                    }
                    assert!(rows[0] == LOW || rows[0] == HIGH);
                    // The opposite sides of a cell mostly take opposite heights (the zig-zag).
                    let other = l[d ^ 1];
                    if other.1 == 1 && other.0[0] != rows[0] {
                        nate += 1;
                    }
                }
            }
        }
        assert!(nate > n / 2, "zig-zag {nate} of {n}");
        assert!(both > n / 20 && both < n / 4, "both {both} of {n}");
    }

    #[test]
    fn the_same_cell_always_draws_the_same_props() {
        let near = reader(&[(1, 0, 0), (-1, 0, 0)], id());
        assert_eq!(
            props(id(), 40, 70, -9, &near),
            props(id(), 40, 70, -9, &near)
        );
    }

    #[test]
    fn a_lone_block_is_one_rod_and_each_joined_side_adds_its_pieces() {
        let lone = props(id(), 0, 64, 0, &|_, _, _| 0);
        assert_eq!(lone.len(), 1);
        let straight = props(id(), 0, 64, 0, &reader(&[(1, 0, 0), (-1, 0, 0)], id()));
        // Post, then per side a rod, one or two inner links and the crossing half.
        assert!((7..=9).contains(&straight.len()), "{}", straight.len());
        let stone = blocks::REGISTRY.id_of("stone").unwrap();
        let wall = props(id(), 0, 64, 0, &reader(&[(0, 0, -1)], stone));
        assert!((4..=5).contains(&wall.len()));
    }

    #[test]
    fn crossing_links_meet_at_the_border() {
        // The east crossing half ends at the cell's edge, the west one starts at it, both at the middle rows.
        let v = sprites();
        let get = |n: &str| v.iter().find(|(m, _)| *m == n).unwrap().1.clone();
        assert!(get("model_bars_edge_e").iter().any(|p| p.x == 15));
        assert!(get("model_bars_edge_w").iter().any(|p| p.x == 0));
        assert!(get("model_bars_edge_s").iter().any(|p| p.z == 15));
        assert!(get("model_bars_edge_n").iter().any(|p| p.z == 0));
    }

    #[test]
    fn collision_is_the_post_and_the_joined_arms_full_height() {
        let mut lone = |_: i32, _: i32, _: i32| 0;
        assert_eq!(boxes(&mut lone).list(), &[POST]);
        let b = id();
        let mut cross = |dx: i32, dy: i32, dz: i32| {
            if dy == 0 && (dx == 0) != (dz == 0) {
                b
            } else {
                0
            }
        };
        let all = boxes(&mut cross);
        assert_eq!(all.n, 5);
        for bx in all.list() {
            assert_eq!((bx[1], bx[4]), (0.0, 1.0));
        }
    }

    #[test]
    fn every_sprite_is_on_the_grid_and_never_black() {
        for (name, v) in sprites().into_iter().chain([("item", item_voxels())]) {
            assert!(!v.is_empty(), "{name}");
            for p in &v {
                assert!(p.x < 16 && p.y < 16 && p.z < 16, "{name}");
                assert!(p.rgb.iter().map(|&c| c as u32).sum::<u32>() >= 90, "{name}");
            }
        }
        assert_eq!(sprites().len(), SPRITES);
    }
}
