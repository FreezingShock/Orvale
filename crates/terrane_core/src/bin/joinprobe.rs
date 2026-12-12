//! Finds and draws where river, lake and ocean water meets itself badly:
//! `cargo run --release -p terrane_core --bin joinprobe -- <seed> [reach] [step]` counts walls (a dry column with the same
//! raised water on two opposite sides within 3 blocks) and prints the busiest 64-block squares.
//! `... -- map <seed> <x> <z> <r> <out.png>` draws one square: dry grey by height, sea blue, each raised water top a hue.
use terrane_core::{terrain::Terrain, world::World, SEA};

fn grid(t: &Terrain, x0: i32, z0: i32, r: i32) -> (usize, Vec<(i32, i32)>) {
    let n = (2 * r + 1) as usize;
    let mut g = vec![(0, 0); n * n];
    for j in 0..n {
        for i in 0..n {
            let c = t.column(x0 - r + i as i32, z0 - r + j as i32, 0);
            g[j * n + i] = (c.height, c.water);
        }
    }
    (n, g)
}

fn walls(n: usize, g: &[(i32, i32)]) -> Vec<(usize, usize)> {
    let wet = |i: i32, j: i32| -> Option<i32> {
        if i < 0 || j < 0 || i >= n as i32 || j >= n as i32 {
            return None;
        }
        let (h, w) = g[j as usize * n + i as usize];
        (h < w && w > SEA).then_some(w)
    };
    let mut out = vec![];
    for j in 0..n as i32 {
        for i in 0..n as i32 {
            let (h, w) = g[j as usize * n + i as usize];
            if h < w {
                continue;
            }
            for (dx, dz) in [(1, 0), (0, 1)] {
                for a in 1..=3 {
                    for b in 1..=3 {
                        if let (Some(p), Some(q)) =
                            (wet(i + dx * a, j + dz * a), wet(i - dx * b, j - dz * b))
                        {
                            if p == q {
                                out.push((i as usize, j as usize));
                            }
                        }
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("row") {
        let seed: u64 = a[2].parse().unwrap();
        let (x0, z0, n): (i32, i32, i32) = (
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
            a[5].parse().unwrap(),
        );
        let world = World::new(seed, 8 << 20, None);
        let t = Terrain {
            plan: world.plan.clone(),
        };
        for x in x0..x0 + n {
            let c = t.column(x, z0, 0);
            let sf = t.surface(x as f32, z0 as f32);
            let r = terrane_core::landform::river(seed, x as f32, z0 as f32);
            let g = r.great();
            let st = r.stream();
            println!(
                "x {x}: h {} water {} surf_h {:.2} lake {:.2} | great ch {:.2} past {:.1} lvl {:.1} | stream ch {:.2} past {:.1} lvl {:.1}",
                c.height, c.water, sf.h, terrane_core::landform::lake_strength(seed, x as f32, z0 as f32),
                g.channel, g.past.min(99.0), g.level, st.channel, st.past.min(99.0), st.level
            );
        }
        return;
    }
    if a.get(1).map(String::as_str) == Some("map") {
        let seed: u64 = a[2].parse().unwrap();
        let (x0, z0, r): (i32, i32, i32) = (
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
            a[5].parse().unwrap(),
        );
        let world = World::new(seed, 8 << 20, None);
        let t = Terrain {
            plan: world.plan.clone(),
        };
        let (n, g) = grid(&t, x0, z0, r);
        let wl = walls(n, &g);
        let scale = 4usize;
        let mut rgb = vec![0u8; n * scale * n * scale * 3];
        for j in 0..n {
            for i in 0..n {
                let (h, w) = g[j * n + i];
                let col: [u8; 3] = if h < w {
                    if w == SEA {
                        let d = ((SEA - h) as f32 / 12.0).min(1.0);
                        [
                            (30.0 - 20.0 * d) as u8,
                            (90.0 - 50.0 * d) as u8,
                            (200.0 - 90.0 * d) as u8,
                        ]
                    } else {
                        let k = ((w - SEA) / 2) as usize % 6;
                        [
                            [255, 200, 40],
                            [60, 220, 90],
                            [240, 60, 200],
                            [40, 220, 220],
                            [250, 120, 40],
                            [170, 110, 255],
                        ][k]
                    }
                } else {
                    let v = (90 + ((h - SEA).clamp(-2, 40) * 3)) as u8;
                    [v, v, v - 10]
                };
                let col = if wl.binary_search(&(i, j)).is_ok() {
                    [255, 0, 0]
                } else {
                    col
                };
                for dj in 0..scale {
                    for di in 0..scale {
                        let o = ((j * scale + dj) * n * scale + i * scale + di) * 3;
                        rgb[o..o + 3].copy_from_slice(&col);
                    }
                }
            }
        }
        terrane_core::png::write_rgb(std::path::Path::new(&a[6]), n * scale, n * scale, &rgb)
            .unwrap();
        println!("walls {}", wl.len());
        return;
    }
    let seed: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let reach: i32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(400);
    let world = World::new(seed, 8 << 20, None);
    let t = Terrain {
        plan: world.plan.clone(),
    };
    let sq = 64;
    let mut best = vec![];
    let mut total = 0;
    let mut z = -reach;
    while z < reach {
        let mut x = -reach;
        while x < reach {
            let (n, g) = grid(&t, x + sq / 2, z + sq / 2, sq / 2);
            let w = walls(n, &g).len();
            total += w;
            if w > 0 {
                best.push((w, x + sq / 2, z + sq / 2));
            }
            x += sq;
        }
        z += sq;
    }
    best.sort_by(|a, b| b.cmp(a));
    println!("seed {seed} reach {reach}: wall columns {total}");
    for (w, x, z) in best.iter().take(6) {
        println!("  {w} at {x},{z}");
    }
}
