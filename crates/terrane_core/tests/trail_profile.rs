//! A trail's ground follows its smoothed profile: path tiles that touch differ by at most one block in height, and
//! no path tile sits under the sea. Checked on every pair of side-by-side path tiles within 6 blocks of a trail's
//! sample points, not only along the centre line, so a second leg of the trail beside the first cannot hide.
use std::collections::HashMap;
use std::sync::Arc;
use terrane_core::{block::Block, gen::Generator, plan::WorldPlan, SEA};

const SEEDS: [u64; 4] = [7, 2026, 1, 42];

/// Points a few blocks apart along a trail's polyline.
fn samples(line: &[(f32, f32)], step: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for w in line.windows(2) {
        let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let n = ((dx * dx + dz * dz).sqrt() / step).ceil().max(1.0) as i32;
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push((w[0].0 + dx * t, w[0].1 + dz * t));
        }
    }
    out
}

#[test]
fn touching_path_tiles_step_at_most_one_block() {
    for seed in SEEDS {
        let plan = Arc::new(WorldPlan::new(seed));
        let g = Generator::new(plan.clone());
        // Height of each path tile seen, by position.
        let mut tiles: HashMap<(i32, i32), i32> = HashMap::new();
        for line in plan.trails.iter() {
            for (x, z) in samples(line, 5.0) {
                let (cx, cz) = (x.round() as i32, z.round() as i32);
                for dz in -6..=6 {
                    for dx in -6..=6 {
                        let p = (cx + dx, cz + dz);
                        if tiles.contains_key(&p) {
                            continue;
                        }
                        let c = g.terrain.column(p.0, p.1, 0);
                        if c.top == Block::Path {
                            assert!(c.height >= SEA, "seed {seed}: path under the sea at {p:?}");
                            tiles.insert(p, c.height);
                        }
                    }
                }
            }
        }
        let mut pairs = 0;
        let mut bad = Vec::new();
        for (&(x, z), &h) in &tiles {
            for n in [(x + 1, z), (x, z + 1)] {
                if let Some(&h2) = tiles.get(&n) {
                    pairs += 1;
                    if (h - h2).abs() > 1 {
                        bad.push(((x, z), n, (h - h2).abs()));
                    }
                }
            }
        }
        eprintln!(
            "TILES seed {seed}: {} path tiles, {pairs} touching pairs, {} steps over one block",
            tiles.len(),
            bad.len()
        );
        bad.sort();
        assert!(
            bad.is_empty(),
            "seed {seed}: {} touching path tiles differ by more than one block, first {:?}",
            bad.len(),
            &bad[..bad.len().min(3)]
        );
        assert!(pairs > 0, "seed {seed}: no path tiles found");
    }
}
