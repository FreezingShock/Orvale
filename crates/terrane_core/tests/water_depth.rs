//! Coarse water depths: border corners are exact, so chunks and levels meet without a seam; inside a chunk the
//! depth comes from the generated columns and stays close to an exact sample.
use std::sync::Arc;
use terrane_core::{gen::Generator, plan::WorldPlan, seabed::water_depths, ChunkPos, CS};

fn exact(g: &Generator, p: ChunkPos, x: usize, z: usize) -> i32 {
    let (ox, _, oz) = p.origin();
    let cell = p.cell();
    let s = g
        .terrain
        .surface((ox + x as i32 * cell) as f32, (oz + z as i32 * cell) as f32);
    (s.water - s.h.floor() as i32).clamp(0, 255)
}

#[test]
fn coarse_depths_are_exact_on_borders_and_close_inside() {
    let g = Generator::new(Arc::new(WorldPlan::new_at_origin(7)));
    let n = CS + 1;
    let (mut inside, mut off, mut wet) = (0usize, 0i64, 0usize);
    for lod in 1..=3u8 {
        for cz in -2..2 {
            for cx in -2..2 {
                let p = ChunkPos::new(lod, cx, 0, cz);
                let d = water_depths(&g, p);
                assert_eq!(d, water_depths(&g, p), "depths repeat");
                for z in 0..n {
                    for x in 0..n {
                        let want = exact(&g, p, x, z);
                        let got = d[x + z * n] as i32;
                        if x == 0 || z == 0 || x == CS || z == CS {
                            assert_eq!(
                                got, want,
                                "lod {lod} chunk ({cx}, {cz}) border corner ({x}, {z})"
                            );
                        } else {
                            inside += 1;
                            if got > 0 || want > 0 {
                                wet += 1;
                                off += (got - want).abs() as i64;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        wet > 1000,
        "the test area needs water: {wet} wet corners of {inside}"
    );
    let mean = off as f64 / wet as f64;
    // 1.1, not 1.0: the shore relief (17 Dec 2026) makes the coast a little steeper (1.05 measured).
    assert!(
        mean < 1.1,
        "inside corners are {mean:.2} blocks off an exact sample on average"
    );
}
