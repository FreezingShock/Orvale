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

/// Leaf blocks: drawn as a cutout (holes in the canopy) rather than as opaque cubes.
#[inline]
pub fn is_leaf(b: u8) -> bool {
    (Block::Leaf as u8..=Block::GoldLeaf as u8).contains(&b)
        || b == Block::Palm as u8
        || (Block::LeafMeadow as u8..=Block::LeafPineLight as u8).contains(&b)
}
