//! Times the batched build the app's world thread runs (prepare a batch, then mesh it on several threads), for
//! the same view as `bench`. Each thread count starts from an empty world, so generation is included.
//! Usage: cargo run --release -p terrane_core --bin parbench -- [seed] [threads,...]
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;
use terrane_core::{gencache::GenCache, lod, par::par_map, world::World, ChunkPos};

const VIEW_RADIUS: i32 = 6; // same as terrane_app
const VIEW_LEVELS: u8 = 5; // same as terrane_app
const BUDGET: usize = 768 << 20;
const BATCH: usize = 32; // same as terrane_app's mesher

fn run(seed: u64, threads: usize, sel: &[ChunkPos], cache: Option<PathBuf>) -> (f64, u64) {
    let drawn: HashSet<ChunkPos> = sel.iter().copied().collect();
    let mut world = World::new(seed, BUDGET, None)
        .with_gen_cache(cache.map(|d| GenCache::open(&d, seed).expect("cache folder")));
    let t = Instant::now();
    let mut quads = 0u64;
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
        let meshes = par_map(&jobs, threads, |&(p, open)| {
            let m = shared.mesh(p, open);
            m.quads.len() as u64 + m.cutout.len() as u64 + m.water.len() as u64
        });
        quads += meshes.iter().sum::<u64>();
    }
    (t.elapsed().as_secs_f64(), quads)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(7);
    let counts: Vec<usize> = args
        .next()
        .map(|s| s.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 4, 6]);
    let cam = (0, 64, 0);
    let sel = lod::select(cam, VIEW_RADIUS, VIEW_LEVELS);
    println!("seed {seed}, view {} chunks, batch {BATCH}", sel.len());
    // Warm loads: a cold run fills a cache folder, and each later run reads the chunks back from it.
    let dir: PathBuf =
        std::env::temp_dir().join(format!("terrane_parbench_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (cold, want) = run(seed, 1, &sel, Some(dir.clone()));
    println!("cache: cold (1 thread, fills the folder) {cold:.3} s, {want} faces");
    let mut base = None;
    for n in counts {
        let (secs, quads) = run(seed, n, &sel, None);
        assert_eq!(quads, want, "thread count {n} gives different meshes");
        let (warm, warm_quads) = run(seed, n, &sel, Some(dir.clone()));
        assert_eq!(
            warm_quads, want,
            "warm loads on {n} threads give different meshes"
        );
        let speed = base.get_or_insert(secs);
        println!(
            "threads {n:>2}  generate {secs:>7.3} s  {:>7.0} chunks/s  x{:.2}  warm {warm:>7.3} s",
            sel.len() as f64 / secs,
            *speed / secs
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
