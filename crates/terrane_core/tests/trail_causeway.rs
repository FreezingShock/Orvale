//! A path never stands on a causeway: every path tile is within a few blocks of the ground there would be with no
//! trail. (Graded river valleys carve far below the trail's profile; the trail must not fill them in.)
use std::sync::Arc;
use terrane_core::{block::Block, gen::Generator, plan::WorldPlan};

const SEEDS: [u64; 4] = [7, 2026, 1, 42];

#[test]
fn path_tiles_stay_near_the_natural_ground() {
    for seed in SEEDS {
        let plan = Arc::new(WorldPlan::new(seed));
        let g = Generator::new(plan.clone());
        let (mut tiles, mut worst, mut bad) = (0, 0.0f32, 0);
        let mut first = None;
        for line in plan.trails.iter() {
            for w in line.windows(2) {
                let n = (((w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)) / 20.0)
                    .ceil()
                    .max(1.0) as i32;
                for k in 0..n {
                    let t = k as f32 / n as f32;
                    let (cx, cz) = (
                        (w[0].0 + (w[1].0 - w[0].0) * t).round() as i32,
                        (w[0].1 + (w[1].1 - w[0].1) * t).round() as i32,
                    );
                    for dz in (-30..=30).step_by(4) {
                        for dx in (-30..=30).step_by(4) {
                            let (x, z) = (cx + dx, cz + dz);
                            let c = g.terrain.column(x, z, 0);
                            if c.top != Block::Path {
                                continue;
                            }
                            // A ford over a river or the shore is meant to stand a little over the water.
                            let wet = (-6..=6).step_by(6).any(|a| {
                                (-6..=6).step_by(6).any(|b| {
                                    let n = g.terrain.column(x + a, z + b, 0);
                                    n.height < n.water
                                })
                            });
                            if wet || c.height - c.water <= 4 {
                                continue;
                            }
                            tiles += 1;
                            let gap = (c.height as f32 + 0.5
                                - g.terrain.natural_height(x as f32, z as f32))
                            .abs();
                            worst = worst.max(gap);
                            if gap > 4.0 {
                                bad += 1;
                                first.get_or_insert((x, z, gap));
                            }
                        }
                    }
                }
            }
        }
        println!(
            "CAUSEWAY seed {seed}: {tiles} path tiles, worst gap {worst:.1}, {bad} over 4 blocks"
        );
        assert!(bad == 0, "seed {seed}: {bad} path tiles stand over 4 blocks off the natural ground, first {first:?}");
    }
}
