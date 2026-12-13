//! A river that runs into a lake shares the lake's bed and surface: no strip of dry ground (a river's bank or the lake's
//! own sloping shore) stands across the water with foam on both sides. Seeds 7 and 2198 had such walls (12 Dec 2026):
//! 122 and 217 wall columns in the two squares below before the fix, a few dozen after.
use std::sync::Arc;
use terrane_core::{gen::Generator, plan::WorldPlan, SEA};

/// Dry columns with the same raised water on both sides within three blocks, in the `2r+1` square round (cx, cz).
fn walls(seed: u64, cx: i32, cz: i32, r: i32) -> usize {
    let g = Generator::new(Arc::new(WorldPlan::new(seed)));
    let n = 2 * r + 1;
    let col: Vec<(i32, i32)> = (0..n * n)
        .map(|k| {
            let c = g.terrain.column(cx - r + k % n, cz - r + k / n, 0);
            (c.height, c.water)
        })
        .collect();
    let wet = |i: i32, j: i32| {
        if i < 0 || j < 0 || i >= n || j >= n {
            return None;
        }
        let (h, w) = col[(j * n + i) as usize];
        (h < w && w > SEA).then_some(w)
    };
    let mut out = 0;
    for j in 0..n {
        for i in 0..n {
            let (h, w) = col[(j * n + i) as usize];
            if h < w {
                continue;
            }
            let hit = [(1, 0), (0, 1)].iter().any(|&(dx, dz)| {
                (1..=3).any(|a| {
                    (1..=3).any(|b| {
                        matches!((wet(i + dx * a, j + dz * a), wet(i - dx * b, j - dz * b)), (Some(p), Some(q)) if p == q)
                    })
                })
            });
            out += hit as usize;
        }
    }
    out
}

#[test]
fn rivers_do_not_wall_off_the_lakes_they_run_into() {
    let a = walls(2198, 336, 16, 60);
    let b = walls(7, -240, -368, 60);
    assert!(a <= 80, "seed 2198 lake at 336,16: {a} wall columns");
    assert!(b <= 40, "seed 7 lake at -240,-368: {b} wall columns");
}
