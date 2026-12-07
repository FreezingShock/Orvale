//! Long-run memory check for the world core: walks a camera across the endless terrain the way a long flight
//! does, loading and meshing the chunks in view each step, and samples this process's resident memory (VmRSS on
//! Linux) and the world's own byte count. A leak shows as RSS and the world's `memory()` climbing with no plateau
//! once the budget is reached.
//! Usage: cargo run --release -p terrane_core --bin memwalk -- [seed] [steps] [blocks_per_step] [budget_mib]
use std::time::Instant;
use terrane_core::{lod, world::World, ChunkPos};

const VIEW_RADIUS: i32 = 6; // same as terrane_app
const VIEW_LEVELS: u8 = 5; // same as terrane_app

/// Resident set size of this process in MiB, from /proc (0 where unavailable).
fn rss_mib() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|kb| kb.parse::<f64>().ok())
        })
        .map(|kb| kb / 1024.0)
        .unwrap_or(0.0)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(7);
    let steps: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(360);
    let per_step: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(20);
    let budget_mib: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(768);
    let mut world = World::new(seed, budget_mib << 20, None);
    println!("seed {seed}, {steps} steps of {per_step} blocks along +x, budget {budget_mib} MiB");
    println!(
        "{:>6} {:>8} {:>10} {:>10} {:>9} {:>9}",
        "step", "x", "loaded", "world_MiB", "rss_MiB", "step_s"
    );
    let t0 = Instant::now();
    for step in 0..=steps {
        let x = step as i32 * per_step;
        let cam = (x, 64, 0);
        let t = Instant::now();
        let selection: Vec<ChunkPos> = lod::select(cam, VIEW_RADIUS, VIEW_LEVELS);
        world.prepare(&selection, 4);
        let drawn: std::collections::HashSet<ChunkPos> = selection.iter().copied().collect();
        for &p in &selection {
            let m = world.mesh_seams(p, lod::open_faces(&drawn, p));
            std::hint::black_box(m.quads.len());
        }
        let step_s = t.elapsed().as_secs_f64();
        if step % 30 == 0 {
            println!(
                "{step:>6} {x:>8} {:>10} {:>10.1} {:>9.1} {:>9.3}",
                world.loaded(),
                world.memory() as f64 / (1 << 20) as f64,
                rss_mib(),
                step_s
            );
        }
    }
    println!(
        "done in {:.1} s, final rss {:.1} MiB",
        t0.elapsed().as_secs_f64(),
        rss_mib()
    );
    // Regression check: the world's own bytes must stay at or under its budget once it has filled. Eviction keeps
    // it under; a count above the budget means chunks are held outside it.
    let limit = budget_mib as f64 * 1.1;
    let world_mib = world.memory() as f64 / (1 << 20) as f64;
    if world_mib > limit {
        println!("FAIL: world holds {world_mib:.1} MiB, over budget {budget_mib} MiB");
        std::process::exit(1);
    }
    println!("PASS: world {world_mib:.1} MiB is within budget {budget_mib} MiB");
}
