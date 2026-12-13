//! The spawn plaza stands on mainland, never on a small islet. Where the origin is sea, the plan moves the spawn to the
//! nearest large land site (`plan::spawn_site`). This test checks the disc round the chosen spawn is mostly land.

use terrane_core::{plan::WorldPlan, terrain::base_height, SEA};

/// The share of a 96-block disc that must be dry land round the spawn (the same rule `spawn_site` uses).
fn land_share(seed: u64, x: i32, z: i32) -> (u32, u32) {
    let (mut land, mut total) = (0u32, 0u32);
    for j in -6i32..=6 {
        for i in -6i32..=6 {
            let (dx, dz) = (i * 16, j * 16);
            if dx * dx + dz * dz > 96 * 96 {
                continue;
            }
            total += 1;
            if base_height(seed, (x + dx) as f32, (z + dz) as f32) > SEA as f32 + 1.0 {
                land += 1;
            }
        }
    }
    (land, total)
}

#[test]
fn spawn_stands_on_the_mainland_not_an_islet() {
    // Seeds 2, 8, 21, 29 and 42 had the origin in the sea before this change. 7 and 1 are the usual test seeds.
    for seed in [2u64, 8, 21, 29, 42, 7, 1] {
        let plan = WorldPlan::new(seed);
        let lm = &plan.landmarks[0];
        let (land, total) = land_share(seed, lm.x, lm.z);
        // A coastal origin keeps its spawn at half land (`ORIGIN_SHARE`); a moved spawn needs three quarters.
        let need = if (lm.x, lm.z) == (0, 0) { 0.5 } else { 0.75 };
        assert!(
            land as f32 >= need * total as f32,
            "seed {seed}: spawn at ({}, {}) has {land} of {total} land samples in its disc",
            lm.x,
            lm.z
        );
    }
}

#[test]
fn spawn_site_is_deterministic_and_near_the_origin() {
    for seed in [2u64, 8, 29] {
        let a = terrane_core::plan::spawn_site(seed);
        assert_eq!(a, terrane_core::plan::spawn_site(seed), "seed {seed}");
        assert!(
            a.0.abs().max(a.1.abs()) <= 640,
            "seed {seed}: spawn {a:?} too far out"
        );
    }
}
