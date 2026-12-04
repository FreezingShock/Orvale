//! Cold and warm loads of the chunks in view, with the generated-chunk cache (`gencache`).
//! Each load meshes the same view the app draws; the warm loads must produce the same quads as the
//! cold ones, or the run fails. Usage: cargo run --release -p terrane_core --bin cachebench -- [seed]
use std::{collections::HashSet, path::PathBuf, time::Instant};
use terrane_core::{gencache::GenCache, lod, world::World, ChunkPos};

const VIEW_RADIUS: i32 = 6; // same as terrane_app
const VIEW_LEVELS: u8 = 5; // same as terrane_app
const BUDGET: usize = 768 << 20;
/// Bytes of one chunk with every block stored as one byte, for the compression ratio.
const DENSE_BYTES: f64 = 32.0 * 32.0 * 32.0;

/// Meshes every chunk in view, as the app's worker does. Returns total quads and seconds.
fn mesh_view(world: &mut World, sel: &[ChunkPos]) -> (usize, f64) {
    let drawn: HashSet<ChunkPos> = sel.iter().copied().collect();
    let t = Instant::now();
    let mut quads = 0;
    for &p in sel {
        let m = world.mesh_seams(p, lod::open_faces(&drawn, p));
        quads += m.quads.len() + m.cutout.len() + m.glass.len() + m.water.len();
    }
    (quads, t.elapsed().as_secs_f64())
}

fn report(label: &str, chunks: usize, secs: f64) {
    println!(
        "{label:<36} {chunks:>6} chunks  {secs:>8.3} s  {:>9.0} chunks/s",
        chunks as f64 / secs
    );
}

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let sel = lod::select((0, 64, 0), VIEW_RADIUS, VIEW_LEVELS);
    let dir: PathBuf =
        std::env::temp_dir().join(format!("terrane_cachebench_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    println!(
        "seed {seed}, view radius {VIEW_RADIUS}, levels {VIEW_LEVELS}, {} chunks in view\n",
        sel.len()
    );

    // 1. No cache: generate and mesh, the way the app loads with TERRANE_NO_GEN_CACHE set.
    let mut w = World::new(seed, BUDGET, None);
    let (q_plain, t) = mesh_view(&mut w, &sel);
    report("no cache: generate + mesh", sel.len(), t);
    let generated = w.stats.generated as usize;

    // 2. Cold cache: the folder is empty, so every chunk is generated and stored.
    let mut w = World::new(seed, BUDGET, None)
        .with_gen_cache(Some(GenCache::open(&dir, seed, "").expect("cache folder")));
    let (q_cold, t_cold) = mesh_view(&mut w, &sel);
    report("cold cache: generate, store, mesh", sel.len(), t_cold);
    let t_flush = Instant::now();
    let generated_cold = w.stats.generated;
    drop(w); // flushes and waits for the writer thread to finish the files
    let t_flush = t_flush.elapsed().as_secs_f64();
    println!(
        "  flush and wait for the writer: {t_flush:.3} s; generated {generated_cold}, cached 0"
    );

    // 3. Warm cache: a new world reads the stored chunks instead of generating them. Twice, to show
    //    that the second read is not a fluke of the first.
    let disk = GenCache::open(&dir, seed, "")
        .expect("cache folder")
        .disk_bytes();
    let per_chunk = disk as f64 / generated as f64;
    println!(
        "  stored {generated} chunks in {:.2} MiB: {per_chunk:.0} bytes each, {:.1}x smaller than one byte per block\n",
        disk as f64 / (1 << 20) as f64,
        DENSE_BYTES / per_chunk
    );
    for run in 1..=2 {
        let mut w = World::new(seed, BUDGET, None)
            .with_gen_cache(Some(GenCache::open(&dir, seed, "").expect("cache folder")));
        let (q_warm, t_warm) = mesh_view(&mut w, &sel);
        report(&format!("warm cache #{run}: read, mesh"), sel.len(), t_warm);
        let cs = w.gen_cache().map(|c| c.stats).unwrap_or_default();
        println!(
            "  read from cache {}, generated {}; column sets read {}; region files read {}, lookups missed {}",
            w.stats.cached, w.stats.generated, cs.column_hits, cs.region_reads, cs.misses
        );
        assert_eq!(
            q_warm, q_cold,
            "warm load meshed different quads from the cold load"
        );
        assert_eq!(w.stats.generated, 0, "warm load still generated chunks");
    }
    assert_eq!(
        q_plain, q_cold,
        "cached load meshed different quads from the uncached load"
    );
    println!("\nquads match across all loads: {q_plain} total");
    let _ = std::fs::remove_dir_all(&dir);
}
