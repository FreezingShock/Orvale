//! Builds the meshes of a batch of chunks on several threads. The world thread first prepares every chunk the
//! batch reads (saved edits, the disk cache, generation: `World::prepare`). Then each chunk is meshed, expanded
//! and packed on its own thread, against the same shared world. Results come back in the batch's order.
use crate::mesh::{expand, lamp_points, Vertex};
use crate::pool::Ranges;
use crate::{player, water};
use std::sync::OnceLock;
use terrane_core::{
    block::AIR,
    chunk::{idx, Chunk},
    fine::Prop,
    par::par_map,
    seabed,
    world::{Shared, World},
    ChunkPos, CS,
};

/// Fewest chunks in one batch. The world thread handles its commands between batches, so a batch is the
/// most a break or a camera move can wait for.
const MIN_BATCH: usize = 32;

/// Chunks per thread in one batch. Keeps every thread busy when the thread count grows.
const PER_THREAD: usize = 8;

/// Most threads the batch uses, unless `TERRANE_MESH_THREADS` says otherwise.
const MAX_THREADS: usize = 16;

/// Chunks in one batch for `threads` threads: at least `MIN_BATCH`, and `PER_THREAD` for each thread.
pub(crate) fn batch_size(threads: usize) -> usize {
    (threads * PER_THREAD).max(MIN_BATCH)
}

/// One finished chunk, ready to send to the render side.
pub(crate) struct Built {
    pub(crate) pos: ChunkPos,
    /// The faces the mesh was made with (see `lod::open_faces`).
    pub(crate) open: [bool; 6],
    pub(crate) verts: Vec<Vertex>,
    pub(crate) ranges: Ranges,
    pub(crate) extra: water::Extra,
    /// World positions of the chunk's lanterns (finest level only).
    pub(crate) lamps: Vec<[f32; 3]>,
    /// Finest chunks only: the solid and water bits, for the player's collision.
    pub(crate) bits: Option<Box<player::Bits>>,
    /// Finest chunks only: the ground plants, from `orvale::placement` checked against the chunk's blocks.
    pub(crate) props: Option<Vec<Prop>>,
}

/// Threads for a batch: the logical cores less two, between one and `MAX_THREADS`. The environment variable
/// `TERRANE_MESH_THREADS` (a number of at least one) replaces that choice, for measuring.
pub(crate) fn threads() -> usize {
    if let Some(n) = std::env::var("TERRANE_MESH_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n >= 1)
    {
        return n;
    }
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    cores.saturating_sub(2).clamp(1, MAX_THREADS)
}

/// Prepares and meshes `jobs` (a chunk and its open faces), using up to `threads` threads.
pub(crate) fn build(
    world: &mut World,
    jobs: &[(ChunkPos, [bool; 6])],
    leaf: u8,
    threads: usize,
) -> Vec<Built> {
    let reads: Vec<ChunkPos> = jobs
        .iter()
        .flat_map(|&(p, open)| World::padding_positions(p, open))
        .collect();
    world.prepare(&reads, threads);
    let shared = world.shared();
    par_map(jobs, threads, |&(pos, open)| {
        build_one(&shared, pos, open, leaf)
    })
}

fn build_one(world: &Shared, pos: ChunkPos, open: [bool; 6], leaf: u8) -> Built {
    let mesh = world.mesh(pos, open);
    let extra = water::Extra {
        water: water::water_vertices(pos, &mesh.water, &mesh.water_corners, &mesh.water_depths),
        props: water::prop_vertices(&seabed::props(world.gen(), pos)),
        glass: crate::glass::vertices(pos, &mesh.glass),
    };
    let (verts, ranges) = expand(pos, &mesh, world.gen(), leaf, orvale::blocks::color);
    let lamps = lamp_points(pos, &mesh.lamps);
    let (bits, props) = if pos.lod == 0 {
        let chunk = world.chunk(pos);
        let props = ground_props(world, pos, &chunk);
        (Some(player::Bits::from_chunk(&chunk)), Some(props))
    } else {
        (None, None)
    };
    Built {
        pos,
        open,
        verts,
        ranges,
        extra,
        lamps,
        bits,
        props,
    }
}

/// The sprite ids, built once and shared by the mesher threads.
fn sprites() -> &'static orvale::placement::SpriteIndex {
    static INDEX: OnceLock<orvale::placement::SpriteIndex> = OnceLock::new();
    INDEX.get_or_init(orvale::placement::SpriteIndex::new)
}

/// The ground plants of one finest chunk: `orvale::placement` picks them from the generator's level-0 columns,
/// then each one is checked against the blocks, so a plant whose cell was built on, or whose ground was dug away,
/// is dropped. A plant on the chunk's lowest layer is not checked against the chunk below (that would read it).
fn ground_props(world: &Shared, p: ChunkPos, chunk: &Chunk) -> Vec<Prop> {
    let cs = CS as i32;
    let gen = world.gen();
    let cols = gen.columns(0, p.x, p.z);
    let (y0, y1) = (p.y * cs, p.y * cs + cs);
    let plan = &gen.terrain.plan;
    let mut props =
        orvale::placement::chunk_props(plan.seed, plan, p.x, p.z, &cols, y0, y1, sprites());
    props.retain(|pr| {
        let (lx, ly, lz) = (
            (pr.x - p.x * cs) as usize,
            (pr.y - y0) as usize,
            (pr.z - p.z * cs) as usize,
        );
        let at = |y: usize| chunk.get(idx(lx, y, lz));
        at(ly) == AIR && (ly == 0 || at(ly - 1) != AIR)
    });
    props
}
