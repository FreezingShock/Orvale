//! A flat biome map: each biome in its own colour over a hillshade, with the share of land each biome takes and the
//! nearest patch of each biome to spawn. A dev tool for biome placement; no window, no GPU.
//! Usage: cargo run --release -p terrane_core --bin biomemap -- [seed] [output folder] [blocks per pixel] [pixels]
use terrane_core::{
    plan::WorldPlan,
    terrain::{Biome, Terrain},
    SEA,
};

const NAMES: [(Biome, &str, [u8; 3]); 14] = [
    (Biome::Ocean, "ocean", [52, 96, 150]),
    (Biome::Beach, "beach", [226, 206, 150]),
    (Biome::Meadow, "meadow", [120, 190, 80]),
    (Biome::Forest, "forest", [40, 120, 52]),
    (Biome::PineForest, "pine", [24, 74, 60]),
    (Biome::Autumn, "autumn", [200, 150, 50]),
    (Biome::Desert, "desert", [232, 196, 110]),
    (Biome::Snow, "snow", [236, 240, 250]),
    (Biome::Highland, "highland", [150, 140, 130]),
    (Biome::Marsh, "marsh", [70, 100, 80]),
    (Biome::Steppe, "steppe", [176, 168, 90]),
    (Biome::MapleSpruce, "maple-spruce", [180, 44, 50]),
    (Biome::Cherry, "cherry", [244, 160, 200]),
    (Biome::OldGrowth, "old-growth", [20, 70, 60]),
];

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    // `biomemap at <seed> x z [x z ...]`: print the biome and ground height of each point, for placing a camera.
    if a.get(1).map(String::as_str) == Some("at") {
        let seed: u64 = a[2].parse().unwrap_or(7);
        let terrain = Terrain::new(std::sync::Arc::new(WorldPlan::new(seed)));
        for p in a[3..].chunks(2) {
            let (x, z) = (p[0].parse().unwrap_or(0), p[1].parse().unwrap_or(0));
            let c = terrain.column(x, z, 0);
            println!(
                "{x} {z}: {:?} ground {} water {} trees {:.2}",
                c.biome, c.height, c.water, c.tree_density
            );
        }
        return Ok(());
    }
    let seed: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let out = std::path::PathBuf::from(a.get(2).cloned().unwrap_or_else(|| ".".into()));
    let step: i32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(8);
    let n: usize = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(768);
    let cx: i32 = a.get(5).and_then(|s| s.parse().ok()).unwrap_or(0);
    let cz: i32 = a.get(6).and_then(|s| s.parse().ok()).unwrap_or(0);
    std::fs::create_dir_all(&out)?;
    let terrain = Terrain::new(std::sync::Arc::new(WorldPlan::new(seed)));
    let mut px = vec![0u8; n * n * 3];
    let mut hs = vec![0i32; n * n];
    let mut kind = vec![0usize; n * n];
    let mut count = [0usize; 14];
    let mut nearest = [(i64::MAX, 0, 0); 14];
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (
                cx + (i as i32 - n as i32 / 2) * step,
                cz + (j as i32 - n as i32 / 2) * step,
            );
            let c = terrain.column(x, z, 0);
            hs[i + j * n] = c.height.max(SEA);
            let k = NAMES.iter().position(|e| e.0 == c.biome).unwrap();
            count[k] += 1;
            kind[i + j * n] = k;
            let d = x as i64 * x as i64 + z as i64 * z as i64;
            if d < nearest[k].0 {
                nearest[k] = (d, x, z);
            }
            let mut rgb = NAMES[k].2;
            if c.water > c.height && c.biome != Biome::Ocean {
                rgb = [70, 130, 190];
            }
            px[(i + j * n) * 3..][..3].copy_from_slice(&rgb);
        }
    }
    for j in 1..n {
        for i in 1..n {
            let s = (1.0 + (hs[i + j * n] - hs[i - 1 + (j - 1) * n]) as f32 * 0.05).clamp(0.6, 1.4);
            for k in 0..3 {
                let p = &mut px[(i + j * n) * 3 + k];
                *p = (*p as f32 * s).min(255.0) as u8;
            }
        }
    }
    let land: usize = count.iter().skip(1).sum();
    println!(
        "seed {seed}: {}x{} blocks",
        n as i32 * step,
        n as i32 * step
    );
    for (k, e) in NAMES.iter().enumerate() {
        let (d, x, z) = nearest[k];
        println!(
            "  {:<13} {:>5.1}% of land   nearest {}",
            e.1,
            if k == 0 {
                0.0
            } else {
                100.0 * count[k] as f32 / land.max(1) as f32
            },
            if d == i64::MAX {
                "none".to_string()
            } else {
                format!("{x}, {z} ({:.0} blocks)", (d as f64).sqrt())
            }
        );
    }
    // Which land biomes touch: neighbouring map cells with different biomes, as a share of all land borders. Hot
    // desert beside snow is what a realistic map must not show, so those two are printed on their own line.
    let mut pairs = std::collections::BTreeMap::<(usize, usize), usize>::new();
    for j in 0..n {
        for i in 0..n {
            for (di, dj) in [(1, 0), (0, 1)] {
                if i + di < n && j + dj < n {
                    let (a, b) = (kind[i + j * n], kind[i + di + (j + dj) * n]);
                    if a != b && a != 0 && b != 0 {
                        *pairs.entry((a.min(b), a.max(b))).or_default() += 1;
                    }
                }
            }
        }
    }
    let total: usize = pairs.values().sum();
    let idx = |b: Biome| NAMES.iter().position(|e| e.0 == b).unwrap();
    let share = |a: Biome, b: Biome| {
        let key = (idx(a).min(idx(b)), idx(a).max(idx(b)));
        100.0 * pairs.get(&key).copied().unwrap_or(0) as f32 / total.max(1) as f32
    };
    println!(
        "  borders: desert|snow {:.2}%  desert|pine {:.2}%  desert|steppe {:.1}%  snow|pine {:.1}%  snow|highland {:.1}%",
        share(Biome::Desert, Biome::Snow),
        share(Biome::Desert, Biome::PineForest),
        share(Biome::Desert, Biome::Steppe),
        share(Biome::Snow, Biome::PineForest),
        share(Biome::Snow, Biome::Highland)
    );
    let path = out.join(format!("biomes_{seed}_{cx}_{cz}_{step}.ppm"));
    let mut f = std::fs::File::create(&path)?;
    use std::io::Write;
    write!(f, "P6\n{n} {n}\n255\n")?;
    f.write_all(&px)?;
    println!("-> {}", path.display());
    Ok(())
}
