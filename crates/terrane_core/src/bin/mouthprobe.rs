//! Counts river mouths that meet the sea with a step: `cargo run --release -p terrane_core --bin mouthprobe -- <seed>...`.
//! A mouth contact is a wet river column (water above the sea, under its water top) with a 4-neighbour that is open
//! sea (water at the sea's level, ground under it). `ledge` is the river water's height over the sea.
use terrane_core::{terrain::Terrain, world::World, SEA};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seeds: Vec<u64> = a[1..].iter().filter_map(|s| s.parse().ok()).collect();
    if a.get(1).map(String::as_str) == Some("notocean") {
        notocean(a[2].parse().unwrap_or(1));
        return;
    }
    if a.get(1).map(String::as_str) == Some("mouths") {
        mouths(a[2].parse().unwrap_or(7));
        return;
    }
    if a.get(1).map(String::as_str) == Some("point") {
        let v: Vec<i32> = a[2..].iter().filter_map(|s| s.parse().ok()).collect();
        point(v[0] as u64, v[1], v[2]);
        return;
    }
    let (reach, step) = (500i32, 2i32);
    for seed in seeds {
        let world = World::new(seed, 8 << 20, None);
        let t = Terrain {
            plan: world.plan.clone(),
        };
        let n = (2 * reach / step + 1) as usize;
        let mut grid = vec![(0i32, 0i32); n * n];
        for j in 0..n {
            for i in 0..n {
                let x = -reach + i as i32 * step;
                let z = -reach + j as i32 * step;
                let s = t.surface(x as f32, z as f32);
                grid[j * n + i] = (s.water, s.h.floor() as i32);
            }
        }
        let (mut mouths, mut max_ledge, mut sum_ledge, mut sample) = (0, 0, 0, None);
        for j in 0..n {
            for i in 0..n {
                let (w, h) = grid[j * n + i];
                if !(w > SEA as i32 && h < w) {
                    continue;
                }
                let mut touches = false;
                for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (ni, nj) = (i as i32 + di, j as i32 + dj);
                    if ni < 0 || nj < 0 || ni >= n as i32 || nj >= n as i32 {
                        continue;
                    }
                    let (nw, nh) = grid[nj as usize * n + ni as usize];
                    if nw == SEA as i32 && nh < SEA as i32 {
                        touches = true;
                    }
                }
                if touches {
                    mouths += 1;
                    let ledge = w - SEA as i32;
                    sum_ledge += ledge;
                    if ledge > max_ledge {
                        max_ledge = ledge;
                        sample = Some((-reach + i as i32 * step, -reach + j as i32 * step, w));
                    }
                }
            }
        }
        let mean = if mouths > 0 {
            sum_ledge as f32 / mouths as f32
        } else {
            0.0
        };
        println!("seed {seed}: mouth contacts {mouths}, mean ledge {mean:.1}, max ledge {max_ledge}, worst at {sample:?}");
    }
}

/// Prints what holds the water at one point: `probe_point <seed> <x> <z>`.
#[allow(dead_code)]
pub fn point(seed: u64, x: i32, z: i32) {
    let world = World::new(seed, 8 << 20, None);
    let t = Terrain {
        plan: world.plan.clone(),
    };
    let s = t.surface(x as f32, z as f32);
    let r = terrane_core::landform::river(seed, x as f32, z as f32);
    println!("h {:.2} water {} water_near {}", s.h, s.water, s.water_near);
    println!("great {:?}", r.great());
    println!("stream {:?}", r.stream());
    let lake = terrane_core::landform::lake(seed, x as f32, z as f32, &|x, z, roll| {
        terrane_core::terrain::lake_allowed(seed, x, z, roll)
    });
    println!(
        "lake {:?} level {:?}",
        lake,
        lake.map(|l| terrane_core::terrain::lake_level(seed, &l))
    );
}

/// Lists a few river mouths on a seed, for capture presets: `mouthprobe mouths <seed>`.
#[allow(dead_code)]
pub fn mouths(seed: u64) {
    let world = World::new(seed, 8 << 20, None);
    let t = Terrain {
        plan: world.plan.clone(),
    };
    let mut found = 0;
    'outer: for z in (-400..=400).step_by(4) {
        for x in (-400..=400).step_by(4) {
            let s = t.surface(x as f32, z as f32);
            if s.water != SEA || s.h < SEA as f32 - 1.0 || s.h > SEA as f32 + 3.0 {
                continue;
            }
            let r = terrane_core::landform::river(seed, x as f32, z as f32);
            if r.stream().channel <= 0.5 && r.great().channel <= 0.5 {
                continue;
            }
            let ocean = [(4, 0), (-4, 0), (0, 4), (0, -4)].iter().any(|&(dx, dz)| {
                let n = t.surface((x + dx) as f32, (z + dz) as f32);
                n.water == SEA && n.h < SEA as f32 - 1.0
            });
            if ocean {
                println!("mouth at {x},{z} h {:.1}", s.h);
                found += 1;
                if found >= 6 {
                    break 'outer;
                }
            }
        }
    }
}

/// Columns under the sea's level that are not Ocean: `mouthprobe notocean <seed>`.
#[allow(dead_code)]
pub fn notocean(seed: u64) {
    let world = World::new(seed, 8 << 20, None);
    let t = Terrain {
        plan: world.plan.clone(),
    };
    let mut n = 0;
    for z in (-900..=900).step_by(6) {
        for x in (-900..=900).step_by(6) {
            let c = t.column(x, z, 0);
            if c.height < SEA && c.water <= SEA && c.biome != terrane_core::terrain::Biome::Ocean {
                if n < 5 {
                    println!(
                        "at {x},{z}: height {} water {} biome {:?} top {:?}",
                        c.height, c.water, c.biome, c.top
                    );
                }
                n += 1;
            }
        }
    }
    println!("total {n}");
}
