//! Draws the world map from the generator's own chunks, the way the game's map thread does, and times each step.
//! A dev tool: no window, no GPU. Writes `map_full.png` (everything around spawn seen), `map_explored.png` (only a
//! walked path seen, the rest under cloud) and `map_far.png` (one level coarser), and prints the timings.
//! Usage: cargo run --release -p orvale_core --bin mapsheet -- [seed] [output folder] [radius in chunks]
use terrane_core::block::BlockId;
use std::{fs, path::PathBuf, sync::Arc, time::Instant};
use terrane_core::{
    block::{is_leaf, is_prop_block, Block as B},
    map::{self, Look, MapStore, TILE, TILE_PX},
    plan::WorldPlan,
    png,
    world::World,
    ChunkPos, CS, WORLD_CHUNKS_Y,
};

/// The map's colours, from the game palette: blue-purple shade, sea, foam, and a three-band cloud.
pub const LOOK: Look = Look {
    shade: [0x3B, 0x35, 0x50],
    water: [60, 140, 190],
    deep: [34, 58, 112],
    foam: [236, 240, 238],
    cloud: [[0xF6, 0xF1, 0xF2], [0xE5, 0xE0, 0xEC], [0xCC, 0xC6, 0xDC]],
};

/// The blocks whose top takes the blended biome colour (grass tops and broadleaf foliage), as in the renderer.
fn blended(b: BlockId) -> bool {
    [
        B::Grass,
        B::ForestGrass,
        B::OliveGrass,
        B::PineGrass,
        B::LeafMeadow,
        B::LeafForest,
        B::LeafOlive,
        B::LeafPine,
    ]
    .iter()
    .any(|&k| k as BlockId == b)
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let out = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "mapsheet".into()));
    let r: i32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(8);
    fs::create_dir_all(&out)?;
    orvale_core::ground::mark_prop_blocks();
    let mut world = World::with_plan(
        Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN)),
        2 << 30,
        None,
    );
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());

    // 1. Generate every chunk of the columns in range, as the world thread would have them loaded.
    let t = Instant::now();
    let mut positions = Vec::new();
    for cz in -r..r {
        for cx in -r..r {
            for cy in 0..WORLD_CHUNKS_Y {
                positions.push(ChunkPos::new(0, cx, cy, cz));
            }
        }
    }
    world.prepare(&positions, threads);
    let gen_ms = t.elapsed().as_secs_f32() * 1e3;
    let shared = world.shared_for(&positions);

    // 2. Summarise each chunk column into map cells, and file them in the store.
    let t = Instant::now();
    let mut store = MapStore::new();
    let water = B::Water as BlockId;
    for cz in -r..r {
        for cx in -r..r {
            let chunks: Vec<_> = (0..WORLD_CHUNKS_Y)
                .map(|cy| shared.loaded(ChunkPos::new(0, cx, cy, cz)))
                .collect();
            let cols = shared.gen().columns(0, cx, cz);
            let color = |b: BlockId, x: i32, z: i32| {
                if blended(b) {
                    let (lx, lz) = (x.rem_euclid(CS as i32), z.rem_euclid(CS as i32));
                    cols[(lx + lz * CS as i32) as usize].grass
                } else {
                    orvale_core::blocks::color(b)
                }
            };
            let read = map::Reader {
                skip: &is_prop_block,
                is_water: &|b| b == water,
                is_leaf: &is_leaf,
                color: &color,
            };
            let cells = map::summarize(0, cx, cz, &chunks, &read);
            store.put(0, cx, cz, &cells);
        }
    }
    let n_cols = (2 * r) * (2 * r);
    let sum_ms = t.elapsed().as_secs_f32() * 1e3;

    // 3. Raster every tile.
    let t0 = (-r * CS as i32).div_euclid(TILE);
    let t1 = (r * CS as i32 - 1).div_euclid(TILE);
    let n = (t1 - t0 + 1) as usize;
    let sheet = |store: &MapStore| -> (Vec<u8>, f32, usize) {
        let w = n * TILE_PX;
        let mut rgb = vec![0u8; w * w * 3];
        let mut tile = vec![0u8; TILE_PX * TILE_PX * 4];
        let t = Instant::now();
        let mut count = 0;
        for tz in t0..=t1 {
            for tx in t0..=t1 {
                map::raster(store, (tx, tz), &LOOK, &mut tile);
                count += 1;
                let (ox, oy) = ((tx - t0) as usize * TILE_PX, (tz - t0) as usize * TILE_PX);
                for y in 0..TILE_PX {
                    for x in 0..TILE_PX {
                        let s = (x + y * TILE_PX) * 4;
                        let d = ((ox + x) + (oy + y) * w) * 3;
                        rgb[d..d + 3].copy_from_slice(&tile[s..s + 3]);
                    }
                }
            }
        }
        (rgb, t.elapsed().as_secs_f32() * 1e3, count)
    };
    let (full, raster_ms, tiles) = sheet(&store);
    let w = n * TILE_PX;
    png::write_rgb(&out.join("map_full.png"), w, w, &full)?;

    // 4. The same ground with only a walked path seen: a wandering line of chunk columns out from spawn.
    let mut walked = MapStore::new();
    let mut seen = std::collections::HashSet::new();
    let (mut px, mut pz) = (0.0f32, 0.0f32);
    for step in 0..60 {
        let a = step as f32 * 0.21;
        px += a.cos() * 3.0 + 2.0;
        pz += a.sin() * 3.0 - 0.6;
        let (cx, cz) = (
            (px / CS as f32).floor() as i32,
            (pz / CS as f32).floor() as i32,
        );
        for dz in -2..=2 {
            for dx in -2..=2 {
                if dx * dx + dz * dz <= 5 {
                    seen.insert((cx + dx - 3, cz + dz));
                }
            }
        }
    }
    for &(cx, cz) in &seen {
        if cx < -r || cz < -r || cx >= r || cz >= r {
            continue;
        }
        let mut cells = Vec::with_capacity(CS * CS);
        for lz in 0..CS as i32 {
            for lx in 0..CS as i32 {
                cells.push(store.cell(cx * CS as i32 + lx, cz * CS as i32 + lz));
            }
        }
        walked.put(0, cx, cz, &cells);
    }
    let (explored, _, _) = sheet(&walked);
    png::write_rgb(&out.join("map_explored.png"), w, w, &explored)?;

    // 5. One level coarser, from four finer tiles: how the zoomed-out map is built.
    let t = Instant::now();
    let mut kids = vec![vec![0u8; TILE_PX * TILE_PX * 4]; 4];
    let mut coarse = vec![0u8; TILE_PX * TILE_PX * 4];
    for (q, kid) in kids.iter_mut().enumerate() {
        map::raster(&store, ((q % 2) as i32 - 1, (q / 2) as i32 - 1), &LOOK, kid);
    }
    let down_t = Instant::now();
    map::downsample([&kids[0], &kids[1], &kids[2], &kids[3]], &mut coarse);
    let down_us = down_t.elapsed().as_secs_f32() * 1e6;
    let _ = t;
    let rgb: Vec<u8> = coarse.chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    png::write_rgb(&out.join("map_far.png"), TILE_PX, TILE_PX, &rgb)?;

    let dir = out.join("tiles");
    let _ = fs::remove_dir_all(&dir);
    let t = Instant::now();
    let saved = store.save(&dir)?;
    let save_ms = t.elapsed().as_secs_f32() * 1e3;
    let bytes: u64 = fs::read_dir(&dir)?
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum();
    let t = Instant::now();
    let back = MapStore::load(&dir);
    let load_ms = t.elapsed().as_secs_f32() * 1e3;

    println!("seed {seed}, {threads} threads, {n_cols} chunk columns ({r} each way), {tiles} tiles of {TILE} blocks");
    println!(
        "  generate chunks   {gen_ms:>8.1} ms  (not map work: the world thread has these already)"
    );
    println!(
        "  summarise         {sum_ms:>8.1} ms  ({:.3} ms per chunk column)",
        sum_ms / n_cols as f32
    );
    println!(
        "  raster            {raster_ms:>8.1} ms  ({:.2} ms per tile, one thread)",
        raster_ms / tiles as f32
    );
    println!("  downsample        {down_us:>8.0} us  per coarser tile");
    println!(
        "  save              {save_ms:>8.1} ms  ({saved} tiles, {} KB on disk, {:.1} KB per tile)",
        bytes / 1024,
        bytes as f32 / 1024.0 / saved.max(1) as f32
    );
    println!(
        "  load              {load_ms:>8.1} ms  ({} tiles)",
        back.len()
    );
    Ok(())
}
