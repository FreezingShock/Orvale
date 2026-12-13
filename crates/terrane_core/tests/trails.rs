//! Trails run over land and bend round water (a trail point under the sea is cut, never walkable). The plan routes
//! each trail before any chunk exists.
use std::sync::Arc;
use terrane_core::{block::Block, gen::Generator, plan::WorldPlan, SEA};

const SEEDS: [u64; 4] = [7, 2026, 1, 42];

/// Points every 2 blocks along a trail's polyline.
fn samples(line: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for w in line.windows(2) {
        let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let n = ((dx * dx + dz * dz).sqrt() / 2.0).ceil().max(1.0) as i32;
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push((w[0].0 + dx * t, w[0].1 + dz * t));
        }
    }
    if let Some(&last) = line.last() {
        out.push(last);
    }
    out
}

#[test]
fn trails_run_over_land_only() {
    for seed in SEEDS {
        let plan = WorldPlan::new(seed);
        let mut routed = 0;
        for (r, line) in plan.trails.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            routed += 1;
            let (a, b) = plan.routes[r];
            for (x, z) in samples(line) {
                let near_lm = plan
                    .landmarks
                    .iter()
                    .any(|lm| lm.rim_distance(x, z) < lm.radius * 1.6);
                // The route is laid out in warped space and stands at its real position now; where that is under the
                // sea the profile cuts the trail, so only walkable points must be on land.
                if near_lm || plan.trail_distance(x, z) > 0.6 {
                    continue;
                }
                // The profile is built on the carved ground, so a walkable point is judged by its profile height.
                let Some((_, h)) = plan.trail_ground(x, z) else {
                    continue;
                };
                assert!(
                    h > SEA as f32,
                    "seed {seed} route {a}-{b}: trail point ({x:.0}, {z:.0}) is under the sea (ground {h:.1})"
                );
            }
        }
        assert!(
            routed >= 1,
            "seed {seed}: no route joins two landmarks by land"
        );
    }
}

#[test]
fn no_path_tile_sits_below_the_sea_or_in_the_ocean() {
    for seed in SEEDS {
        let plan = Arc::new(WorldPlan::new(seed));
        let g = Generator::new(plan.clone());
        for line in &plan.trails {
            for (x, z) in samples(line) {
                let c = g.terrain.column(x.round() as i32, z.round() as i32, 0);
                if c.top == Block::Path {
                    assert!(
                        c.height >= SEA,
                        "seed {seed}: path tile at ({x:.0}, {z:.0}) under the sea"
                    );
                    assert_ne!(
                        format!("{:?}", c.biome),
                        "Ocean",
                        "seed {seed}: path tile at ({x:.0}, {z:.0}) in the ocean"
                    );
                }
            }
        }
    }
}

#[test]
fn trail_routing_is_deterministic() {
    for seed in SEEDS {
        assert_eq!(
            WorldPlan::new(seed).trails,
            WorldPlan::new(seed).trails,
            "seed {seed}"
        );
    }
}

#[test]
fn trails_keep_their_grade_under_the_cap() {
    // The router refuses steps steeper than 1.5 blocks per block on its 16-block grid. Sampled every 2 blocks along
    // the polyline the grade can read a little steeper, so 2.0 is the bound the test enforces.
    for seed in SEEDS {
        let plan = WorldPlan::new(seed);
        for line in plan.trails.iter() {
            // Every trail, fallbacks included, is carved so no step runs over the cap.
            if line.is_empty() {
                continue;
            }
            let pts = samples(line);
            for w in pts.windows(2) {
                let near_lm = plan
                    .landmarks
                    .iter()
                    .any(|lm| lm.rim_distance(w[0].0, w[0].1) < lm.radius * 1.6);
                if near_lm {
                    continue;
                }
                let h0 = terrane_core::terrain::coarse_height(seed, w[0].0, w[0].1);
                let h1 = terrane_core::terrain::coarse_height(seed, w[1].0, w[1].1);
                let d = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2))
                    .sqrt()
                    .max(1e-3);
                let grade = (h1 - h0).abs() / d;
                assert!(
                    grade <= 2.0,
                    "seed {seed}: trail grade {grade:.2} at ({:.0}, {:.0})",
                    w[0].0,
                    w[0].1
                );
            }
        }
    }
}

#[test]
fn every_landmark_pair_that_land_can_join_is_joined() {
    // The switchback fallback runs for any route the grade cap cuts off, so the trail count matches the count of
    // pairs that land can join with no limit at all.
    for seed in SEEDS {
        let plan = WorldPlan::new(seed);
        let routed = plan.trails.iter().filter(|l| !l.is_empty()).count();
        assert_eq!(
            routed,
            plan.joinable_routes(),
            "seed {seed}: trails joined {routed} of the joinable routes"
        );
    }
}
