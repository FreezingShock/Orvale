//! A trail's ground follows its smoothed profile: neighbouring path tiles differ by at most one block in height,
//! and no path tile sits under the sea.
use std::sync::Arc;
use terrane_core::{block::Block, gen::Generator, plan::WorldPlan, SEA};

const SEEDS: [u64; 4] = [7, 2026, 1, 42];

/// Points one block apart along a trail's polyline.
fn unit_samples(line: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for w in line.windows(2) {
        let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let n = ((dx * dx + dz * dz).sqrt()).ceil().max(1.0) as i32;
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push((w[0].0 + dx * t, w[0].1 + dz * t));
        }
    }
    out
}

#[test]
fn path_tiles_step_at_most_one_block() {
    for seed in SEEDS {
        let plan = Arc::new(WorldPlan::new(seed));
        let g = Generator::new(plan.clone());
        let mut pairs = 0;
        for line in plan.trails.iter() {
            let mut prev: Option<(i32, i32)> = None;
            for (x, z) in unit_samples(line) {
                let (xi, zi) = (x.round() as i32, z.round() as i32);
                let c = g.terrain.column(xi, zi, 0);
                if c.top != Block::Path {
                    prev = None;
                    continue;
                }
                assert!(
                    c.height >= SEA,
                    "seed {seed}: path under the sea at ({xi}, {zi})"
                );
                if let Some((px, pz)) = prev {
                    let pc = g.terrain.column(px, pz, 0);
                    let step = (c.height - pc.height).abs();
                    assert!(
                        step <= 1,
                        "seed {seed}: path steps {step} blocks at ({xi}, {zi})"
                    );
                    pairs += 1;
                }
                prev = Some((xi, zi));
            }
        }
        assert!(pairs > 0, "seed {seed}: no path tiles found");
    }
}
