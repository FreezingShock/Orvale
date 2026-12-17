//! Ground-plant census: `cargo run --release -p orvale_core --bin grasscensus -- [seed ...]`.
//!
//! Generates real ground columns over a wide sample (every third chunk column in a 97 x 97 chunk square round the
//! spawn, about 1,100 chunk columns, 1.1 M ground columns per seed) and runs the plant rules on each one. Per biome it
//! prints how much ground is planted, the plants by kind and model variant, the mean vertex count a planted column
//! costs (full detail), and how far a tinted plant's colour is from the ground colour under it. It is the audit tool
//! for `placement.rs`: run it before and after a rule change and compare the tables.
//!
//! `grasscensus find <family> [seed] [biome]` instead prints the ground spot (x, ground height, z) within 600 blocks of the
//! spawn whose 9 x 9 block patch holds the most plants of that family, for placing a capture preset.
use orvale_core::placement::{place, plant_tint, SpriteIndex};
use orvale_core::sprites::world_library;
use std::collections::BTreeMap;
use std::sync::Arc;
use terrane_core::{fine::mesh_index, gen::Generator, plan::WorldPlan, terrain::Biome, CS};

#[derive(Default)]
struct Tally {
    ground: u64,
    planted: u64,
    verts: u64,
    tint_err: f64,
    tinted: u64,
    names: BTreeMap<&'static str, u64>,
    name_verts: BTreeMap<&'static str, u64>,
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("find") {
        return find();
    }
    let seeds: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let seeds = if seeds.is_empty() {
        vec![7, 2026, 1]
    } else {
        seeds
    };
    // What the game pays once at start-up, on its own thread (`render/setup.rs`): the sprite entries and the library.
    let t = std::time::Instant::now();
    let lib = world_library();
    let lib_ms = t.elapsed().as_secs_f64() * 1e3;
    let index = SpriteIndex::new();
    let mut all: BTreeMap<String, Tally> = BTreeMap::new();
    for &seed in &seeds {
        let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
        let gen = Generator::new(plan.clone());
        for cz in (-48..=48).step_by(3) {
            for cx in (-48..=48).step_by(3) {
                let cols = gen.columns(0, cx, cz);
                for k in 0..CS {
                    for i in 0..CS {
                        let c = &cols[i + k * CS];
                        if c.biome == Biome::Ocean || c.height < terrane_core::SEA {
                            continue;
                        }
                        let (x, z) = (cx * CS as i32 + i as i32, cz * CS as i32 + k as i32);
                        let t = all.entry(format!("{:?}", c.biome)).or_default();
                        t.ground += 1;
                        if let Some(p) = place(seed, &plan, x, z, c) {
                            t.planted += 1;
                            *t.names.entry(p.name).or_default() += 1;
                            match index.get(p.name, p.tint, p.step) {
                                Some(id) => {
                                    let v = lib.mesh(mesh_index(id, false)).verts.len() as u64;
                                    t.verts += v;
                                    *t.name_verts.entry(p.name).or_default() += v;
                                }
                                None => *t.names.entry("(no sprite)").or_default() += 1,
                            }
                            if p.tint.is_some() {
                                let pt = plant_tint(c);
                                let d: f64 = (0..3)
                                    .map(|i| (pt[i] as f64 - c.grass[i] as f64).powi(2))
                                    .sum::<f64>()
                                    .sqrt();
                                t.tint_err += d;
                                t.tinted += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("seeds {seeds:?}, every third chunk column in -48..=48 (CS {CS})");
    println!(
        "{:<12} {:>9} {:>7} {:>9} {:>8}  kinds (share of plants)",
        "biome", "ground", "cover", "verts/pl", "tint_err"
    );
    for (b, t) in &all {
        let cover = t.planted as f64 / t.ground.max(1) as f64;
        let vpp = t.verts as f64 / t.planted.max(1) as f64;
        let te = t.tint_err / t.tinted.max(1) as f64;
        let mut kinds: Vec<_> = t.names.iter().collect();
        kinds.sort_by(|a, b| b.1.cmp(a.1));
        let kinds: Vec<String> = kinds
            .iter()
            .take(12)
            .map(|(n, c)| format!("{n} {:.0}%", **c as f64 * 100.0 / t.planted.max(1) as f64))
            .collect();
        println!(
            "{b:<12} {:>9} {:>6.1}% {vpp:>9.0} {te:>8.1}  {}",
            t.ground,
            cover * 100.0,
            kinds.join(", ")
        );
    }
    // `GRASSCENSUS_BIOME=<Biome>` adds that biome's vertex cost per plant kind.
    if let Ok(b) = std::env::var("GRASSCENSUS_BIOME") {
        if let Some(t) = all.get(&b) {
            println!("{b}: kind, plants, mean vertices");
            for (n, c) in &t.names {
                let v = t.name_verts.get(n).copied().unwrap_or(0);
                println!("  {n:<22} {c:>7} {:>6}", v / (*c).max(1));
            }
        }
    }
    println!(
        "library: {} props, {} meshes, {:.1} MB of vertex and index data, built in {lib_ms:.0} ms",
        lib.prop_count(),
        lib.mesh_count(),
        (0..lib.mesh_count())
            .map(|i| lib.mesh(i).bytes())
            .sum::<usize>() as f64
            / 1e6
    );
}

/// The `find` mode: see the module doc.
fn find() {
    let family = std::env::args()
        .nth(2)
        .expect("grasscensus find <family> [seed]");
    let seed: u64 = std::env::args()
        .nth(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    // An optional biome name (`Desert`, `Beach`, ...) keeps only plants on that biome's ground.
    let biome = std::env::args().nth(4);
    let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
    let gen = Generator::new(plan.clone());
    let mut best = (0u32, 0i32, 0i32, 0i32);
    for cz in -18..18 {
        for cx in -18..18 {
            let cols = gen.columns(0, cx, cz);
            let mut grid = [[false; CS]; CS];
            for k in 0..CS {
                for i in 0..CS {
                    let (x, z) = (cx * CS as i32 + i as i32, cz * CS as i32 + k as i32);
                    let c = &cols[i + k * CS];
                    let here = biome
                        .as_ref()
                        .is_none_or(|b| *b == format!("{:?}", c.biome));
                    grid[k][i] = here
                        && place(seed, &plan, x, z, c).is_some_and(|p| {
                            orvale_core::grass_models::family_of(p.name) == family
                        });
                }
            }
            for k in (4..CS - 4).step_by(4) {
                for i in (4..CS - 4).step_by(4) {
                    let n: u32 = (k - 4..=k + 4)
                        .flat_map(|kk| (i - 4..=i + 4).map(move |ii| (kk, ii)))
                        .filter(|&(kk, ii)| grid[kk][ii])
                        .count() as u32;
                    if n > best.0 {
                        let c = &cols[i + k * CS];
                        best = (
                            n,
                            cx * CS as i32 + i as i32,
                            c.height,
                            cz * CS as i32 + k as i32,
                        );
                    }
                }
            }
        }
    }
    println!(
        "{family} seed {seed}: {} plants in the 9 x 9 round x {} z {} (ground {})",
        best.0, best.1, best.3, best.2
    );
}
