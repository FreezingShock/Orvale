//! Banners (13 Dec 2026): a long cloth with a pointed tail and a metal trim, hung from a wooden rod with metal caps.
//! One item per cloth colour, eight blocks behind it.
//!
//! A banner is two cells tall and walked through. It hangs on the side of a block (a wall banner: its rod in the cell
//! beside the face that was clicked, the cloth hanging into the cell below) or stands on the ground on a pole (its pole
//! in the cell that was clicked on, the cloth and crossbar reaching into the cell above). The state is
//! `wall * 4 + facing` as signs have it (`Dir::ALL` order): for a standing banner the way the cloth faces, for a wall
//! banner the side of the cell the wall is on. Both cells hold the same state; the upper cell is the one whose block
//! below is the same banner, as doors do it. State 0 (standing, facing east) is the item and what a break drops.
//!
//! The art is code: the cloth in its wool colour with soft vertical folds and a shade under the rod, a one-voxel edge,
//! a metal trim line inside it that follows the tail's point, and a dark wood rod with metal caps. A glyph painted on
//! the cloth (`banner_designs`) is drawn over the cloth by the app, on the face `Banner::glyph_face` gives.
use crate::blocks::{self, BANNERS};
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, Dir, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The blue-purple shade every shadow mixes toward (never black).
const SHADE: Rgb = [0x2B, 0x20, 0x40];
/// The rod's wood: base and dark.
const ROD: Rgb = [0x6B, 0x4A, 0x34];
const ROD_DARK: Rgb = [0x4A, 0x32, 0x2A];
/// The two trims: brass on most cloths, pewter where brass would not read (pale and warm cloths).
const BRASS: Rgb = [0xE0, 0xAE, 0x52];
const BRASS_DARK: Rgb = [0xA8, 0x74, 0x3A];
const PEWTER: Rgb = [0xD2, 0xCE, 0xE0];
const PEWTER_DARK: Rgb = [0x8E, 0x88, 0xA6];

/// The cloth: 12 voxels wide (x 2 to 13), its top just under the rod, its tail a six-row point.
const CLOTH_X0: i32 = 2;
const CLOTH_X1: i32 = 13;
const CLOTH_TOP: i32 = 28;
const TAIL: i32 = 6;

/// One banner state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Banner {
    pub wall: bool,
    pub side: Dir,
}

fn side_index(d: Dir) -> usize {
    Dir::ALL.iter().position(|&x| x == d).expect("a side")
}

impl Banner {
    pub fn index(self) -> usize {
        self.wall as usize * 4 + side_index(self.side)
    }

    pub fn from_index(i: usize) -> Banner {
        Banner {
            wall: i >= 4,
            side: Dir::ALL[i % 4],
        }
    }

    /// The way the cloth faces.
    pub fn facing(self) -> Dir {
        if self.wall {
            self.side.opposite()
        } else {
            self.side
        }
    }

    /// The box it fills in one of its cells, as fractions of the cell: the footprint of both halves, full height.
    pub fn bounds(self) -> [f32; 6] {
        let (mut lo, mut hi) = ([i32::MAX; 3], [0; 3]);
        for v in shape(0, self) {
            let (x, z) = turn(self.facing(), v.0, v.2);
            for (a, p) in [x, v.1.min(G - 1), z].into_iter().enumerate() {
                lo[a] = lo[a].min(p);
                hi[a] = hi[a].max(p + 1);
            }
        }
        lo[1] = 0;
        hi[1] = G;
        [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]].map(|p| p as f32 / G as f32)
    }

    /// The square the glyph is painted on, as fractions of the LOWER cell (so y runs past 1 into the upper cell): top
    /// left, top right, bottom right, bottom left as seen from the front. Seven voxels across, centred in the field
    /// between the trims, a hair off the cloth. Same turn as the voxels.
    pub fn glyph_face(self) -> [[f32; 3]; 4] {
        // Exactly on the cloth's face: the glyph cubes stand out from it by `GLYPH_DEPTH`, so nothing is coplanar.
        let front = cloth_z(self.wall) as f32 + 1.0;
        let top = CLOTH_TOP as f32 - 2.5;
        let (l, r, b) = (4.5, 11.5, top - 7.0);
        let g = G as f32;
        [(l, top), (r, top), (r, b), (l, b)].map(|(x, y)| {
            let (x, z) = match self.facing() {
                Dir::South => (x, front),
                Dir::North => (g - x, g - front),
                Dir::East => (front, g - x),
                Dir::West => (g - front, x),
            };
            [x / g, y / g, z / g]
        })
    }
}

/// The depth (z, in the canonical pose) of the cloth: against the rod on a wall, in front of the pole when standing.
fn cloth_z(wall: bool) -> i32 {
    if wall {
        2
    } else {
        9
    }
}

/// The state a banner takes on a face: a side face hangs a wall banner on that wall; the top of a block stands one
/// facing the player. The underside holds nothing.
pub fn place_from_aim(normal: [i32; 3], look: [f32; 3]) -> Option<Banner> {
    crate::signs::place_from_aim(normal, look).map(|s| Banner {
        wall: s.wall,
        side: s.side,
    })
}

/// The two cells a banner placed at `cell` (the cell beside the face clicked) takes: lower first. A wall banner hangs
/// from `cell` into the cell below; a standing banner stands in `cell` and reaches into the one above.
pub fn cells(cell: [i32; 3], b: Banner) -> [[i32; 3]; 2] {
    if b.wall {
        [[cell[0], cell[1] - 1, cell[2]], cell]
    } else {
        [cell, [cell[0], cell[1] + 1, cell[2]]]
    }
}

/// The other cell of the banner at `cell`. `block_at` reads the world.
pub fn other_half(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> Option<[i32; 3]> {
    let here = block_at(cell);
    banner_of(here)?;
    let (up, down) = (
        [cell[0], cell[1] + 1, cell[2]],
        [cell[0], cell[1] - 1, cell[2]],
    );
    if block_at(down) == here {
        Some(down)
    } else if block_at(up) == here {
        Some(up)
    } else {
        None
    }
}

/// The lower cell of the banner at `cell` (where its design is kept), or `None` when `cell` holds no banner.
pub fn lower_cell(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> Option<[i32; 3]> {
    let here = block_at(cell);
    banner_of(here)?;
    let down = [cell[0], cell[1] - 1, cell[2]];
    Some(if block_at(down) == here { down } else { cell })
}

// ---- the table ------------------------------------------------------------------------------------------------------

fn ids() -> &'static Vec<BlockId> {
    static IDS: OnceLock<Vec<BlockId>> = OnceLock::new();
    IDS.get_or_init(|| {
        BANNERS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| blocks::REGISTRY.id_of(n).expect("banner block"))
            .collect()
    })
}

pub fn banner_id(colour: usize, state: usize) -> BlockId {
    ids()[colour * 8 + state]
}

/// The cloth colour (index into `dyes::COLOURS`) and state of a banner block.
pub fn banner_of(id: BlockId) -> Option<(usize, Banner)> {
    let first = *ids().first()?;
    if id < first || id >= first + ids().len() as BlockId {
        return None;
    }
    let i = (id - first) as usize;
    (ids()[i] == id).then(|| (i / 8, Banner::from_index(i % 8)))
}

pub fn is_banner(id: BlockId) -> bool {
    banner_of(id).is_some()
}

pub fn base_of(colour: usize) -> BlockId {
    banner_id(colour, 0)
}

/// How many cloth colours there are.
pub const COLOURS: usize = BANNERS.len();

/// The cloth's colour.
pub fn cloth_rgb(colour: usize) -> Rgb {
    blocks::WOOL_DEFS[BANNERS[colour].0].color
}

/// The banner of colour `colour` in the same state as `id` (a recolour in the banner menu).
pub fn recoloured(id: BlockId, colour: usize) -> Option<BlockId> {
    let (_, b) = banner_of(id)?;
    Some(banner_id(colour.min(BANNERS.len() - 1), b.index()))
}

// ---- art --------------------------------------------------------------------------------------------------------------

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

fn lift(a: Rgb, t: f32) -> Rgb {
    mix(a, [0xFF, 0xF2, 0xE0], t)
}

/// Pale and warm cloths take pewter; the rest brass.
fn trim(colour: usize) -> (Rgb, Rgb) {
    let c = cloth_rgb(colour);
    let lum = 0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32;
    let warm = c[0] > 190 && c[1] > 100;
    if lum > 165.0 || warm {
        (PEWTER, PEWTER_DARK)
    } else {
        (BRASS, BRASS_DARK)
    }
}

/// Whether the cloth covers column `x` at row `y` (rows count up from the tail's tip at `bottom`).
fn covers(x: i32, y: i32, bottom: i32) -> bool {
    if !(CLOTH_X0..=CLOTH_X1).contains(&x) || y < bottom || y > CLOTH_TOP {
        return false;
    }
    let k = y - bottom;
    if k >= TAIL {
        return true;
    }
    // The point: row k holds the columns within k + 1 of the middle (7.5).
    (x as f32 - 7.5).abs() < (k + 1) as f32
}

/// The cloth's pixel at (x, y): edge, trim or field, with folds and the rod's shade.
fn cloth_px(colour: usize, x: i32, y: i32, bottom: i32) -> Rgb {
    let base = cloth_rgb(colour);
    let (metal, metal_dark) = trim(colour);
    let inside = |x, y| covers(x, y, bottom);
    // Distance to the outline in steps (sides and tail; the top runs under the rod).
    let edge = |x: i32, y: i32| {
        [(1, 0), (-1, 0), (0, -1)]
            .iter()
            .any(|&(dx, dy)| !inside(x + dx, y + dy))
            || (y <= bottom + TAIL && !inside(x - 1, y - 1))
            || (y <= bottom + TAIL && !inside(x + 1, y - 1))
    };
    if edge(x, y) {
        return mix(base, SHADE, 0.32);
    }
    let near_edge = [(1, 0), (-1, 0), (0, -1), (1, -1), (-1, -1)]
        .iter()
        .any(|&(dx, dy)| inside(x + dx, y + dy) && edge(x + dx, y + dy));
    if near_edge && y < CLOTH_TOP - 1 {
        // The trim catches light on its left and top-facing runs, darker on the right.
        return if x > 8 { metal_dark } else { metal };
    }
    // Soft vertical folds: a light crest, then two steps of shade, repeating every four columns.
    let fold = [0.10f32, 0.0, -0.08, -0.04][((x - CLOTH_X0) % 4) as usize];
    let mut c = if fold >= 0.0 {
        lift(base, fold)
    } else {
        mix(base, SHADE, -fold)
    };
    // The rod's shadow over the top two rows.
    if y >= CLOTH_TOP - 1 {
        c = mix(c, SHADE, 0.28);
    }
    c
}

/// The voxels of one state on a 16 grid, both cells at once (y 0 to 31), in the canonical pose (facing south) before
/// the turn: (x, y, z, colour).
fn shape(colour: usize, b: Banner) -> Vec<(i32, i32, i32, Rgb)> {
    let mut out = Vec::new();
    let z = cloth_z(b.wall);
    let bottom = if b.wall { 0 } else { 3 };
    for y in bottom..=CLOTH_TOP {
        for x in CLOTH_X0..=CLOTH_X1 {
            if covers(x, y, bottom) {
                out.push((x, y, z, cloth_px(colour, x, y, bottom)));
            }
        }
    }
    // The rod: two voxels square across the whole cell, metal caps at both ends, a darker underside.
    let (metal, metal_dark) = trim(colour);
    let rod_z = if b.wall { [1, 2] } else { [7, 8] };
    for x in 0..G {
        for (yi, y) in [29, 30].into_iter().enumerate() {
            for (zi, rz) in rod_z.into_iter().enumerate() {
                let cap = x == 0 || x == G - 1;
                let c = match (cap, yi, zi) {
                    (true, 0, _) => metal_dark,
                    (true, _, _) => metal,
                    (false, 0, _) => ROD_DARK,
                    (false, _, 1) => ROD,
                    _ => mix(ROD, ROD_DARK, 0.4),
                };
                out.push((x, y, rz, c));
            }
        }
    }
    if b.wall {
        // Two iron brackets from the wall to the rod.
        for x in [3, 12] {
            out.push((x, 30, 0, metal_dark));
            out.push((x, 29, 0, mix(metal_dark, SHADE, 0.3)));
        }
    } else {
        // The pole, two voxels square, from the ground to the crossbar, and a metal finial on top.
        for y in 0..29 {
            for (px, pz) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
                let c = if px == 7 { ROD } else { ROD_DARK };
                out.push((px, y, pz, if y % 6 == 0 { mix(c, SHADE, 0.2) } else { c }));
            }
        }
        for (px, pz) in [(7, 7), (8, 7), (7, 8), (8, 8)] {
            out.push((px, 31, pz, if px == 7 { metal } else { metal_dark }));
        }
    }
    out
}

/// Turns canonical (south-facing) voxels to the state's facing.
fn turn(f: Dir, x: i32, z: i32) -> (i32, i32) {
    match f {
        Dir::South => (x, z),
        Dir::North => (G - 1 - x, G - 1 - z),
        Dir::East => (z, G - 1 - x),
        Dir::West => (G - 1 - z, x),
    }
}

/// One cell's voxels (`upper` for the top cell), turned to the state's facing.
fn voxels(colour: usize, b: Banner, upper: bool) -> Vec<Voxel> {
    let f = b.facing();
    shape(colour, b)
        .into_iter()
        .filter(|&(_, y, _, _)| (y >= G) == upper)
        .map(|(x, y, z, rgb)| {
            let (x, z) = turn(f, x, z);
            Voxel {
                x: x as u8,
                y: (y - if upper { G } else { 0 }) as u8,
                z: z as u8,
                rgb,
            }
        })
        .collect()
}

fn sprite_name(colour: usize, state: usize, upper: bool) -> &'static str {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        BANNERS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .flat_map(|n| {
                [
                    &*Box::leak(format!("model_{n}_lo").into_boxed_str()),
                    &*Box::leak(format!("model_{n}_hi").into_boxed_str()),
                ]
            })
            .collect()
    })[(colour * 8 + state) * 2 + upper as usize]
}

pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for c in 0..BANNERS.len() {
        for s in 0..8 {
            for upper in [false, true] {
                out.push((
                    sprite_name(c, s, upper),
                    voxels(c, Banner::from_index(s), upper),
                ));
            }
        }
    }
    out
}

/// The prop for the banner cell at (x, y, z); `below` is the block under it (the same banner under the upper cell).
pub fn prop(block: BlockId, x: i32, y: i32, z: i32, below: BlockId) -> Option<Prop> {
    let (colour, b) = banner_of(block)?;
    let upper = below == block;
    let id = crate::ground::sprites().get(sprite_name(colour, b.index(), upper), None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model groups, for `model::register`: each state its own group, breaking into its colour's item. Walked through.
pub fn groups() -> Vec<Vec<StateDef>> {
    let mut out = Vec::new();
    for c in 0..BANNERS.len() {
        for s in 0..8 {
            out.push(vec![StateDef {
                id: banner_id(c, s),
                attach: Attach::Floor,
                bounds: Banner::from_index(s).bounds(),
                collide: None,
                free: true,
                prop: true,
                joins: false,
                base_override: Some(base_of(c)),
            }]);
        }
    }
    out
}

/// A wall banner seen straight from the front, for menus: each visible pixel as (column, row from the top, colour)
/// on a 16 by 32 grid, the nearest voxel winning. The glyph square sits at `GLYPH_PX` on it.
pub fn front_pixels(colour: usize) -> Vec<(i32, i32, Rgb)> {
    let mut best: std::collections::HashMap<(i32, i32), (i32, Rgb)> = Default::default();
    for (x, y, z, c) in shape(
        colour,
        Banner {
            wall: true,
            side: Dir::North,
        },
    ) {
        let e = best.entry((x, y)).or_insert((z, c));
        if z >= e.0 {
            *e = (z, c);
        }
    }
    let mut out: Vec<_> = best
        .into_iter()
        .map(|((x, y), (_, c))| (x, 2 * G - 1 - y, c))
        .collect();
    out.sort_by_key(|p| (p.1, p.0));
    out
}

/// The glyph square on `front_pixels`' grid: left, top, size (in pixels of that grid).
pub const GLYPH_PX: (f32, f32, f32) = (4.5, (2 * G - CLOTH_TOP) as f32 + 1.5, 7.0);

/// How far each glyph cube stands out of the cloth, in blocks: one voxel. The glyph is drawn as real cubes of this
/// depth, so their front faces sit a full voxel off the cloth and the depth buffer can tell them apart at range.
pub const GLYPH_DEPTH: f32 = 1.0 / G as f32;

/// The grid the item's voxels are on: both cells and the rod fit one item block.
pub const ITEM_GRID: u8 = 32;

/// The item as held and in slots: a wall banner facing the viewer, both cells, centred on a 32 grid.
pub fn item_voxels(colour: usize) -> Vec<Voxel> {
    shape(
        colour,
        Banner {
            wall: true,
            side: Dir::North,
        },
    )
    .into_iter()
    .map(|(x, y, z, rgb)| Voxel {
        x: (x + 8) as u8,
        y: y as u8,
        z: (z + 14) as u8,
        rgb,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_is_a_block_and_two_sprites() {
        for c in 0..BANNERS.len() {
            for s in 0..8 {
                let id = banner_id(c, s);
                assert_eq!(banner_of(id), Some((c, Banner::from_index(s))));
                assert!(!voxels(c, Banner::from_index(s), false).is_empty());
                assert!(!voxels(c, Banner::from_index(s), true).is_empty());
            }
        }
        assert_eq!(sprites().len(), BANNERS.len() * 16);
        assert!(!is_banner(blocks::REGISTRY.id_of("white_wool").unwrap()));
    }

    #[test]
    fn every_voxel_sits_in_its_cell() {
        for s in 0..8 {
            for upper in [false, true] {
                for v in voxels(5, Banner::from_index(s), upper) {
                    assert!(v.x < GRID && v.y < GRID && v.z < GRID, "{s} {v:?}");
                }
            }
        }
    }

    #[test]
    fn a_wall_banner_hangs_from_the_clicked_cell_and_a_standing_one_rises() {
        let wall = Banner {
            wall: true,
            side: Dir::North,
        };
        assert_eq!(cells([0, 10, 0], wall), [[0, 9, 0], [0, 10, 0]]);
        let stand = Banner {
            wall: false,
            side: Dir::South,
        };
        assert_eq!(cells([0, 10, 0], stand), [[0, 10, 0], [0, 11, 0]]);
    }

    #[test]
    fn a_wall_banner_hugs_its_wall() {
        for side in Dir::ALL {
            let b = Banner { wall: true, side }.bounds();
            let touches = match side {
                Dir::North => b[2] == 0.0,
                Dir::South => b[5] == 1.0,
                Dir::West => b[0] == 0.0,
                Dir::East => b[3] == 1.0,
            };
            assert!(touches, "{side:?} {b:?}");
        }
    }

    #[test]
    fn the_glyph_face_looks_the_way_the_cloth_faces() {
        for i in 0..8 {
            let b = Banner::from_index(i);
            let [tl, tr, _, bl] = b.glyph_face();
            let sub = |a: [f32; 3], c: [f32; 3]| [a[0] - c[0], a[1] - c[1], a[2] - c[2]];
            let (right, down) = (sub(tr, tl), sub(bl, tl));
            let n = [
                right[1] * down[2] - right[2] * down[1],
                right[2] * down[0] - right[0] * down[2],
                right[0] * down[1] - right[1] * down[0],
            ];
            let step = b.facing().step();
            let dot = -(n[0] * step[0] as f32 + n[2] * step[1] as f32);
            assert!(dot > 0.0, "state {i}");
            assert!(
                tl[1] > 1.0 && bl[1] > 0.5,
                "state {i}: the glyph sits high on the cloth"
            );
        }
    }

    #[test]
    fn the_tail_comes_to_a_point_and_the_trim_runs_inside_the_edge() {
        let bottom = 1;
        assert!(covers(7, bottom, bottom) && covers(8, bottom, bottom));
        assert!(!covers(6, bottom, bottom) && !covers(9, bottom, bottom));
        assert!(covers(CLOTH_X0, bottom + TAIL, bottom));
        // Brass trim on red, pewter on white.
        let red = 5;
        assert_eq!(cloth_px(red, CLOTH_X0 + 1, 20, bottom), BRASS);
        assert_eq!(cloth_px(0, CLOTH_X0 + 1, 20, bottom), PEWTER);
    }
}
