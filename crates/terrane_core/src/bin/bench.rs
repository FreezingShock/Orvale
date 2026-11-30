//! Times the world core on this machine: generating and meshing the chunks in view.
//! Uses the same view as the app (radius and levels), so the numbers match what the game does.
//! Usage: cargo run --release -p terrane_core --bin bench -- [seed]
use std::time::Instant;
use terrane_core::{lod, world::World, ChunkPos};

const VIEW_RADIUS: i32 = 6; // same as terrane_app
const VIEW_LEVELS: u8 = 5; // same as terrane_app
const BUDGET: usize = 768 << 20;

fn report(label: &str, chunks: usize, secs: f64) {
    println!(
        "{label:<44} {chunks:>6} chunks  {secs:>8.3} s  {:>9.0} chunks/s",
        chunks as f64 / secs
    );
}

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let cam = (0, 64, 0);
    let selection: Vec<ChunkPos> = lod::select(cam, VIEW_RADIUS, VIEW_LEVELS);
    println!("seed {seed}, camera {cam:?}, view radius {VIEW_RADIUS}, levels {VIEW_LEVELS}");

    // Phase 1: generation alone, with no cache, one chunk at a time.
    let world = World::new(seed, BUDGET, None);
    let t = Instant::now();
    let mut bytes = 0usize;
    for &p in &selection {
        bytes += world.gen.generate(p).bytes();
    }
    let secs = t.elapsed().as_secs_f64();
    report("generate (no cache)", selection.len(), secs);

    // Phase 2: meshing through the world, as the app's worker does it (shared column cache, neighbours).
    let mut world = World::new(seed, BUDGET, None);
    let t = Instant::now();
    let mut quads = 0usize;
    let drawn: std::collections::HashSet<ChunkPos> = selection.iter().copied().collect();
    for &p in &selection {
        quads += world.mesh_seams(p, lod::open_faces(&drawn, p)).quads.len();
    }
    let secs = t.elapsed().as_secs_f64();
    report(
        "mesh_seams (world, as the app runs it)",
        selection.len(),
        secs,
    );
    println!(
        "quads: {quads} total, {:.0} per chunk, chunk data {} bytes total (sink {bytes})",
        quads as f64 / selection.len() as f64,
        bytes
    );
    println!(
        "cache: generated {}, hits {}, evicted {}",
        world.stats.generated, world.stats.hits, world.stats.evicted
    );
}
