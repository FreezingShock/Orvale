//! Block types. Two bytes each (`BlockId`, u16), one flat color each. Add a block by adding a line in both lists.
#[repr(u16)]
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
/// A block id: 16 bits, so 65536 blocks. It was 8 bits until Dec 2026, when the 256-id ceiling blocked stairs and doors.
pub type BlockId = u16;
/// How many ids the per-id tables hold: every `BlockId` value.
pub const ID_SPACE: usize = 1 << 16;
/// Words of a one-bit-per-id set: `ID_SPACE / 64`.
pub const ID_WORDS: usize = ID_SPACE / 64;

pub const AIR: BlockId = 0;
/// Glass block id, for the mesher's hot loop.
pub const GLASS: BlockId = Block::Glass as BlockId;

#[inline]
fn bit_of(b: BlockId) -> (usize, u64) {
    ((b >> 6) as usize, 1u64 << (b & 63))
}

/// Blocks drawn by the prop layer instead of as cubes: a game's walk-through plants. The mesher treats them as air
/// (no faces, nothing hidden behind them) and the body walks through them; the app draws each as a sprite in its cell.
/// The game marks them once at start (`mark_prop_block`). Nothing is marked by default, so the engine alone behaves as
/// before.
static PROP_BLOCKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Marks block `b` as drawn by the prop layer (see `PROP_BLOCKS`). Air cannot be marked.
pub fn mark_prop_block(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        PROP_BLOCKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Every mark at once, one bit per block id, for a loop that checks many cells.
pub fn prop_block_marks() -> [u64; ID_WORDS] {
    std::array::from_fn(|i| PROP_BLOCKS[i].load(std::sync::atomic::Ordering::Relaxed))
}

/// Blocks the body climbs while it stands in them (a ladder). A bit per block id, like `PROP_BLOCKS`; nothing is marked
/// by default, so the engine alone never climbs.
static CLIMB_BLOCKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Marks block `b` as one the body climbs in (see `CLIMB_BLOCKS`). Air cannot be marked.
pub fn mark_climb_block(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        CLIMB_BLOCKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether the body climbs in block `b` (a ladder).
#[inline]
pub fn is_climb_block(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    CLIMB_BLOCKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

/// Whether block `b` is drawn by the prop layer rather than as a cube.
#[inline]
pub fn is_prop_block(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    PROP_BLOCKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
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
    pub base: BlockId,
    pub half: SlabHalf,
    pub lo: u8,
    pub hi: u8,
}

/// One word per block id: bit 0 marked, bits 1-5 `lo`, bits 6-10 `hi`, bits 16-31 `base`. 0 when not a slab.
static SLABS: [std::sync::atomic::AtomicU64; ID_SPACE] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_SPACE];

/// Marks `id` as a cut block of block `base` filling the span `lo..hi` (sixteenths) of its cell. It collides as that
/// span (`mark_collider`). Air cannot be marked. Returns nothing; an out-of-range span is ignored.
pub fn mark_span_block(id: BlockId, base: BlockId, lo: u8, hi: u8) {
    if id == AIR || lo >= hi || hi > SPAN_FULL {
        return;
    }
    SLABS[id as usize].store(
        1 | u64::from(lo) << 1 | u64::from(hi) << 6 | u64::from(base) << 16,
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
pub fn mark_slab_block(id: BlockId, base: BlockId, half: SlabHalf) {
    match half {
        SlabHalf::Bottom => mark_span_block(id, base, 0, 8),
        SlabHalf::Top => mark_span_block(id, base, 8, 16),
    }
}

/// Marks `id` as a full cell of block `base` with its top shaved to `top` sixteenths (tilled dirt is 15).
pub fn mark_shaved_block(id: BlockId, base: BlockId, top: u8) {
    mark_span_block(id, base, 0, top);
}

/// The slab facts of block `b`, or `None` when it is not a slab (nor a shaved block).
#[inline]
pub fn slab_info(b: BlockId) -> Option<SlabInfo> {
    let w = SLABS[b as usize].load(std::sync::atomic::Ordering::Relaxed);
    (w & 1 != 0).then(|| {
        let lo = ((w >> 1) & 31) as u8;
        let hi = ((w >> 6) & 31) as u8;
        SlabInfo {
            base: (w >> 16) as BlockId,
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
pub fn is_slab(b: BlockId) -> bool {
    SLABS[b as usize].load(std::sync::atomic::Ordering::Relaxed) & 1 != 0
}

/// The block whose art, colour and season `b` is drawn with: its base when it is a slab, else itself.
#[inline]
pub fn look_of(b: BlockId) -> BlockId {
    slab_info(b).map_or(b, |s| s.base)
}

/// Collision boxes of blocks that do not fill their cell (slabs, fences): `[min x, min y, min z, max x, max y, max z]`
/// in block units from the cell corner. A box may reach up to 2 high; the part above 1 spills into the cell above
/// (`player` reads it from the cell below), so a fence is a barrier the body cannot step over.
static COLLIDER_MARKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];
static COLLIDER_BOXES: std::sync::RwLock<[[f32; 6]; ID_SPACE]> =
    std::sync::RwLock::new([[0.0; 6]; ID_SPACE]);
static TALL_COLLIDERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Most collision boxes one cell can have from a shape rule (a stair with an inner corner has three).
pub const MAX_BOXES: usize = 8;

/// The collision boxes of one cell, from a shape rule: `n` of the `MAX_BOXES` are used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boxes {
    pub boxes: [[f32; 6]; MAX_BOXES],
    pub n: usize,
}

/// A shape rule: the boxes of a block whose shape depends on its neighbours. `near(dx, dy, dz)` gives the id of the
/// block at that offset from the cell. Returns `None` for a block the rule does not cover. The game sets one rule
/// (`set_shape_rule`) and marks its blocks (`mark_shaped`); the engine does not know what the blocks are.
impl Boxes {
    /// The boxes in use.
    pub fn list(&self) -> &[[f32; 6]] {
        &self.boxes[..self.n]
    }
}

pub type ShapeRule = fn(BlockId, &mut dyn FnMut(i32, i32, i32) -> BlockId) -> Option<Boxes>;

static SHAPED_MARKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];
static SHAPE_RULES: std::sync::RwLock<Vec<ShapeRule>> = std::sync::RwLock::new(Vec::new());
static TRANSLUCENT_MARKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Adds a shape rule. Each rule is asked in turn for the blocks it covers (`shaped_boxes`), so a game can register
/// several (stairs, panes) and none replaces another.
pub fn set_shape_rule(rule: ShapeRule) {
    SHAPE_RULES.write().unwrap().push(rule);
}

/// Marks `b` as translucent: its shaped faces go to the glass pass (`Mesh::shaped_glass`) and are drawn see-through.
pub fn mark_translucent(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        TRANSLUCENT_MARKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether `b` is a translucent block (`mark_translucent`).
#[inline]
pub fn is_translucent(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    TRANSLUCENT_MARKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

static GLASS_MARKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Marks `b` as a glass cube: the mesher gives it the glass class (see-through, drawn by the glass pass, faces
/// between glass cubes hidden), as it does for the built-in `GLASS`. A game's stained glass is marked this way.
pub fn mark_glass(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        GLASS_MARKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether `b` is a glass cube: the built-in `GLASS`, or a block marked with `mark_glass`.
#[inline]
pub fn is_glass(b: BlockId) -> bool {
    b == GLASS || {
        let (w, m) = bit_of(b);
        GLASS_MARKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
    }
}

static UNDRAWN_SHAPE_MARKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Marks `b` as a shaped block whose boxes are for collision only: the mesher draws no faces for it, because the
/// game draws it in the prop layer (a grate of fine-voxel bars that joins its neighbours). Mark it `mark_shaped` too.
pub fn mark_undrawn_shape(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        UNDRAWN_SHAPE_MARKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether `b`'s shape is for collision only (`mark_undrawn_shape`).
#[inline]
pub fn is_undrawn_shape(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    UNDRAWN_SHAPE_MARKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

/// Marks `b` as a block whose collision comes from the shape rule, not from its one box.
pub fn mark_shaped(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        SHAPED_MARKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The boxes of block `b` from the shape rule, when it is a shaped block and the rule covers it.
#[inline]
/// Whether `b` is a shaped block (`mark_shaped`): its collision comes from a shape rule, from its neighbours.
pub fn is_shaped(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    SHAPED_MARKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

pub fn shaped_boxes(b: BlockId, near: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> Option<Boxes> {
    let (w, m) = bit_of(b);
    if SHAPED_MARKS[w].load(std::sync::atomic::Ordering::Relaxed) & m == 0 {
        return None;
    }
    let rules = SHAPE_RULES.read().unwrap();
    rules.iter().find_map(|rule| rule(b, near))
}

/// Whether any collider reaches above its cell (so a lookup must read the cell below too).
#[inline]
pub fn has_tall_colliders() -> bool {
    TALL_COLLIDERS.load(std::sync::atomic::Ordering::Relaxed)
}

static AIM_BOXES: std::sync::RwLock<Vec<(BlockId, [f32; 6])>> = std::sync::RwLock::new(Vec::new());
static ANY_AIM_BOX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Gives block `b` an aim box smaller than its cell (`[min x, min y, min z, max x, max y, max z]` in block units from
/// the cell's corner): the aim hits only that box and a ray through the rest of the cell goes on. For a plant that
/// is not a model state (a young crop is low, so a swing passes over it). Air cannot be marked. A second mark of the
/// same block replaces the first.
pub fn mark_aim_box(b: BlockId, bounds: [f32; 6]) {
    if b == AIR {
        return;
    }
    let mut boxes = AIM_BOXES.write().unwrap();
    match boxes.iter_mut().find(|(id, _)| *id == b) {
        Some(e) => e.1 = bounds,
        None => boxes.push((b, bounds)),
    }
    ANY_AIM_BOX.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// The aim box of `b`, when it has one (`mark_aim_box`). One relaxed load when no block is marked.
#[inline]
pub fn aim_box(b: BlockId) -> Option<[f32; 6]> {
    if !ANY_AIM_BOX.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    AIM_BOXES
        .read()
        .unwrap()
        .iter()
        .find(|(id, _)| *id == b)
        .map(|e| e.1)
}

/// Gives block `b` a collision box smaller (or taller) than its cell. Air cannot be marked.
pub fn mark_collider(b: BlockId, bounds: [f32; 6]) {
    if b == AIR {
        return;
    }
    COLLIDER_BOXES.write().unwrap()[b as usize] = bounds;
    if bounds[4] > 1.0 {
        TALL_COLLIDERS.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let (w, m) = bit_of(b);
    COLLIDER_MARKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
}

static SOFT_MARKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];
static ANY_SOFT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Marks a collider as soft: it blocks the body, except while the body is already inside it (a door that shut on the
/// player), so nobody is trapped or shoved by it. Mark the block with `mark_collider` too.
pub fn mark_soft_collider(b: BlockId) {
    let (w, m) = bit_of(b);
    SOFT_MARKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    ANY_SOFT.store(true, std::sync::atomic::Ordering::Relaxed);
}

#[inline]
pub fn is_soft_collider(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    SOFT_MARKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

#[inline]
pub fn has_soft_colliders() -> bool {
    ANY_SOFT.load(std::sync::atomic::Ordering::Relaxed)
}

static HELD_PROPS: std::sync::RwLock<Vec<[i32; 3]>> = std::sync::RwLock::new(Vec::new());
static ANY_HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Holds back the prop drawn at `cell` (the block stays; the mesher just leaves its prop out) while something else
/// draws it moving. Release it with `release_prop`, and re-mesh the chunk after each.
pub fn hold_prop(cell: [i32; 3]) {
    let mut v = HELD_PROPS.write().unwrap();
    if !v.contains(&cell) {
        v.push(cell);
    }
    ANY_HELD.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn release_prop(cell: [i32; 3]) {
    let mut v = HELD_PROPS.write().unwrap();
    v.retain(|c| *c != cell);
    ANY_HELD.store(!v.is_empty(), std::sync::atomic::Ordering::Relaxed);
}

/// Whether the prop at the cell is held back. One atomic read when nothing is held.
#[inline]
pub fn prop_held(x: i32, y: i32, z: i32) -> bool {
    ANY_HELD.load(std::sync::atomic::Ordering::Relaxed)
        && HELD_PROPS.read().unwrap().contains(&[x, y, z])
}

/// The collision box of block `b`, when it has one of its own. A block with none collides as a whole cell if it is
/// solid (the body's own rule), and not at all otherwise.
#[inline]
pub fn collider(b: BlockId) -> Option<[f32; 6]> {
    let (w, m) = bit_of(b);
    if COLLIDER_MARKS[w].load(std::sync::atomic::Ordering::Relaxed) & m == 0 {
        return None;
    }
    Some(COLLIDER_BOXES.read().unwrap()[b as usize])
}

/// Blocks that give off light. A bit per block id, like `PROP_BLOCKS`, set whenever a block's level in
/// `LIGHT_LEVELS` is above zero. The lantern of the world's original palette is marked from the start, so the engine
/// alone behaves as before; a game sets the rest with `mark_light` (each state of a lantern model is its own id).
static LAMP_BLOCKS: [std::sync::atomic::AtomicU64; ID_WORDS] = {
    let mut w = [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];
    w[(Block::Lantern as usize) >> 6] =
        std::sync::atomic::AtomicU64::new(1 << (Block::Lantern as u64 & 63));
    w
};

/// The brightest light level a block can give off (the light module's `LIGHT_MAX` is this value).
pub const MAX_LIGHT_LEVEL: u8 = 15;
/// The level the lantern gives off (the light module's `EMIT_LANTERN` is this value).
pub const LANTERN_LIGHT_LEVEL: u8 = 14;

/// The light level each block id gives off, 0 (none) to `MAX_LIGHT_LEVEL`. One byte per id.
static LIGHT_LEVELS: [std::sync::atomic::AtomicU8; ID_SPACE] = {
    let mut l = [const { std::sync::atomic::AtomicU8::new(0) }; ID_SPACE];
    l[Block::Lantern as usize] = std::sync::atomic::AtomicU8::new(LANTERN_LIGHT_LEVEL);
    l
};

/// Makes block `b` give off light at `level` (clamped to `MAX_LIGHT_LEVEL`; 0 makes it dark again). This is the one
/// way to register a light source: lanterns, torches, candles (one id per count and lit state), glowing blocks.
/// The baked block light (the light module's flood fill) reads it, so any number of sources light the world, walls stop them, and
/// sources close together settle at the brightest one instead of adding up. Air cannot be marked.
pub fn mark_light(b: BlockId, level: u8) {
    if b == AIR {
        return;
    }
    let level = level.min(MAX_LIGHT_LEVEL);
    LIGHT_LEVELS[b as usize].store(level, std::sync::atomic::Ordering::Relaxed);
    let (w, m) = bit_of(b);
    if level > 0 {
        LAMP_BLOCKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    } else {
        LAMP_BLOCKS[w].fetch_and(!m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Marks block `b` as a light source at the lantern's level (`LANTERN_LIGHT_LEVEL`). Kept for callers that predate
/// `mark_light`.
pub fn mark_lamp_block(b: BlockId) {
    mark_light(b, LANTERN_LIGHT_LEVEL);
}

/// The light level block `b` gives off, 0 for none.
#[inline]
pub fn light_level(b: BlockId) -> u8 {
    LIGHT_LEVELS[b as usize].load(std::sync::atomic::Ordering::Relaxed)
}

/// Every lamp mark at once, one bit per block id, for a loop that checks many cells.
pub fn lamp_marks() -> [u64; ID_WORDS] {
    std::array::from_fn(|i| LAMP_BLOCKS[i].load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether block `b` is a light source.
#[inline]
pub fn is_lamp(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    LAMP_BLOCKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

/// Leaf blocks: drawn as a cutout (holes in the canopy) rather than as opaque cubes. The built-in foliage, plus any
/// block the game marked as a leaf (`mark_leaf_block`).
#[inline]
pub fn is_leaf(b: BlockId) -> bool {
    (Block::Leaf as BlockId..=Block::GoldLeaf as BlockId).contains(&b)
        || b == Block::Palm as BlockId
        || (Block::LeafMeadow as BlockId..=Block::LeafPineLight as BlockId).contains(&b)
        || {
            let (w, m) = bit_of(b);
            LEAF_BLOCKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
        }
}

static SEASONAL_BLOCKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Marks a game block whose colour follows the seasons, as the grass and the oak leaves do.
pub fn mark_seasonal_block(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        SEASONAL_BLOCKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether the game marked the block as following the seasons (`mark_seasonal_block`).
#[inline]
pub fn is_seasonal_marked(b: BlockId) -> bool {
    let (w, m) = bit_of(b);
    SEASONAL_BLOCKS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

static LEAF_BLOCKS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Marks a game block as tree foliage, so it is meshed and drawn like the built-in leaves (cutout, cards, wind). Called
/// once at start, before any chunk is meshed. Air cannot be marked.
pub fn mark_leaf_block(b: BlockId) {
    if b != AIR {
        let (w, m) = bit_of(b);
        LEAF_BLOCKS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Blocks of a tree for the world map: its foliage and its trunk. Both are drawn without a wall under them, so a
/// tall tree reads as a canopy on open ground rather than a column of blocks running down to the ground.
#[inline]
pub fn is_tree(b: BlockId) -> bool {
    let b = unvariant(b);
    let (w, m) = bit_of(b);
    is_leaf(b)
        || b == Block::Trunk as BlockId
        || TREE_WOODS[w].load(std::sync::atomic::Ordering::Relaxed) & m != 0
}

static TREE_WOODS: [std::sync::atomic::AtomicU64; ID_WORDS] =
    [const { std::sync::atomic::AtomicU64::new(0) }; ID_WORDS];

/// Marks a wood block a tree can grow as (`tree::set_wood_id`), so the world map treats it like a trunk.
pub fn mark_tree_wood(id: BlockId) {
    let (w, m) = bit_of(id);
    TREE_WOODS[w].fetch_or(m, std::sync::atomic::Ordering::Relaxed);
}

/// First id of flowing water. Ids `FLOW_BASE` to `FLOW_BASE + FLOW_LEVELS - 1` are flowing water of amount 1 to 8
/// (amount 8 is a full block that is not a source). They come after the ids the block tables already use (72 of them),
/// so no existing id moves. `Block::Water` is the source: it never runs out and never drains.
/// The block table must hold one definition per flow id, named `flowing_water_<amount>`. A test in the game crate checks it.
pub const FLOW_BASE: BlockId = 72;
/// How many amounts of flowing water there are. Amount 8 fills a block; a surface at amount `a` sits at `a / 8` up.
pub const FLOW_LEVELS: u8 = 8;

/// Whether `b` is any water: the source or a flowing amount. Engine code checks water with this, never `== Water`.
#[inline]
pub fn is_water(b: BlockId) -> bool {
    b == Block::Water as BlockId || is_flow(b)
}

/// Whether `b` is flowing water (not the source).
#[inline]
pub fn is_flow(b: BlockId) -> bool {
    (FLOW_BASE..FLOW_BASE + BlockId::from(FLOW_LEVELS)).contains(&b)
}

/// The flowing-water id for amount `a` (1 to 8), or `None` outside that range.
#[inline]
pub fn flow_block(a: u8) -> Option<BlockId> {
    (1..=FLOW_LEVELS)
        .contains(&a)
        .then(|| FLOW_BASE + BlockId::from(a) - 1)
}

/// The amount of flowing water in `b` (1 to 8), or `None` when `b` is not flowing water.
#[inline]
pub fn flow_amount(b: BlockId) -> Option<u8> {
    is_flow(b).then(|| (b - FLOW_BASE + 1) as u8)
}

/// Height of the water surface above the bottom of its cell, in blocks. The source and any full cell are 1.0.
/// Air and solid blocks are not water and have no surface, so the caller checks `is_water` first.
#[inline]
pub fn water_surface(b: BlockId) -> f32 {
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
static AXIS_OF: [std::sync::atomic::AtomicU32; ID_SPACE] =
    [const { std::sync::atomic::AtomicU32::new(0) }; ID_SPACE];
/// The variant ids of each base block: `[base * 2]` is its `X` variant and `[base * 2 + 1]` its `Z` variant, 0 when
/// it has none.
static AXIS_VARIANTS: [std::sync::atomic::AtomicU16; ID_SPACE * 2] =
    [const { std::sync::atomic::AtomicU16::new(0) }; ID_SPACE * 2];

/// Marks `id` as the `axis` variant of block `base`: the same block, lying along `axis`. `Axis::Y` marks nothing (the
/// base is already upright). Air cannot be marked.
pub fn mark_axis_block(id: BlockId, base: BlockId, axis: Axis) {
    let (code, slot) = match axis {
        Axis::X => (1u32, 0usize),
        Axis::Z => (2u32, 1usize),
        Axis::Y => return,
    };
    if id == AIR || base == AIR {
        return;
    }
    AXIS_OF[id as usize].store(
        1 | code << 1 | u32::from(base) << 8,
        std::sync::atomic::Ordering::Relaxed,
    );
    AXIS_VARIANTS[base as usize * 2 + slot].store(id, std::sync::atomic::Ordering::Relaxed);
}

/// The base block and axis of `b` when it is an axis variant, else `None`.
#[inline]
pub fn axis_info(b: BlockId) -> Option<(BlockId, Axis)> {
    let w = AXIS_OF[b as usize].load(std::sync::atomic::Ordering::Relaxed);
    (w & 1 != 0).then(|| {
        let axis = if (w >> 1) & 3 == 1 { Axis::X } else { Axis::Z };
        ((w >> 8) as BlockId, axis)
    })
}

/// The grain code the block shader reads: 0 for a block with no axis, 1 when it lies along x, 2 along z.
#[inline]
pub fn grain_code(b: BlockId) -> u8 {
    let w = AXIS_OF[b as usize].load(std::sync::atomic::Ordering::Relaxed);
    if w & 1 != 0 {
        ((w >> 1) & 3) as u8
    } else {
        0
    }
}

/// The variant of block `base` that lies along `axis`, or `None` when `base` has no such variant (or `axis` is `Y`).
#[inline]
pub fn axis_variant(base: BlockId, axis: Axis) -> Option<BlockId> {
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
pub fn oriented(base: BlockId, normal: [i32; 3]) -> BlockId {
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
pub fn unvariant(b: BlockId) -> BlockId {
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
    fn ids_past_the_old_byte_ceiling_work() {
        // The id space is 16 bits: an id of 300 or more marks and reads like any other.
        mark_axis_block(4000, 3999, Axis::X);
        mark_prop_block(60000);
        mark_lamp_block(60001);
        assert_eq!(axis_info(4000), Some((3999, Axis::X)));
        assert!(is_prop_block(60000));
        assert!(is_lamp(60001));
        assert_eq!(light_level(60001), LANTERN_LIGHT_LEVEL);
        assert!(!is_prop_block(60001));
    }

    #[test]
    fn a_light_level_marks_and_unmarks_the_source() {
        mark_light(61000, 6);
        assert!(is_lamp(61000));
        assert_eq!(light_level(61000), 6);
        mark_light(61000, 99);
        assert_eq!(light_level(61000), MAX_LIGHT_LEVEL, "clamped");
        mark_light(61000, 0);
        assert!(!is_lamp(61000));
        assert_eq!(light_level(61000), 0);
        assert_eq!(light_level(Block::Lantern as BlockId), LANTERN_LIGHT_LEVEL);
        mark_light(AIR, 9);
        assert_eq!(light_level(AIR), 0, "air never glows");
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
