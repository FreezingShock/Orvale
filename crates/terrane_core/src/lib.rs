//! Terrane world core. Everything here is plain data and math: no window, no GPU.
//! The renderer (wgpu, later) only consumes the packed quads that `mesh` produces.
pub mod anim;
pub mod art;
pub mod art_paint;
pub mod bed;
pub mod blend;
pub mod block;
pub mod bounds;
pub mod cactus;
pub mod camera;
pub mod camfeel;
pub mod chamfer;
pub mod chat;
pub mod chunk;
pub(crate) mod cliffs;
pub mod color;
pub mod command;
pub mod content;
pub mod continent;
pub mod coord;
pub mod dimension;
pub mod door;
pub mod edge_outline;
pub mod edit;
pub mod entity;
pub mod fine;
pub mod flames;
pub mod fluid;
pub mod foliage;
pub mod gateway;
pub mod gen;
pub mod gencache;
pub mod ids;
pub mod landform;
pub mod light;
pub mod lod;
pub mod map;
pub mod mesh;
pub mod model;
pub mod moves;
pub mod noise;
pub mod par;
pub mod particles;
pub mod plan;
pub mod player;
pub mod png;
pub mod radial;
pub mod ray;
pub mod reeds;
pub mod region;
pub mod registry;
pub mod rivernet;
pub mod salt;
pub mod seabed;
pub mod shrubs;
pub mod sky;
pub mod spring;
pub mod swing;
pub mod terrain;
pub mod toast;
pub mod toss;
pub mod trail;
pub mod tree;
pub mod weather;
pub mod world;
pub mod zone;

/// Blocks per chunk edge. Every level of detail uses 32^3 cells; coarser levels use bigger cells.
pub const CS: usize = 32;
pub const CS3: usize = CS * CS * CS;
/// Highest block that holds water. The water surface is the top of this block, so it is SEA + 1 = 48.
/// 48 is a multiple of 16, so every level of detail up to 16 blocks per cell has an exact water surface
/// and the water does not step at a level boundary.
pub const SEA: i32 = 47;
/// The natural top of the generated world: terrain, trees and landmarks stay below this many chunks at full detail
/// (320 blocks). Players can still build higher, up to `BUILD_TOP_Y`.
pub const WORLD_CHUNKS_Y: i32 = 10;
/// The lowest block a chunk can hold. Chunks exist from `WORLD_MIN_CY` up to (not including) `WORLD_TOP_CY`
/// at full detail, so the buildable range is y = -512 to 511 (Nathan, 16 Dec 2026). Below the range is solid for
/// bodies and rays; above it is air.
pub const BUILD_MIN_Y: i32 = -512;
/// One past the highest block that can hold anything (the build ceiling).
pub const BUILD_TOP_Y: i32 = 512;
/// Lowest and one-past-highest chunk row at full detail (`BUILD_MIN_Y / CS` and `BUILD_TOP_Y / CS`).
pub const WORLD_MIN_CY: i32 = -16;
pub const WORLD_TOP_CY: i32 = 16;
/// Natural terrain fills down to this block with ordinary stone and seabed; below it, generation gives air
/// (empty chunks cost nothing). Oceans that dip under y = 0 are whole down to here.
pub const NATURAL_FLOOR_Y: i32 = -64;

/// Which chunk, at which level of detail. At `lod` L one cell is 2^L blocks wide,
/// so the chunk covers 32 * 2^L blocks per edge. x, y, z count chunks of that size.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct ChunkPos {
    pub lod: u8,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
impl ChunkPos {
    pub fn new(lod: u8, x: i32, y: i32, z: i32) -> Self {
        Self { lod, x, y, z }
    }
    pub fn cell(&self) -> i32 {
        1 << self.lod
    }
    pub fn origin(&self) -> (i32, i32, i32) {
        let s = CS as i32 * self.cell();
        (self.x * s, self.y * s, self.z * s)
    }
}
