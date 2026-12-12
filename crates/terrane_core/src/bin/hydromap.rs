//! Top-down map of water and relief, for judging rivers, lakes, valleys and shores by eye, plus depth counts.
//! Usage: cargo run --release -p terrane_core --bin hydromap -- <seed> <centre x> <centre z> <blocks per px> <out.ppm>
//! The map is 1024 px square. Land is hill-shaded by height; water is coloured by depth (pale cyan for one block,
//! deep blue for many), with water above the sea (rivers, lakes) tinted greener than the sea so the joins show.
//! `... -- strips <seed> <radius>` counts one-wide dry strips (a dry column with water of one level on both opposite
//! sides) over a square at full detail, split by sea level and above it: the joins between waters must have none.
//! Prints how many water columns hold 1, 2, 3-5, 6-10 and more blocks of water, split by sea level and above it.
use std::io::Write;
use terrane_core::{
    block::COLORS,
    terrain::{Biome, Terrain},
    world::World,
    SEA,
};

fn strips(seed: u64, r: i32) {
    let world = World::new(seed, 16 << 20, None);
    let t = Terrain {
        plan: world.plan.clone(),
    };
    let n = (2 * r + 1) as usize;
    let mut g = vec![(0i32, 0i32); n * n];
    for j in 0..n {
        for i in 0..n {
            let c = t.column(i as i32 - r, j as i32 - r, 0);
            g[i + j * n] = (c.height, c.water);
        }
    }
    let (mut sea, mut above) = (0, 0);
    for j in 1..n - 1 {
        for i in 1..n - 1 {
            let (h, _) = g[i + j * n];
            let wet = |k: usize| {
                let (h2, w2) = g[k];
                (h2 < w2).then_some(w2)
            };
            for (a, b) in [(i - 1 + j * n, i + 1 + j * n), (i + (j - 1) * n, i + (j + 1) * n)] {
                if let (Some(wa), Some(wb)) = (wet(a), wet(b)) {
                    if wa == wb && h >= wa {
                        if wa > SEA {
                            above += 1;
                        } else {
                            sea += 1;
                        }
                        break;
                    }
                }
            }
        }
    }
    println!("seed {seed} r {r}: one-wide dry strips at sea level {sea}, above it {above}");
}

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("strips") {
        let seed = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(7);
        let r = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(400);
        strips(seed, r);
        return Ok(());
    }
    let seed: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let cx: i32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
    let cz: i32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let step: i32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(3);
    let out = a.get(5).cloned().unwrap_or_else(|| "hydro.ppm".into());
    const N: usize = 1024;
    let world = World::new(seed, 16 << 20, None);
    let terrain = Terrain {
        plan: world.plan.clone(),
    };
    let t = std::time::Instant::now();
    let mut hs = vec![0i32; N * N];
    let mut ws = vec![0i32; N * N];
    let mut rgb0 = vec![[0f32; 3]; N * N];
    // depth buckets: [sea level][1, 2, 3-5, 6-10, 11+]
    let mut buckets = [[0usize; 5]; 2];
    for j in 0..N {
        for i in 0..N {
            let x = cx + (i as i32 - N as i32 / 2) * step;
            let z = cz + (j as i32 - N as i32 / 2) * step;
            let c = terrain.column(x, z, 0);
            let k = i + j * N;
            hs[k] = c.height;
            ws[k] = c.water;
            let mut col = COLORS[c.top as usize].map(|v| v as f32);
            if c.tree_density > 0.5 && c.biome != Biome::Ocean {
                let leaf = terrane_core::terrain::grass_color(c.biome);
                for q in 0..3 {
                    col[q] = col[q] * 0.5 + leaf[q] as f32 * 0.5;
                }
            }
            rgb0[k] = col;
            let d = c.water - c.height;
            if d > 0 {
                let b = match d {
                    1 => 0,
                    2 => 1,
                    3..=5 => 2,
                    6..=10 => 3,
                    _ => 4,
                };
                buckets[(c.water > SEA) as usize][b] += 1;
            }
        }
    }
    let mut px = vec![0u8; N * N * 3];
    for j in 0..N {
        for i in 0..N {
            let k = i + j * N;
            let d = ws[k] - hs[k];
            let rgb = if d > 0 {
                let t = ((d - 1) as f32 / 14.0).clamp(0.0, 1.0);
                let mut c = [
                    150.0 - 120.0 * t,
                    225.0 - 150.0 * t,
                    235.0 - 95.0 * t,
                ];
                if ws[k] > SEA {
                    c[1] += 20.0;
                    c[0] -= 20.0;
                }
                c
            } else {
                // Hill shade from the slope toward the north-west light.
                let l = hs[k.saturating_sub(1)] - hs[k];
                let u = hs[k.saturating_sub(N)] - hs[k];
                let shade = (1.0 + 0.10 * (l + u) as f32 / step as f32).clamp(0.45, 1.5);
                let alt = ((hs[k] - SEA) as f32 / 120.0).clamp(0.0, 1.0);
                let c = rgb0[k];
                [
                    (c[0] * (1.0 - alt * 0.4) + 235.0 * alt * 0.4) * shade,
                    (c[1] * (1.0 - alt * 0.4) + 235.0 * alt * 0.4) * shade,
                    (c[2] * (1.0 - alt * 0.4) + 240.0 * alt * 0.4) * shade,
                ]
            };
            for q in 0..3 {
                px[k * 3 + q] = rgb[q].clamp(0.0, 255.0) as u8;
            }
        }
    }
    let mut f = std::fs::File::create(&out)?;
    write!(f, "P6\n{N} {N}\n255\n")?;
    f.write_all(&px)?;
    println!(
        "seed {seed} centre {cx},{cz} step {step}: {:.1} s",
        t.elapsed().as_secs_f32()
    );
    for (name, b) in [("sea", buckets[0]), ("above", buckets[1])] {
        let total: usize = b.iter().sum::<usize>().max(1);
        println!(
            "  {name:<5} water cols {total:>7}: depth 1 {:>5.1}%  2 {:>5.1}%  3-5 {:>5.1}%  6-10 {:>5.1}%  11+ {:>5.1}%",
            100.0 * b[0] as f32 / total as f32,
            100.0 * b[1] as f32 / total as f32,
            100.0 * b[2] as f32 / total as f32,
            100.0 * b[3] as f32 / total as f32,
            100.0 * b[4] as f32 / total as f32,
        );
    }
    Ok(())
}
