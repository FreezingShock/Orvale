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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
        Species::Spruce => conifer(&mut r, tree, &mut wood, &mut leaves, lead, accent, false),
        Species::Oak => {
            // Three builds: a spreading oak (low, long limbs), a classic one, and an upright one. The trunk may lean
            // a block halfway up, roots grip the ground, and limbs fork a twig with its own small tuft.
            let kind = r.f();
            let th = if kind < 0.35 {
                r.range(4, 6)
            } else {
                r.range(5, 8)
            };
            let lean = if r.f() < 0.4 {
                [(1, 0), (-1, 0), (0, 1), (0, -1)][r.range(0, 3) as usize]
            } else {
                (0, 0)
            };
            let ly = th / 2 + 1;
            let off = |y: i32| if y >= ly { lean } else { (0, 0) };
            for y in 1..=th {
                let (ox, oz) = off(y);
                wood.push((ox, y, oz));
                if y == ly && lean != (0, 0) {
                    wood.push((lean.0, y - 1, lean.1));
                }
            }
            let n = r.range(2, 3);
            roots(&mut r, &mut wood, 0, n, 2);
            let (tx0, tz0) = off(th);
            let nb = if kind < 0.35 {
                r.range(4, 6)
            } else {
                r.range(3, 5)
            };
            for i in 0..nb {
                let ang = r.f() * std::f32::consts::TAU;
                let len = if kind < 0.35 {
                    r.range(2, 3)
                } else {
                    r.range(2, 3)
                };
                let hb = th - 1 - (i % 3);
                let (ox, oz) = off(hb);
                let (cx, cz) = (ang.cos(), ang.sin());
                let mut last = (ox, hb, oz);
                let mut mid = last;
                for t in 1..=len {
                    let rise = if kind >= 0.7 { t / 2 + 1 } else { (t + 1) / 2 };
                    let p = (
                        ox + (cx * t as f32).round() as i32,
                        hb + rise,
                        oz + (cz * t as f32).round() as i32,
                    );
                    if p.0 != last.0 && p.2 != last.2 {
                        wood.push((p.0, last.1, last.2));
                    }
                    wood.push(p);
                    if t == 1 {
                        mid = p;
                    }
                    last = p;
                }
                // A twig off the first block of the limb, ending in a small tuft.
                if r.f() < 0.45 {
                    let a2 = ang + if r.f() < 0.5 { 1.2 } else { -1.2 };
                    let (c2, s2) = (a2.cos(), a2.sin());
                    let q = (
                        mid.0 + c2.round() as i32,
                        mid.1 + 1,
                        mid.2 + s2.round() as i32,
                    );
                    wood.push((q.0, mid.1, q.2));
                    wood.push(q);
                    clump(
                        &mut r,
                        &mut leaves,
                        (q.0, q.1 + 1, q.2),
                        1.7,
                        1.4,
                        &mut leaf_at,
                    );
                }
                // Leafy clump at the branch tip.
                let rad = r.range(2, 3) as f32;
                clump(&mut r, &mut leaves, last, rad, rad * 0.8, &mut leaf_at);
            }
            // Central crown above the trunk top.
            let cr = if kind < 0.35 { 3.0 } else { 2.6 };
            clump(
                &mut r,
                &mut leaves,
                (tx0, th + 2, tz0),
                cr,
                2.0,
                &mut leaf_at,
            );
        }
        Species::Birch => {
            // Slim and pale: a lean, often a second thin stem that splits off low, a few twigs with small tufts, and
            // either a tall narrow crown or a rounder one.
            let th = r.range(7, 10);
            let lean = r.range(-2, 2);
            let off = |y: i32| ((lean as f32) * (y as f32 / th as f32) * 1.5).round() as i32;
            for y in 1..=th {
                wood.push((off(y), y, 0));
            }
            if r.f() < 0.5 {
                let n = r.range(1, 2);
                roots(&mut r, &mut wood, 0, n, 1);
            }
            if r.f() < 0.25 {
                // A twin stem leaning the other way, shorter, with its own crown.
                let side = if lean >= 0 { -1 } else { 1 };
                let h2 = th - r.range(2, 3);
                for y in 1..=h2 {
                    wood.push((side, y, 0));
                }
                clump(&mut r, &mut leaves, (side, h2, 0), 2.2, 2.4, &mut leaf_at);
            }
            let top = (off(th), th, 0);
            let (rh, rv) = if r.f() < 0.5 { (2.4, 3.6) } else { (3.0, 3.0) };
            for _ in 0..r.range(1, 2) {
                let y = r.range(th / 2 + 1, th - 2);
                let side = if r.f() < 0.5 { -1 } else { 1 };
                let along_z = r.f() < 0.5;
                let (qx, qz) = if along_z {
                    (off(y), side)
                } else {
                    (off(y) + side, 0)
                };
                wood.push((qx, y, qz));
                clump(&mut r, &mut leaves, (qx, y + 1, qz), 1.7, 1.5, &mut leaf_at);
            }
            clump(
                &mut r,
                &mut leaves,
                (top.0, th - 1, 0),
                rh,
                rv,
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
            let n = r.range(2, 4);
            roots(&mut r, &mut wood, 0, n, 2);
            let w = 3.0 + r.f() * 1.0;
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
        Species::GiantSpruce => conifer(&mut r, tree, &mut wood, &mut leaves, lead, accent, true),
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
            let arms = r.range(2, 3);
            roots(&mut r, &mut wood, 0, arms, 2);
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
            // A short trunk with roots, forking into two or three limbs that spread by different amounts; each carries
            // a dome of its own, under one broad crown.
            let th = r.range(4, 6);
            for y in 1..=th {
                wood.push((0, y, 0));
            }
            let n = r.range(2, 4);
            roots(&mut r, &mut wood, 0, n, 2);
            let spread = r.range(1, 2);
            for t in 1..=2 {
                wood.push((-spread * t / 2, th + t, 0));
                wood.push((spread * t / 2, th + t, 0));
            }
            let third = r.f() < 0.5;
            if third {
                wood.push((0, th + 1, spread));
                wood.push((0, th + 2, spread));
            }
            let rad = 3.2 + r.f() * 1.0;
            clump(&mut r, &mut leaves, (0, th + 2, 0), rad, 2.6, &mut leaf_at);
            let (r1, r2) = (1.9 + r.f() * 0.8, 1.9 + r.f() * 0.8);
            clump(
                &mut r,
                &mut leaves,
                (-spread, th + 3, 0),
                r1,
                2.0,
                &mut leaf_at,
            );
            clump(
                &mut r,
                &mut leaves,
                (spread, th + 3, 0),
                r2,
                2.0,
                &mut leaf_at,
            );
            if third {
                clump(
                    &mut r,
                    &mut leaves,
                    (0, th + 3, spread + 1),
                    2.2,
                    1.9,
                    &mut leaf_at,
                );
            }
        }
        Species::Acacia => {
            // A bent trunk on roots. Either one broad umbrella, or the trunk forks into two limbs under two smaller,
            // offset umbrellas: the savanna silhouette.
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
            let n = r.range(2, 3);
            roots(&mut r, &mut wood, 0, n, 2);
            let (cx, cy) = (off(th + 1), th + 2);
            if r.f() < 0.4 {
                let l2 = if r.f() < 0.5 { -1 } else { 1 };
                for t in 1..=2 {
                    wood.push((cx - l2 * t, th + 1 + t / 2, 0));
                    wood.push((cx + l2 * t, th + 1 + t / 2, 0));
                }
                let (y2, ra) = (th + 2 + 1, r.range(2, 3) as f32);
                umbrella(&mut r, &mut leaves, (cx - l2 * 3, y2, 0), ra, lead, accent);
                let zz = r.range(-1, 1);
                umbrella(
                    &mut r,
                    &mut leaves,
                    (cx + l2 * 2, y2, zz),
                    ra + 0.5,
                    lead,
                    accent,
                );
            } else {
                let ra = r.range(3, 4) as f32;
                umbrella(&mut r, &mut leaves, (cx, cy, 0), ra, lead, accent);
            }
        }
        Species::Palm => {
            let th = r.range(5, 8);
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
            let bend = if r.f() < 0.5 { 0 } else { r.range(-1, 1) };
            for y in 1..=th {
                wood.push((if y > th / 2 { bend } else { 0 }, y, 0));
                if y == th / 2 + 1 && bend != 0 {
                    wood.push((bend, y - 1, 0));
                }
            }
            let n = r.range(2, 4);
            roots(&mut r, &mut wood, 0, n, 2);
            let cy = th + 1;
            let wr = 3.4 + r.f() * 0.5;
            clump(&mut r, &mut leaves, (bend, cy, 0), wr, 2.4, &mut leaf_at);
            // Strands fall from the rim of the dome; they only hang into air (the caller enforces that).
            for a in -4..=4i32 {
                for b in -4..=4i32 {
                    let d = ((a * a + b * b) as f32).sqrt();
                    if bend + a > MAX_REACH
                        || bend + a < -MAX_REACH
                        || !(2.6..=3.8).contains(&d)
                        || r.f() > 0.45
                    {
                        continue;
                    }
                    let len = r.range(2, 4);
                    for k in 0..len {
                        leaves.push((bend + a, cy - 1 - k, b, accent));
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

/// Roots: short arms of wood lying on the ground around the foot of the trunk, with a raised block where an arm leaves
/// the trunk (the buttress). `span` is 0 for a one-block trunk and 1 for a 2x2 one; `arms` is how many, `reach` the
/// longest one. They sit at height 1, touching the trunk, so they never float.
fn roots(r: &mut Rolls, wood: &mut Vec<(i32, i32, i32)>, span: i32, arms: i32, reach: i32) {
    for _ in 0..arms {
        let (dx, dz) = [(1, 0), (-1, 0), (0, 1), (0, -1)][r.range(0, 3) as usize];
        let o = r.range(0, span);
        let sx = if dx > 0 {
            span + 1
        } else if dx < 0 {
            -1
        } else {
            o
        };
        let sz = if dz > 0 {
            span + 1
        } else if dz < 0 {
            -1
        } else {
            o
        };
        for k in 0..r.range(1, reach) {
            wood.push((sx + dx * k, 1, sz + dz * k));
        }
        if r.f() < 0.5 {
            wood.push((sx, 2, sz));
        }
    }
}

/// A conifer, small (`giant` false: one-block trunk, 9-19 tall) or huge (2x2 trunk, 22-31 tall). Each tree rolls its
/// own build: a slender, classic or broad outline, a tier spacing, a skirt that droops, a lean that shifts the crown
/// one block, and a different wobble for every tier, so no two outlines match. Leaves fill every layer from the lowest
/// tier to the spire (the crown is solid and covers the top: the leader is wrapped by leaves and a spike above it). The
/// bare trunk below carries roots, and dead stubs of branches with a tuft at the tip.
fn conifer(
    r: &mut Rolls,
    tree: &Tree,
    wood: &mut Vec<(i32, i32, i32)>,
    leaves: &mut Vec<(i32, i32, i32, B)>,
    lead: B,
    accent: B,
    giant: bool,
) {
    let tau = std::f32::consts::TAU;
    let kind = r.f();
    let (th, maxr, skirt_w) = if giant {
        let th = if tree.biome == Biome::OldGrowth {
            r.range(27, 31)
        } else {
            r.range(22, 29)
        };
        (th, 3.6 + r.f() * 1.0, 0.7 + r.f() * 0.6)
    } else {
        let th = if tree.biome == Biome::MapleSpruce {
            r.range(13, 19)
        } else {
            r.range(9, 14)
        };
        let m = if kind < 0.3 {
            2.0 + r.f() * 0.6
        } else if kind < 0.72 {
            2.8 + r.f() * 0.7
        } else {
            3.5 + r.f() * 0.6
        };
        (th, m, 0.6 + r.f() * 0.6)
    };
    // Slender trees taper late and stay narrow; broad ones are full to the top.
    let profile = if giant {
        0.9
    } else if kind < 0.3 {
        1.15
    } else if kind < 0.72 {
        1.0
    } else {
        0.8
    };
    let period = if giant {
        3
    } else if kind < 0.3 {
        2
    } else {
        3
    };
    let clear = if giant {
        th / 3 + r.range(0, 2)
    } else {
        r.range(2, 4)
    };
    let first = clear + 1;
    let top = th + 1;
    // The lean: the whole crown above `ly` stands one block off the foot.
    let (lx, lz, ly) = if !giant && r.f() < 0.3 {
        let (dx, dz) = [(1, 0), (-1, 0), (0, 1), (0, -1)][r.range(0, 3) as usize];
        let at = first + ((top - first) as f32 * (0.35 + 0.3 * r.f())) as i32;
        (dx, dz, at)
    } else {
        (0, 0, i32::MAX)
    };
    let off = |y: i32| if y >= ly { (lx, lz) } else { (0, 0) };
    let thick = if giant { th / 3 } else { 0 };
    for y in 1..=th {
        let (ox, oz) = off(y);
        wood.push((ox, y, oz));
        if y <= thick {
            wood.push((1, y, 0));
            wood.push((0, y, 1));
            wood.push((1, y, 1));
        }
        if y == ly {
            wood.push((lx, y - 1, lz));
        }
    }
    let span = i32::from(giant);
    if giant {
        let n = r.range(4, 6);
        roots(r, wood, span, n, 3);
    } else {
        let n = r.range(2, 4);
        roots(r, wood, span, n, 2);
    }
    // Dead lower branches: short stubs off the bare trunk, each with a small tuft of needles at the tip.
    let stubs = if giant { r.range(3, 6) } else { r.range(1, 3) };
    for _ in 0..stubs {
        let lo = if giant { 4 } else { 2 };
        if clear < lo {
            break;
        }
        let y = r.range(lo, clear);
        let (dx, dz) = [(1, 0), (-1, 0), (0, 1), (0, -1)][r.range(0, 3) as usize];
        let len = r.range(1, if giant { 3 } else { 2 });
        let (sx, sz) = (
            if dx > 0 {
                span + 1
            } else if dx < 0 {
                -1
            } else {
                r.range(0, span)
            },
            if dz > 0 {
                span + 1
            } else if dz < 0 {
                -1
            } else {
                r.range(0, span)
            },
        );
        for k in 0..len {
            wood.push((sx + dx * k, y, sz + dz * k));
        }
        let (ex, ez) = (sx + dx * len, sz + dz * len);
        leaves.push((ex, y, ez, lead));
        leaves.push((ex, y + 1, ez, accent));
        if r.f() < 0.6 {
            leaves.push((ex + dx, y, ez + dz, lead));
        }
    }
    // Per-tier wobble: a radius jitter and two lobes of different frequency, so tiers are not matching rings.
    let tiers = ((top - first) / period + 2) as usize;
    let wob: Vec<(f32, f32, f32, f32)> = (0..tiers)
        .map(|_| {
            (
                (r.f() - 0.5) * 0.7,
                r.f() * tau,
                r.f() * tau,
                0.05 + 0.09 * r.f(),
            )
        })
        .collect();
    let c0 = if giant { 0.5 } else { 0.0 };
    let angles = conifer_angles();
    for y in first..=top {
        let frac = (y - first) as f32 / (top - first).max(1) as f32;
        let t = ((y - first) / period) as usize;
        let k = (y - first) % period;
        let within = k as f32 / period as f32;
        let body = 1.0 + (maxr - 1.0) * (1.0 - frac).powf(profile);
        let mut tier = body * (1.0 - 0.38 * within) + wob[t].0;
        if k == 0 {
            tier += skirt_w;
        }
        let tier = tier.max(1.0);
        let (ox, oz) = off(y);
        let (cx, cz) = (ox as f32 + c0, oz as f32 + c0);
        let rim_drop = 0.07 + 0.2 * (1.0 - frac);
        for a in -7..=7i32 {
            for b in -7..=7i32 {
                let (px, pz) = (a + ox, b + oz);
                if px.abs() > MAX_REACH || pz.abs() > MAX_REACH {
                    continue;
                }
                let (dx, dz) = (px as f32 - cx, pz as f32 - cz);
                let d = (dx * dx + dz * dz).sqrt();
                let (_, p1, p2, amp) = wob[t];
                // The rim never passes `tier * (1 + 1.5 amp)`, so cells well outside it skip the angle and cosines.
                // Nothing has been rolled yet, so the tree comes out the same.
                if d > tier * (1.0 + 1.5 * amp.abs()) + 0.41 {
                    continue;
                }
                let ang = angles[usize::from(giant)][(a + 7) as usize][(b + 7) as usize];
                let rr = tier
                    * (1.0 + amp * (2.0 * ang + p1).cos() + 0.5 * amp * (3.0 * ang + p2).cos());
                if d > rr + 0.4 {
                    continue;
                }
                if d > rr - 0.7 && r.f() < rim_drop {
                    continue;
                }
                // The rim of a tier's lowest layer hangs one block lower: the droop of the skirt.
                let low = i32::from(k == 0 && d > rr - 1.2 && rr > 2.0);
                let snow_here = tree.snowy && y >= top - 4 && d > rr - 1.1 && r.f() < 0.6;
                let b_ = if snow_here {
                    B::Snow
                } else if r.f() < 0.33 {
                    accent
                } else {
                    lead
                };
                leaves.push((px, y - low, pz, b_));
            }
        }
    }
    // The spike: the leader and two leaves above the top layer, so the crown is capped.
    let (ox, oz) = off(top);
    let (sx, sz) = if giant { (0, 0) } else { (ox, oz) };
    leaves.push((sx, top + 1, sz, lead));
    leaves.push((sx, top + 2, sz, lead));
}

/// The bearing of each cell a conifer layer can hold, from the layer's centre: `[giant][a + 7][b + 7]`, the centre
/// half a block off the trunk on a giant. The same `atan2` as working it out per cell, made once.
fn conifer_angles() -> &'static [[[f32; 15]; 15]; 2] {
    static ANGLES: std::sync::OnceLock<[[[f32; 15]; 15]; 2]> = std::sync::OnceLock::new();
    ANGLES.get_or_init(|| {
        std::array::from_fn(|g| {
            let c0 = if g == 1 { 0.5 } else { 0.0 };
            std::array::from_fn(|a| {
                std::array::from_fn(|b| {
                    (((b as i32 - 7) as f32) - c0).atan2(((a as i32 - 7) as f32) - c0)
                })
            })
        })
    })
}

/// A broad flat canopy: a ragged disc of radius `rad` with a smaller dome on top, as an acacia wears.
fn umbrella(
    r: &mut Rolls,
    out: &mut Vec<(i32, i32, i32, B)>,
    c: (i32, i32, i32),
    rad: f32,
    lead: B,
    accent: B,
) {
    let ri = rad.ceil() as i32 + 1;
    for a in -ri..=ri {
        for b in -ri..=ri {
            let (x, z) = (c.0 + a, c.2 + b);
            if x.abs() > MAX_REACH || z.abs() > MAX_REACH {
                continue;
            }
            let d = ((a * a + b * b) as f32).sqrt();
            if d > rad + 0.3 {
                continue;
            }
            if d > rad - 0.7 && r.f() < 0.3 {
                continue;
            }
            out.push((x, c.1, z, if r.f() < 0.33 { accent } else { lead }));
            if d <= rad - 1.5 {
                out.push((x, c.1 + 1, z, lead));
            }
        }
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
