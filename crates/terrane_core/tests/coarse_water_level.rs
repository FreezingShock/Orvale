//! Every level of detail draws the sea at the fine level. A coarse water cell spans `cell` blocks, so before this
//! check the top water cell was full and the coarse sea stood up to `cell - 1` blocks over the fine one (level 5 drew
//! the sea at 64, not 48). The top cell is now a flowing amount, so its surface lands on the fine level.
use terrane_core::block::{is_water, water_surface};
use terrane_core::chunk::idx;
use terrane_core::{world::World, ChunkPos, CS, SEA};

#[test]
fn coarse_sea_surface_matches_the_fine_level() {
    let w = World::new(7, 256 << 20, None);
    for lod in 1..=5u8 {
        let cell = 1i32 << lod;
        let span = CS as i32 * cell;
        let mut checked = 0;
        // The chunk column that holds the sea level, over open sea east of the spawn (seed 7).
        for cx in [1i32, 2] {
            let x0 = 512 / span + cx;
            let cy = SEA.div_euclid(span);
            let pos = ChunkPos::new(lod, x0, cy, 0);
            let chunk = w.gen.generate(pos);
            let cols = w.gen.columns(lod, x0, 0);
            let (_, oy, _) = pos.origin();
            for k in 0..CS {
                for i in 0..CS {
                    // Highest water cell in this column of the chunk.
                    let top = (0..CS).rev().find(|&j| is_water(chunk.get(idx(i, j, k))));
                    let Some(j) = top else { continue };
                    if cols[i + k * CS].water != SEA {
                        continue;
                    }
                    if j + 1 < CS && !matches!(chunk.get(idx(i, j + 1, k)), 0) {
                        continue; // something sits on the water: not a free surface
                    }
                    // The column's own level: coarse columns near a river can hold its higher water.
                    let fine_top = (cols[i + k * CS].water + 1) as f32;
                    let b = chunk.get(idx(i, j, k));
                    let surface = oy as f32 + (j as f32 + water_surface(b)) * cell as f32;
                    let err = (surface - fine_top).abs();
                    assert!(
                        err <= cell as f32 / 8.0 + 1e-3,
                        "lod {lod}: coarse sea at {surface}, fine sea at {fine_top}"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 0, "lod {lod}: no sea surface found to check");
    }
}
