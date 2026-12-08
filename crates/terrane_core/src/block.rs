//! Block types. One byte each, one flat color each. Add a block by adding a line in both lists.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Block {
    Air = 0,
    Grass,
    Dirt,
    Sand,
    Stone,
    DarkStone,
    Snow,
    Path,
    Cobble,
    Plank,
    Trunk,
    Leaf,
    LightLeaf,
    PineLeaf,
    AutumnLeaf,
    GoldLeaf,
    Lantern,
    Water,
    Marble,
    Birch,
    ForestGrass,
    ForestLight,
    /// Retired (7 Dec 2026): the olive ground was the grass block in autumn and steppe colour. Nothing generates it
    /// now; the id stays so saves and caches keep their numbers, and `BlockIds` reads it as `Grass`.
    OliveGrass,
    /// Retired, see `OliveGrass`.
    OliveLight,
    PineGrass,
    PineLight,
    Thatch,
    Tile,
    Rose,
    Wheat,
    WornGrass,
    Clay,
    Gravel,
    /// See-through. Solid for the player; meshed into its own list (`Mesh.glass`).
    Glass,
    /// Palm fronds. Drawn as a cutout like the other leaves.
    Palm,
    // Tree foliage in the biome colours. They share a colour with the ground blocks of the same biome (the
    // renderer blends them the same way) but are separate ids so only the foliage gets leaf treatment.
    LeafMeadow,
    LeafForest,
    LeafForestLight,
    LeafOlive,
    LeafOliveLight,
    LeafPine,
    LeafPineLight,
}
pub const COLORS: [[u8; 3]; 42] = [
    [0, 0, 0],
    [75, 179, 58],
    [107, 84, 64],
    [214, 201, 140],
    [128, 131, 140],
    [92, 95, 107],
    [238, 243, 251],
    [140, 123, 102],
    [150, 150, 158],
    [168, 120, 63],
    [74, 47, 34],
    [63, 154, 52],
    [111, 191, 74],
    [31, 90, 51],
    [217, 112, 42],
    [201, 161, 58],
    [247, 180, 90],
    [60, 140, 190],
    [226, 224, 214],
    [236, 231, 216],
    [52, 130, 60],
    [74, 150, 72],
    [166, 150, 62],
    [188, 172, 84],
    [34, 84, 64],
    [52, 112, 84],
    [196, 152, 84],
    [168, 84, 58],
    [186, 66, 98],
    [226, 186, 92],
    [120, 150, 70],
    [158, 142, 126],
    [136, 128, 120],
    // Glass: pale blue-grey, a lighter step of Slate (#6B5A6E family) pulled toward Sky so it never reads black.
    [184, 206, 224],
    [47, 143, 58],
    // Tree foliage, same colours as Grass, ForestGrass, ForestLight, OliveGrass, OliveLight, PineGrass, PineLight.
    [75, 179, 58],
    [52, 130, 60],
    [74, 150, 72],
    [166, 150, 62],
    [188, 172, 84],
    [34, 84, 64],
    [52, 112, 84],
];
pub const AIR: u8 = 0;
/// Glass block id, for the mesher's hot loop.
pub const GLASS: u8 = Block::Glass as u8;
/// Blocks drawn by the prop layer instead of as cubes: a game's walk-through plants. The mesher treats them as air
/// (no faces, nothing hidden behind them) and the body walks through them; the app draws each as a sprite in its cell.
/// The game marks them once at start (`mark_prop_block`). Nothing is marked by default, so the engine alone behaves as
/// before.
static PROP_BLOCKS: [std::sync::atomic::AtomicU64; 4] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

/// Marks block `b` as drawn by the prop layer (see `PROP_BLOCKS`). Air cannot be marked.
pub fn mark_prop_block(b: u8) {
    if b != AIR {
        PROP_BLOCKS[(b >> 6) as usize]
            .fetch_or(1 << (b & 63), std::sync::atomic::Ordering::Relaxed);
    }
}

/// Every mark at once, one bit per block id, for a loop that checks many cells.
pub fn prop_block_marks() -> [u64; 4] {
    std::array::from_fn(|i| PROP_BLOCKS[i].load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether block `b` is drawn by the prop layer rather than as a cube.
#[inline]
pub fn is_prop_block(b: u8) -> bool {
    PROP_BLOCKS[(b >> 6) as usize].load(std::sync::atomic::Ordering::Relaxed) & (1 << (b & 63)) != 0
}

/// Which half of its cell a slab fills.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlabHalf {
    Bottom,
    Top,
}

/// A vertical span in sixteenths of a cell: `lo` is the bottom, `hi` the top, `0 <= lo < hi <= 16`. A slab is a
/// span of 8 (bottom `0..8`, top `8..16`). A tilled dirt block is `0..15`: the top sixteenth is shaved off.
pub const SPAN_FULL: u8 = 16;

/// A slab-style block: a cut cell drawn by the mesher, not by the prop layer. `base` is the full block it is cut from:
/// it takes that block's art, colour and season, so it matches the world block. `lo` and `hi` are its span in
/// sixteenths (see `SPAN_FULL`); `half` is the slab half, kept for the slab callers (for a shaved block it is `Bottom`).
/// The game marks these once at start (`mark_slab_block`, `mark_shaved_block`). Nothing is marked by default.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SlabInfo {
    pub base: u8,
    pub half: SlabHalf,
    pub lo: u8,
    pub hi: u8,
}

/// One word per block id: bit 0 marked, bits 1-5 `lo`, bits 6-10 `hi`, bits 16-23 `base`. 0 when not a slab.
static SLABS: [std::sync::atomic::AtomicU32; 256] =
    [const { std::sync::atomic::AtomicU32::new(0) }; 256];

/// Marks `id` as a cut block of block `base` filling the span `lo..hi` (sixteenths) of its cell. It collides as that
/// span (`mark_collider`). Air cannot be marked. Returns nothing; an out-of-range span is ignored.
pub fn mark_span_block(id: u8, base: u8, lo: u8, hi: u8) {
    if id == AIR || lo >= hi || hi > SPAN_FULL {
        return;
    }
    SLABS[id as usize].store(
        1 | u32::from(lo) << 1 | u32::from(hi) << 6 | u32::from(base) << 16,
        std::sync::atomic::Ordering::Relaxed,
    );
    mark_collider(
        id,
        [
            0.0,
            f32::from(lo) / 16.0,
            0.0,
            1.0,
            f32::from(hi) / 16.0,
            1.0,
        ],
    );
}

/// Marks `id` as a slab of block `base` filling `half` of its cell (the span 0..8 or 8..16).
pub fn mark_slab_block(id: u8, base: u8, half: SlabHalf) {
    match half {
        SlabHalf::Bottom => mark_span_block(id, base, 0, 8),
        SlabHalf::Top => mark_span_block(id, base, 8, 16),
    }
}

/// Marks `id` as a full cell of block `base` with its top shaved to `top` sixteenths (tilled dirt is 15).
pub fn mark_shaved_block(id: u8, base: u8, top: u8) {
    mark_span_block(id, base, 0, top);
}

/// The slab facts of block `b`, or `None` when it is not a slab (nor a shaved block).
#[inline]
pub fn slab_info(b: u8) -> Option<SlabInfo> {
    let w = SLABS[b as usize].load(std::sync::atomic::Ordering::Relaxed);
    (w & 1 != 0).then(|| {
        let lo = ((w >> 1) & 31) as u8;
        let hi = ((w >> 6) & 31) as u8;
        SlabInfo {
            base: (w >> 16) as u8,
            half: if lo >= 8 {
                SlabHalf::Top
            } else {
                SlabHalf::Bottom
            },
            lo,
            hi,
        }
    })
}

/// Whether block `b` is a slab or a shaved block: a cut cell that the mesher draws, not a whole cube.
#[inline]
pub fn is_slab(b: u8) -> bool {
    SLABS[b as usize].load(std::sync::atomic::Ordering::Relaxed) & 1 != 0
}

/// The block whose art, colour and season `b` is drawn with: its base when it is a slab, else itself.
#[inline]
pub fn look_of(b: u8) -> u8 {
    slab_info(b).map_or(b, |s| s.base)
}

/// Collision boxes of blocks that do not fill their cell (slabs, fences): `[min x, min y, min z, max x, max y, max z]`
/// in block units from the cell corner. A box may reach up to 2 high; the part above 1 spills into the cell above
/// (`player` reads it from the cell below), so a fence is a barrier the body cannot step over.
static COLLIDER_MARKS: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];
static COLLIDER_BOXES: std::sync::RwLock<[[f32; 6]; 256]> = std::sync::RwLock::new([[0.0; 6]; 256]);
static TALL_COLLIDERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Gives block `b` a collision box smaller (or taller) than its cell. Air cannot be marked.
pub fn mark_collider(b: u8, bounds: [f32; 6]) {
    if b == AIR {
        return;
    }
    COLLIDER_BOXES.write().unwrap()[b as usize] = bounds;
    if bounds[4] > 1.0 {
        TALL_COLLIDERS.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    COLLIDER_MARKS[(b >> 6) as usize].fetch_or(1 << (b & 63), std::sync::atomic::Ordering::Relaxed);
}

/// The collision box of block `b`, when it has one of its own. A block with none collides as a whole cell if it is
/// solid (the body's own rule), and not at all otherwise.
#[inline]
pub fn collider(b: u8) -> Option<[f32; 6]> {
    if COLLIDER_MARKS[(b >> 6) as usize].load(std::sync::atomic::Ordering::Relaxed)
        & (1 << (b & 63))
        == 0
    {
        return None;
    }
    Some(COLLIDER_BOXES.read().unwrap()[b as usize])
}

/// Whether any collider reaches above its cell (so a lookup must read the cell below too).
#[inline]
pub fn has_tall_colliders() -> bool {
    TALL_COLLIDERS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Blocks that give off light: the lanterns. A bit per block id, like `PROP_BLOCKS`. The lantern of the world's
/// original palette is marked from the start, so the engine alone behaves as before; a game marks the rest (each
/// state of a lantern model is its own id) with `mark_lamp_block`.
static LAMP_BLOCKS: [std::sync::atomic::AtomicU64; 4] = [
    std::sync::atomic::AtomicU64::new(1 << Block::Lantern as u8),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

/// Marks block `b` as a light source (see `LAMP_BLOCKS`). Air cannot be marked.
pub fn mark_lamp_block(b: u8) {
    if b != AIR {
        LAMP_BLOCKS[(b >> 6) as usize]
            .fetch_or(1 << (b & 63), std::sync::atomic::Ordering::Relaxed);
    }
}

/// Every lamp mark at once, one bit per block id, for a loop that checks many cells.
pub fn lamp_marks() -> [u64; 4] {
    std::array::from_fn(|i| LAMP_BLOCKS[i].load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether block `b` is a light source.
#[inline]
pub fn is_lamp(b: u8) -> bool {
    LAMP_BLOCKS[(b >> 6) as usize].load(std::sync::atomic::Ordering::Relaxed) & (1 << (b & 63)) != 0
}

/// Leaf blocks: drawn as a cutout (holes in the canopy) rather than as opaque cubes.
#[inline]
pub fn is_leaf(b: u8) -> bool {
    (Block::Leaf as u8..=Block::GoldLeaf as u8).contains(&b)
        || b == Block::Palm as u8
        || (Block::LeafMeadow as u8..=Block::LeafPineLight as u8).contains(&b)
}

/// Blocks of a tree for the world map: its foliage and its trunk. Both are drawn without a wall under them, so a
/// tall tree reads as a canopy on open ground rather than a column of blocks running down to the ground.
#[inline]
pub fn is_tree(b: u8) -> bool {
    let b = unvariant(b);
    is_leaf(b)
        || b == Block::Trunk as u8
        || TREE_WOODS[(b >> 6) as usize].load(std::sync::atomic::Ordering::Relaxed)
            & (1 << (b & 63))
            != 0
}

static TREE_WOODS: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Marks a wood block a tree can grow as (`tree::set_wood_id`), so the world map treats it like a trunk.
pub fn mark_tree_wood(id: u8) {
    TREE_WOODS[(id >> 6) as usize].fetch_or(1 << (id & 63), std::sync::atomic::Ordering::Relaxed);
}

/// First id of flowing water. Ids `FLOW_BASE` to `FLOW_BASE + FLOW_LEVELS - 1` are flowing water of amount 1 to 8
/// (amount 8 is a full block that is not a source). They come after the ids the block tables already use (72 of them),
/// so no existing id moves. `Block::Water` is the source: it never runs out and never drains.
/// The block table must hold one definition per flow id, named `flowing_water_<amount>`. A test in the game crate checks it.
pub const FLOW_BASE: u8 = 72;
/// How many amounts of flowing water there are. Amount 8 fills a block; a surface at amount `a` sits at `a / 8` up.
pub const FLOW_LEVELS: u8 = 8;

/// Whether `b` is any water: the source or a flowing amount. Engine code checks water with this, never `== Water`.
#[inline]
pub fn is_water(b: u8) -> bool {
    b == Block::Water as u8 || is_flow(b)
}

/// Whether `b` is flowing water (not the source).
#[inline]
pub fn is_flow(b: u8) -> bool {
    (FLOW_BASE..FLOW_BASE + FLOW_LEVELS).contains(&b)
}

/// The flowing-water id for amount `a` (1 to 8), or `None` outside that range.
#[inline]
pub fn flow_block(a: u8) -> Option<u8> {
    (1..=FLOW_LEVELS).contains(&a).then(|| FLOW_BASE + a - 1)
}

/// The amount of flowing water in `b` (1 to 8), or `None` when `b` is not flowing water.
#[inline]
pub fn flow_amount(b: u8) -> Option<u8> {
    is_flow(b).then(|| b - FLOW_BASE + 1)
}

/// Height of the water surface above the bottom of its cell, in blocks. The source and any full cell are 1.0.
/// Air and solid blocks are not water and have no surface, so the caller checks `is_water` first.
#[inline]
pub fn water_surface(b: u8) -> f32 {
    match flow_amount(b) {
        Some(a) => a as f32 / FLOW_LEVELS as f32,
        None => 1.0,
    }
}

/// Which way a log lies. `X` and `Z` are the variants of a log lying along that axis; `Y` is the upright base block
/// itself. A placed log takes the axis of the face clicked, and a natural branch takes the axis it runs along.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    X,
    Y,
    Z,
}

/// One word per block id that is an axis variant: 0 when it is not, else `1 | code << 1 | base << 8`, where `code`
/// is 1 for `X` and 2 for `Z`. The code is also what the block shader reads for the grain (`art.rs`).
static AXIS_OF: [std::sync::atomic::AtomicU16; 256] =
    [const { std::sync::atomic::AtomicU16::new(0) }; 256];
/// The variant ids of each base block: `[base * 2]` is its `X` variant and `[base * 2 + 1]` its `Z` variant, 0 when
/// it has none.
static AXIS_VARIANTS: [std::sync::atomic::AtomicU8; 512] =
    [const { std::sync::atomic::AtomicU8::new(0) }; 512];

/// Marks `id` as the `axis` variant of block `base`: the same block, lying along `axis`. `Axis::Y` marks nothing (the
/// base is already upright). Air cannot be marked.
pub fn mark_axis_block(id: u8, base: u8, axis: Axis) {
    let (code, slot) = match axis {
        Axis::X => (1u16, 0usize),
        Axis::Z => (2u16, 1usize),
        Axis::Y => return,
    };
    if id == AIR || base == AIR {
        return;
    }
    AXIS_OF[id as usize].store(
        1 | code << 1 | (base as u16) << 8,
        std::sync::atomic::Ordering::Relaxed,
    );
    AXIS_VARIANTS[base as usize * 2 + slot].store(id, std::sync::atomic::Ordering::Relaxed);
}

/// The base block and axis of `b` when it is an axis variant, else `None`.
#[inline]
pub fn axis_info(b: u8) -> Option<(u8, Axis)> {
    let w = AXIS_OF[b as usize].load(std::sync::atomic::Ordering::Relaxed);
    (w & 1 != 0).then(|| {
        let axis = if (w >> 1) & 3 == 1 { Axis::X } else { Axis::Z };
        ((w >> 8) as u8, axis)
    })
}

/// The grain code the block shader reads: 0 for a block with no axis, 1 when it lies along x, 2 along z.
#[inline]
pub fn grain_code(b: u8) -> u8 {
    let w = AXIS_OF[b as usize].load(std::sync::atomic::Ordering::Relaxed);
    if w & 1 != 0 {
        ((w >> 1) & 3) as u8
    } else {
        0
    }
}

/// The variant of block `base` that lies along `axis`, or `None` when `base` has no such variant (or `axis` is `Y`).
#[inline]
pub fn axis_variant(base: u8, axis: Axis) -> Option<u8> {
    let slot = match axis {
        Axis::X => 0,
        Axis::Z => 1,
        Axis::Y => return None,
    };
    let id = AXIS_VARIANTS[base as usize * 2 + slot].load(std::sync::atomic::Ordering::Relaxed);
    (id != 0).then_some(id)
}

/// The block to put down for `base` on a face with outward `normal`: the variant along the normal's horizontal axis
/// when the base has one (a log set against the side of a block lies along that side's axis), else `base`. A top or
/// bottom face keeps the log upright.
pub fn oriented(base: u8, normal: [i32; 3]) -> u8 {
    let axis = if normal[0] != 0 {
        Axis::X
    } else if normal[2] != 0 {
        Axis::Z
    } else {
        Axis::Y
    };
    axis_variant(base, axis).unwrap_or(base)
}

/// The block a variant is a copy of (the upright log), or `b` itself when it is not a variant. Breaks, drops and the
/// tree rules count an axis variant as its base.
#[inline]
pub fn unvariant(b: u8) -> u8 {
    axis_info(b).map_or(b, |(base, _)| base)
}

#[cfg(test)]
mod axis_tests {
    use super::*;

    #[test]
    fn a_variant_knows_its_base_and_axis() {
        // Ids high in the table, away from what the other tests mark.
        mark_axis_block(250, 249, Axis::X);
        mark_axis_block(251, 249, Axis::Z);
        assert_eq!(axis_info(250), Some((249, Axis::X)));
        assert_eq!(axis_info(251), Some((249, Axis::Z)));
        assert_eq!(axis_info(249), None);
        assert_eq!(grain_code(250), 1);
        assert_eq!(grain_code(251), 2);
        assert_eq!(grain_code(249), 0);
        assert_eq!(axis_variant(249, Axis::X), Some(250));
        assert_eq!(axis_variant(249, Axis::Z), Some(251));
        assert_eq!(axis_variant(249, Axis::Y), None);
        assert_eq!(unvariant(251), 249);
        assert_eq!(unvariant(249), 249);
    }

    #[test]
    fn a_side_face_lays_the_log_along_its_normal() {
        mark_axis_block(252, 248, Axis::X);
        mark_axis_block(253, 248, Axis::Z);
        assert_eq!(oriented(248, [1, 0, 0]), 252);
        assert_eq!(oriented(248, [-1, 0, 0]), 252);
        assert_eq!(oriented(248, [0, 0, 1]), 253);
        assert_eq!(
            oriented(248, [0, 1, 0]),
            248,
            "a top face keeps the log upright"
        );
        assert_eq!(oriented(248, [0, -1, 0]), 248);
        assert_eq!(
            oriented(200, [1, 0, 0]),
            200,
            "a block with no variant is unchanged"
        );
    }
}
