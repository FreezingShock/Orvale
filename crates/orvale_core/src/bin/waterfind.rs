//! Finds sea columns near the spawn for the water-landing input script: a column whose surface is water at
//! sea level 47 with air above it, nearest the plaza first. A dev tool: no window, no GPU.
//! Usage: cargo run --release -p orvale_core --bin waterfind -- [seed] [radius in blocks]
use std::sync::Arc;
use terrane_core::{block::Block, plan::WorldPlan, world::World, ChunkPos, CS, WORLD_CHUNKS_Y};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let r: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(160);
    orvale_core::ground::mark_prop_blocks();
    let mut world = World::with_plan(
        Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN)),
        2 << 30,
        None,
    );
    let chunks = (r / CS as i32) + 1;
    let mut positions = Vec::new();
    for cz in -chunks..=chunks {
        for cx in -chunks..=chunks {
            for cy in 0..WORLD_CHUNKS_Y {
                positions.push(ChunkPos::new(0, cx, cy, cz));
            }
        }
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    world.prepare(&positions, threads);
    let water = Block::Water as u16;
    let air = Block::Air as u16;
    let mut hits: Vec<(i32, i32, i32)> = Vec::new();
    let mut z = -r;
    while z <= r {
        let mut x = -r;
        while x <= r {
            let sea = world.get_block(x, 47, z) == water;
            let open = world.get_block(x, 48, z) == air;
            let deep = world.get_block(x, 45, z) == water;
            if sea && open && deep {
                hits.push((x * x + z * z, x, z));
            }
            x += 2;
        }
        z += 2;
    }
    hits.sort();
    for (d, x, z) in hits.iter().take(12) {
        println!("sea column at x {x} z {z} (distance^2 {d})");
    }
    if hits.is_empty() {
        println!("no sea column found within {r} blocks");
    }
}
