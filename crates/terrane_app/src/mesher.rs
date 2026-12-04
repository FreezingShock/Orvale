//! Builds the meshes of a batch of chunks on several threads. The world thread first prepares every chunk the
//! batch reads (saved edits, the disk cache, generation: `World::prepare`). Then each chunk is meshed, expanded
//! and packed on its own thread, against the same shared world. Results come back in the batch's order.
use crate::mesh::{expand, Vertex};
use crate::pool::Ranges;
use crate::{player, water};
use terrane_core::{
    par::par_map,
    seabed,
    world::{Shared, World},
    ChunkPos,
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
    /// Finest chunks only: the solid and water bits, for the player's collision.
    pub(crate) bits: Option<Box<player::Bits>>,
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
    };
    let (verts, ranges) = expand(pos, &mesh, world.gen(), leaf);
    let bits = (pos.lod == 0).then(|| player::Bits::from_chunk(&world.chunk(pos)));
    Built {
        pos,
        open,
        verts,
        ranges,
        extra,
        bits,
    }
}
