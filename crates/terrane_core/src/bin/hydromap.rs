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
            for (a, b) in [
                (i - 1 + j * n, i + 1 + j * n),
                (i + (j - 1) * n, i + (j + 1) * n),
            ] {
                if let (Some(wa), Some(wb)) = (wet(a), wet(b)) {
                    if wa == wb && h >= wa {
                        if std::env::var_os("HYDRO_LIST").is_some() {
                            println!("strip {} {} h {h} water {wa}", i as i32 - r, j as i32 - r);
                        }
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

/// Drainage network facts over (2r)^2 nodes round the origin: how many nodes carry a river, how many of those reach the
/// sea, how many pits hold the end of a river, and the spread of upstream counts.
fn stats(seed: u64, r: i32) {
    use terrane_core::rivernet::{node_info, STREAM_ACC};
    let (mut land, mut river, mut to_sea, mut pits_end, mut great) = (0, 0, 0, 0, 0);
    let mut hist = [0usize; 8];
    for j in -r..r {
        for i in -r..r {
            let (_, _, h, kind, _, acc, _, end) = node_info(seed, i, j);
            if h <= SEA as f32 {
                continue;
            }
            land += 1;
            let b = match acc {
                0..=3 => 0,
                4..=11 => 1,
                12..=29 => 2,
                30..=59 => 3,
                60..=109 => 4,
                110..=219 => 5,
                _ => 6,
            };
            hist[b] += 1;
            if acc >= STREAM_ACC {
                river += 1;
                if end == 0 {
                    to_sea += 1;
                }
                if kind == 1 {
                    pits_end += 1;
                }
                if acc >= terrane_core::rivernet::GREAT_ACC {
                    great += 1;
                }
            }
        }
    }
    println!(
        "seed {seed}: land nodes {land}, river nodes {river} ({:.0}% reach the sea), great {great}, pits ending a river {pits_end}",
        100.0 * to_sea as f32 / river.max(1) as f32
    );
    println!(
        "  acc 1-3 {} | 4-11 {} | 12-29 {} | 30-59 {} | 60-109 {} | 110-219 {} | 220 {}",
        hist[0], hist[1], hist[2], hist[3], hist[4], hist[5], hist[6]
    );
}

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("stats") {
        let seed = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(7);
        let r: i32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(64);
        stats(seed, r);
        return Ok(());
    }
    if a.get(1).map(String::as_str) == Some("probe") {
        let seed = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(7);
        let x: i32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
        let z: i32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let r: i32 = a.get(5).and_then(|s| s.parse().ok()).unwrap_or(4);
        let world = World::new(seed, 16 << 20, None);
        let t = Terrain {
            plan: world.plan.clone(),
        };
        for dz in -r..=r {
            let mut line = String::new();
            for dx in -r..=r {
                let s = t.surface((x + dx) as f32, (z + dz) as f32);
                let h = s.h.floor() as i32;
                if h < s.water {
                    line += &format!(" ~{:>3}/{:<3}", s.water, h);
                } else {
                    line += &format!("  {:>3}    ", h);
                }
            }
            println!("{line}");
        }
        for dx in -r..=r {
            let q = terrane_core::landform::river(seed, (x + dx) as f32, z as f32);
            let s = t.surface((x + dx) as f32, z as f32);
            println!(
                "  dx {dx:>3}: h {:>6.2} w {:>3}  G ch {:.2} past {:>5.1} lvl {:>5.1} | S ch {:.2} past {:>5.1} lvl {:>5.1} | floor {:>6.1}",
                s.h, s.water, q.0[0].channel, q.0[0].past.min(999.0), q.0[0].level, q.0[1].channel, q.0[1].past.min(999.0), q.0[1].level, q.1.min(999.0)
            );
        }
        let rv = terrane_core::landform::river(seed, x as f32, z as f32);
        println!("great {:?}\nstream {:?}\nfloor {}", rv.0[0], rv.0[1], rv.1);
        println!(
            "lake {:?}",
            terrane_core::landform::lake(seed, x as f32, z as f32, &|x, z, roll| {
                terrane_core::terrain::lake_allowed(seed, x, z, roll)
            })
        );
        let (wx, wz) = (x as f32, z as f32);
        println!(
            "rivernet raw (unwarped) {:?}",
            terrane_core::rivernet::nearest(seed, wx, wz)
        );
        return Ok(());
    }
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
                let mut c = [150.0 - 120.0 * t, 225.0 - 150.0 * t, 235.0 - 95.0 * t];
                if ws[k] > SEA {
                    c[1] += 20.0;
                    c[0] -= 20.0;
                }
                c
            } else {
                // Hill shade from the slope toward the north-west light.
                let l = hs[k.saturating_sub(1)] - hs[k];
                let u = hs[k.saturating_sub(N)] - hs[k];
                let shade = (1.0 + 0.22 * (l + u) as f32 / step as f32).clamp(0.4, 1.6);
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
