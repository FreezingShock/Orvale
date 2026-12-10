//! Timing of the map's tile path: drawing one tile, saving the store, and loading it back. Ignored by default;
//! run with `cargo test --release -p terrane_core --test map_bench -- --ignored --nocapture`.
use std::time::Instant;
use terrane_core::map::{raster, raster_smooth, Cell, Look, MapStore, TILE, TILE_PX};
use terrane_core::CS;

const LOOK: Look = Look {
    shade: [59, 53, 80],
    water: [60, 140, 190],
    deep: [30, 50, 100],
    foam: [230, 240, 245],
    cloud: [[246, 240, 246], [226, 222, 236], [196, 192, 216]],
};

fn cell(x: i32, z: i32) -> Cell {
    let h = 40 + ((x * 7 + z * 3).rem_euclid(23) + (x / 5 + z / 7).rem_euclid(9)) as u16;
    let water = if h < 46 { (47 - h) as u8 } else { 0 };
    Cell {
        h,
        rgb: [(60 + (x & 15) * 4) as u8, (120 + (z & 15) * 3) as u8, 70],
        water,
        kind: u8::from((x + z) % 11 == 0),
    }
}

#[test]
#[ignore]
fn tile_timings() {
    let side = 12; // tiles per side: 144 tiles
    let mut store = MapStore::new();
    let cs = CS as i32;
    for tz in 0..side {
        for tx in 0..side {
            for j in 0..(TILE / cs) {
                for i in 0..(TILE / cs) {
                    let cx = tx * (TILE / cs) + i;
                    let cz = tz * (TILE / cs) + j;
                    let (x0, z0) = (cx * cs, cz * cs);
                    let cells: Vec<Cell> = (0..cs * cs)
                        .map(|k| cell(x0 + k % cs, z0 + k / cs))
                        .collect();
                    store.put(0, cx, cz, &cells);
                }
            }
        }
    }
    let n = (side * side) as usize;
    let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
    let t = Instant::now();
    for k in 0..n {
        raster(&store, (k as i32 % side, k as i32 / side), &LOOK, &mut out);
    }
    let per = t.elapsed().as_secs_f64() * 1e3 / n as f64;
    println!("raster: {per:.2} ms per tile ({n} tiles)");
    let t = Instant::now();
    for k in 0..n {
        raster_smooth(&store, (k as i32 % side, k as i32 / side), &LOOK, &mut out);
    }
    let per_s = t.elapsed().as_secs_f64() * 1e3 / n as f64;
    println!(
        "raster_smooth: {per_s:.2} ms per tile ({:.1}x plain)",
        per_s / per
    );

    let keys: Vec<(i32, i32)> = (0..n as i32).map(|k| (k % side, k / side)).collect();
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(8);
    let t = Instant::now();
    let one = terrane_core::map::raster_many(&store, &keys, &LOOK, 1);
    let serial = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let many = terrane_core::map::raster_many(&store, &keys, &LOOK, threads);
    let par = t.elapsed().as_secs_f64() * 1e3;
    assert!(one == many, "parallel draw differs from serial");
    println!("raster_many: 1 thread {serial:.0} ms, {threads} threads {par:.0} ms ({:.1}x), identical output", serial / par);

    let dir = std::env::temp_dir().join("terrane-map-bench");
    let _ = std::fs::remove_dir_all(&dir);
    let t = Instant::now();
    let saved = store.save(&dir).unwrap();
    println!(
        "save: {:.1} ms for {saved} tiles",
        t.elapsed().as_secs_f64() * 1e3
    );
    let t = Instant::now();
    let back = MapStore::load(&dir);
    println!(
        "load: {:.1} ms for {} tiles",
        t.elapsed().as_secs_f64() * 1e3,
        back.len()
    );
    let _ = std::fs::remove_dir_all(&dir);
}
