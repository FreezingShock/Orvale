//! Generated water never stands taller than what holds it. Before the drainage network (7 Dec 2026) a river's level
//! could be read hundreds of blocks away, so one column held water at 103 beside another at 77 (a "water icicle"),
//! and a valley's whole width took the river's level, so dips beside a river filled and stood over their banks.
use std::sync::Arc;
use terrane_core::{gen::Generator, plan::WorldPlan, terrain::WATER_STEP};

/// The most two side-by-side water surfaces may differ: a steep river comes down in falls of up to
/// `rivernet::FALL_STEP` (rounded to whole water steps), the tallest `gen::add_falls` draws as flowing water (12 Dec
/// 2026; before, 2 water steps).
const MAX_JUMP: i32 = 16;

/// Checks the `n` by `n` square of columns centred on (cx, cz). Returns how many wet columns it saw.
fn check(seed: u64, cx: i32, cz: i32, n: i32) -> usize {
    let g = Generator::new(Arc::new(WorldPlan::new(seed)));
    let s: Vec<_> = (0..n * n)
        .map(|k| {
            g.terrain
                .surface((cx - n / 2 + k % n) as f32, (cz - n / 2 + k / n) as f32)
        })
        .collect();
    let at = |i: i32, k: i32| s[(i + k * n) as usize];
    let mut wet = 0;
    let mut low_banks = 0;
    for k in 1..n - 1 {
        for i in 1..n - 1 {
            let c = at(i, k);
            if c.h.floor() as i32 >= c.water {
                continue;
            }
            wet += 1;
            let (x, z) = (cx - n / 2 + i, cz - n / 2 + k);
            for (di, dk) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let o = at(i + di, k + dk);
                let ground = o.h.floor() as i32;
                if ground < o.water {
                    assert!(
                        c.water - o.water <= MAX_JUMP,
                        "seed {seed}: water at {} beside water at {} at ({x}, {z})",
                        c.water,
                        o.water
                    );
                } else {
                    // A dry bank may sit a step under the water: the generator raises it to the water (`seal_bank`).
                    // At the corner of a fall, or where two rivers at different levels run side by side, it can sit
                    // lower; `seal_bank` raises those too. They must stay rare (`LOW_BANK_SHARE`).
                    if c.water - ground > WATER_STEP as i32 {
                        low_banks += 1;
                    }
                    assert!(
                        c.water - ground <= MAX_JUMP,
                        "seed {seed}: water at {} beside dry ground at {ground} at ({x}, {z})",
                        c.water
                    );
                }
            }
        }
    }
    assert!(
        low_banks as f32 <= LOW_BANK_SHARE * wet as f32,
        "seed {seed}: {low_banks} dry banks more than a water step under the water, of {wet} wet columns"
    );
    wet
}

/// The largest share of wet columns that may have a dry bank more than a water step under their water (12 Dec 2026:
/// at most about 0.2% in six 640-block squares on seeds 7, 2026 and 1).
const LOW_BANK_SHARE: f32 = 0.004;

#[test]
fn water_never_stands_over_its_banks_near_the_origin() {
    for seed in [7u64, 2026, 1] {
        assert!(
            check(seed, 0, 0, 640) > 1000,
            "seed {seed}: too little water to test"
        );
    }
}

/// The places the old rivers stood water far over its banks.
#[test]
fn the_old_water_icicles_are_gone() {
    for (seed, x, z) in [
        (2026u64, 1426, 1174),
        (1, -349, 1392),
        (1, 778, 1025),
        (99, 1279, -693),
    ] {
        check(seed, x, z, 200);
    }
}
