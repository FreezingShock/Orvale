//! Rivers and lakes above the sea: each holds its own flat water level, the water stays inside its banks, a river
//! steps down in falls of at most `MAX_FALL` blocks, and the falls are flowing water.
use std::sync::Arc;
use terrane_core::{block, gen::Generator, plan::WorldPlan, terrain::Surface, ChunkPos, CS};

const SEEDS: [u64; 3] = [7, 2026, 1];

fn generator(seed: u64) -> Generator {
    Generator::new(Arc::new(WorldPlan::new(seed)))
}

/// The surface over an `n` by `n` block square with its corner at (`x0`, `z0`).
fn surfaces(g: &Generator, x0: i32, z0: i32, n: i32) -> Vec<Surface> {
    let mut out = Vec::with_capacity((n * n) as usize);
    for k in 0..n {
        for i in 0..n {
            out.push(g.terrain.surface((x0 + i) as f32, (z0 + k) as f32));
        }
    }
    out
}

fn wet(s: &Surface) -> bool {
    (s.h.floor() as i32) < s.water
}

/// The tallest step from a river's water to the column beside it.
const MAX_FALL: f32 = 16.0;

#[test]
fn water_stays_in_its_banks_and_steps_down_in_short_falls() {
    for seed in SEEDS {
        let g = generator(seed);
        let n = 640;
        let s = surfaces(&g, -320, -320, n);
        // Rivers that reach the sea settle to its level, so the count is every wet column, not only those above it.
        let (mut wet_cols, mut falls) = (0, 0);
        for k in 1..n - 1 {
            for i in 1..n - 1 {
                let c = s[(k * n + i) as usize];
                if !wet(&c) {
                    continue;
                }
                wet_cols += 1;
                for (di, dk) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let o = s[((k + dk) * n + i + di) as usize];
                    // The block beside the water's top is ground, water as high, or (at a fall) water a step lower.
                    let beside = (o.h.floor() as i32).max(o.water);
                    if beside >= c.water {
                        continue;
                    }
                    let drop = c.water - beside;
                    // A steep stretch comes down in falls of up to `FALL_STEP` (rounded to whole water steps), the
                    // tallest `gen::add_falls` draws as flowing water (16, a hanging valley's fall).
                    assert!(
                        drop as f32 <= MAX_FALL,
                        "seed {seed}: water at ({}, {}) stands {drop} blocks over the column beside it",
                        i - 320,
                        k - 320
                    );
                    falls += 1;
                }
            }
        }
        assert!(wet_cols > 500, "seed {seed}: only {wet_cols} wet columns");
        // A fall is a short stretch across a river; most of the water has none.
        assert!(
            falls * 10 < wet_cols,
            "seed {seed}: {falls} fall faces for {wet_cols} wet columns"
        );
    }
}

#[test]
fn every_fall_is_flowing_water() {
    let g = generator(7);
    let mut checked = 0;
    for cx in -8..8 {
        for cz in -8..8 {
            let cols = g.columns(0, cx, cz);
            for (c_idx, c) in cols.iter().enumerate() {
                if c.fall == 0 {
                    continue;
                }
                let (i, k) = (c_idx % CS, c_idx / CS);
                let y = c.water + 1;
                let pos = ChunkPos::new(0, cx, y.div_euclid(CS as i32), cz);
                let chunk = g.generate(pos);
                let j = y.rem_euclid(CS as i32) as usize;
                let b = chunk.get(terrane_core::chunk::idx(i, j, k));
                // A tree or a landmark can stand there; otherwise the fall is flowing water.
                if b != 0 && !block::is_water(b) {
                    continue;
                }
                assert!(
                    block::is_flow(b),
                    "fall over column ({}, {}) at y {y} is block {b}",
                    cx * CS as i32 + i as i32,
                    cz * CS as i32 + k as i32
                );
                checked += 1;
                if checked > 40 {
                    return;
                }
            }
        }
    }
    assert!(checked > 0, "no falls found near the origin of seed 7");
}

#[test]
fn a_lake_is_flat() {
    // Every wet column of one lake holds the same water: sample the lakes near the origin of a few seeds.
    for seed in SEEDS {
        let g = generator(seed);
        let mut lakes = 0;
        for k in -30..30 {
            for i in -30..30 {
                let (x, z) = (i as f32 * 40.0, k as f32 * 40.0);
                let Some(lake) = terrane_core::landform::lake(seed, x, z, &|x, z, roll| {
                    terrane_core::terrain::lake_allowed(seed, x, z, roll)
                }) else {
                    continue;
                };
                if lake.strength < 0.9 {
                    continue;
                }
                let s = g.terrain.surface(x, z);
                let level = terrane_core::terrain::water_top(terrane_core::terrain::lake_level(
                    seed, &lake,
                ));
                // A trail can cross a lake on a causeway; elsewhere the deep middle holds the lake's level, rivers
                // running in or out included.
                if s.on_trail {
                    continue;
                }
                assert_eq!(s.water, level, "seed {seed} lake at ({x}, {z})");
                lakes += 1;
            }
        }
        assert!(lakes > 0, "seed {seed}: no lake middle sampled");
    }
}
