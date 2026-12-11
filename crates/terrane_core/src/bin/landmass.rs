//! Counts islands on a coarse grid: `cargo run --release -p terrane_core --bin landmass -- <seed>...`.
//! A land mass is a 4-connected set of samples (4 blocks apart) whose coarse ground is at or above sea level.
//! A mass that does not touch the edge of the window is wholly inside it, so it is a real island with sea all
//! round. Masses that touch the edge are continents cut by the window and are only counted, not judged.
//! Prints: origin (land or sea), interior islands and their total area, edge-touching masses, the largest islands.
use terrane_core::{terrain::coarse_height, SEA};

const STEP: i32 = 4;
const HALF: i32 = 1200;

fn main() {
    if let Ok(q) = std::env::var("LM_POINT") {
        // Debug: print coarse height on a 5x5 block around "seed x z".
        let v: Vec<f64> = q.split_whitespace().map(|t| t.parse().unwrap()).collect();
        let (seed, x0, z0) = (v[0] as u64, v[1] as i32, v[2] as i32);
        let g = terrane_core::gen::Generator::new(std::sync::Arc::new(terrane_core::plan::WorldPlan::new(seed)));
        for dz in (-16..=16).step_by(8) {
            let row: Vec<String> = (-16..=16).step_by(8)
                .map(|dx| format!("{:4}", g.terrain.column(v[1] as i32 + dx, v[2] as i32 + dz, 0).height))
                .collect();
            println!("column {}", row.join(" "));
        }
        let t = std::time::Instant::now();
        let _ = coarse_height(seed, 0.0, 0.0);
        println!("first call (builds the mainland window): {:?}", t.elapsed());
        let t = std::time::Instant::now();
        for k in 0..100000 { let _ = coarse_height(seed, k as f32 * 0.37, 5.0); }
        println!("100k warm coarse_height: {:?}", t.elapsed());
        for dz in (-16..=16).step_by(8) {
            let row: Vec<String> = (-16..=16).step_by(8)
                .map(|dx| format!("{:6.1}", coarse_height(seed, (x0 + dx) as f32, (z0 + dz) as f32)))
                .collect();
            println!("{}", row.join(" "));
        }
        return;
    }
    let seeds: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    for seed in seeds {
        let n = (2 * HALF / STEP) as usize;
        let mut grid = vec![false; n * n];
        for j in 0..n {
            for i in 0..n {
                let x = -HALF + i as i32 * STEP;
                let z = -HALF + j as i32 * STEP;
                grid[j * n + i] = coarse_height(seed, x as f32, z as f32) >= SEA as f32;
            }
        }
        let origin = (HALF / STEP) as usize;
        let origin_land = grid[origin * n + origin];
        // Distance from the origin to the nearest land sample, for seeds where the origin is sea.
        let nearest = (0..n * n)
            .filter(|&p| grid[p])
            .map(|p| {
                let (dx, dz) = ((p % n) as i32 - origin as i32, (p / n) as i32 - origin as i32);
                ((dx * dx + dz * dz) as f32).sqrt() * STEP as f32
            })
            .fold(f32::MAX, f32::min);
        let mut label = vec![false; n * n];
        let (mut islands, mut island_area, mut edge_masses) = (vec![], 0usize, 0usize);
        for start in 0..n * n {
            if !grid[start] || label[start] {
                continue;
            }
            let mut stack = vec![start];
            label[start] = true;
            let (mut size, mut touches) = (0usize, false);
            while let Some(p) = stack.pop() {
                size += 1;
                let (i, j) = (p % n, p / n);
                if i == 0 || j == 0 || i == n - 1 || j == n - 1 {
                    touches = true;
                }
                let mut nb = Vec::with_capacity(4);
                if i > 0 { nb.push(p - 1); }
                if i + 1 < n { nb.push(p + 1); }
                if j > 0 { nb.push(p - n); }
                if j + 1 < n { nb.push(p + n); }
                for q in nb {
                    if grid[q] && !label[q] {
                        label[q] = true;
                        stack.push(q);
                    }
                }
            }
            if touches {
                edge_masses += 1;
            } else {
                island_area += size;
                islands.push((size, -HALF + (start % n) as i32 * STEP, -HALF + (start / n) as i32 * STEP));
            }
        }
        islands.sort_by(|a, b| b.0.cmp(&a.0));
        println!(
            "seed {seed}: origin {} (nearest land {:.0} blocks) | interior islands {} ({} blocks^2) | edge-cut masses {} | largest {:?}",
            if origin_land { "land" } else { "SEA" },
            nearest,
            islands.len(),
            island_area * (STEP * STEP) as usize,
            edge_masses,
            islands.iter().take(3).collect::<Vec<_>>()
        );
    }
}
