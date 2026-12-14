//! Trees as data. A species is a silhouette plus a few block types; `grow` turns one planted tree
//! into a list of blocks in world coordinates. Everything is derived from the seed and the tree's
//! own cell, so a tree that crosses a chunk edge comes out the same from both chunks.
//! Generic on purpose: no landmark, UI or story names here. The look (which species sit where, and
//! their colors) is the theme described in `docs/game/TREES.md`.
use crate::block::BlockId;
use crate::{
    block::{self, Axis, Block as B},
    noise::rand,
    terrain::Biome,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Species {
    /// Stacked, ragged tiers on a straight trunk. Conifer forests and snow.
    Spruce,
    /// Trunk that forks into branches, each ending in a leafy clump.
    Oak,
    /// Slim pale trunk with a slight lean and a small oval crown.
    Birch,
    /// Short fork, broad rounded dome. Autumn woods.
    Maple,
    /// Bent trunk under a flat umbrella canopy. Open meadow.
    Acacia,
    /// Dome of leaves with strands hanging to the ground. Lowland by water.
    Willow,
    /// Trunk that leans one way, under a crown of drooping fronds. Sandy shores.
    Palm,
    /// A low, round shrub on a stub of trunk. Forest edges and thin groves.
    Bush,
    /// A young tree: a thin stem with a small tuft on top. Forest edges and thin groves.
    Sapling,
    /// A towering spruce, two blocks thick at the foot, with long drooping skirts. The maple-spruce wood.
    GiantSpruce,
    /// A crooked trunk that forks into arching limbs, each under a broad flat pad of blossom. Cherry groves.
    Cherry,
}

pub const SPECIES: [Species; 11] = [
    Species::Spruce,
    Species::Oak,
    Species::Birch,
    Species::Maple,
    Species::Acacia,
    Species::Willow,
    Species::Palm,
    Species::Bush,
    Species::Sapling,
    Species::GiantSpruce,
    Species::Cherry,
];

/// The block id a species' wood is placed as, when the game gave it one (`set_wood_id`); 0 means "none, use
/// `Species::wood`". The id is only what lands in a level-0 chunk: the coarse levels keep the plain wood block, which
/// is hidden under the leaves anyway.
static WOOD_IDS: [std::sync::atomic::AtomicU16; 11] =
    [const { std::sync::atomic::AtomicU16::new(0) }; 11];

/// Gives a species its own wood block id. Called once at start, before any chunk is generated.
pub fn set_wood_id(species: Species, id: BlockId) {
    if let Some(i) = SPECIES.iter().position(|&s| s == species) {
        WOOD_IDS[i].store(id, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The block id each engine leaf block is placed as, when the game gave it one (`set_leaf_id`); 0 means "the
/// block itself". Indexed by the engine block. Unlike wood, the id is used at every level, so a far canopy keeps the
/// colour of the near one.
static LEAF_IDS: [std::sync::atomic::AtomicU16; 64] =
    [const { std::sync::atomic::AtomicU16::new(0) }; 64];

/// Places every tree leaf of the engine block `leaf` as the game's block `id`. Called once at start, before any
/// chunk is generated.
pub fn set_leaf_id(leaf: B, id: BlockId) {
    if let Some(slot) = LEAF_IDS.get(leaf as usize) {
        slot.store(id, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The block id a tree block lands in the world as: the game's leaf for it when one was set, else the block itself.
pub fn leaf_id(b: B) -> BlockId {
    let set = LEAF_IDS
        .get(b as usize)
        .map_or(0, |s| s.load(std::sync::atomic::Ordering::Relaxed));
    if set != 0 {
        set
    } else {
        b as BlockId
    }
}

/// The own leaf blocks of a species, `[base, shade]` as the world stores them, when the game gave it some
/// (`set_species_leaves`); 0 means "none". Such a species grows `B::Leaf` for its base and `B::LeafOliveLight` for its
/// shade (`Species::leaves`), and `Species::leaf_id` turns those two into the game's blocks.
static SPECIES_LEAVES: [[std::sync::atomic::AtomicU16; 2]; 11] = [const {
    [
        std::sync::atomic::AtomicU16::new(0),
        std::sync::atomic::AtomicU16::new(0),
    ]
}; 11];

/// Gives a species its own two leaf blocks (base, shade). Called once at start, before any chunk is generated.
pub fn set_species_leaves(species: Species, base: BlockId, shade: BlockId) {
    if let Some(i) = SPECIES.iter().position(|&s| s == species) {
        SPECIES_LEAVES[i][0].store(base, std::sync::atomic::Ordering::Relaxed);
        SPECIES_LEAVES[i][1].store(shade, std::sync::atomic::Ordering::Relaxed);
    }
}

impl Species {
    /// The block id a tree block of this species lands in the world as: its own leaf blocks for the two stand-ins
    /// (`B::Leaf` base, anything else the shade) when the game gave it some, else `leaf_id(b)`.
    pub fn leaf_id(self, b: B) -> BlockId {
        if let Some(i) = SPECIES.iter().position(|&s| s == self) {
            let base = SPECIES_LEAVES[i][0].load(std::sync::atomic::Ordering::Relaxed);
            if base != 0 && matches!(b, B::Leaf | B::LeafOliveLight) {
                if b == B::Leaf {
                    return base;
                }
                return SPECIES_LEAVES[i][1].load(std::sync::atomic::Ordering::Relaxed);
            }
        }
        leaf_id(b)
    }
    /// Whether the game gave this species its own leaf blocks.
    pub fn has_own_leaves(self) -> bool {
        SPECIES
            .iter()
            .position(|&s| s == self)
            .is_some_and(|i| SPECIES_LEAVES[i][0].load(std::sync::atomic::Ordering::Relaxed) != 0)
    }
    /// The wood block id of the trunk and branches as the world stores it: the game's own block for this species
    /// when it set one, else `wood()`.
    pub fn wood_id(self) -> BlockId {
        let set = SPECIES.iter().position(|&s| s == self).map_or(0, |i| {
            WOOD_IDS[i].load(std::sync::atomic::Ordering::Relaxed)
        });
        if set != 0 {
            set
        } else {
            self.wood() as BlockId
        }
    }
    /// The wood id of a trunk or branch that lies along `axis` (`block::axis_variant`); the upright id when the wood
    /// has no variant for that axis.
    pub fn wood_id_along(self, axis: Axis) -> BlockId {
        let id = self.wood_id();
        block::axis_variant(id, axis).unwrap_or(id)
    }
    /// The wood block of the trunk and branches.
    pub fn wood(self) -> B {
        match self {
            Species::Birch => B::Birch,
            _ => B::Trunk,
        }
    }
    /// The two leaf blocks in a biome: the base, and a shade used on about a third of the leaves.
    /// Broadleaf foliage takes the grass color of its biome, so a tree reads as part of that ground.
    /// Spruce keeps its own dark needle color everywhere.
    pub fn leaves(self, biome: Biome) -> [B; 2] {
        match (self, biome) {
            // The maple-spruce wood's ground is warmed toward red, so its spruces take the fixed dark needle green
            // (`PineLeaf`, not blended with the ground) and stay green (Nate, 14 Dec).
            (Species::Spruce | Species::GiantSpruce, Biome::MapleSpruce) => {
                [B::PineLeaf, B::PineLeaf]
            }
            (Species::Spruce | Species::GiantSpruce, _) => [B::LeafPine, B::LeafPineLight],
            (Species::Cherry, _) => [B::GoldLeaf, B::GoldLeaf],
            // The maple-spruce wood's maples are the one red leaf, whatever the season.
            (Species::Maple | Species::Bush | Species::Sapling, Biome::MapleSpruce) => {
                [B::AutumnLeaf, B::AutumnLeaf]
            }
            (Species::Bush | Species::Sapling, Biome::Cherry) => [B::GoldLeaf, B::LeafMeadow],
            (Species::Palm, _) => [B::Palm, B::Palm],
            // Birch, acacia and willow have leaves of their own. `Leaf` and `LeafOliveLight` stand in for the base and
            // the shade; `Species::leaf_id` swaps in the game's blocks (and they fall back to these two when it set none).
            (Species::Birch | Species::Acacia | Species::Willow, _) => [B::Leaf, B::LeafOliveLight],
            (_, Biome::Forest) => [B::LeafForest, B::LeafForestLight],
            // Autumn leaves are the one blended leaf: they take the autumn grass colour, shade and all.
            (_, Biome::Autumn) => [B::LeafOlive, B::LeafOlive],
            (_, Biome::Marsh) => [B::LeafPine, B::LeafPineLight],
            _ => [B::LeafMeadow, B::LightLeaf],
        }
    }
    /// Block used for the far-level silhouette of this species in a biome (the main leaf).
    pub fn far_leaf(self, biome: Biome) -> B {
        self.leaves(biome)[0]
    }
}

/// Share of trees that come out as a bush or sapling instead of their full species, for a column of this
/// tree density. Thin ground (the rim of a wood, or a sparse grove) grows small trees; the heart of a wood
/// keeps its full trees. Only the column's own density is read, so the rule needs no neighbours.
pub fn small_share(tree_density: f32) -> f32 {
    let t = ((tree_density - 0.15) / 0.30).clamp(0.0, 1.0);
    0.6 * (1.0 - t)
}

/// Which small tree a roll in 0..1 gives: a bush, or a sapling.
pub fn small_species(roll: f32) -> Species {
    if roll < 0.5 {
        Species::Bush
    } else {
        Species::Sapling
    }
}

/// Which species grows on a column of this biome, given a roll in 0..1 and the ground height.
/// The ground shapes the stand: broadleaf woods give way to spruce up the slopes (a mountain belt from about 50 blocks
/// over the sea), and willows lean over the water on low banks in open country.
pub fn choose(biome: Biome, ground: i32, roll: f32) -> Species {
    let above = (ground - crate::SEA) as f32;
    let broadleaf = matches!(
        biome,
        Biome::Forest | Biome::Autumn | Biome::Meadow | Biome::Steppe
    );
    // The roll decides both: a low roll on high ground is a spruce, so the belt thickens gradually upwards.
    if broadleaf && roll < crate::noise::smoothstep(48.0, 85.0, above) * 0.9 {
        return Species::Spruce;
    }
    if matches!(biome, Biome::Meadow | Biome::Autumn | Biome::Steppe) && above <= 3.0 && roll > 0.62
    {
        return Species::Willow;
    }
    match biome {
        Biome::MapleSpruce => {
            // Nate's mix (13 Dec 2026): about 60% maple, 30% spruce, 10% giant spruce. Spruce leans a little
            // further up the slopes (22% low down, 42% high up), so maples hold the low ground.
            let spruce = 0.22 + 0.20 * crate::noise::smoothstep(10.0, 60.0, above);
            if roll < 0.10 {
                Species::GiantSpruce
            } else if roll < 0.10 + spruce {
                Species::Spruce
            } else {
                Species::Maple
            }
        }
        Biome::Cherry => Species::Cherry,
        // Old growth: mostly the 2x2 giants (3 in 4), spruces between them.
        Biome::OldGrowth => {
            if roll < 0.75 {
                Species::GiantSpruce
            } else {
                Species::Spruce
            }
        }
        Biome::PineForest | Biome::Snow => Species::Spruce,
        Biome::Beach => Species::Palm,
        Biome::Autumn => {
            if roll < 0.7 {
                Species::Maple
            } else {
                Species::Birch
            }
        }
        Biome::Forest => {
            if ground <= crate::SEA + 4 && roll < 0.45 {
                Species::Willow
            } else if roll < 0.72 {
                Species::Oak
            } else {
                Species::Birch
            }
        }
        Biome::Meadow => {
            if roll < 0.6 {
                Species::Acacia
            } else {
                Species::Birch
            }
        }
        Biome::Highland => Species::Spruce,
        Biome::Marsh => Species::Willow,
        Biome::Steppe => Species::Acacia,
        _ => Species::Oak,
    }
}

/// One planted tree: where its trunk meets the ground and what it is.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub species: Species,
    /// Trunk base, world coordinates.
    pub x: i32,
    pub base: i32,
    pub z: i32,
    /// Biome the tree grows in: sets its leaf colors.
    pub biome: Biome,
    /// Snow-capped (only spruce in snow).
    pub snowy: bool,
    /// Seed of this tree's own random sequence.
    pub seed: u64,
    /// For a bush or sapling standing where a full tree was swapped out: the species whose leaves it wears, so a
    /// small birch has birch leaves. `None` takes the leaves of the tree's own species.
    pub leaf_of: Option<Species>,
}

/// A deterministic sequence of rolls for one tree. Each roll is in 0..1.
struct Rolls {
    seed: u64,
    x: i32,
    z: i32,
    n: i32,
}
impl Rolls {
    fn new(tree: &Tree) -> Self {
        Self {
            seed: tree.seed,
            x: tree.x,
            z: tree.z,
            n: 0,
        }
    }
    fn f(&mut self) -> f32 {
        self.n += 1;
        rand(
            self.seed,
            self.x.wrapping_mul(31).wrapping_add(self.n),
            self.z ^ self.n.wrapping_mul(0x9E37),
        )
    }
    /// Integer in lo..=hi.
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        (lo + (self.f() * (hi - lo + 1) as f32) as i32).min(hi)
    }
}

/// Grow a tree. `put` gets world coordinates and a block, in the order they should land:
/// wood first, then leaves. The caller decides what overwrites what.
pub fn grow(tree: &Tree, put: &mut dyn FnMut(i32, i32, i32, B)) {
    grow_axes(tree, &mut |x, y, z, b, _| put(x, y, z, b));
}

/// The way a wood cell lies, from the wood around it: a cell with wood above or below is upright (the trunk, and
/// any branch that climbs), a cell whose only wood runs east and west lies along x, and one whose only wood runs
/// north and south lies along z. Anything else (a junction, a lone cell) stays upright. `cells` is sorted.
fn wood_axis(cells: &[(i32, i32, i32)], (x, y, z): (i32, i32, i32)) -> Axis {
    let has = |q: (i32, i32, i32)| cells.binary_search(&q).is_ok();
    let vertical = has((x, y + 1, z)) || has((x, y - 1, z));
    let along_x = has((x + 1, y, z)) || has((x - 1, y, z));
    let along_z = has((x, y, z + 1)) || has((x, y, z - 1));
    match (vertical, along_x, along_z) {
        (false, true, false) => Axis::X,
        (false, false, true) => Axis::Z,
        _ => Axis::Y,
    }
}

impl Tree {
    /// The species whose leaf blocks this tree wears.
    pub fn leaf_species(&self) -> Species {
        self.leaf_of.unwrap_or(self.species)
    }
}

/// `grow`, with each wood cell's way of lying too (`block::Axis`). Leaves are `Axis::Y`. The same cells, in the same
/// order, as `grow`: only the extra argument is new.
pub fn grow_axes(tree: &Tree, put: &mut dyn FnMut(i32, i32, i32, B, Axis)) {
    let mut r = Rolls::new(tree);
    let mut wood: Vec<(i32, i32, i32)> = Vec::new();
    let mut leaves: Vec<(i32, i32, i32, B)> = Vec::new();
    let [lead, accent] = tree.leaf_species().leaves(tree.biome);
    let (tx, tz, base) = (tree.x, tree.z, tree.base);
    // Pick a leaf block for one voxel: about a third of the time, the accent.
    let mut leaf_at = |r: &mut Rolls| if r.f() < 0.33 { accent } else { lead };

    match tree.species {
        Species::Spruce => {
            let th = if tree.biome == Biome::MapleSpruce {
                r.range(13, 19)
            } else {
                r.range(9, 14)
            };
            for y in 1..=th {
                wood.push((0, y, 0));
            }
            let top = th + 1;
            for y in 3..=top {
                let frac = (y - 3) as f32 / (top - 3).max(1) as f32;
                // Each tier is a short cone; the skirt just under a tier is wider.
                let skirt = (y - 3) % 3 == 2;
                let rad = (3.7 * (1.0 - frac) + 0.8) + if skirt { 0.9 } else { 0.0 };
                for a in -5..=5i32 {
                    for b in -5..=5i32 {
                        let d = ((a * a + b * b) as f32).sqrt();
                        if d > rad + 0.4 {
                            continue;
                        }
                        // Ragged edge: drop some of the outermost leaves.
                        if d > rad - 0.6 && r.f() < 0.25 {
                            continue;
                        }
                        let snow_here = tree.snowy && y >= top - 4 && d > rad - 1.1 && r.f() < 0.6;
                        leaves.push((a, y, b, if snow_here { B::Snow } else { lead }));
                    }
                }
            }
            leaves.push((0, top + 1, 0, lead));
        }
        Species::Oak => {
            let th = r.range(5, 7);
            for y in 1..=th {
                wood.push((0, y, 0));
            }
            let nb = r.range(3, 5);
            for i in 0..nb {
                let ang = r.f() * std::f32::consts::TAU;
                let len = r.range(2, 3);
                let hb = th - 1 - (i % 3);
                let (cx, cz) = (ang.cos(), ang.sin());
                let mut last = (0, hb, 0);
                for t in 1..=len {
                    let p = (
                        (cx * t as f32).round() as i32,
                        hb + t / 2 + 1,
                        (cz * t as f32).round() as i32,
                    );
                    wood.push(p);
                    last = p;
                }
                // Leafy clump at the branch tip.
                let rad = r.range(2, 3) as f32;
                clump(&mut r, &mut leaves, last, rad, rad * 0.8, &mut leaf_at);
            }
            // Central crown above the trunk top.
            clump(&mut r, &mut leaves, (0, th + 2, 0), 2.6, 2.0, &mut leaf_at);
        }
        Species::Birch => {
            let th = r.range(7, 10);
            let lean = r.range(-2, 2);
            let off = |y: i32| ((lean as f32) * (y as f32 / th as f32) * 1.5).round() as i32;
            for y in 1..=th {
                wood.push((off(y), y, 0));
            }
            let top = (off(th), th, 0);
            clump(
                &mut r,
                &mut leaves,
                (top.0, th - 1, 0),
                3.0,
                3.4,
                &mut leaf_at,
            );
            leaves.push((top.0, th + 2, 0, lead));
        }
        Species::Maple if tree.biome == Biome::MapleSpruce => {
            // A tall maple: a long clear trunk, then a crown of three stacked lobes that narrow upward, so it stands
            // as high as the spruce beside it and reads as a rounded spire of red, not a dome.
            let th = r.range(7, 10);
            for y in 1..=th {
                wood.push((0, y, 0));
            }
            // Two short limbs out of the upper trunk, hidden in the lower lobe.
            for (sx, sz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if r.f() < 0.5 {
                    wood.push((sx, th - 1, sz));
                }
            }
            wood.push((0, th + 1, 0));
            wood.push((0, th + 2, 0));
            let w = 3.2 + r.f() * 0.8;
            clump(&mut r, &mut leaves, (0, th - 1, 0), w, 2.4, &mut leaf_at);
            clump(
                &mut r,
                &mut leaves,
                (0, th + 2, 0),
                w * 0.8,
                2.3,
                &mut leaf_at,
            );
            clump(
                &mut r,
                &mut leaves,
                (0, th + 5, 0),
                w * 0.55,
                1.9,
                &mut leaf_at,
            );
            leaves.push((0, th + 7, 0, lead));
        }
        Species::GiantSpruce => {
            // Two blocks thick at the foot (a 2x2 trunk), thinning to one past a third of the height. Tiers of
            // drooping skirts step up to a spire; the lowest tiers start high, so there is room to walk under.
            // Old growth giants stand taller still: up to 31, the tallest trees in the world.
            let th = if tree.biome == Biome::OldGrowth {
                r.range(27, 31)
            } else {
                r.range(22, 29)
            };
            let thick = th / 3;
            for y in 1..=th {
                wood.push((0, y, 0));
                if y <= thick {
                    wood.push((1, y, 0));
                    wood.push((0, y, 1));
                    wood.push((1, y, 1));
                }
            }
            // Roots: a block of flare at two corners.
            wood.push((-1, 1, 0));
            wood.push((2, 1, 1));
            let top = th + 1;
            let first = th / 3 + 2;
            let mut y = first;
            while y <= top {
                let frac = (y - first) as f32 / (top - first).max(1) as f32;
                let rad = 5.2 * (1.0 - frac) + 1.0;
                // Each tier: a flat disc, then the rim one block lower (the droop).
                for a in -6..=6i32 {
                    for b in -6..=6i32 {
                        let d = ((a * a + b * b) as f32).sqrt();
                        if d > rad + 0.4 {
                            continue;
                        }
                        if d > rad - 0.7 && r.f() < 0.3 {
                            continue;
                        }
                        let droop = i32::from(d > rad - 1.2 && rad > 2.0);
                        leaves.push((a, y - droop, b, leaf_at(&mut r)));
                        if d < rad * 0.55 {
                            leaves.push((a, y + 1, b, lead));
                        }
                    }
                }
                y += if frac < 0.5 { 3 } else { 2 };
            }
            leaves.push((0, top + 1, 0, lead));
            leaves.push((0, top + 2, 0, lead));
        }
        Species::Cherry => {
            // A short crooked trunk that forks into two to four limbs. Each limb arches out and up, then carries a
            // broad flat pad of blossom: a wide lower layer and a smaller upper one, so the crown is a cluster of
            // shelves with sky between them, not a ball.
            let th = r.range(3, 5);
            let mut tip = (0, 0);
            for y in 1..=th {
                if y == th - 1 && r.f() < 0.6 {
                    tip.0 += if r.f() < 0.5 { 1 } else { -1 };
                }
                wood.push((tip.0, y, tip.1));
            }
            let n = r.range(2, 4);
            let a0 = r.f() * std::f32::consts::TAU;
            for i in 0..n {
                let ang = a0 + i as f32 * std::f32::consts::TAU / n as f32 + (r.f() - 0.5) * 0.8;
                let len = r.range(2, 4);
                let (cx, cz) = (ang.cos(), ang.sin());
                let mut last = (tip.0, th, tip.1);
                for t in 1..=len {
                    let p = (
                        tip.0 + (cx * t as f32).round() as i32,
                        th + (t + 1) / 2,
                        tip.1 + (cz * t as f32).round() as i32,
                    );
                    // A step that moves sideways and up at once gets a joint, so the limb never touches only at an edge.
                    if p.0 != last.0 && p.2 != last.2 {
                        wood.push((p.0, last.1, last.2));
                    }
                    if p.1 != last.1 {
                        wood.push((p.0, last.1, p.2));
                    }
                    wood.push(p);
                    last = p;
                }
                let rad = 2.6 + r.f() * 1.1;
                pad(
                    &mut r,
                    &mut leaves,
                    (last.0, last.1 + 1, last.2),
                    rad,
                    &mut leaf_at,
                );
                pad(
                    &mut r,
                    &mut leaves,
                    (last.0, last.1 + 2, last.2),
                    rad * 0.62,
                    &mut leaf_at,
                );
            }
            // A cap over the fork ties the limbs' pads into one crown.
            pad(
                &mut r,
                &mut leaves,
                (tip.0, th + 3, tip.1),
                2.4,
                &mut leaf_at,
            );
        }
        Species::Maple => {
            let th = r.range(4, 6);
            for y in 1..=th {
                wood.push((0, y, 0));
            }
            // Fork into two limbs, each carrying its own dome.
            let spread = r.range(1, 2);
            for t in 1..=2 {
                wood.push((-spread * t / 2, th + t, 0));
                wood.push((spread * t / 2, th + t, 0));
            }
            let rad = 3.4 + r.f() * 0.8;
            clump(&mut r, &mut leaves, (0, th + 2, 0), rad, 2.6, &mut leaf_at);
            clump(
                &mut r,
                &mut leaves,
                (-spread, th + 3, 0),
                2.4,
                2.0,
                &mut leaf_at,
            );
            clump(
                &mut r,
                &mut leaves,
                (spread, th + 3, 0),
                2.4,
                2.0,
                &mut leaf_at,
            );
        }
        Species::Acacia => {
            let th = r.range(3, 4);
            let lean = if r.f() < 0.5 { -1 } else { 1 };
            // The trunk bends by at most one block, so the canopy stays within reach of the base.
            let off = |y: i32| {
                if y > th / 2 {
                    lean * ((y - th / 2) / 2)
                } else {
                    0
                }
            };
            for y in 1..=th + 1 {
                wood.push((off(y), y, 0));
            }
            let (cx, cy) = (off(th + 1), th + 2);
            let rad = r.range(3, 4);
            for a in -rad - 1..=rad + 1 {
                for b in -rad - 1..=rad + 1 {
                    let d = ((a * a + b * b) as f32).sqrt();
                    if d > rad as f32 + 0.3 {
                        continue;
                    }
                    if d > rad as f32 - 0.7 && r.f() < 0.3 {
                        continue;
                    }
                    leaves.push((cx + a, cy, b, leaf_at(&mut r)));
                    if d <= rad as f32 - 1.5 {
                        leaves.push((cx + a, cy + 1, b, lead));
                    }
                }
            }
        }
        Species::Palm => {
            let th = r.range(5, 7);
            // The trunk leans one way and steps sideways at heights 3 and 5, as the style lab's palm does.
            let (ex, ez) = [(1, 0), (-1, 0), (0, 1), (0, -1)][r.range(0, 3) as usize];
            let off = |y: i32| (if y >= 3 { ex } else { 0 }, if y >= 5 { ez } else { 0 });
            for y in 1..=th {
                let (dx, dz) = off(y);
                wood.push((dx, y, dz));
            }
            let (cx, cz) = off(th);
            // Eight fronds from the top: the straight ones reach three blocks, the diagonals two, and each droops.
            for (dx, dz) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
            ] {
                let diagonal = dx != 0 && dz != 0;
                for k in 1..=3 {
                    if diagonal && k > 2 {
                        continue;
                    }
                    let dy = if k < 2 {
                        1
                    } else if k < 3 {
                        0
                    } else {
                        -1
                    };
                    leaves.push((cx + dx * k, th + dy, cz + dz * k, lead));
                }
            }
            leaves.push((cx, th + 1, cz, lead));
        }
        Species::Willow => {
            let th = r.range(4, 6);
            for y in 1..=th {
                wood.push((0, y, 0));
            }
            let cy = th + 1;
            clump(&mut r, &mut leaves, (0, cy, 0), 3.6, 2.4, &mut leaf_at);
            // Strands fall from the rim of the dome; they only hang into air (the caller enforces that).
            for a in -4..=4i32 {
                for b in -4..=4i32 {
                    let d = ((a * a + b * b) as f32).sqrt();
                    if !(2.6..=3.8).contains(&d) || r.f() > 0.45 {
                        continue;
                    }
                    let len = r.range(2, 4);
                    for k in 0..len {
                        leaves.push((a, cy - 1 - k, b, accent));
                    }
                }
            }
        }
        Species::Bush => {
            // A stub of one or two blocks, then a round clump close to the ground.
            let stub = r.range(1, 2);
            for y in 1..=stub {
                wood.push((0, y, 0));
            }
            let rad = 1.8 + r.f() * 0.8;
            clump(
                &mut r,
                &mut leaves,
                (0, stub + 1, 0),
                rad,
                rad * 0.75,
                &mut leaf_at,
            );
        }
        Species::Sapling => {
            // A thin stem of two or three blocks with a small tuft on top.
            let th = r.range(2, 3);
            for y in 1..=th {
                wood.push((0, y, 0));
            }
            clump(&mut r, &mut leaves, (0, th + 1, 0), 1.6, 1.4, &mut leaf_at);
        }
    }

    let mut sorted = wood.clone();
    sorted.sort_unstable();
    sorted.dedup();
    for &(dx, dy, dz) in &wood {
        let axis = wood_axis(&sorted, (dx, dy, dz));
        put(tx + dx, base + dy, tz + dz, tree.species.wood(), axis);
    }
    for (dx, dy, dz, b) in leaves {
        put(tx + dx, base + dy, tz + dz, b, Axis::Y);
    }
}

/// A flat pad of leaves one block thick, centred on `c`, radius `rad`, with a ragged rim and a few blocks hanging
/// one below the rim (the droop of a blossom shelf).
fn pad(
    r: &mut Rolls,
    out: &mut Vec<(i32, i32, i32, B)>,
    c: (i32, i32, i32),
    rad: f32,
    leaf_at: &mut dyn FnMut(&mut Rolls) -> B,
) {
    let ri = rad.ceil() as i32 + 1;
    for dx in -ri..=ri {
        for dz in -ri..=ri {
            let (x, z) = (c.0 + dx, c.2 + dz);
            if x.abs() > MAX_REACH || z.abs() > MAX_REACH || c.1 > MAX_HEIGHT {
                continue;
            }
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            let roll = r.f();
            if d > rad + 0.5 || (d > rad - 0.6 && roll < 0.35) {
                continue;
            }
            out.push((x, c.1, z, leaf_at(r)));
            if d > rad - 1.4 && roll > 0.72 {
                out.push((x, c.1 - 1, z, leaf_at(r)));
            }
        }
    }
}

/// An ellipsoid of leaves centred on `c`, ragged at the shell. Horizontal radius `rh`, vertical `rv`.
fn clump(
    r: &mut Rolls,
    out: &mut Vec<(i32, i32, i32, B)>,
    c: (i32, i32, i32),
    rh: f32,
    rv: f32,
    leaf_at: &mut dyn FnMut(&mut Rolls) -> B,
) {
    // A clump is a blob, not one ellipsoid: the main body plus two smaller lobes pushed off-centre, so the outline
    // bulges and dents like a modded tree's crown instead of reading as a rounded box. Edge cells drop out more
    // often near the rim (missing corners), and a few cells just past the rim are kept (stray tufts).
    let lobes: [(f32, f32, f32, f32); 2] = [0, 1].map(|_| {
        let ang = r.f() * std::f32::consts::TAU;
        let off = 0.35 * rh;
        (
            off * ang.cos(),
            (r.f() - 0.3) * 0.5 * rv,
            off * ang.sin(),
            0.65 + 0.15 * r.f(),
        )
    });
    // The blob's "distance": the smallest of the body's and the lobes' scaled ellipsoid distances.
    let blob = |dx: f32, dy: f32, dz: f32| {
        let mut e = (dx * dx + dz * dz) / (rh * rh) + (dy * dy) / (rv * rv);
        for &(lx, ly, lz, k) in &lobes {
            let (ax, ay, az) = (dx - lx, dy - ly, dz - lz);
            let el = (ax * ax + az * az) / (rh * rh * k * k) + (ay * ay) / (rv * rv * k * k);
            e = e.min(el);
        }
        e
    };
    let ri = (rh * 1.2).ceil() as i32;
    let vi = (rv * 1.2).ceil() as i32;
    for dy in -vi..=vi {
        for dx in -ri..=ri {
            for dz in -ri..=ri {
                let (x, z) = (c.0 + dx, c.2 + dz);
                if x.abs() > MAX_REACH || z.abs() > MAX_REACH || c.1 + dy > MAX_HEIGHT {
                    continue;
                }
                let e = blob(dx as f32, dy as f32, dz as f32);
                let roll = r.f();
                if e > 1.3 {
                    continue;
                }
                // Just past the rim: an occasional stray tuft.
                if e > 1.0 && roll > 0.12 {
                    continue;
                }
                // The rim: drop out more the farther out, so corners go missing.
                if e > 0.55 && e <= 1.0 && roll < 0.15 + 0.35 * (e - 0.55) / 0.45 {
                    continue;
                }
                // The core: about a third of the cells go, so the crown has air pockets inside and light and sky
                // show through its holes instead of landing on the next leaf face (Nate, 10 Dec: see-through).
                if e <= 0.55 && roll < 0.33 {
                    continue;
                }
                out.push((x, c.1 + dy, z, leaf_at(r)));
            }
        }
    }
}

/// Largest horizontal reach of any species from the trunk, in blocks. Planting looks this far
/// around each tree cell, so `gen.rs` must scan at least this far beyond a chunk's edge.
pub const MAX_REACH: i32 = 6;
/// Highest block of any species above its base, in blocks.
pub const MAX_HEIGHT: i32 = 32;

/// Wood blocks overwrite leaves when two trees meet; leaves only fill air.
pub fn is_wood(b: B) -> bool {
    matches!(b, B::Trunk | B::Birch)
}

#[cfg(test)]
mod axis_tests {
    use super::*;

    #[test]
    fn wood_lies_along_the_run_of_its_branch() {
        // A trunk column at x=0, z=0, with a branch running east from its top and one running north from its foot.
        let mut cells: Vec<(i32, i32, i32)> = (0..4).map(|y| (0, y, 0)).collect();
        cells.extend([(1, 4, 0), (2, 4, 0), (0, 0, -1), (0, 0, -2)]);
        cells.sort_unstable();
        assert_eq!(wood_axis(&cells, (0, 2, 0)), Axis::Y, "trunk");
        assert_eq!(wood_axis(&cells, (2, 4, 0)), Axis::X, "branch tip");
        assert_eq!(wood_axis(&cells, (1, 4, 0)), Axis::X, "branch joint");
        assert_eq!(wood_axis(&cells, (0, 4, 0)), Axis::Y, "top of the trunk");
        assert_eq!(
            wood_axis(&cells, (0, 0, -2)),
            Axis::Z,
            "branch tip running north"
        );
        assert_eq!(
            wood_axis(&cells, (0, 0, -1)),
            Axis::Z,
            "branch running north"
        );
        assert_eq!(wood_axis(&cells, (0, 0, 0)), Axis::Y, "foot of the trunk");
    }

    #[test]
    fn grow_axes_places_the_same_cells_as_grow() {
        let t = Tree {
            leaf_of: None,
            species: Species::Oak,
            x: 40,
            base: 60,
            z: -12,
            biome: Biome::Meadow,
            snowy: false,
            seed: 99,
        };
        let mut a = Vec::new();
        grow(&t, &mut |x, y, z, b| a.push((x, y, z, b as u8)));
        let mut b = Vec::new();
        grow_axes(&t, &mut |x, y, z, blk, _| b.push((x, y, z, blk as u8)));
        assert_eq!(a, b);
    }
}

#[cfg(test)]
mod axis_share_tests {
    use super::*;

    #[test]
    fn trees_grow_some_sideways_wood() {
        let mut lying = 0;
        let mut total = 0;
        for seed in 0..200u64 {
            for species in [
                Species::Oak,
                Species::Birch,
                Species::Spruce,
                Species::Maple,
            ] {
                let t = Tree {
                    leaf_of: None,
                    species,
                    x: 0,
                    base: 60,
                    z: 0,
                    biome: Biome::Meadow,
                    snowy: false,
                    seed,
                };
                grow_axes(&t, &mut |_, _, _, b, axis| {
                    if is_wood(b) {
                        total += 1;
                        if axis != Axis::Y {
                            lying += 1;
                        }
                    }
                });
            }
        }
        println!("wood cells {total}, lying {lying}");
        assert!(
            lying > 0 && lying < total,
            "some wood lies sideways, most stands"
        );
    }
}

#[cfg(test)]
mod old_growth_tests {
    use super::*;

    #[test]
    fn old_growth_is_mostly_giant_spruce() {
        let mut giants = 0;
        for i in 0..100 {
            let sp = choose(Biome::OldGrowth, crate::SEA + 20, i as f32 / 100.0);
            assert!(matches!(sp, Species::GiantSpruce | Species::Spruce));
            if sp == Species::GiantSpruce {
                giants += 1;
            }
        }
        assert_eq!(giants, 75);
    }
}
