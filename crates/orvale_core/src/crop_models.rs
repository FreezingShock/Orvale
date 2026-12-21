//! The crop models: wheat and barley, eight stages each (0 just sown to 7 ripe, as `crops::RIPE`), in fine voxels.
//!
//! Nate's brief (14 Dec 2026): every stage visibly bigger than the one before, ripe about one and a half blocks tall
//! while it stands in one block, straight on the block grid, and dense enough that a field of ripe crops side by side
//! reads as one full stand. So:
//!
//! - A crop is drawn on a finer grid than the other plants, `GRID` cells per block (a twentieth), in a box `SIDE`
//!   cells high (one and a half blocks). Only x and z below `GRID` are used.
//! - Stalks stand on a fixed lattice, `LATTICE`, five cells apart and two in from the edge, so the spacing is the same
//!   inside a block and across the join to the next one: a field is one even planting, and the rows line up with the
//!   blocks. The crop is placed with no jitter and no turn (`ground.rs`).
//! - Heights rise every stage (`stage_top` is the tallest cell of each stage, tested), and each ripe stand is filled
//!   from the ground to the heads: tall stalks with ears, a lower rank of shorter tillers between them, leaves.
//! - Two variants of every stage (`variant`), picked per cell, so a field does not repeat block by block.
//!
//! Wheat stands upright with a flat golden ear on each stalk, turned to alternate ways so it is full from every side.
//! Barley nods: the stem bends over at the top and the head hangs from it, chequered with kernels, with long pale awns
//! fanning up from it, and its stems stay greener low down. Original art in the Orvale sunset palette; the shade is
//! pulled toward blue-purple, never black.
use std::collections::BTreeMap;
use terrane_core::fine::Voxel;

use crate::crops::Crop;

/// Cells per block edge for a crop model.
pub const GRID: u8 = 20;
/// Cells up the box a crop lives in: one and a half blocks. A prop box is a cube, so this is also its side.
pub const SIDE: u8 = 30;
/// Where barley's stalks stand across a block: five cells (a quarter block) apart, two in from the near edge, so the
/// next block's first row is five cells on too. Its nodding heads are wide, so it needs fewer than wheat. The lower
/// rank of short tillers stands two cells on from each (`UNDER`).
pub const LATTICE: [i32; 4] = [2, 7, 12, 17];
/// Where wheat's stalks stand: four cells apart, two in, five by five, so the upright ears close into one canopy.
pub const WHEAT_LATTICE: [i32; 5] = [2, 6, 10, 14, 18];

/// The lattice a crop stands on.
fn lattice(crop: Crop) -> &'static [i32] {
    match crop {
        Crop::Wheat => &WHEAT_LATTICE,
        // Root crops are one plant in the middle of the cell (`root_model`); the cereal lattice is never asked for.
        Crop::Barley | Crop::Carrot | Crop::Potato | Crop::Rice | Crop::Corn | Crop::Onion => {
            &LATTICE
        }
    }
}
/// How far the lower rank of short tillers stands from the tall stalks, on both axes.
pub const UNDER: i32 = 2;
/// Variants of each stage. A cell picks one by its position (`variant`).
pub const VARIANTS: u8 = 2;

pub(crate) type Rgb = [u8; 3];

/// The blue-purple shade the feet of a stand fall into.
pub(crate) const DUSK: Rgb = [0x3B, 0x35, 0x50];

pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [m(0), m(1), m(2)]
}

pub(crate) fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x2C1B_3C6D;
    h ^= h >> 15;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 12;
    h
}

/// A model under construction: later writes win, and writes outside the box are dropped (a nodding head near the edge
/// is turned inward before it is drawn, so nothing that matters is lost).
pub(crate) struct Model {
    cells: BTreeMap<(u8, u8, u8), Rgb>,
}

impl Model {
    pub(crate) fn new() -> Self {
        Self {
            cells: BTreeMap::new(),
        }
    }
    pub(crate) fn set(&mut self, x: i32, y: i32, z: i32, c: Rgb) {
        let g = GRID as i32;
        if (0..g).contains(&x) && (0..g).contains(&z) && (0..SIDE as i32).contains(&y) {
            self.cells.insert((x as u8, y as u8, z as u8), c);
        }
    }
    /// Sets a cell only if it is empty, so a leaf never cuts through a stalk.
    pub(crate) fn add(&mut self, x: i32, y: i32, z: i32, c: Rgb) {
        let g = GRID as i32;
        if (0..g).contains(&x) && (0..g).contains(&z) && (0..SIDE as i32).contains(&y) {
            self.cells.entry((x as u8, y as u8, z as u8)).or_insert(c);
        }
    }
    /// The finished voxels. Colours stay exactly as set, so runs of one colour merge in the greedy mesh.
    pub(crate) fn done(self) -> Vec<Voxel> {
        self.cells
            .into_iter()
            .map(|((x, y, z), rgb)| Voxel { x, y, z, rgb })
            .collect()
    }
}

/// The colours of one crop at one stage: stalk low and high, leaf, ear dark, mid and light, and the awn.
#[derive(Clone, Copy)]
struct Tones {
    foot: Rgb,
    stalk: Rgb,
    leaf: Rgb,
    leaf_l: Rgb,
    ear_d: Rgb,
    ear: Rgb,
    ear_l: Rgb,
    awn: Rgb,
}

// Greens of the young crop (shared by both; barley's lean blue, the bloom on its leaves).
const SPROUT: Rgb = [0x8C, 0xC0, 0x4A];
const LEAF_D: Rgb = [0x4C, 0x6B, 0x35];
const LEAF: Rgb = [0x6F, 0x8F, 0x3A];
const LEAF_L: Rgb = [0xA3, 0xB5, 0x52];
const BLEAF_D: Rgb = [0x4A, 0x6E, 0x4E];
const BLEAF: Rgb = [0x6A, 0x92, 0x62];
const BLEAF_L: Rgb = [0x9C, 0xBA, 0x7E];

fn tones(crop: Crop, stage: u8) -> Tones {
    match crop {
        Crop::Wheat => match stage {
            0..=3 => Tones {
                foot: LEAF_D,
                stalk: LEAF,
                leaf: LEAF,
                leaf_l: if stage == 0 { SPROUT } else { LEAF_L },
                ear_d: LEAF,
                ear: LEAF_L,
                ear_l: LEAF_L,
                awn: LEAF_L,
            },
            4 => Tones {
                foot: LEAF_D,
                stalk: LEAF,
                leaf: LEAF,
                leaf_l: LEAF_L,
                ear_d: [0x8C, 0xA8, 0x48],
                ear: [0xA8, 0xBE, 0x58],
                ear_l: [0xC4, 0xD0, 0x70],
                awn: [0xC4, 0xD0, 0x70],
            },
            5 => Tones {
                foot: LEAF_D,
                stalk: [0x86, 0x9E, 0x44],
                leaf: LEAF,
                leaf_l: LEAF_L,
                ear_d: [0xB0, 0xB4, 0x50],
                ear: [0xCC, 0xC2, 0x5C],
                ear_l: [0xE0, 0xD4, 0x7A],
                awn: [0xE0, 0xD4, 0x7A],
            },
            6 => Tones {
                foot: [0x7A, 0x84, 0x3E],
                stalk: [0xB8, 0xA8, 0x52],
                leaf: [0x96, 0x9C, 0x48],
                leaf_l: [0xB8, 0xB4, 0x5C],
                ear_d: [0xCC, 0xA8, 0x48],
                ear: [0xE6, 0xC2, 0x5C],
                ear_l: [0xFA, 0xF0, 0xB4], // cream pollen
                awn: [0xF0, 0xDC, 0x90],
            },
            _ => Tones {
                foot: [0xA0, 0x74, 0x3C],
                stalk: [0xD2, 0xA4, 0x4C],
                leaf: [0xB8, 0x88, 0x3E],
                leaf_l: [0xDA, 0xB2, 0x5C],
                ear_d: [0xD4, 0x92, 0x2C],
                ear: [0xF0, 0xB8, 0x40],
                ear_l: [0xFF, 0xDA, 0x7A],
                awn: [0xFF, 0xE6, 0xA0],
            },
        },
        Crop::Barley | Crop::Carrot | Crop::Potato | Crop::Rice | Crop::Corn | Crop::Onion => {
            match stage {
                0..=3 => Tones {
                    foot: BLEAF_D,
                    stalk: BLEAF,
                    leaf: BLEAF,
                    leaf_l: BLEAF_L,
                    ear_d: BLEAF,
                    ear: BLEAF_L,
                    ear_l: BLEAF_L,
                    awn: BLEAF_L,
                },
                4 => Tones {
                    foot: BLEAF_D,
                    stalk: BLEAF,
                    leaf: BLEAF,
                    leaf_l: BLEAF_L,
                    ear_d: [0x7C, 0xA0, 0x5C],
                    ear: [0x98, 0xB8, 0x6A],
                    ear_l: [0xB8, 0xCE, 0x86],
                    awn: [0xB8, 0xCE, 0x86],
                },
                5 => Tones {
                    foot: BLEAF_D,
                    stalk: [0x84, 0xA0, 0x5E],
                    leaf: BLEAF,
                    leaf_l: BLEAF_L,
                    ear_d: [0x9C, 0xAC, 0x5A],
                    ear: [0xBC, 0xC0, 0x6C],
                    ear_l: [0xD6, 0xD2, 0x8A],
                    awn: [0xD6, 0xD6, 0x9A],
                },
                6 => Tones {
                    foot: [0x5C, 0x86, 0x4E],
                    stalk: [0x8E, 0xAA, 0x5E],
                    leaf: [0x88, 0x9C, 0x5C],
                    leaf_l: [0xAE, 0xB6, 0x72],
                    ear_d: [0xC0, 0x9C, 0x4A],
                    ear: [0xDA, 0xB8, 0x5E],
                    ear_l: [0xEC, 0xD6, 0x88],
                    awn: [0xEE, 0xE2, 0xAA],
                },
                // Ripe barley: tan-gold heads chequered with kernels, sage-green stems (greener at the foot) like a field just
                // turning,
                // and pale awns.
                _ => Tones {
                    foot: [0x5E, 0x86, 0x4C],
                    stalk: [0x94, 0xAC, 0x5C],
                    leaf: [0xA8, 0x92, 0x58],
                    leaf_l: [0xC8, 0xB2, 0x70],
                    ear_d: [0xB0, 0x8E, 0x46],
                    ear: [0xD8, 0xBA, 0x68],
                    ear_l: [0xF0, 0xDA, 0x94],
                    awn: [0xEA, 0xDE, 0xA8],
                },
            }
        }
    }
}

/// How each stage is built, per tall stalk: the stalk's height range (cells), the ear's length, and how many of the
/// lattice's 16 spots hold a tall stalk.
struct Shape {
    lo: i32,
    hi: i32,
    ear: i32,
    fill: u32,
    /// Whether the lower rank of short tillers fills in between the tall stalks.
    under: bool,
}

fn shape(crop: Crop, stage: u8) -> Shape {
    let sh = |lo, hi, ear, fill, under| Shape {
        lo,
        hi,
        ear,
        fill,
        under,
    };
    match (crop, stage) {
        // Wheat fills its 25 spots as it grows and needs no lower rank: its ears stand at staggered heights, so the
        // canopy is layered and full from the side.
        (Crop::Wheat, 0) => sh(2, 3, 0, 5, false),
        (Crop::Wheat, 1) => sh(4, 6, 0, 9, false),
        (Crop::Wheat, 2) => sh(8, 10, 0, 13, false),
        (Crop::Wheat, 3) => sh(12, 14, 0, 17, false),
        (Crop::Wheat, 4) => sh(13, 15, 3, 21, false),
        (Crop::Wheat, 5) => sh(14, 17, 5, 25, false),
        (Crop::Wheat, 6) => sh(15, 18, 6, 25, false),
        (Crop::Wheat, _) => sh(17, 20, 8, 25, false),
        (_, 0) => sh(2, 3, 0, 4, false),
        (_, 1) => sh(4, 6, 0, 7, false),
        (_, 2) => sh(8, 10, 0, 10, false),
        (_, 3) => sh(12, 14, 0, 13, true),
        // Barley's head stands up green while it fills (4 to 6), then the ripe stem grows on and the head nods over.
        (Crop::Barley, 4) => sh(13, 14, 3, 15, true),
        (Crop::Barley, 5) => sh(14, 15, 4, 16, true),
        (Crop::Barley, 6) => sh(16, 17, 5, 16, true),
        // Ripe barley has no lower rank: its nodding heads hang down into the gaps instead.
        (_, _) => sh(23, 24, 7, 16, false),
    }
}

/// The lattice spots in the order they fill as a crop grows: the middle first, then the rest by a fixed shuffle, so a
/// young crop is a sparse handful and each stage adds stalks without moving the ones it had.
fn spots(crop: Crop, v: u8) -> Vec<(i32, i32)> {
    let lat = lattice(crop);
    let mid = lat.len() as i32 - 1;
    let mut all: Vec<(i32, i32, u32)> = Vec::new();
    for (i, &x) in lat.iter().enumerate() {
        for (j, &z) in lat.iter().enumerate() {
            // Young crops start from the middle, so a sprout sits in the middle of its cell.
            let ring = (2 * i as i32 - mid).abs().max((2 * j as i32 - mid).abs()) as u32;
            let k = ring * 1000 + hash(x as u32 * 7 + u32::from(v), z as u32 * 13) % 1000;
            all.push((x, z, k));
        }
    }
    all.sort_by_key(|&(_, _, k)| k);
    all.into_iter().map(|(x, z, _)| (x, z)).collect()
}

/// A leaf from the stalk at (x, z), springing out at height `y` toward (dx, dz) and arching down at the tip.
fn leaf(m: &mut Model, x: i32, z: i32, y: i32, d: (i32, i32), len: i32, t: Tones) {
    for k in 1..=len {
        let rise = if k <= len / 2 + 1 {
            k / 2 + 1
        } else {
            len / 2 + 1 - (k - len / 2 - 1)
        };
        let c = if k == len { t.leaf_l } else { t.leaf };
        m.add(x + d.0 * k, y + rise.max(0), z + d.1 * k, c);
    }
}

/// The four ways a leaf or a head can point.
const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The stalk of a plant from the ground to `top` (exclusive): a darker foot for its lower third, then the stalk colour.
fn stalk(m: &mut Model, x: i32, z: i32, top: i32, t: Tones) {
    // Two runs, so each side of the stalk is two faces: the foot (darker, toward the blue shade) and the stalk.
    let foot = mix(t.foot, DUSK, 0.2);
    for y in 0..top {
        m.set(x, y, z, if y < top / 3 { foot } else { t.stalk });
    }
}

/// A wheat ear standing on the stalk at (x, z) from `y0`, `len` cells long: a core column and two flanks of grain on
/// one axis (`along_x`), flat like a real ear, banded so the spikelets read, with an awn or two at the tip.
fn wheat_ear(m: &mut Model, x: i32, z: i32, y0: i32, len: i32, along_x: bool, t: Tones, h: u32) {
    // One colour per run, so the ear is a handful of faces: the core, a lit flank and a shaded flank.
    let (fx, fz) = if along_x { (1, 0) } else { (0, 1) };
    for k in 0..len {
        m.set(x, y0 + k, z, t.ear);
        // The flanks start one cell up and stop one short of the tip, so the ear tapers both ends.
        if k >= 1 && k < len - 1 {
            m.set(x + fx, y0 + k, z + fz, t.ear_l);
            m.set(x - fx, y0 + k, z - fz, t.ear_d);
        }
    }
    // The awn: one bright cell at the tip, and on a few ears a second, longer.
    if len >= 3 {
        m.set(x, y0 + len, z, t.awn);
        if h % 4 == 0 {
            m.set(x, y0 + len + 1, z, t.awn);
        }
    }
}

/// A barley head on the stalk at (x, z) whose stem ends at `top`: the neck bends over toward `d` and the head hangs
/// down and out from it, chequered with kernels, with long awns fanning up and out. `len` is the head's length; a
/// young head (`droop` false) still stands upright, green, its awns straight up.
#[allow(clippy::too_many_arguments)]
fn barley_head(
    m: &mut Model,
    x: i32,
    z: i32,
    top: i32,
    len: i32,
    d: (i32, i32),
    droop: bool,
    t: Tones,
) {
    // The flank axis is across the way the head leans.
    let f = (d.1.abs(), d.0.abs());
    if !droop {
        // Upright and green while it fills: one colour per run (core, lit flank, shaded flank), awns straight up.
        for k in 0..len {
            m.set(x, top + k, z, t.ear);
            if k >= 1 && k < len - 1 {
                m.set(x + f.0, top + k, z + f.1, t.ear_l);
                m.set(x - f.0, top + k, z - f.1, t.ear_d);
            }
        }
        for a in 0..2 {
            m.set(x, top + len + a, z, t.awn);
        }
        return;
    }
    // The neck arches over: up one, out one, then out again a cell lower, so the stem curves into the head instead
    // of snapping sideways.
    m.set(x, top, z, t.stalk);
    m.set(x + d.0, top + 1, z + d.1, t.stalk);
    m.set(x + d.0 * 2, top + 1, z + d.1 * 2, t.stalk);
    // The head hangs from the neck, falling away from the stem on a slant (a cell further out every three). It is a
    // plump, knobbly ear: the amber core, a shaded row of kernels on one side and lit kernels alternating on the
    // other, so it reads as rows of grain rather than a stick.
    for k in 0..len {
        let out = 2 + k / 3;
        let (cx, cy, cz) = (x + d.0 * out, top - k, z + d.1 * out);
        m.set(cx, cy, cz, t.ear);
        if k < len - 1 {
            m.set(cx + f.0, cy, cz + f.1, t.ear_d);
        }
        if k % 2 == 1 {
            m.set(cx - f.0, cy, cz - f.1, t.ear_l);
        }
        // The ear is thickest in the middle: a kernel bulges out on the far side.
        if k == len / 2 {
            m.set(cx + d.0, cy, cz + d.1, t.ear_d);
        }
    }
    // The beard: long awns trailing down past the tip and sweeping out from the upper half, three cells each.
    let tip_out = 2 + (len - 1) / 3;
    for a in 1..=3 {
        m.add(
            x + d.0 * tip_out,
            top - len + 1 - a,
            z + d.1 * tip_out,
            t.awn,
        );
        m.add(x + d.0 * (2 + a), top - 1 - a / 2, z + d.1 * (2 + a), t.awn);
        m.add(
            x + d.0 * (2 + a) + f.0,
            top - 3 - a / 2,
            z + d.1 * (2 + a) + f.1,
            t.awn,
        );
    }
}

/// A dry, withered leaf on a ripe stem: it springs out one cell, then hangs down, the way barley's old leaves droop.
fn dry_leaf(m: &mut Model, x: i32, z: i32, y: i32, d: (i32, i32), t: Tones) {
    m.add(x + d.0, y, z + d.1, t.leaf_l);
    m.add(x + d.0 * 2, y, z + d.1 * 2, t.leaf);
    m.add(x + d.0 * 2, y - 1, z + d.1 * 2, t.leaf);
    m.add(x + d.0 * 3, y - 2, z + d.1 * 3, t.leaf);
}

fn nod(x: i32, z: i32, h: u32) -> (i32, i32) {
    let mut d = DIRS[(h % 4) as usize];
    let reach = 6;
    if !(0..GRID as i32).contains(&(x + d.0 * reach))
        || !(0..GRID as i32).contains(&(z + d.1 * reach))
    {
        d = (-d.0, -d.1);
    }
    d
}

/// The model of `crop` at `stage` (0 to `crops::RIPE`), variant `v` (0 or 1).
pub fn model(crop: Crop, stage: u8, v: u8) -> Vec<Voxel> {
    if crop.is_root() {
        return crate::root_models::model(crop, stage, v);
    }
    if crop == Crop::Rice {
        return crate::rice_models::model(stage, v);
    }
    if crop == Crop::Onion {
        return crate::onion_models::model(stage, v);
    }
    if crop == Crop::Corn {
        return crate::corn_models::model(stage, v);
    }
    let t = tones(crop, stage);
    let sh = shape(crop, stage);
    let mut m = Model::new();
    let salt = match crop {
        Crop::Wheat => 11u32,
        _ => 29u32,
    } + u32::from(v) * 101;
    let spots = spots(crop, v);
    for (n, &(x, z)) in spots.iter().take(sh.fill as usize).enumerate() {
        let h = hash(x as u32 * 31 + salt, z as u32 * 17 + u32::from(stage));
        let span = (sh.hi - sh.lo + 1) as u32;
        let top = sh.lo + (h % span) as i32;
        let d = DIRS[((h >> 4) % 4) as usize];
        match stage {
            // Sprout: two or three short blades fanning from one point.
            0 => {
                stalk(&mut m, x, z, top, t);
                m.set(x, top - 1, z, t.leaf_l);
                for i in 0..(1 + h % 2) as usize {
                    let dir = DIRS[((h >> 5) as usize + i * 2) % 4];
                    m.set(x + dir.0, top - 1, z + dir.1, t.leaf_l);
                }
            }
            // Seedling and shoot: a short stem with leaves springing from it.
            1 | 2 => {
                stalk(&mut m, x, z, top, t);
                m.set(x, top, z, t.leaf_l);
                leaf(&mut m, x, z, top / 2, d, 2 + i32::from(stage), t);
                if stage == 2 {
                    let d2 = (-d.0, -d.1);
                    leaf(&mut m, x, z, top / 2 - 2, d2, 3, t);
                }
            }
            // Stalk onward: a tall stalk, leaves low and high, and (from 4) the ear or head.
            _ => {
                stalk(&mut m, x, z, top, t);
                // One leaf on every other stalk: enough to read as a leafy stand, few faces.
                // Ripe barley's leaves have withered off the stem: its heads carry the look.
                let ripe_barley = crop == Crop::Barley && stage == crate::crops::RIPE;
                if n % 2 == 0 && !ripe_barley {
                    leaf(&mut m, x, z, top / 3, d, 3, t);
                }
                // Ripe barley keeps a few dry, hanging leaves low on the stem.
                if ripe_barley && n % 3 == 0 {
                    dry_leaf(&mut m, x, z, top / 3 + (h % 3) as i32, d, t);
                }
                if sh.ear == 0 {
                    m.set(x, top, z, t.leaf_l);
                    m.set(x, top + 1, z, t.leaf_l);
                } else {
                    match crop {
                        Crop::Wheat => {
                            let along_x = (n + usize::from(v)) % 2 == 0;
                            wheat_ear(&mut m, x, z, top, sh.ear, along_x, t, h);
                        }
                        _ => {
                            let droop = stage == crate::crops::RIPE;
                            let d = nod(x, z, h >> 7);
                            barley_head(&mut m, x, z, top, sh.ear, d, droop, t);
                        }
                    }
                }
                // Flowering wheat: cream pollen on the ear's flanks.
                if crop == Crop::Wheat && stage == 6 && h % 2 == 0 {
                    m.set(x, top + 2, z + 1, t.ear_l);
                }
            }
        }
    }
    // The lower rank: short tillers between the tall stalks, so the stand is filled from the ground up and a field
    // has no gaps to see the soil through at eye height. They stand at the lattice's midpoints, on the same grid.
    if sh.under {
        for &x in lattice(crop) {
            for &z in lattice(crop) {
                let (ux, uz) = (x + UNDER, z + UNDER);
                let h = hash(ux as u32 * 5 + salt, uz as u32 * 3 + 7);
                if h % 100 >= 60 || ux >= GRID as i32 || uz >= GRID as i32 {
                    continue;
                }
                let top = sh.lo / 2 + (h % 3) as i32;
                stalk(&mut m, ux, uz, top, t);
                if sh.ear > 0 && crop == Crop::Wheat {
                    for k in 0..3 {
                        m.set(ux, top + k, uz, t.ear);
                    }
                } else {
                    m.set(ux, top, uz, t.leaf_l);
                }
            }
        }
    }
    m.done()
}

/// The sprite names of a crop's stages, variant by variant: `crop_<crop>_<stage>` and `crop_<crop>_<stage>_b`.
pub const WHEAT_SPRITES: [[&str; 8]; 2] = [
    [
        "crop_wheat_0",
        "crop_wheat_1",
        "crop_wheat_2",
        "crop_wheat_3",
        "crop_wheat_4",
        "crop_wheat_5",
        "crop_wheat_6",
        "crop_wheat_7",
    ],
    [
        "crop_wheat_0_b",
        "crop_wheat_1_b",
        "crop_wheat_2_b",
        "crop_wheat_3_b",
        "crop_wheat_4_b",
        "crop_wheat_5_b",
        "crop_wheat_6_b",
        "crop_wheat_7_b",
    ],
];
pub const BARLEY_SPRITES: [[&str; 8]; 2] = [
    [
        "crop_barley_0",
        "crop_barley_1",
        "crop_barley_2",
        "crop_barley_3",
        "crop_barley_4",
        "crop_barley_5",
        "crop_barley_6",
        "crop_barley_7",
    ],
    [
        "crop_barley_0_b",
        "crop_barley_1_b",
        "crop_barley_2_b",
        "crop_barley_3_b",
        "crop_barley_4_b",
        "crop_barley_5_b",
        "crop_barley_6_b",
        "crop_barley_7_b",
    ],
];

pub const CARROT_SPRITES: [[&str; 8]; 2] = [
    [
        "crop_carrot_0",
        "crop_carrot_1",
        "crop_carrot_2",
        "crop_carrot_3",
        "crop_carrot_4",
        "crop_carrot_5",
        "crop_carrot_6",
        "crop_carrot_7",
    ],
    [
        "crop_carrot_0_b",
        "crop_carrot_1_b",
        "crop_carrot_2_b",
        "crop_carrot_3_b",
        "crop_carrot_4_b",
        "crop_carrot_5_b",
        "crop_carrot_6_b",
        "crop_carrot_7_b",
    ],
];
pub const POTATO_SPRITES: [[&str; 8]; 2] = [
    [
        "crop_potato_0",
        "crop_potato_1",
        "crop_potato_2",
        "crop_potato_3",
        "crop_potato_4",
        "crop_potato_5",
        "crop_potato_6",
        "crop_potato_7",
    ],
    [
        "crop_potato_0_b",
        "crop_potato_1_b",
        "crop_potato_2_b",
        "crop_potato_3_b",
        "crop_potato_4_b",
        "crop_potato_5_b",
        "crop_potato_6_b",
        "crop_potato_7_b",
    ],
];

pub const RICE_SPRITES: [[&str; 8]; 2] = [
    [
        "crop_rice_0",
        "crop_rice_1",
        "crop_rice_2",
        "crop_rice_3",
        "crop_rice_4",
        "crop_rice_5",
        "crop_rice_6",
        "crop_rice_7",
    ],
    [
        "crop_rice_0_b",
        "crop_rice_1_b",
        "crop_rice_2_b",
        "crop_rice_3_b",
        "crop_rice_4_b",
        "crop_rice_5_b",
        "crop_rice_6_b",
        "crop_rice_7_b",
    ],
];

pub const CORN_SPRITES: [[&str; 8]; 2] = [
    [
        "crop_corn_0",
        "crop_corn_1",
        "crop_corn_2",
        "crop_corn_3",
        "crop_corn_4",
        "crop_corn_5",
        "crop_corn_6",
        "crop_corn_7",
    ],
    [
        "crop_corn_0_b",
        "crop_corn_1_b",
        "crop_corn_2_b",
        "crop_corn_3_b",
        "crop_corn_4_b",
        "crop_corn_5_b",
        "crop_corn_6_b",
        "crop_corn_7_b",
    ],
];

pub const ONION_SPRITES: [[&str; 8]; 2] = [
    [
        "crop_onion_0",
        "crop_onion_1",
        "crop_onion_2",
        "crop_onion_3",
        "crop_onion_4",
        "crop_onion_5",
        "crop_onion_6",
        "crop_onion_7",
    ],
    [
        "crop_onion_0_b",
        "crop_onion_1_b",
        "crop_onion_2_b",
        "crop_onion_3_b",
        "crop_onion_4_b",
        "crop_onion_5_b",
        "crop_onion_6_b",
        "crop_onion_7_b",
    ],
];

/// The sprite name of `crop` at `stage`, variant `v`.
pub fn sprite_name(crop: Crop, stage: u8, v: u8) -> &'static str {
    let table = match crop {
        Crop::Wheat => &WHEAT_SPRITES,
        Crop::Barley => &BARLEY_SPRITES,
        Crop::Carrot => &CARROT_SPRITES,
        Crop::Potato => &POTATO_SPRITES,
        Crop::Rice => &RICE_SPRITES,
        Crop::Corn => &CORN_SPRITES,
        Crop::Onion => &ONION_SPRITES,
    };
    table[usize::from(v.min(VARIANTS - 1))][usize::from(stage.min(crate::crops::RIPE))]
}

/// Whether a sprite name is one of the crop models (drawn on `GRID` in a `SIDE` box).
pub fn is_crop_sprite(name: &str) -> bool {
    [
        "crop_wheat_",
        "crop_barley_",
        "crop_carrot_",
        "crop_potato_",
        "crop_rice_",
        "crop_corn_",
        "crop_onion_",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

/// How tall `crop` stands at `stage`, in blocks above its cell's floor: the top of its model. A crop is aimed and cut
/// only up to here (`ground::plant_along`), so a young crop's low box lets a swing pass over it to the ripe ones behind
/// (Nate, 18 Dec: cutting down a bunch of old crops must not hit the young ones). Every stage is its own height.
pub fn aim_height(crop: Crop, stage: u8) -> f32 {
    use std::sync::OnceLock;
    static HEIGHTS: OnceLock<Vec<[f32; 8]>> = OnceLock::new();
    let table = HEIGHTS.get_or_init(|| {
        Crop::ALL
            .iter()
            .map(|&c| {
                let mut row = [0.0f32; 8];
                for (s, h) in row.iter_mut().enumerate() {
                    let top = (0..VARIANTS)
                        .flat_map(|v| model(c, s as u8, v))
                        .map(|vx| u32::from(vx.y) + 1)
                        .max()
                        .unwrap_or(1);
                    // The model stands 1/16 sunk into the tilled dirt, so its top is that much lower in the cell.
                    *h = (top as f32 / f32::from(GRID) - 1.0 / 16.0).max(0.05);
                }
                row
            })
            .collect()
    });
    table[usize::from(crop.index())][usize::from(stage.min(crate::crops::RIPE))]
}

/// Marks every crop stage block with its aim box (`terrane_core::block::mark_aim_box`): the whole cell across, as tall
/// as the stage stands (`aim_height`). Once, at startup, with the model groups.
pub fn register_aim_boxes() {
    for crop in Crop::ALL {
        for stage in 0..=crate::crops::RIPE {
            if let Some(id) = crate::farming::crop_block(crop, stage) {
                // A little wider than the plant's cell sprite, and the height of this stage's model.
                let h = aim_height(crop, stage).clamp(0.05, 1.0);
                terrane_core::block::mark_aim_box(id, [0.0, 0.0, 0.0, 1.0, h, 1.0]);
            }
        }
    }
}

/// The variant a crop in cell `pos` shows, from its position alone.
pub fn variant(pos: [i32; 3]) -> u8 {
    (crate::crops::hash(pos[0], pos[1], pos[2], 0, 0xC7) % u64::from(VARIANTS)) as u8
}

/// Every crop model, as `(sprite name, voxels)`, in a fixed order.
pub fn all() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for crop in Crop::ALL {
        for v in 0..VARIANTS {
            for stage in 0..=crate::crops::RIPE {
                out.push((sprite_name(crop, stage, v), model(crop, stage, v)));
            }
        }
    }
    out
}

/// The tallest cell of a model, plus one: how high it stands, in cells.
pub fn top_of(voxels: &[Voxel]) -> u8 {
    voxels.iter().map(|v| v.y + 1).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crops::RIPE;

    #[test]
    fn every_stage_stands_taller_and_fuller_than_the_last() {
        for crop in Crop::ALL {
            for v in 0..VARIANTS {
                let mut last = (0u8, 0usize);
                for stage in 0..=RIPE {
                    let m = model(crop, stage, v);
                    let now = (top_of(&m), m.len());
                    assert!(
                        now.0 > last.0,
                        "{crop:?} stage {stage} v{v}: top {} not above {}",
                        now.0,
                        last.0
                    );
                    assert!(
                        now.1 > last.1,
                        "{crop:?} stage {stage} v{v}: {} cells not above {}",
                        now.1,
                        last.1
                    );
                    last = now;
                }
            }
        }
    }

    #[test]
    fn ripe_crops_are_about_one_and_a_half_blocks_tall() {
        for crop in [Crop::Wheat, Crop::Barley] {
            for v in 0..VARIANTS {
                let top = top_of(&model(crop, RIPE, v));
                // 26 to 30 cells of a twentieth: 1.3 to 1.5 blocks.
                assert!((26..=SIDE).contains(&top), "{crop:?} v{v} ripe top {top}");
            }
        }
    }

    #[test]
    fn stalks_stand_on_the_lattice_so_rows_line_up_across_blocks() {
        // The foot of every stalk (y = 0) is on the lattice or its midpoints, and the lattice is evenly spaced across
        // the join: the last spot plus the spacing is the next block's first. Root crops are one plant per cell.
        for crop in [Crop::Wheat, Crop::Barley] {
            let lat = lattice(crop);
            let step = lat[1] - lat[0];
            assert_eq!(lat[lat.len() - 1] + step - GRID as i32, lat[0]);
            let on = |c: u8| lat.iter().any(|&l| c as i32 == l || c as i32 == l + UNDER);
            for stage in 0..=RIPE {
                for v in model(crop, stage, 0).iter().filter(|v| v.y == 0) {
                    assert!(
                        on(v.x) && on(v.z),
                        "{crop:?} {stage}: foot at {},{}",
                        v.x,
                        v.z
                    );
                }
            }
        }
    }

    #[test]
    fn every_sprite_name_is_unique_and_fits_its_box() {
        let all = all();
        let mut names: Vec<_> = all.iter().map(|(n, _)| *n).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len());
        for (name, vox) in &all {
            assert!(is_crop_sprite(name));
            assert!(!vox.is_empty(), "{name}");
            assert!(
                vox.iter().all(|v| v.x < GRID && v.z < GRID && v.y < SIDE),
                "{name}"
            );
        }
    }

    #[test]
    fn barley_ripe_heads_hang_below_their_neck() {
        // A ripe barley model has awn cells above the stalks' tops and head cells below them: the head droops.
        let m = model(Crop::Barley, RIPE, 0);
        let awn = tones(Crop::Barley, RIPE).awn;
        assert!(
            m.iter().filter(|v| v.rgb == awn).count() > 30,
            "barley wears long awns"
        );
        for (name, v) in all() {
            let full = terrane_core::fine::mesh_greedy_box(&v, SIDE, GRID).len();
            assert!(full < 8000, "{name} full {full}");
        }
    }
}

#[cfg(test)]
mod aim_tests {
    use super::*;

    #[test]
    fn every_stage_stands_taller_than_the_last_so_young_crops_are_aimed_under() {
        for c in Crop::ALL {
            for s in 1..=crate::crops::RIPE {
                assert!(
                    aim_height(c, s) > aim_height(c, s - 1),
                    "{c:?} stage {s}: {} vs {}",
                    aim_height(c, s),
                    aim_height(c, s - 1)
                );
            }
            assert!(aim_height(c, 0) < 0.2, "{c:?} sprout is low");
        }
    }

    #[test]
    fn a_swing_over_a_sprout_passes_and_one_at_a_ripe_crop_hits() {
        // Boxes are marked at startup with the model groups (`models::register`).
        crate::models::register();
        for c in Crop::ALL {
            let sprout = crate::farming::crop_block(c, 0).unwrap();
            let ripe = crate::farming::crop_block(c, crate::crops::RIPE).unwrap();
            let (sb, rb) = (
                terrane_core::block::aim_box(sprout).expect("box"),
                terrane_core::block::aim_box(ripe).expect("box"),
            );
            assert!(sb[4] < 0.2 && rb[4] > sb[4], "{c:?}");
            // A ray at half a block height misses the sprout and meets the ripe crop.
            assert!(terrane_core::model::ray_box([-1.0, 0.5, 0.5], [1.0, 0.0, 0.0], sb).is_none());
            assert!(terrane_core::model::ray_box([-1.0, 0.5, 0.5], [1.0, 0.0, 0.0], rb).is_some());
        }
    }
}
