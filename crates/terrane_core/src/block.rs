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
    OliveGrass,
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
    is_leaf(b) || b == Block::Trunk as u8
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
