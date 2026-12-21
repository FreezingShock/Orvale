//! Finds where each species log (and the desert cactus shore sugarcane and spruce-forest cherry bushes) grows in the generated world, to aim capture shots at a real forest of each wood.
//! A dev tool: no window, no GPU. Prints, for each log, the chunk column with the most of it and its ground height.
//! Usage: cargo run --release -p orvale_core --bin woodfind -- [seed] [radius in chunks]
use std::sync::Arc;
use terrane_core::block::BlockId;
use terrane_core::{plan::WorldPlan, world::World, ChunkPos, CS, WORLD_CHUNKS_Y};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let r: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
    orvale_core::ground::mark_prop_blocks();
    let mut world = World::with_plan(
        Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN)),
        2 << 30,
        None,
    );
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut positions = Vec::new();
    for cz in -r..r {
        for cx in -r..r {
            for cy in 0..WORLD_CHUNKS_Y {
                positions.push(ChunkPos::new(0, cx, cy, cz));
            }
        }
    }
    world.prepare(&positions, threads);
    let shared = world.shared_for(&positions);
    let logs: Vec<(&str, BlockId)> = orvale_core::blocks::WOODS
        .iter()
        .map(|w| w.0)
        .chain([
            "trunk",
            "birch",
            "cactus",
            "sugarcane",
            "cherry_bush_ripe",
            "cherry_bush_fruit",
        ])
        .map(|n| (n, orvale_core::blocks::REGISTRY.id_of(n).expect("log")))
        .collect();
    let mut best: Vec<(usize, [i32; 3])> = vec![(0, [0; 3]); logs.len()];
    for cz in -r..r {
        for cx in -r..r {
            let mut count = vec![0usize; logs.len()];
            let mut top = vec![0i32; logs.len()];
            for cy in 0..WORLD_CHUNKS_Y {
                let Some(chunk) = shared.loaded(ChunkPos::new(0, cx, cy, cz)) else {
                    continue;
                };
                for i in 0..CS * CS * CS {
                    let b = chunk.get(i);
                    if let Some(k) = logs.iter().position(|l| l.1 == b) {
                        count[k] += 1;
                        top[k] = top[k].max(cy * CS as i32 + (i / (CS * CS)) as i32);
                    }
                }
            }
            for k in 0..logs.len() {
                if count[k] > best[k].0 {
                    best[k] = (count[k], [cx * CS as i32 + 8, top[k], cz * CS as i32 + 8]);
                }
            }
        }
    }
    for (k, (name, _)) in logs.iter().enumerate() {
        println!("{name}: {} blocks, chunk centre {:?}", best[k].0, best[k].1);
    }
}
