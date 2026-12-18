//! Tall-fall census: `cargo run --release -p terrane_core --bin fallprobe -- <seed> <x> <z> [radius]`.
//! For each wet column beside a higher wet column, the drop (higher water - this water), as a histogram, and the
//! tallest few with their positions. `Generator`'s `fall` caps at 8 (`gen.rs`), so drops past that are the ones to watch.
use terrane_core::{terrain::Terrain, world::World};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let x0: i32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(766);
    let z0: i32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(-886);
    let r: i32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(60);
    let world = World::new(seed, 8 << 20, None);
    let t = Terrain::new(world.plan.clone());
    let n = 2 * r + 3;
    let mut cols = Vec::new();
    for z in z0 - r - 1..=z0 + r + 1 {
        for x in x0 - r - 1..=x0 + r + 1 {
            cols.push(t.column(x, z, 0));
        }
    }
    let mut hist = std::collections::BTreeMap::new();
    let mut tall = Vec::new();
    for k in 1..n - 1 {
        for i in 1..n - 1 {
            let c = &cols[(i + k * n) as usize];
            if c.height >= c.water {
                continue;
            }
            let mut best = 0;
            for o in [(i - 1, k), (i + 1, k), (i, k - 1), (i, k + 1)] {
                let o = &cols[(o.0 + o.1 * n) as usize];
                if o.height < o.water && o.water > c.water {
                    best = best.max(o.water - c.water);
                }
            }
            if best > 0 {
                *hist.entry(best).or_insert(0) += 1;
                if best >= 6 {
                    tall.push((best, x0 - r + i - 1, z0 - r + k - 1, c.water));
                }
            }
        }
    }
    if a.get(5).is_some_and(|m| m == "map") {
        for k in 1..n - 1 {
            let mut line = String::new();
            for i in 1..n - 1 {
                let c = &cols[(i + k * n) as usize];
                if c.height < c.water {
                    line += &format!("{:3}", c.water);
                } else {
                    line += "  .";
                }
            }
            println!("{line}");
        }
    }
    println!("drop histogram (drop: columns): {hist:?}");
    tall.sort();
    tall.reverse();
    for t in tall.iter().take(12) {
        println!("drop {} at x {} z {} (pool water {})", t.0, t.1, t.2, t.3);
    }
}
