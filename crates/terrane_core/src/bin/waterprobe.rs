//! Counts water faults round a point: `cargo run --release -p terrane_core --bin waterprobe -- <seed> <x> <z> [radius]`.
//! Flush: dry columns whose ground is exactly at a water top (a block poking up to the surface).
//! OceanLake: columns labelled Ocean that stand under a lake or river level above the sea.
//! Rims: wet neighbours of a column that is above the water (a dry shore), counted once per column.
use terrane_core::{
    terrain::{Biome, Terrain},
    world::World,
    SEA,
};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(6947);
    let x0: i32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(-360);
    let z0: i32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(120);
    let r: i32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(40);
    let show: bool = a.get(5).map_or(false, |s| s == "show");
    let world = World::new(seed, 8 << 20, None);
    let t = Terrain {
        plan: world.plan.clone(),
    };
    let (mut flush, mut ocean_lake, mut wet, mut lake_cols, mut under_sea) = (0, 0, 0, 0, 0);
    for z in z0 - r..=z0 + r {
        let mut line = String::new();
        for x in x0 - r..=x0 + r {
            let c = t.column(x, z, 0);
            let s = t.surface(x as f32, z as f32);
            if c.water > SEA {
                lake_cols += 1;
                if c.height < SEA && c.biome == Biome::Ocean {
                    ocean_lake += 1;
                }
                if c.height == c.water {
                    flush += 1;
                }
            } else if c.height < c.water {
                under_sea += 1
            }
            wet += (c.height < c.water) as u32;
            if show && (x - x0) % 2 == 0 && (z - z0) % 2 == 0 {
                let ch = if c.height < c.water {
                    if c.water > SEA {
                        '~'
                    } else {
                        '-'
                    }
                } else if c.height == c.water {
                    '!'
                } else {
                    '#'
                };
                line.push(ch);
            }
            let _ = s;
        }
        if show && (z - z0) % 2 == 0 {
            println!("{line}");
        }
    }
    println!("seed {seed} r {r} at {x0},{z0}: lake-water columns {lake_cols}, flush dry-at-water {flush}, Ocean-on-lake {ocean_lake}, wet {wet}, sea-under {under_sea}");
}
