//! A coarse cell must be water wherever any fine column under it is under the sea line. Level 1 checks
//! its four fine columns exactly; levels 2 and up use the lowest fine ground near the sea. If a coarse
//! column misses a fine dip, its solid ground shows where the water should be.
use terrane_core::{world::World, CS, SEA};

#[test]
fn coarse_cells_hide_no_fine_water() {
    // The toggle is read when a world is made, so set it before any world exists.
    std::env::set_var("TERRANE_FINE_WATER", "1");
    for seed in [7u64, 2] {
        let w = World::new(seed, 768 << 20, None);
        for lod in 1..=4u8 {
            let cell = 1i32 << lod;
            let span = CS as i32 * cell;
            let mut hidden = Vec::new();
            let mut columns = 0u32;
            for cz in -256 / span..=256 / span {
                for cx in 0..=512 / span {
                    let cols = w.gen.columns(lod, cx, cz);
                    for k in 0..CS {
                        for i in 0..CS {
                            let c = cols[i + k * CS];
                            if !(SEA - 12..=SEA + 12).contains(&c.height) {
                                continue;
                            }
                            columns += 1;
                            let (x0, z0) =
                                (cx * span + i as i32 * cell, cz * span + k as i32 * cell);
                            let mut fine_low = i32::MAX;
                            for b in 0..cell {
                                for a in 0..cell {
                                    let (h, _) =
                                        w.gen.terrain.height((x0 + a) as f32, (z0 + b) as f32);
                                    fine_low = fine_low.min(h.floor() as i32);
                                }
                            }
                            if fine_low < SEA && c.low >= SEA && hidden.len() < 4 {
                                hidden.push((x0, z0, fine_low, c.low));
                            }
                        }
                    }
                }
            }
            assert!(
                columns > 0,
                "no near-sea columns to test at seed {seed} level {lod}"
            );
            assert!(
                hidden.is_empty(),
                "seed {seed} level {lod}: fine water hidden under coarse ground at {hidden:?}"
            );
        }
    }
}
