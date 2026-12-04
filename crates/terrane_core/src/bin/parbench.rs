//! Times the batched build the app's world thread runs: prepare a batch, then mesh it on several threads.
//! Same view as `bench`. Each thread count starts from an empty world, so generation is included. The
//! batch size follows the app: at least 32 chunks, and 8 for each thread (`mesher::batch_size`).
//! Usage: cargo run --release -p terrane_core --bin parbench -- [seed] [threads,...]
//! e.g. `parbench 7 1,2,4,6,8,12,16,24` on a 24-thread PC.
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;
use terrane_core::{gencache::GenCache, lod, par::par_map, world::World, ChunkPos};

const VIEW_RADIUS: i32 = 6; // same as terrane_app
const VIEW_LEVELS: u8 = 5; // same as terrane_app
const BUDGET: usize = 768 << 20;
const MIN_BATCH: usize = 32; // same as terrane_app's mesher
const PER_THREAD: usize = 8; // same as terrane_app's mesher

/// Chunks per batch for `threads` threads, as the app chooses them.
fn batch_size(threads: usize) -> usize {
    (threads * PER_THREAD).max(MIN_BATCH)
}

/// Seconds spent preparing batches (serial part), seconds meshing them (parallel part), faces made.
struct Run {
    total: f64,
    prepare: f64,
    mesh: f64,
    faces: u64,
}

fn run(seed: u64, threads: usize, sel: &[ChunkPos], cache: Option<PathBuf>) -> Run {
    let drawn: HashSet<ChunkPos> = sel.iter().copied().collect();
    let mut world = World::new(seed, BUDGET, None)
        .with_gen_cache(cache.map(|d| GenCache::open(&d, seed, "").expect("cache folder")));
    let (mut prepare, mut mesh) = (0.0, 0.0);
    let mut faces = 0u64;
    let t = Instant::now();
    for batch in sel.chunks(batch_size(threads)) {
        let jobs: Vec<(ChunkPos, [bool; 6])> = batch
            .iter()
            .map(|&p| (p, lod::open_faces(&drawn, p)))
            .collect();
        let reads: Vec<ChunkPos> = jobs
            .iter()
            .flat_map(|&(p, open)| World::padding_positions(p, open))
            .collect();
        let t0 = Instant::now();
        world.prepare(&reads, threads);
        prepare += t0.elapsed().as_secs_f64();
        let shared = world.shared_for(&reads);
        let t1 = Instant::now();
        let counts = par_map(&jobs, threads, |&(p, open)| {
            let m = shared.mesh(p, open);
            m.quads.len() as u64 + m.cutout.len() as u64 + m.water.len() as u64
        });
        mesh += t1.elapsed().as_secs_f64();
        faces += counts.iter().sum::<u64>();
    }
    Run {
        total: t.elapsed().as_secs_f64(),
        prepare,
        mesh,
        faces,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(7);
    let counts: Vec<usize> = args
        .next()
        .map(|s| s.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 4, 6, 8, 12, 16, 24]);
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    let sel = lod::select((0, 64, 0), VIEW_RADIUS, VIEW_LEVELS);
    println!(
        "seed {seed}, view {} chunks, {cores} logical cores",
        sel.len()
    );
    // Warm loads: a cold run fills a cache folder, and each later run reads the chunks back from it.
    let dir: PathBuf =
        std::env::temp_dir().join(format!("terrane_parbench_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let cold = run(seed, 1, &sel, Some(dir.clone()));
    let want = cold.faces;
    println!(
        "cache: cold (1 thread, fills the folder) {:.3} s (prepare {:.3} s), {want} faces",
        cold.total, cold.prepare
    );
    let mut base = None;
    for n in counts {
        let r = run(seed, n, &sel, None);
        assert_eq!(r.faces, want, "thread count {n} gives different meshes");
        // A cold load on this many threads: the cache folder is new, so every chunk is generated and encoded.
        let cdir =
            std::env::temp_dir().join(format!("terrane_parbench_cold_{}_{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cdir);
        let cold_n = run(seed, n, &sel, Some(cdir.clone()));
        assert_eq!(
            cold_n.faces, want,
            "cold load on {n} threads gives different meshes"
        );
        let _ = std::fs::remove_dir_all(&cdir);
        let warm = run(seed, n, &sel, Some(dir.clone()));
        assert_eq!(
            warm.faces, want,
            "warm loads on {n} threads give different meshes"
        );
        let speed = base.get_or_insert(r.total);
        println!(
            "threads {n:>2}  total {:>6.3} s  prepare {:>6.3} s  mesh {:>6.3} s  x{:>5.2}  cold {:>6.3} s  warm {:>6.3} s (prepare {:>6.3} s)  batch {:>3}",
            r.total,
            r.prepare,
            r.mesh,
            *speed / r.total,
            cold_n.total,
            warm.total,
            warm.prepare,
            batch_size(n)
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
