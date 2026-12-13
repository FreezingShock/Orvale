//! Beds of every wool colour: the table, the art, the props and the lab. The rules (two halves, facing, where a
//! sleeper's eye lies, where they stand up) are `terrane_core::bed`; sleeping itself is `sleep`, world edits are
//! `bed_edits`.
//!
//! A bed is two cells long. The foot is where it was placed, the head one cell further the way the player looked.
//! Each colour has eight blocks: the facing times the half. Every cell draws its own half on the 16 grid, in code:
//! a wooden frame on four legs, a headboard, a cream mattress and pillow, and a quilted blanket in the wool's colour
//! with its top turned down below the pillow.
use crate::blocks::{self, BEDS, WOOL_DEFS};
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::bed::Bed;
use terrane_core::block::{BlockId, AIR};
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, Dir, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The colours in `blocks::WOOL_DEFS` order, as the wool's name without `_wool`.
pub fn colour_name(c: usize) -> &'static str {
    let n = WOOL_DEFS[c].name;
    &n[..n.len() - "_wool".len()]
}

/// The block id of shape `shape` (a `Bed::index`) of colour `c`.
pub fn bed_id(c: usize, shape: usize) -> BlockId {
    ids()[c * 8 + shape]
}

fn ids() -> &'static Vec<BlockId> {
    static IDS: OnceLock<Vec<BlockId>> = OnceLock::new();
    IDS.get_or_init(|| {
        BEDS.iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| blocks::REGISTRY.id_of(n).expect("bed block"))
            .collect()
    })
}

/// The range of ids the beds take (they are one run at the end of the table), for a quick test before the lookup.
fn id_range() -> (BlockId, BlockId) {
    static R: OnceLock<(BlockId, BlockId)> = OnceLock::new();
    *R.get_or_init(|| {
        let v = ids();
        (*v.iter().min().unwrap(), *v.iter().max().unwrap())
    })
}

/// Which bed a block is: its colour and its shape.
pub fn bed_of(id: BlockId) -> Option<(usize, Bed)> {
    let (lo, hi) = id_range();
    if id < lo || id > hi {
        return None;
    }
    let i = ids().iter().position(|&d| d == id)?;
    Some((i / 8, Bed::from_index(i % 8)?))
}

pub fn is_bed(id: BlockId) -> bool {
    bed_of(id).is_some()
}

/// The item a bed drops and places: shape 0 of its colour.
pub fn base_of(c: usize) -> BlockId {
    bed_id(c, 0)
}

/// The wool block of colour `c`.
pub fn wool_id(c: usize) -> BlockId {
    blocks::REGISTRY
        .id_of(WOOL_DEFS[c].name)
        .expect("wool block")
}

// ---- art ----------------------------------------------------------------------------------------------------------

// The frame is warm oak, the linen cream; their shade leans blue-purple, never black.
const WOOD: Rgb = [184, 137, 78];
const WOOD_LIGHT: Rgb = [207, 164, 104];
const WOOD_DARK: Rgb = [128, 88, 62];
const LEG: Rgb = [112, 76, 58];
const LINEN: Rgb = [236, 228, 208];
const LINEN_SHADE: Rgb = [198, 188, 190];
const PILLOW: Rgb = [246, 240, 226];
const PILLOW_SHADE: Rgb = [210, 202, 204];

fn scale(c: Rgb, k: f32, add: [f32; 3]) -> Rgb {
    [0, 1, 2].map(|i| (c[i] as f32 * k + add[i]).clamp(0.0, 255.0) as u8)
}

/// The blanket's three tones for colour `c`: base, a stitch shade toward blue-purple, and the lit turned-down band.
fn blanket(c: usize) -> (Rgb, Rgb, Rgb) {
    let base = WOOL_DEFS[c].color;
    (
        base,
        scale(base, 0.74, [4.0, 4.0, 14.0]),
        scale(base, 0.82, [44.0, 42.0, 36.0]),
    )
}

/// One voxel of a whole bed with blanket `tones` (`blanket`), in the bed's own frame: `a` along it from the foot end (0) to the head end (31), `w`
/// across it (0 to 15), `y` up (0 to 15). `None` is empty.
fn bed_px(tones: (Rgb, Rgb, Rgb), a: i32, w: i32, y: i32) -> Option<Rgb> {
    let (base, stitch, band) = tones;
    let side = w == 0 || w == G - 1;
    let corner = |lo: i32, hi: i32| (a <= lo || a >= hi) && (w <= 2 || w >= G - 3);
    // Four square legs at the corners.
    if y <= 2 {
        return corner(2, 29).then_some(if y == 0 { WOOD_DARK } else { LEG });
    }
    // The headboard: two posts and a panel between, with a lit cap and a framed inset on the side facing the bed.
    if a >= 30 {
        let post = w <= 1 || w >= G - 2;
        let top = if post { 13 } else { 12 };
        if y > top {
            return None;
        }
        if y == top {
            return Some(WOOD_LIGHT);
        }
        if post {
            return Some(if a == 30 && (w == 1 || w == G - 2) {
                WOOD_LIGHT
            } else {
                WOOD
            });
        }
        if a == 30 && (3..=12).contains(&w) && (6..=10).contains(&y) {
            let rim = w == 3 || w == 12 || y == 6 || y == 10;
            return Some(if rim { WOOD_DARK } else { WOOD });
        }
        return Some(if y == 3 { WOOD_DARK } else { WOOD });
    }
    // The frame: two rails of wood, lit along the top edge, dark along the bottom.
    if y <= 4 {
        let edge = side || a == 0;
        return Some(match (y, edge) {
            (4, true) => WOOD_LIGHT,
            (3, _) => WOOD_DARK,
            _ => WOOD,
        });
    }
    // The head end: the mattress shows under a plump pillow.
    if a >= 22 {
        if y <= 7 {
            // A piping line along the mattress side.
            return Some(if side && y == 6 { LINEN_SHADE } else { LINEN });
        }
        let pillow = (24..=29).contains(&a) && (2..=13).contains(&w);
        if y == 8 && pillow {
            let rim = a == 24 || a == 29 || w == 2 || w == 13;
            return Some(if rim { PILLOW_SHADE } else { PILLOW });
        }
        if y == 9 && (25..=28).contains(&a) && (3..=12).contains(&w) {
            // A soft dent in the middle where the head goes.
            let dent = (7..=8).contains(&w) && (26..=27).contains(&a);
            return Some(if dent { PILLOW_SHADE } else { PILLOW });
        }
        return None;
    }
    // The blanket: quilted on top, its top edge turned down in a lit band, hemmed and gently folded down the sides.
    if y <= 8 {
        if y == 8 {
            if a >= 19 {
                return Some(band);
            }
            if a == 18 {
                return Some(stitch);
            }
            let quilt = (a + w) % 6 == 0 || (a - w + 48) % 6 == 0;
            return Some(if quilt { stitch } else { base });
        }
        if y == 5 && (side || a == 0) {
            return Some(stitch);
        }
        if (side && a % 5 == 2) || (a == 0 && w % 5 == 2) {
            return Some(scale(base, 0.88, [0.0, 0.0, 6.0]));
        }
        if a >= 19 && side {
            return Some(band);
        }
        return Some(base);
    }
    None
}

/// The whole bed of colour `c` in its own frame, `grid[a][w][y]` (see `bed_px`), painted once.
type Grid = Vec<[[Option<Rgb>; 16]; 16]>;

fn grid(c: usize) -> Grid {
    // The tones are read once: indexing the const table inside the loop copies the whole table on every read.
    let tones = blanket(c);
    (0..2 * G)
        .map(|a| {
            std::array::from_fn(|w| std::array::from_fn(|y| bed_px(tones, a, w as i32, y as i32)))
        })
        .collect()
}

/// The voxels of one half of bed `bed` of colour `c`, on the 16 grid. Only voxels with an open side are kept: the inside
/// of the mattress is never seen.
#[cfg(test)]
fn half_voxels(c: usize, bed: Bed) -> Vec<Voxel> {
    half_from(&grid(c), bed)
}

fn half_from(g: &Grid, bed: Bed) -> Vec<Voxel> {
    orient(&shell(g, bed.head), bed.facing)
}

/// The seen voxels of one half in the bed's own frame, as (along, across, up, colour): a voxel with all six sides
/// against the bed is left out. The same for every facing, so it is worked out once per half.
fn shell(g: &Grid, head: bool) -> Vec<(i32, i32, i32, Rgb)> {
    let off = if head { G } else { 0 };
    let filled = |la: i32, w: i32, y: i32| {
        (0..G).contains(&la)
            && (0..G).contains(&w)
            && (0..G).contains(&y)
            && g[(la + off) as usize][w as usize][y as usize].is_some()
    };
    let mut out = Vec::new();
    for la in 0..G {
        for w in 0..G {
            for y in 0..G {
                let Some(rgb) = g[(la + off) as usize][w as usize][y as usize] else {
                    continue;
                };
                let hidden = filled(la + 1, w, y)
                    && filled(la - 1, w, y)
                    && filled(la, w + 1, y)
                    && filled(la, w - 1, y)
                    && filled(la, w, y + 1)
                    && filled(la, w, y - 1);
                if !hidden {
                    out.push((la, w, y, rgb));
                }
            }
        }
    }
    out
}

/// Turns a half's voxels from the bed's frame to the world's: `la` runs along the facing.
fn orient(cells: &[(i32, i32, i32, Rgb)], facing: Dir) -> Vec<Voxel> {
    cells
        .iter()
        .map(|&(la, w, y, rgb)| {
            let (x, z) = match facing {
                Dir::East => (la, w),
                Dir::West => (G - 1 - la, G - 1 - w),
                Dir::South => (G - 1 - w, la),
                Dir::North => (w, G - 1 - la),
            };
            Voxel {
                x: x as u8,
                y: y as u8,
                z: z as u8,
                rgb,
            }
        })
        .collect()
}

fn sprite_name(c: usize, shape: usize) -> &'static str {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        BEDS.iter()
            .flat_map(|(_, names)| names.iter())
            .map(|n| &*Box::leak(format!("model_{n}").into_boxed_str()))
            .collect()
    })[c * 8 + shape]
}

/// Every bed sprite (16 colours, 4 facings, 2 halves), for the sprite table.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::with_capacity(BEDS.len() * 8);
    for c in 0..BEDS.len() {
        let g = grid(c);
        let halves = [shell(&g, false), shell(&g, true)];
        for s in 0..Bed::COUNT {
            let bed = Bed::from_index(s).unwrap();
            out.push((
                sprite_name(c, s),
                orient(&halves[bed.head as usize], bed.facing),
            ));
        }
    }
    out
}

/// The prop of a placed bed cell.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32) -> Option<Prop> {
    let (c, bed) = bed_of(block)?;
    let id = crate::ground::sprites().get(sprite_name(c, bed.index()), None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model groups of the beds, for `model::register`: each shape is its own group whose base is its colour's bed.
/// A bed stands free (a break beside or under it leaves it), and the body stands on its blanket.
pub fn groups() -> Vec<Vec<StateDef>> {
    let bounds = Bed::bounds();
    let mut out = Vec::new();
    for c in 0..BEDS.len() {
        for s in 0..Bed::COUNT {
            out.push(vec![StateDef {
                id: bed_id(c, s),
                attach: Attach::Floor,
                bounds,
                collide: Some(bounds),
                free: true,
                prop: true,
                joins: false,
                base_override: Some(base_of(c)),
            }]);
        }
    }
    out
}

/// The bed as an item shows it: both halves end to end on a 32 grid, the head to the east, centred.
pub fn item_voxels(c: usize) -> Vec<Voxel> {
    let mut out = Vec::new();
    let g = grid(c);
    for head in [false, true] {
        let bed = Bed {
            facing: Dir::East,
            head,
        };
        let shift = if head { 16 } else { 0 };
        for v in half_from(&g, bed) {
            out.push(Voxel {
                x: v.x + shift,
                y: v.y + 8,
                z: v.z + 8,
                rgb: v.rgb,
            });
        }
    }
    out
}

/// The cell of the other half of the bed at `cell`, when that half is still there and belongs to the same bed.
pub fn other_half(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> Option<[i32; 3]> {
    let (c, bed) = bed_of(block_at(cell))?;
    let [dx, dz] = bed.to_other();
    let at = [cell[0] + dx, cell[1], cell[2] + dz];
    (bed_of(block_at(at)) == Some((c, bed.other()))).then_some(at)
}

/// Whether a bed's half can go in `cell`: open (air, or a plant a placement may replace) with a floor that holds it.
pub fn can_hold(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> bool {
    let b = block_at(cell);
    let open = b == AIR
        || blocks::def(b).is_some_and(|d| {
            !d.solid && !terrane_core::model::is_model(b) && d.hardness.is_some_and(|h| h <= 0.0)
        });
    open && crate::models::supports(block_at([cell[0], cell[1] - 1, cell[2]]), Attach::Floor)
}

/// The two cells (foot, head) and ids of a new bed of colour `c` placed at `foot` by a player looking along `look`, or
/// `None` when either cell is taken or has no floor.
pub fn placement(
    c: usize,
    foot: [i32; 3],
    look: [f32; 3],
    block_at: &dyn Fn([i32; 3]) -> BlockId,
) -> Option<[([i32; 3], BlockId); 2]> {
    let facing = Bed::placed(look);
    let [dx, dz] = facing.step();
    let head = [foot[0] + dx, foot[1], foot[2] + dz];
    if !can_hold(foot, block_at) || !can_hold(head, block_at) {
        return None;
    }
    let id = |h: bool| bed_id(c, Bed { facing, head: h }.index());
    Some([(foot, id(false)), (head, id(true))])
}

/// What resting on the bed at `cell` would mean, read from the world: its foot, facing, whether something solid sits
/// on it, and the first open cell beside it to stand up in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    pub foot: [i32; 3],
    pub head: [i32; 3],
    pub facing: Dir,
    /// The bed's colour (index into `WOOL_DEFS`), for the quilt drawn over a sleeper.
    pub colour: usize,
    /// A solid block on either half: nobody fits in.
    pub obstructed: bool,
    /// Where the feet go on waking (the cell's floor). `None`: the sleeper stands up on the bed.
    pub stand: Option<[i32; 3]>,
}

/// One box of the quilt over a sleeper, in the bed's own frame and in blocks: `min`/`max` as (along the bed from the
/// foot end, across it from its middle line, up from the top of the blanket).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuiltBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub rgb: Rgb,
}

/// How far along the bed the quilt reaches when pulled all the way up: over the dwarf's chest, under the beard.
pub const QUILT_REACH: f32 = 1.05;

/// The quilt of a bed of colour `c` drawn over a sleeper, pulled `cover` (0 none to 1 up to the chin) from the foot
/// end, its top lifted by `rise` blocks (the breath). It is wider than the bed and hangs a little over both sides, as
/// a quilt over a body does; the last hand of it is the linen turned down, and three stitched seams cross the top in
/// the blanket's stitch colour. Code-drawn like the bed: the colours are the bed's own.
pub fn quilt(c: usize, cover: f32, rise: f32) -> Vec<QuiltBox> {
    let cover = cover.clamp(0.0, 1.0);
    let reach = QUILT_REACH * cover;
    if reach < 0.02 {
        return Vec::new();
    }
    let (base, stitch, _) = blanket(c);
    // Over the body: high in the middle (over the chest), stepping down over the sides to below the blanket's top,
    // so it drapes rather than sitting on the bed as a box.
    let top = 0.56 + rise;
    let shoulder = 0.38 + 0.5 * rise;
    let (inner, outer, drop) = (0.46, 0.74, -0.12);
    let fold = (reach - 0.16).max(0.0);
    let mut out = Vec::new();
    for (lo, hi, rgb) in [(0.02, fold.max(0.02), base), (fold, reach, LINEN)] {
        let lift = if rgb == LINEN { 0.02 } else { 0.0 };
        out.push(QuiltBox {
            min: [lo, -inner, drop],
            max: [hi, inner, top + lift],
            rgb,
        });
        for side in [-1.0, 1.0] {
            let (a, b) = (side * inner, side * outer);
            out.push(QuiltBox {
                min: [lo, a.min(b), drop],
                max: [hi, a.max(b), shoulder + lift],
                rgb,
            });
        }
    }
    for i in 1..=3 {
        let a = fold * i as f32 / 4.0;
        if a > 0.08 {
            out.push(QuiltBox {
                min: [a - 0.025, -inner - 0.005, top - 0.005],
                max: [a + 0.025, inner + 0.005, top + 0.01],
                rgb: stitch,
            });
        }
    }
    out
}

pub fn rest(cell: [i32; 3], block_at: &dyn Fn([i32; 3]) -> BlockId) -> Option<Rest> {
    let (colour, bed) = bed_of(block_at(cell))?;
    let foot = bed.foot_cell(cell);
    let [dx, dz] = bed.facing.step();
    let head = [foot[0] + dx, foot[1], foot[2] + dz];
    let solid = |p: [i32; 3]| {
        let b = block_at(p);
        b != AIR && blocks::def(b).is_some_and(|d| d.solid)
    };
    let up = |p: [i32; 3]| [p[0], p[1] + 1, p[2]];
    let obstructed = solid(up(foot)) || solid(up(head));
    let stand = terrane_core::bed::stand_cells(foot, bed.facing)
        .into_iter()
        .find(|&c| {
            let below = [c[0], c[1] - 1, c[2]];
            !solid(c) && !solid(up(c)) && !is_bed(block_at(c)) && solid(below)
        });
    Some(Rest {
        foot,
        head,
        facing: bed.facing,
        colour,
        obstructed,
        stand,
    })
}

// ---- lab ----------------------------------------------------------------------------------------------------------

/// The bed lab: a floating stone floor at `LAB_BASE` with all sixteen beds in two rows, a bed in a small room, and a
/// wall of every wool, for captures and the bed scripts (`TERRANE_BED_LAB`).
pub const LAB_BASE: [i32; 3] = [1024, 180, 1160];

pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let stone = blocks::REGISTRY.id_of("stone").expect("stone");
    let plank = blocks::REGISTRY.id_of("plank").expect("plank");
    let mut out = Vec::new();
    for x in -14..=14 {
        for z in -8..=10 {
            out.push((at(x, 0, z), stone));
        }
    }
    let put = |out: &mut Vec<_>, c: usize, foot: [i32; 3], facing: Dir| {
        let [dx, dz] = facing.step();
        out.push((
            foot,
            bed_id(
                c,
                Bed {
                    facing,
                    head: false,
                }
                .index(),
            ),
        ));
        out.push((
            [foot[0] + dx, foot[1], foot[2] + dz],
            bed_id(c, Bed { facing, head: true }.index()),
        ));
    };
    // Two rows of eight, heads to the north, one cell apart.
    for c in 0..BEDS.len() {
        let x = (c % 8) as i32 * 2 - 7;
        let z = if c < 8 { -2 } else { 2 };
        put(&mut out, c, at(x, 1, z), Dir::North);
    }
    // A wall of every wool behind the beds.
    for c in 0..WOOL_DEFS.len() {
        let x = c as i32 - 8;
        for y in 1..=3 {
            out.push((at(x, y, -7), wool_id(c)));
        }
    }
    // A small plank room with a red bed against the east wall, head to the east, and a lantern-free doorway.
    for x in 9..=13 {
        for z in -3..=3 {
            for y in 1..=3 {
                let wall = x == 9 || x == 13 || z == -3 || z == 3;
                let door = x == 9 && z == 0 && y <= 2;
                if wall && !door {
                    out.push((at(x, y, z), plank));
                }
            }
            out.push((at(x, 4, z), plank));
        }
    }
    put(&mut out, 5, at(11, 1, 0), Dir::East);
    out
}

pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("bed_lab_rows", [0.5, 5.5, 9.0], [0.5, 1.0, 0.0]),
        look("bed_lab_close", [-4.0, 3.0, 5.5], [-6.0, 1.4, 1.5]),
        look("bed_lab_wool", [0.0, 3.0, -2.5], [0.0, 2.0, -7.0]),
        look("bed_lab_room", [10.4, 2.6, 2.4], [12.0, 1.2, 0.5]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bed_is_a_block_with_a_sprite() {
        let sprites = sprites();
        assert_eq!(sprites.len(), BEDS.len() * Bed::COUNT);
        for (_, v) in &sprites {
            assert!(!v.is_empty());
        }
        for c in 0..BEDS.len() {
            for s in 0..Bed::COUNT {
                let (cc, b) = bed_of(bed_id(c, s)).unwrap();
                assert_eq!((cc, b.index()), (c, s));
            }
        }
        assert!(!is_bed(wool_id(0)));
        assert_eq!(colour_name(11), "light_blue");
    }

    #[test]
    fn the_sixteen_blankets_differ() {
        let mut tops: Vec<Rgb> = (0..BEDS.len())
            .map(|c| bed_px(blanket(c), 4, 4, 8).unwrap())
            .collect();
        tops.sort();
        tops.dedup();
        assert_eq!(tops.len(), 16);
    }

    #[test]
    fn a_half_never_reaches_past_its_cell_or_above_the_pillow() {
        for s in 0..Bed::COUNT {
            for v in half_voxels(3, Bed::from_index(s).unwrap()) {
                assert!(v.x < GRID && v.z < GRID && v.y <= 13);
            }
        }
    }

    #[test]
    fn halves_name_each_other_and_a_lone_half_names_nothing() {
        let foot = bed_id(
            2,
            Bed {
                facing: Dir::South,
                head: false,
            }
            .index(),
        );
        let head = bed_id(
            2,
            Bed {
                facing: Dir::South,
                head: true,
            }
            .index(),
        );
        let world = |p: [i32; 3]| match p {
            [0, 5, 0] => foot,
            [0, 5, 1] => head,
            [3, 5, 3] => foot,
            _ => AIR,
        };
        assert_eq!(other_half([0, 5, 0], &world), Some([0, 5, 1]));
        assert_eq!(other_half([0, 5, 1], &world), Some([0, 5, 0]));
        assert_eq!(other_half([3, 5, 3], &world), None);
    }

    #[test]
    fn a_bed_needs_two_open_cells_with_floors() {
        let stone = blocks::REGISTRY.id_of("stone").unwrap();
        let floor = |p: [i32; 3]| if p[1] <= 4 { stone } else { AIR };
        let placed = placement(0, [0, 5, 0], [0.0, 0.0, 1.0], &floor).unwrap();
        assert_eq!(placed[1].0, [0, 5, 1]);
        // A wall where the head would go.
        let wall = |p: [i32; 3]| {
            if p[1] <= 4 || p == [0, 5, 1] {
                stone
            } else {
                AIR
            }
        };
        assert!(placement(0, [0, 5, 0], [0.0, 0.0, 1.0], &wall).is_none());
        // Over a drop: no floor under the head.
        let ledge = |p: [i32; 3]| if p[1] <= 4 && p[2] <= 0 { stone } else { AIR };
        assert!(placement(0, [0, 5, 0], [0.0, 0.0, 1.0], &ledge).is_none());
    }

    #[test]
    fn the_quilt_pulls_up_from_the_foot_and_drapes_over_the_sides() {
        assert!(quilt(3, 0.0, 0.0).is_empty());
        let half = quilt(3, 0.5, 0.0);
        let full = quilt(3, 1.0, 0.0);
        let reach = |q: &[QuiltBox]| q.iter().map(|b| b.max[0]).fold(0.0, f32::max);
        assert!((reach(&full) - QUILT_REACH).abs() < 1e-5);
        assert!(reach(&half) < reach(&full));
        let top = |q: &[QuiltBox], w: f32| {
            q.iter()
                .filter(|b| b.min[1] <= w && b.max[1] >= w)
                .map(|b| b.max[2])
                .fold(0.0, f32::max)
        };
        assert!(
            top(&full, 0.0) > top(&full, 0.6),
            "higher over the middle than the sides"
        );
        assert!(full.iter().any(|b| b.rgb == WOOL_DEFS[3].color));
    }

    #[test]
    fn rest_finds_the_foot_a_roof_and_a_place_to_stand() {
        let stone = blocks::REGISTRY.id_of("stone").unwrap();
        let foot = bed_id(
            0,
            Bed {
                facing: Dir::East,
                head: false,
            }
            .index(),
        );
        let head = bed_id(
            0,
            Bed {
                facing: Dir::East,
                head: true,
            }
            .index(),
        );
        let world = |p: [i32; 3]| match p {
            [0, 5, 0] => foot,
            [1, 5, 0] => head,
            [_, y, _] if y <= 4 => stone,
            _ => AIR,
        };
        let r = rest([1, 5, 0], &world).unwrap();
        assert_eq!(
            (r.foot, r.head, r.facing),
            ([0, 5, 0], [1, 5, 0], Dir::East)
        );
        assert!(!r.obstructed);
        let s = r.stand.unwrap();
        assert_eq!(s[1], 5);
        let roofed = |p: [i32; 3]| if p == [1, 6, 0] { stone } else { world(p) };
        assert!(rest([0, 5, 0], &roofed).unwrap().obstructed);
    }
}
