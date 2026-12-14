//! Saplings (14 Dec 2026): one for every tree the world grows. Plant one on grass, dirt or a forest floor and it
//! becomes a full tree of its own kind, a different one each time (the engine's tree code rolls the size and shape
//! from the planting cell: oaks fork differently, spruces stand taller or shorter, cherries lean one way or the other).
//!
//! Each kind is two blocks: the sprout (the item, `oak_sapling`) and the young sapling (`oak_sapling_grown`). Both are
//! fine-voxel models on the 16 grid, walked through, broken by hand at once (the sprout is what a break gives back).
//! Decisions (the thread picked):
//! - Growth: one step per `TICKS_PER_STAGE` (10 minutes) give or take a quarter, each sapling on its own period, while
//!   it is within `GROW_REACH` chunks of the player. Sprout, young, tree: about 20 minutes.
//! - Bone meal moves it a step one time in three; fertilizer one step two times in three and two steps otherwise
//!   (the cherry bush's rule, PR #1373).
//! - A tree needs room: if its trunk or a branch would run into solid ground the sapling waits for the next step.
//!   Leaves only fill free air. The leaf colour comes from the kind (a maple is red, a cherry pink), not from the
//!   ground, so a tree reads the same wherever it is planted.
//! - Pairing for the drops (`item_for_leaf`): a broken leaf block names the sapling its tree would have been.
use crate::blocks;
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::{self, Block as B, BlockId};
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, StateDef};
use terrane_core::terrain::Biome;
use terrane_core::tree::{self, Species};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The kinds, in the order of their blocks (`blocks::SAPLING_NAMES`: sprout then young for each).
pub const KINDS: [Species; 9] = [
    Species::Oak,
    Species::Birch,
    Species::Spruce,
    Species::GiantSpruce,
    Species::Maple,
    Species::Cherry,
    Species::Acacia,
    Species::Willow,
    Species::Palm,
];
/// Sprout, young, and the tree they become.
pub const SPROUT: u8 = 0;
pub const YOUNG: u8 = 1;
pub const TREE: u8 = 2;

/// Game ticks (20 a second) a sapling needs at each step, before its own spread of plus or minus a quarter.
pub const TICKS_PER_STAGE: u64 = 20 * 60 * 10;
/// Saplings grow only within this many chunks (32 blocks each) of the player's, on each axis.
pub const GROW_REACH: i32 = 4;
/// The world looks at its saplings once every this many ticks (five seconds).
pub const SCAN_TICKS: u64 = 20 * 5;

/// The block name of kind `k` at stage `s` (0 sprout, 1 young).
pub fn name(k: usize, s: u8) -> &'static str {
    blocks::SAPLING_NAMES[k * 2 + usize::from(s.min(YOUNG))]
}

/// The item a kind is held and planted as: its sprout block's name.
pub fn item(k: usize) -> &'static str {
    name(k, SPROUT)
}

fn first_id() -> BlockId {
    static FIRST: OnceLock<BlockId> = OnceLock::new();
    *FIRST.get_or_init(|| {
        blocks::REGISTRY
            .id_of(blocks::SAPLING_NAMES[0])
            .expect("sapling blocks")
    })
}

/// The id of kind `k` at stage `s`.
pub fn stage_id(k: usize, s: u8) -> BlockId {
    first_id() + (k * 2 + usize::from(s.min(YOUNG))) as BlockId
}

/// The kind and stage `id` is, or `None` when it is no sapling. The ids are consecutive, so this is one subtraction.
#[inline]
pub fn kind_of(id: BlockId) -> Option<(usize, u8)> {
    let d = id.wrapping_sub(first_id()) as usize;
    (d < KINDS.len() * 2).then_some((d / 2, (d % 2) as u8))
}

/// Whether `id` is a sapling at any stage.
pub fn is_sapling(id: BlockId) -> bool {
    kind_of(id).is_some()
}

/// The index of `species` in `KINDS`, when it has a sapling (the small worldgen `Bush` and `Sapling` have none).
pub fn kind_for(species: Species) -> Option<usize> {
    KINDS.iter().position(|&s| s == species)
}

/// The sapling item key for a species, for any code that needs one (`None` for the small worldgen shrubs).
pub fn item_for_species(species: Species) -> Option<&'static str> {
    kind_for(species).map(item)
}

/// The sapling item a broken leaf block gives (the API for leaf drops): the kind of tree that wears this leaf, and
/// where a leaf is shared by several kinds (meadow green belongs to birch, acacia and oak) one picked from `cell`, so
/// the same leaf always gives the same answer. `None` when `block` is no leaf of any tree.
pub fn item_for_leaf(block: BlockId, cell: [i32; 3]) -> Option<&'static str> {
    let is = |b: B| block == b as BlockId || block == tree::leaf_id(b);
    let roll = (crate::crops::hash(cell[0], cell[1], cell[2], 0, 0x5A9) % 100) as u32;
    let pick = |opts: &[(Species, u32)]| {
        let mut at = 0;
        for &(sp, w) in opts {
            at += w;
            if roll < at {
                return item_for_species(sp);
            }
        }
        item_for_species(opts[0].0)
    };
    // The birch, the acacia and the willow have leaves of their own (`blocks::LEAF_DEFS`).
    if let Some(name) = blocks::def(block).map(|d| d.name) {
        for (key, sp) in [
            ("birch_leaf", Species::Birch),
            ("acacia_leaf", Species::Acacia),
            ("willow_leaf", Species::Willow),
        ] {
            if name.strip_suffix("_light").unwrap_or(name) == key {
                return item_for_species(sp);
            }
        }
    }
    if is(B::AutumnLeaf) {
        return item_for_species(Species::Maple);
    }
    if is(B::GoldLeaf) {
        return item_for_species(Species::Cherry);
    }
    if is(B::Palm) {
        return item_for_species(Species::Palm);
    }
    if is(B::PineLeaf) || is(B::LeafPine) || is(B::LeafPineLight) {
        return pick(&[(Species::Spruce, 80), (Species::GiantSpruce, 20)]);
    }
    if is(B::LeafForest) || is(B::LeafForestLight) || is(B::LeafOlive) || is(B::LeafOliveLight) {
        return item_for_species(Species::Oak);
    }
    if is(B::LeafMeadow) || is(B::LightLeaf) || is(B::Leaf) {
        return item_for_species(Species::Oak);
    }
    None
}

/// The biome whose leaf colours and size rules kind `k` grows with, rolled from the cell where the tree has a choice:
/// spruces grow in the pine forest or the taller maple-spruce wood, giants in either wood or the old growth.
fn biome_for(k: usize, cell: [i32; 3]) -> Biome {
    let roll = crate::crops::hash(cell[0], cell[1], cell[2], 0, 0x5AA) % 100;
    match KINDS[k] {
        Species::Oak | Species::Birch | Species::Willow => Biome::Forest,
        Species::Spruce => {
            if roll < 70 {
                Biome::PineForest
            } else {
                Biome::MapleSpruce
            }
        }
        Species::GiantSpruce => match roll {
            0..=39 => Biome::MapleSpruce,
            40..=69 => Biome::PineForest,
            _ => Biome::OldGrowth,
        },
        Species::Maple => Biome::MapleSpruce,
        Species::Cherry => Biome::Cherry,
        Species::Acacia => Biome::Meadow,
        Species::Palm => Biome::Beach,
        _ => Biome::Forest,
    }
}

fn free(id: BlockId) -> bool {
    id == terrane_core::block::AIR
        || block::is_leaf(id)
        || blocks::def(id).is_some_and(|d| d.material == terrane_core::registry::Material::Plant)
}

/// The blocks of the tree kind `k` planted in `cell` (the cell the sapling stands in; its trunk starts there), wood
/// first and then leaves, or `None` when the trunk or a branch would run into something solid. `get` reads the world.
pub fn plan_tree(
    k: usize,
    cell: [i32; 3],
    get: &mut dyn FnMut(i32, i32, i32) -> BlockId,
) -> Option<Vec<([i32; 3], BlockId)>> {
    let species = KINDS[k];
    if cell[1] < 2
        || cell[1] + tree::MAX_HEIGHT + 2
            >= (terrane_core::WORLD_CHUNKS_Y * terrane_core::CS as i32)
    {
        return None;
    }
    let t = tree::Tree {
        leaf_of: None,
        species,
        x: cell[0],
        base: cell[1] - 1,
        z: cell[2],
        biome: biome_for(k, cell),
        snowy: false,
        seed: 0x5A9_71EE ^ (k as u64) << 40,
    };
    let mut wood: Vec<([i32; 3], BlockId)> = Vec::new();
    let mut leaves: Vec<([i32; 3], BlockId)> = Vec::new();
    tree::grow_axes(&t, &mut |x, y, z, b, axis| {
        if tree::is_wood(b) {
            wood.push(([x, y, z], species.wood_id_along(axis)));
        } else {
            leaves.push(([x, y, z], tree::leaf_id(b)));
        }
    });
    if wood.is_empty() || wood.iter().any(|&([x, y, z], _)| !free(get(x, y, z))) {
        return None;
    }
    let mut out = wood;
    let taken: std::collections::HashSet<[i32; 3]> = out.iter().map(|&(c, _)| c).collect();
    for (c, id) in leaves {
        if !taken.contains(&c) && {
            let b = get(c[0], c[1], c[2]);
            b == terrane_core::block::AIR
                || blocks::def(b)
                    .is_some_and(|d| d.material == terrane_core::registry::Material::Plant)
        } {
            out.push((c, id));
        }
    }
    Some(out)
}

/// Whether a sapling of kind `k` may stand on `ground`: grass, pine grass, dirt and the forest floors, and sand for the
/// palm (by name).
pub fn may_stand_on(k: usize, ground: BlockId) -> bool {
    blocks::def(ground).is_some_and(|d| {
        matches!(
            d.name,
            "grass" | "pine_grass" | "dirt" | "coarse_dirt" | "forest_floor" | "moss_block"
        ) || (KINDS[k] == Species::Palm && matches!(d.name, "sand" | "sandstone"))
    })
}

fn hash(p: [i32; 3], t: u64, salt: u64) -> u64 {
    crate::crops::hash(p[0], p[1], p[2], t, salt)
}

/// This sapling's own step period: `TICKS_PER_STAGE` give or take a quarter, fixed per cell.
pub fn period(pos: [i32; 3]) -> u64 {
    let spread = TICKS_PER_STAGE / 2;
    TICKS_PER_STAGE - spread / 2 + hash(pos, 0, 0xD1) % (spread + 1)
}

/// The stage after the ticks `from` (exclusive) to `to` (inclusive): one on when one of the sapling's periods ends
/// inside the window. Depends on the cell and the two ticks alone, never on load order.
pub fn grow(stage: u8, pos: [i32; 3], from: u64, to: u64) -> u8 {
    if stage >= TREE || to <= from {
        return stage;
    }
    let p = period(pos);
    let phase = hash(pos, 0, 0xD2) % p;
    if (to + phase) / p > (from + phase) / p {
        stage + 1
    } else {
        stage
    }
}

/// Bone meal or fertilizer on a sapling: bone meal moves it up a step one time in three, fertilizer one step two times
/// in three and two otherwise. Never past `TREE`. Returns the new stage and how far it moved.
pub fn feed(stage: u8, pos: [i32; 3], tick: u64, nonce: u64, bone_meal: bool) -> (u8, u8) {
    if stage >= TREE {
        return (stage, 0);
    }
    let roll = hash(pos, tick ^ nonce, 0xD3) % 3;
    let moved = match (bone_meal, roll) {
        (true, 0) => 1,
        (true, _) => 0,
        (false, 0) => 2,
        (false, _) => 1,
    };
    let new = (stage + moved).min(TREE);
    (new, new - stage)
}

// ----- the art -----

#[derive(Clone, Copy)]
struct Pal {
    lit: Rgb,
    mid: Rgb,
    shade: Rgb,
    stem: Rgb,
    stem_shade: Rgb,
}

const PALS: [Pal; 9] = [
    // Oak: broad leafy green on a sturdy brown stem.
    Pal {
        lit: [112, 172, 84],
        mid: [78, 138, 72],
        shade: [52, 96, 88],
        stem: [112, 78, 62],
        stem_shade: [78, 56, 70],
    },
    // Birch: lighter, yellower leaves on a pale stem.
    Pal {
        lit: [156, 200, 100],
        mid: [116, 168, 86],
        shade: [72, 120, 94],
        stem: [226, 220, 206],
        stem_shade: [172, 164, 180],
    },
    // Spruce: dark needle green.
    Pal {
        lit: [96, 170, 108],
        mid: [58, 130, 94],
        shade: [46, 90, 100],
        stem: [92, 66, 62],
        stem_shade: [64, 48, 66],
    },
    // Giant spruce: cooler, bluer needles.
    Pal {
        lit: [104, 176, 150],
        mid: [62, 136, 128],
        shade: [48, 94, 118],
        stem: [80, 58, 62],
        stem_shade: [58, 44, 66],
    },
    // Maple: red.
    Pal {
        lit: [222, 100, 62],
        mid: [180, 58, 52],
        shade: [118, 40, 72],
        stem: [118, 80, 68],
        stem_shade: [82, 58, 72],
    },
    // Cherry: blossom pink on a plum stem.
    Pal {
        lit: [252, 196, 212],
        mid: [234, 142, 176],
        shade: [172, 98, 152],
        stem: [92, 58, 72],
        stem_shade: [66, 46, 68],
    },
    // Acacia: dry olive green on a pale tan stem.
    Pal {
        lit: [172, 188, 86],
        mid: [130, 158, 72],
        shade: [80, 108, 86],
        stem: [158, 122, 94],
        stem_shade: [112, 88, 92],
    },
    // Willow: soft sea green.
    Pal {
        lit: [146, 190, 108],
        mid: [102, 154, 94],
        shade: [64, 110, 102],
        stem: [124, 102, 78],
        stem_shade: [88, 72, 78],
    },
    // Palm: bright green on a sandy stem.
    Pal {
        lit: [116, 196, 98],
        mid: [66, 152, 86],
        shade: [40, 104, 94],
        stem: [172, 136, 94],
        stem_shade: [124, 96, 86],
    },
];

struct Grid {
    v: Vec<Option<Rgb>>,
}

impl Grid {
    fn new() -> Self {
        Self {
            v: vec![None; (G * G * G) as usize],
        }
    }
    fn set(&mut self, x: i32, y: i32, z: i32, rgb: Rgb) {
        if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
            self.v[((y * G + z) * G + x) as usize] = Some(rgb);
        }
    }
    fn has(&self, x: i32, y: i32, z: i32) -> bool {
        (0..G).contains(&x)
            && (0..G).contains(&y)
            && (0..G).contains(&z)
            && self.v[((y * G + z) * G + x) as usize].is_some()
    }
    /// A leafy ellipsoid centred on (`cx`, `cy`, `cz`): lit on top and to one side, shaded below, with ragged holes
    /// near the rim so it reads as leaves, not a ball. `salt` tells blobs of one tree apart.
    fn blob(&mut self, c: [f32; 3], r: [f32; 3], p: &Pal, salt: u64) {
        for y in (c[1] - r[1]).floor() as i32..=(c[1] + r[1]).ceil() as i32 {
            for z in (c[2] - r[2]).floor() as i32..=(c[2] + r[2]).ceil() as i32 {
                for x in (c[0] - r[0]).floor() as i32..=(c[0] + r[0]).ceil() as i32 {
                    let (dx, dy, dz) = (
                        (x as f32 + 0.5 - c[0]) / r[0],
                        (y as f32 + 0.5 - c[1]) / r[1],
                        (z as f32 + 0.5 - c[2]) / r[2],
                    );
                    let d = dx * dx + dy * dy + dz * dz;
                    if d > 1.0 {
                        continue;
                    }
                    let h = hash([x, y, z], 0, salt) % 100;
                    if d > 0.55 && h < 24 {
                        continue;
                    }
                    let s = dy * 0.75 + dx * 0.3 - dz * 0.2 + (h as f32 - 50.0) / 400.0;
                    let rgb = if s > 0.38 {
                        p.lit
                    } else if s < -0.3 {
                        p.shade
                    } else {
                        p.mid
                    };
                    self.set(x, y, z, rgb);
                }
            }
        }
    }
    /// A flat disc of leaves at height `y`, radius `r`, ragged at the rim.
    fn disc(&mut self, cx: f32, cz: f32, y: i32, r: f32, p: &Pal, salt: u64, top: bool) {
        for z in (cz - r).floor() as i32..=(cz + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let d =
                    (((x as f32 + 0.5 - cx).powi(2) + (z as f32 + 0.5 - cz).powi(2)).sqrt()) / r;
                if d > 1.0 || (d > 0.7 && hash([x, y, z], 0, salt) % 100 < 28) {
                    continue;
                }
                let rgb = if top && d < 0.6 {
                    p.lit
                } else if d > 0.8 {
                    p.shade
                } else {
                    p.mid
                };
                self.set(x, y, z, rgb);
            }
        }
    }
    /// The last pass, so no crown is a smooth ball: leaf voxels speckle with lit and shade, and leaflets poke out of
    /// the surface at random angles, some with a second voxel drooping off. The foot flares into roots.
    fn finish(&mut self, p: &Pal, salt: u64) {
        let snap = self.v.clone();
        let leaf = |c: Option<Rgb>| c.is_some_and(|c| c == p.lit || c == p.mid || c == p.shade);
        let at = |x: i32, y: i32, z: i32| ((y * G + z) * G + x) as usize;
        for y in 0..G {
            for z in 0..G {
                for x in 0..G {
                    if !leaf(snap[at(x, y, z)]) {
                        continue;
                    }
                    let h = hash([x, y, z], 1, salt ^ 0x77) % 100;
                    if h < 14 {
                        self.set(x, y, z, if h < 7 { p.lit } else { p.shade });
                    }
                    for (i, (dx, dy, dz)) in
                        [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0)]
                            .into_iter()
                            .enumerate()
                    {
                        let (nx, ny, nz) = (x + dx, y + dy, z + dz);
                        if !(0..G).contains(&nx) || !(0..G).contains(&ny) || !(0..G).contains(&nz) {
                            continue;
                        }
                        if snap[at(nx, ny, nz)].is_some() {
                            continue;
                        }
                        let r = hash([x, y, z], i as u64 + 2, salt ^ 0x99) % 100;
                        if r < 16 {
                            let rgb = if dy > 0 {
                                p.lit
                            } else if dx + dz > 0 {
                                p.mid
                            } else {
                                p.shade
                            };
                            self.set(nx, ny, nz, rgb);
                            if r < 5 && ny > 0 && snap[at(nx, ny - 1, nz)].is_none() {
                                self.set(nx, ny - 1, nz, p.mid);
                            }
                        }
                    }
                }
            }
        }
        if self.has(7, 0, 7) {
            self.set(6, 0, 7, p.stem_shade);
            self.set(7, 0, 6, p.stem_shade);
            self.set(8, 0, 8, p.stem_shade);
        }
    }
    /// A stem cell, two voxels wide when `fat`.
    fn stem(&mut self, x: i32, y: i32, z: i32, fat: bool, p: &Pal) {
        self.set(x, y, z, p.stem);
        if fat {
            self.set(x + 1, y, z, p.stem);
            self.set(x, y, z + 1, p.stem_shade);
            self.set(x + 1, y, z + 1, p.stem_shade);
        }
    }
}

/// The voxels of kind `k` at stage `s` (0 sprout, 1 young) on the 16 grid. The sprout is half the height of the young
/// sapling, with the same leaves in small; the young one is a small copy of its tree's silhouette, so each kind reads
/// at a glance: oak a round fork, birch a slim pale stem, spruce stacked cones, maple red forks, cherry a crooked
/// stem under flat blossom, acacia a bent stem under an umbrella, willow a dome with strands, palm leaning fronds.
pub fn voxels(k: usize, s: u8) -> Vec<Voxel> {
    let p = &PALS[k];
    let mut g = Grid::new();
    let big = s >= YOUNG;
    let salt = 0x5B0 + k as u64 * 17 + u64::from(s);
    match KINDS[k] {
        Species::Oak => {
            let h = if big { 5 } else { 2 };
            for y in 0..h {
                g.stem(7, y, 7, big, p);
            }
            if big {
                g.blob([8.0, 10.0, 8.0], [4.6, 3.6, 4.6], p, salt);
                g.blob([4.6, 8.0, 7.0], [3.0, 2.6, 3.0], p, salt + 1);
                g.blob([11.4, 8.4, 9.0], [3.0, 2.6, 3.0], p, salt + 2);
            } else {
                g.blob([8.0, 4.6, 8.0], [3.2, 2.6, 3.2], p, salt);
            }
        }
        Species::Birch => {
            let h = if big { 8 } else { 3 };
            for y in 0..h {
                let x = if y >= 6 { 8 } else { 7 };
                g.set(x, y, 7, if y % 3 == 1 { p.stem_shade } else { p.stem });
                if y % 3 == 1 {
                    g.set(x, y, 8, [58, 50, 68]);
                }
            }
            if big {
                g.blob([8.0, 11.0, 8.0], [3.2, 4.4, 3.2], p, salt);
                g.blob([8.5, 7.5, 7.0], [2.0, 1.6, 2.0], p, salt + 1);
            } else {
                g.blob([7.5, 5.0, 7.5], [2.2, 2.4, 2.2], p, salt);
            }
        }
        Species::Spruce => {
            let top = if big { 14 } else { 7 };
            for y in 0..if big { 4 } else { 2 } {
                g.stem(7, y, 7, false, p);
            }
            let tiers: &[(i32, f32)] = if big {
                &[(2, 5.4), (5, 4.4), (8, 3.4), (11, 2.4)]
            } else {
                &[(1, 3.2), (3, 2.4), (5, 1.6)]
            };
            for &(y0, r) in tiers {
                g.disc(7.5, 7.5, y0, r, p, salt + y0 as u64, false);
                g.disc(7.5, 7.5, y0 + 1, r * 0.72, p, salt + y0 as u64 + 9, false);
                g.disc(7.5, 7.5, y0 + 2, r * 0.4, p, salt + y0 as u64 + 18, true);
            }
            g.set(7, top.min(15), 7, p.lit);
            g.set(8, top.min(15) - 1, 8, p.lit);
        }
        Species::GiantSpruce => {
            let thick = big;
            for y in 0..if big { 7 } else { 3 } {
                g.stem(7, y, 7, thick && y < 4, p);
            }
            let tiers: &[(i32, f32)] = if big {
                &[(3, 6.0), (5, 5.0), (7, 4.2), (9, 3.4), (11, 2.6), (13, 1.6)]
            } else {
                &[(2, 3.4), (4, 2.6), (6, 1.6)]
            };
            for &(y0, r) in tiers {
                // The skirts droop: a wide ring one voxel down from the tier.
                g.disc(7.5, 7.5, y0, r, p, salt + y0 as u64, false);
                g.disc(7.5, 7.5, y0 + 1, r * 0.66, p, salt + y0 as u64 + 9, true);
            }
            let top = if big { 15 } else { 8 };
            g.set(7, top, 7, p.lit);
            g.set(7, top - 1, 7, p.mid);
        }
        Species::Maple => {
            let h = if big { 4 } else { 2 };
            for y in 0..h {
                g.stem(7, y, 7, big, p);
            }
            if big {
                for (x, y) in [(6, 4), (5, 5), (9, 4), (10, 5)] {
                    g.set(x, y, 7, p.stem);
                }
                g.blob([4.6, 8.6, 7.6], [3.4, 3.0, 3.4], p, salt);
                g.blob([11.2, 8.6, 8.0], [3.4, 3.0, 3.4], p, salt + 1);
                g.blob([8.0, 11.4, 8.0], [3.8, 3.0, 3.8], p, salt + 2);
            } else {
                g.blob([8.0, 4.4, 8.0], [3.0, 2.5, 3.0], p, salt);
            }
        }
        Species::Cherry => {
            // A crooked stem that leans one way then the other, under flat pads of blossom.
            let pts: &[(i32, i32)] = if big {
                &[
                    (7, 0),
                    (7, 1),
                    (8, 2),
                    (8, 3),
                    (9, 4),
                    (9, 5),
                    (6, 5),
                    (5, 6),
                ]
            } else {
                &[(7, 0), (7, 1), (8, 2)]
            };
            for &(x, y) in pts {
                g.set(x, y, 7, if x > 8 { p.stem_shade } else { p.stem });
            }
            if big {
                g.blob([9.4, 8.0, 8.0], [5.2, 1.9, 4.6], p, salt);
                g.blob([5.0, 8.0, 8.0], [3.6, 1.6, 3.6], p, salt + 1);
                // Blossoms hanging under the pads.
                for (x, z) in [(6, 7), (10, 9), (12, 7), (4, 9)] {
                    g.set(x, 6, z, p.mid);
                    g.set(x, 5, z, p.lit);
                }
            } else {
                g.blob([8.0, 4.4, 8.0], [3.2, 1.6, 3.2], p, salt);
            }
        }
        Species::Acacia => {
            let pts: &[(i32, i32)] = if big {
                &[
                    (7, 0),
                    (7, 1),
                    (7, 2),
                    (7, 3),
                    (8, 4),
                    (8, 5),
                    (9, 6),
                    (9, 7),
                ]
            } else {
                &[(7, 0), (7, 1), (8, 2)]
            };
            for &(x, y) in pts {
                g.stem(x, y, 7, false, p);
            }
            if big {
                g.blob([9.4, 9.0, 8.0], [6.4, 1.6, 5.4], p, salt);
                g.blob([6.0, 7.6, 8.0], [3.4, 1.2, 3.0], p, salt + 1);
            } else {
                g.blob([8.5, 4.2, 8.0], [3.4, 1.3, 3.0], p, salt);
            }
        }
        Species::Willow => {
            let h = if big { 5 } else { 2 };
            for y in 0..h {
                g.stem(7, y, 7, big, p);
            }
            if big {
                g.blob([8.0, 9.6, 8.0], [4.6, 3.0, 4.6], p, salt);
                // Strands hang from the dome's rim to the ground.
                for i in 0..12 {
                    let a = i as f32 / 12.0 * std::f32::consts::TAU;
                    let (x, z) = (
                        (8.0 + 4.9 * a.cos()).floor() as i32,
                        (8.0 + 4.9 * a.sin()).floor() as i32,
                    );
                    let len = 4 + (hash([i, 3, 3], 0, salt) % 4) as i32;
                    for d in 0..len {
                        g.set(x, 8 - d, z, if d % 2 == 0 { p.mid } else { p.lit });
                    }
                    g.set(x, 8 - len, z, p.shade);
                }
            } else {
                g.blob([8.0, 4.4, 8.0], [3.0, 2.0, 3.0], p, salt);
                for (x, z) in [(5, 8), (10, 8), (8, 5), (8, 11)] {
                    g.set(x, 3, z, p.mid);
                    g.set(x, 2, z, p.lit);
                }
            }
        }
        Species::Palm => {
            let pts: &[(i32, i32)] = if big {
                &[
                    (6, 0),
                    (6, 1),
                    (6, 2),
                    (7, 3),
                    (7, 4),
                    (8, 5),
                    (8, 6),
                    (9, 7),
                ]
            } else {
                &[(7, 0), (7, 1), (8, 2)]
            };
            for &(x, y) in pts {
                g.set(x, y, 7, if y % 2 == 0 { p.stem } else { p.stem_shade });
            }
            let (cx, cy, n, len) = if big {
                (9.0_f32, 8_i32, 7, 6.5_f32)
            } else {
                (8.5, 3, 5, 3.4)
            };
            for f in 0..n {
                let a = (f as f32 + 0.3 * (hash([f, 1, 1], 0, salt) % 3) as f32) / n as f32
                    * std::f32::consts::TAU;
                let (dx, dz) = (a.cos(), a.sin());
                let steps = (len * 2.0) as i32;
                for i in 0..=steps {
                    let t = i as f32 / steps as f32;
                    let (x, z) = (
                        (cx + dx * len * t).floor() as i32,
                        (7.5 + dz * len * t).floor() as i32,
                    );
                    // Up and out, then drooping at the tip.
                    let y = cy as f32 + 2.2 * (4.0 * t * (1.0 - t)) - 2.6 * t * t;
                    let rgb = if t < 0.3 {
                        p.shade
                    } else if t < 0.7 {
                        p.mid
                    } else {
                        p.lit
                    };
                    g.set(x, y.floor() as i32, z, rgb);
                    if i % 2 == 1 && t > 0.25 {
                        // Leaflets either side of the rib, hanging.
                        g.set(
                            x - (dz.round() as i32),
                            y.floor() as i32 - 1,
                            z + (dx.round() as i32),
                            rgb,
                        );
                        g.set(
                            x + (dz.round() as i32),
                            y.floor() as i32 - 1,
                            z - (dx.round() as i32),
                            rgb,
                        );
                    }
                }
            }
            g.set(cx.floor() as i32, cy, 7, p.lit);
        }
        _ => {}
    }
    g.finish(p, salt);
    let mut out = Vec::new();
    for (i, c) in g.v.iter().enumerate() {
        if let Some(rgb) = *c {
            let i = i as i32;
            out.push(Voxel {
                x: (i % G) as u8,
                y: (i / (G * G)) as u8,
                z: (i / G % G) as u8,
                rgb,
            });
        }
    }
    let _ = g.has(0, 0, 0);
    out
}

/// The sprite names, one per block (sprout then young for each kind).
pub const SPRITES: [&str; 18] = [
    "model_sapling_oak_0",
    "model_sapling_oak_1",
    "model_sapling_birch_0",
    "model_sapling_birch_1",
    "model_sapling_spruce_0",
    "model_sapling_spruce_1",
    "model_sapling_giant_spruce_0",
    "model_sapling_giant_spruce_1",
    "model_sapling_maple_0",
    "model_sapling_maple_1",
    "model_sapling_cherry_0",
    "model_sapling_cherry_1",
    "model_sapling_acacia_0",
    "model_sapling_acacia_1",
    "model_sapling_willow_0",
    "model_sapling_willow_1",
    "model_sapling_palm_0",
    "model_sapling_palm_1",
];

/// The sprites, for the library: one per block.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    (0..KINDS.len() * 2)
        .map(|i| (SPRITES[i], voxels(i / 2, (i % 2) as u8)))
        .collect()
}

/// The prop a placed sapling is drawn as.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32) -> Option<Prop> {
    let (k, s) = kind_of(block)?;
    let id = crate::ground::sprites().get(SPRITES[k * 2 + usize::from(s)], None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The box a sapling fills, as fractions of its cell.
pub fn bounds(s: u8) -> [f32; 6] {
    if s == SPROUT {
        [
            3.0 / 16.0,
            0.0,
            3.0 / 16.0,
            13.0 / 16.0,
            10.0 / 16.0,
            13.0 / 16.0,
        ]
    } else {
        [1.0 / 16.0, 0.0, 1.0 / 16.0, 15.0 / 16.0, 1.0, 15.0 / 16.0]
    }
}

/// The model groups, for `model::register`: each block on its own, standing on the ground, walked through.
pub fn groups() -> Vec<Vec<StateDef>> {
    (0..KINDS.len() * 2)
        .map(|i| {
            vec![StateDef {
                id: stage_id(i / 2, (i % 2) as u8),
                attach: Attach::Floor,
                bounds: bounds((i % 2) as u8),
                collide: None,
                free: false,
                prop: true,
                joins: false,
                base_override: None,
            }]
        })
        .collect()
}

/// Where the sapling lab stands (`TERRANE_SAPLING_LAB=1`).
pub const LAB_BASE: [i32; 3] = [1024, 180, 1400];

/// The lab: a grass floor with a row of sprouts and a row of young saplings of every kind, and behind them each kind
/// grown into its tree.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let grass = blocks::REGISTRY.id_of("grass").expect("grass");
    let mut out = Vec::new();
    for x in 0..130 {
        for z in 0..44 {
            out.push(([x, 0, z], grass));
        }
    }
    for k in 0..KINDS.len() {
        let x = 4 + k as i32 * 2 + 0;
        out.push(([x, 1, 1], stage_id(k, SPROUT)));
        out.push(([x, 1, 3], stage_id(k, YOUNG)));
    }
    for k in 0..KINDS.len() {
        let cell = [
            LAB_BASE[0] + 8 + k as i32 * 14,
            LAB_BASE[1] + 1,
            LAB_BASE[2] + 22,
        ];
        let mut get = |_x: i32, y: i32, _z: i32| {
            if y <= LAB_BASE[1] {
                1
            } else {
                terrane_core::block::AIR
            }
        };
        if let Some(t) = plan_tree(k, cell, &mut get) {
            out.extend(
                t.into_iter().map(|([x, y, z], id)| {
                    ([x - LAB_BASE[0], y - LAB_BASE[1], z - LAB_BASE[2]], id)
                }),
            );
        }
    }
    out.into_iter()
        .map(|([x, y, z], b)| ([LAB_BASE[0] + x, LAB_BASE[1] + y, LAB_BASE[2] + z], b))
        .collect()
}

/// The lab's views: name, eye, yaw, pitch.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("saplings_rows", [13.0, 2.6, -2.5], [13.0, 1.3, 2.0]),
        look("saplings_oak_close", [5.2, 1.8, -0.2], [4.6, 1.3, 1.0]),
        look("saplings_young_close", [9.0, 1.9, 0.6], [9.0, 1.4, 3.0]),
        look("saplings_side", [20.0, 1.6, 3.0], [12.0, 1.3, 3.0]),
        look("saplings_trees", [72.0, 12.0, -14.0], [72.0, 9.0, 22.0]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_two_walk_through_plant_models_and_art() {
        for k in 0..KINDS.len() {
            for s in [SPROUT, YOUNG] {
                let id = stage_id(k, s);
                let d = blocks::def(id).unwrap();
                assert_eq!(d.name, name(k, s));
                assert_eq!(d.material, terrane_core::registry::Material::Plant);
                assert_eq!(d.shape, terrane_core::registry::Shape::Model);
                assert!(!d.solid);
                assert_eq!(kind_of(id), Some((k, s)));
                let v = voxels(k, s);
                assert!(v.len() > 12, "{} has art", d.name);
                assert!(v
                    .iter()
                    .all(|q| (q.x as i32) < G && (q.y as i32) < G && (q.z as i32) < G));
            }
            assert!(voxels(k, SPROUT).len() < voxels(k, YOUNG).len() + 40);
        }
        assert!(!is_sapling(terrane_core::block::AIR));
    }

    #[test]
    fn every_tree_species_with_a_wood_has_a_sapling_and_leaves_name_one() {
        for sp in KINDS {
            assert!(item_for_species(sp).is_some());
        }
        assert!(item_for_species(Species::Bush).is_none());
        for sp in KINDS {
            for biome in [
                Biome::Forest,
                Biome::MapleSpruce,
                Biome::Cherry,
                Biome::PineForest,
            ] {
                for lb in sp.leaves(biome) {
                    let item = item_for_leaf(tree::leaf_id(lb), [1, 2, 3]);
                    assert!(item.is_some(), "{lb:?} names a sapling");
                    assert!(blocks::REGISTRY.id_of(item.unwrap()).is_some());
                }
            }
        }
        assert_eq!(item_for_leaf(terrane_core::block::AIR, [0, 0, 0]), None);
    }

    #[test]
    fn a_sapling_grows_one_step_per_period_and_bone_meal_keeps_its_odds() {
        let pos = [12, 70, -40];
        let (mut s, mut t) = (0, 0);
        while t < period(pos) * 5 {
            let n = grow(s, pos, t, t + SCAN_TICKS);
            assert!(n == s || n == s + 1);
            s = n;
            t += SCAN_TICKS;
        }
        assert_eq!(s, TREE);
        let (mut bone, mut one, mut two) = (0, 0, 0);
        for n in 0..3000 {
            if feed(0, [3, 70, 9], 500, n, true).1 == 1 {
                bone += 1;
            }
            match feed(0, [3, 70, 9], 500, n, false).1 {
                1 => one += 1,
                2 => two += 1,
                m => panic!("fertilizer moved {m}"),
            }
        }
        assert!((850..1150).contains(&bone), "bone meal grew {bone}");
        assert!((1850..2150).contains(&one) && one + two == 3000);
        assert_eq!(feed(TREE, pos, 1, 1, false), (TREE, 0));
    }

    #[test]
    fn each_kind_plants_a_tree_on_open_ground_and_refuses_a_walled_in_one() {
        for k in 0..KINDS.len() {
            let cell = [100 + k as i32 * 7, 80, 40];
            let mut open = |_x: i32, y: i32, _z: i32| {
                if y < cell[1] {
                    1
                } else {
                    terrane_core::block::AIR
                }
            };
            let t = plan_tree(k, cell, &mut open).expect("room to grow");
            assert!(t
                .iter()
                .any(|&(c, id)| c == cell
                    && id == KINDS[k].wood_id_along(terrane_core::block::Axis::Y)));
            assert!(t.len() > 20);
            let mut solid = |_x: i32, _y: i32, _z: i32| 1;
            assert!(plan_tree(k, cell, &mut solid).is_none());
        }
    }

    #[test]
    fn trees_come_out_in_more_than_one_size() {
        let mut heights = std::collections::HashSet::new();
        for i in 0..40 {
            let cell = [i * 13, 80, i * 5];
            let mut open =
                |_x: i32, y: i32, _z: i32| if y < 80 { 1 } else { terrane_core::block::AIR };
            if let Some(t) = plan_tree(2, cell, &mut open) {
                heights.insert(t.iter().map(|&(c, _)| c[1]).max().unwrap());
            }
        }
        assert!(heights.len() > 2, "{heights:?}");
    }
}

#[cfg(test)]
mod sheet {
    /// `SAPLING_SHEET=path cargo test -p orvale_core sapling_sheet -- --ignored`: a front and side view of every model.
    #[test]
    #[ignore]
    fn sapling_sheet() {
        let Ok(path) = std::env::var("SAPLING_SHEET") else {
            return;
        };
        let (s, w, h) = (12usize, 9 * 2 * 2 * 16 * 12 / 2, 16 * 12);
        let (w, h) = (w.min(9 * 2 * 2 * 16 * 6), h);
        let _ = (s, w, h);
        let scale = 6usize;
        let (cw, ch) = (9 * 4 * 16 * scale, 16 * scale);
        let mut img = vec![[236u8, 222, 214]; cw * ch];
        for k in 0..9 {
            for st in 0..2 {
                for view in 0..2 {
                    let ox = ((k * 2 + st) * 2 + view) * 16 * scale;
                    let mut vs = super::voxels(k, st as u8);
                    vs.sort_by_key(|v| {
                        if view == 0 {
                            -(v.z as i32)
                        } else {
                            -(v.x as i32)
                        }
                    });
                    for v in vs {
                        let u = if view == 0 { v.x } else { v.z } as usize;
                        for dy in 0..scale {
                            for dx in 0..scale {
                                let x = ox + u * scale + dx;
                                let y = (15 - v.y as usize) * scale + dy;
                                img[y * cw + x] = v.rgb;
                            }
                        }
                    }
                }
            }
        }
        let mut out = format!("P6\n{cw} {ch}\n255\n").into_bytes();
        for p in img {
            out.extend_from_slice(&p);
        }
        std::fs::write(path, out).unwrap();
    }
}
