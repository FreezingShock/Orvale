//! The spawn landmark's content, supplied from outside the engine. The engine knows where the spawn plaza is and how
//! its ground is flattened (`plan`, `gen`, `terrain`). What the plaza is built from (its buildings, paths and
//! lanterns) is game content and lives in the game crate, which passes it in through `WorldPlan::with_spawn`.
//!
//! A `WorldPlan` made with `WorldPlan::new` uses `NO_SPAWN`: the plaza ground with nothing built on it. That is
//! what the engine's own tests and tools see. Anything that shows the game's world must use `with_spawn`.
use crate::block::BlockId;
use crate::{
    block::Block,
    fine::Prop,
    plan::WorldPlan,
    terrain::{Biome, Column},
    ChunkPos,
};

/// What the spawn plaza draws above its ground. Every method is a pure function of its arguments, so the content
/// keeps generation independent of load order (see `gen`).
pub trait SpawnContent: Sync {
    /// The highest block above the plaza ground that the content draws. Nothing is drawn above it.
    fn height(&self) -> i32;
    /// The block at an offset from spawn, `dy` up from the plaza ground, or None where the content leaves it alone.
    fn block(&self, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<Block>;
    /// A state block (a model such as a wall lantern, see `model`) at an offset from spawn, or None. It is a block id,
    /// because state blocks are not in the legacy `Block` list, and it wins over `block` for the same cell. A
    /// structure uses `model::Attach` and `Attach::support_cell` to put one against the wall it stands on, and must
    /// leave that wall block in place: `block` and this method together describe the whole structure. The default
    /// has none.
    fn state_block(&self, _dx: i32, _dy: i32, _dz: i32, _seed: u64) -> Option<BlockId> {
        None
    }
    /// How far from the plaza's centre (blocks, horizontal) this content places blocks. The landmark pass covers the
    /// landmark's own radius even when this is smaller.
    fn reach(&self) -> f32 {
        0.0
    }
    /// The top block of a column at an offset from spawn, or None where the content leaves the ground alone.
    fn surface(&self, dx: i32, dz: i32, seed: u64) -> Option<Block>;
    /// The same as `surface`, for the spawn plaza in biome `biome`. Content themes its ground per biome here.
    /// The default ignores the biome, so a biome without its own blocks keeps the plain plaza.
    fn surface_in(&self, _biome: Biome, dx: i32, dz: i32, seed: u64) -> Option<Block> {
        self.surface(dx, dz, seed)
    }
    /// The bearings (radians, `atan2(dz, dx)` from the plaza centre) where world trails cross a circle of
    /// `APPROACH_RADIUS` blocks round the plaza, in increasing order. `WorldPlan::with_spawn` calls it once, before any
    /// block is asked for, so the content can lay a gate and a road where each trail arrives. Pure in `seed`: the
    /// same seed always gets the same bearings. The default ignores them.
    fn approaches(&self, _seed: u64, _bearings: &[f32]) {}
    /// The ids of the game's terrain blocks (forest floor, coarse dirt, granite, andesite, slate). The engine places
    /// them where the ground and rock rules say; a zero id means the game has none, and the plain blocks stay.
    fn palette(&self) -> Palette {
        Palette::NONE
    }
    /// The content's own source text. It is hashed into the generated-chunk cache's version, so changing the
    /// content clears the cache. Content with no source returns an empty string.
    fn source(&self) -> &'static str;
}

/// A trail material other than the plain path: what shows on the trail's flat columns (`top`, 0 keeps the path
/// block), its half-height block and its bottom stairs (south, north, east, west). A zero `slab` means none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathKit {
    pub top: BlockId,
    pub slab: BlockId,
    pub stairs: [BlockId; 4],
}

impl PathKit {
    pub const NONE: PathKit = PathKit {
        top: 0,
        slab: 0,
        stairs: [0; 4],
    };
}

/// The game's terrain block ids, read by the generator. Ids, not names: the engine never names a game block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub forest_floor: BlockId,
    pub coarse_dirt: BlockId,
    pub granite: BlockId,
    pub andesite: BlockId,
    pub slate: BlockId,
    pub diorite: BlockId,
    pub calcite: BlockId,
    /// The path's half-height block: a path column half a block above the whole block below shows this on its top.
    /// 0: none, and the path climbs in whole blocks only.
    pub path_slab: BlockId,
    /// The path's bottom stairs, facing (the low front) south, north, east, west: placed on a path slab where the
    /// trail climbs along one axis. All 0: none.
    pub path_stairs: [BlockId; 4],
    /// Trails across desert and across high bare ground can wear their own material (a `PathKit::NONE` keeps the path).
    pub desert_path: PathKit,
    pub highland_path: PathKit,
}

impl Palette {
    /// No terrain blocks: the generator keeps grass, dirt and stone everywhere.
    pub const NONE: Palette = Palette {
        forest_floor: 0,
        coarse_dirt: 0,
        granite: 0,
        andesite: 0,
        slate: 0,
        diorite: 0,
        calcite: 0,
        path_slab: 0,
        path_stairs: [0; 4],
        desert_path: PathKit::NONE,
        highland_path: PathKit::NONE,
    };
}

/// The radius, in blocks from the plaza centre, at which `SpawnContent::approaches` measures where trails come in.
pub const APPROACH_RADIUS: f32 = 34.0;

/// The empty plaza: no buildings, no paving, no lanterns.
pub struct NoSpawn;

/// The one value of `NoSpawn`, borrowed by `WorldPlan::new`.
pub static NO_SPAWN: NoSpawn = NoSpawn;

impl SpawnContent for NoSpawn {
    fn height(&self) -> i32 {
        0
    }
    fn block(&self, _dx: i32, _dy: i32, _dz: i32, _seed: u64) -> Option<Block> {
        None
    }
    fn surface(&self, _dx: i32, _dz: i32, _seed: u64) -> Option<Block> {
        None
    }
    fn source(&self) -> &'static str {
        ""
    }
}

/// The game's ground plants (grass, flowers and similar). The engine asks for the candidates in one finest chunk, and
/// then checks each against the chunk's blocks itself (`terrane_app::mesher`). Candidates must be a pure function of the
/// seed, the plan and the columns, so the result never depends on load order (see `gen`).
pub trait PlantContent: Sync {
    /// The candidate plants of the chunk at `p`, whose columns are `cols` and whose world heights are `y0..y1`.
    fn candidates(
        &self,
        plan: &WorldPlan,
        p: ChunkPos,
        cols: &[Column],
        y0: i32,
        y1: i32,
    ) -> Vec<Prop>;
    /// The seabed's rocks and seagrass of one chunk, as prop-layer props. `seabed::props` gives their places.
    fn seabed(&self, props: &[crate::seabed::Prop]) -> Vec<Prop>;
    /// The prop drawn for a placed block that the game draws by the prop layer (`block::is_prop_block`), at the cell
    /// (`x`, `y`, `z`) of the ground column `c`. The prop must be a pure function of the plan, the cell and the block,
    /// so a placed plant looks the same however its chunk loads. `near(dx, dy, dz)` reads the block at an offset of at
    /// most one cell in each axis from (`x`, `y`, `z`), for a prop that joins its neighbours (a fence); it is the
    /// chunk's padded view, so it reads the same across a chunk border. `None` draws nothing.
    // The prop hook takes the plan, the cell, the column, the block and the neighbour reader: one argument each.
    #[allow(clippy::too_many_arguments)]
    fn placed(
        &self,
        plan: &WorldPlan,
        x: i32,
        y: i32,
        z: i32,
        c: &Column,
        block: BlockId,
        near: &dyn Fn(i32, i32, i32) -> BlockId,
    ) -> Option<Prop> {
        let _ = (plan, x, y, z, c, block, near);
        None
    }
    /// More props for the same placed block, pushed to `out`: the rails of a fence that join the post `placed`
    /// returned. Same rules as `placed`. Draws nothing by default.
    #[allow(clippy::too_many_arguments)]
    fn placed_more(
        &self,
        plan: &WorldPlan,
        x: i32,
        y: i32,
        z: i32,
        block: BlockId,
        near: &dyn Fn(i32, i32, i32) -> BlockId,
        out: &mut Vec<Prop>,
    ) {
        let _ = (plan, x, y, z, block, near, out);
    }
    /// A finest chunk was just built from `chunk`, whose lowest corner is the world cell `lo`: the game may note what
    /// stands in it (where its work blocks are). Called on a mesh worker thread. Does nothing by default.
    fn chunk_built(&self, lo: [i32; 3], chunk: &crate::chunk::Chunk) {
        let _ = (lo, chunk);
    }
}
