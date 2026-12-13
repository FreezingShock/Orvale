//! Meshing a batch on several threads from one prepared world must give exactly the meshes that meshing each
//! chunk in turn gives. Checked with player edits, on a world that keeps everything in memory, on a world that
//! prepares and then reads on several threads, and on a world with a budget so small that nothing it prepares
//! stays in memory.
use terrane_core::block::BlockId;
use terrane_core::{lod, mesh::Mesh, par::par_map, world::World, ChunkPos};

const SEED: u64 = 7;
const BIG: usize = 1 << 28;
const BATCH: usize = 32;

/// The chunks of a small view around the origin, from the same selection the app uses.
fn view() -> Vec<ChunkPos> {
    lod::select((0, 64, 0), 3, 3)
}

/// The same edits in every world: a few breaks and placements in level-0 chunks inside the view.
fn edit(world: &mut World) {
    for (x, y, z, b) in [
        (3, 50, 3, 0 as BlockId),
        (40, 50, 40, 4),
        (-9, 48, 12, 0),
        (-33, 60, 5, 4),
        (70, 52, -20, 0),
    ] {
        world.set_block(x, y, z, b);
    }
}

fn same(a: &Mesh, b: &Mesh) -> bool {
    a.quads == b.quads
        && a.cutout == b.cutout
        && a.inner == b.inner
        && a.glass == b.glass
        && a.faces == b.faces
        && a.water == b.water
        && a.water_corners == b.water_corners
        && a.water_depths == b.water_depths
        && a.water_ramps == b.water_ramps
        && a.water_falls == b.water_falls
}

/// Each chunk of the view meshed one at a time with `mesh_seams`: the reference every other path must match.
fn reference(seed: u64, budget: usize) -> Vec<Mesh> {
    let sel = view();
    let drawn: std::collections::HashSet<ChunkPos> = sel.iter().copied().collect();
    let mut world = World::new(seed, budget, None);
    edit(&mut world);
    sel.iter()
        .map(|&p| world.mesh_seams(p, lod::open_faces(&drawn, p)))
        .collect()
}

/// The same chunks in batches, as the app's world thread does: prepare the batch's reads on `threads`, then
/// mesh the batch in parallel from the shared view.
fn batched(seed: u64, budget: usize, threads: usize) -> Vec<Mesh> {
    let sel = view();
    let drawn: std::collections::HashSet<ChunkPos> = sel.iter().copied().collect();
    let mut world = World::new(seed, budget, None);
    edit(&mut world);
    let mut out = Vec::new();
    for batch in sel.chunks(BATCH) {
        let jobs: Vec<(ChunkPos, [bool; 6])> = batch
            .iter()
            .map(|&p| (p, lod::open_faces(&drawn, p)))
            .collect();
        let reads: Vec<ChunkPos> = jobs
            .iter()
            .flat_map(|&(p, open)| World::padding_positions(p, open))
            .collect();
        world.prepare(&reads, threads);
        let shared = world.shared();
        out.extend(par_map(&jobs, threads, |&(p, open)| shared.mesh(p, open)));
    }
    out
}

fn assert_same(want: &[Mesh], got: &[Mesh], what: &str) {
    assert_eq!(want.len(), got.len(), "{what}: chunk count");
    let bad: Vec<usize> = (0..want.len())
        .filter(|&i| !same(&want[i], &got[i]))
        .collect();
    assert!(
        bad.is_empty(),
        "{what}: {} chunks differ, first {:?}",
        bad.len(),
        bad.first()
    );
}

#[test]
fn prepared_threads_match_one_chunk_at_a_time() {
    let want = reference(SEED, BIG);
    assert_same(&want, &batched(SEED, BIG, 1), "one thread");
    assert_same(&want, &batched(SEED, BIG, 4), "four threads");
}

#[test]
fn a_world_too_small_to_keep_its_chunks_still_matches() {
    // Nothing prepared stays in memory, so every shared read makes its chunk again, with the same edits.
    let want = reference(SEED, BIG);
    assert_same(&want, &batched(SEED, 1, 3), "tiny budget");
}

#[test]
fn edits_are_in_the_prepared_chunk() {
    // The block placed at (40, 50, 40) lies in chunk (1, 1, 1) at local cell (8, 18, 8).
    let mut world = World::new(SEED, BIG, None);
    edit(&mut world);
    let p = ChunkPos::new(0, 1, 1, 1);
    world.prepare(&[p], 2);
    let shared = world.shared();
    let dense = shared.chunk(p).to_dense();
    let cell = terrane_core::chunk::idx(8, 18, 8);
    assert_eq!(
        dense[cell], 4,
        "the prepared chunk holds the player's block"
    );
}
