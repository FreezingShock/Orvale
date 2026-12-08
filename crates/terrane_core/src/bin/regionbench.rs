//! Region save cost: how long one flush takes, and how many bytes it writes, when a player changes one chunk and when
//! every chunk of a region changes. Also checks that the saves read back the same after a reopen.
//! Usage: cargo run --release -p terrane_core --bin regionbench -- [rounds]
use std::{fs, path::PathBuf, time::Instant};
use terrane_core::block::BlockId;
use terrane_core::{edit::Overrides, region::RegionStore, ChunkPos};

/// Chunks in the test region: an 8 x 8 x 8 block of them, all inside one 16 x 16 x 16 region.
const SIDE: i32 = 8;
/// Edited voxels per chunk when the region is first filled.
const EDITS: usize = 200;

/// Edits for chunk `k` in round `round`: a fixed spread of voxels, so each round changes the chunk.
fn edits_for(k: usize, round: usize) -> Overrides {
    let mut ov = Overrides::default();
    for c in 0..EDITS {
        let i = (k * 37 + c * 7 + round * 13) % 4096;
        ov.set(i, 1 + ((k + c + round) % 50) as BlockId);
    }
    ov
}

fn chunk_at(k: usize) -> ChunkPos {
    let k = k as i32;
    ChunkPos::new(0, k % SIDE, (k / SIDE) % SIDE, k / (SIDE * SIDE))
}

fn chunks() -> usize {
    (SIDE * SIDE * SIDE) as usize
}

fn main() {
    let rounds: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(20);
    let dir: PathBuf = std::env::temp_dir().join(format!("regionbench_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let file = dir.join("d.0.0.0.trn");

    // Fill the region once, as a player's first saves would.
    let mut store = RegionStore::open(&dir).unwrap();
    for k in 0..chunks() {
        store.save_edits(chunk_at(k), &edits_for(k, 0));
    }
    let t = Instant::now();
    let fill_bytes = store.flush().unwrap();
    println!(
        "fill: {} chunks, {} bytes, {:.2} ms",
        chunks(),
        fill_bytes,
        t.elapsed().as_secs_f64() * 1e3
    );

    // One chunk changes per flush: the common case while the player digs in one place.
    let mut one_ms = 0.0;
    let mut one_bytes = 0usize;
    for r in 1..=rounds {
        let k = (r * 5) % chunks();
        store.save_edits(chunk_at(k), &edits_for(k, r));
        let t = Instant::now();
        one_bytes += store.flush().unwrap();
        one_ms += t.elapsed().as_secs_f64() * 1e3;
    }
    println!(
        "one chunk per flush: {:.3} ms and {:.0} bytes per flush (mean of {rounds})",
        one_ms / rounds as f64,
        one_bytes as f64 / rounds as f64
    );

    // Every chunk changes per flush: the worst case for the save.
    let mut all_ms = 0.0;
    let mut all_bytes = 0usize;
    for r in 1..=rounds {
        for k in 0..chunks() {
            store.save_edits(chunk_at(k), &edits_for(k, r + rounds));
        }
        let t = Instant::now();
        all_bytes += store.flush().unwrap();
        all_ms += t.elapsed().as_secs_f64() * 1e3;
    }
    println!(
        "all chunks per flush: {:.3} ms and {:.0} bytes per flush (mean of {rounds})",
        all_ms / rounds as f64,
        all_bytes as f64 / rounds as f64
    );
    let size = fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
    println!("file size after the runs: {size} bytes");

    // Reopen and compare every chunk with the last round written.
    let mut again = RegionStore::open(&dir).unwrap();
    let mut wrong = 0;
    for k in 0..chunks() {
        let want = edits_for(k, 2 * rounds);
        let got = again.load_edits(chunk_at(k)).unwrap_or_default();
        if got.encode() != want.encode() {
            wrong += 1;
        }
    }
    println!("reopen check: {wrong} of {} chunks differ", chunks());
    let _ = fs::remove_dir_all(&dir);
    if wrong > 0 {
        std::process::exit(1);
    }
}
