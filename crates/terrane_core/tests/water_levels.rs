use std::collections::BTreeMap;
use terrane_core::block::BlockId;
use terrane_core::{chunk::idx, world::World, ChunkPos, CS};

/// Where a level-1 cell shows solid ground at the water line but the fine ground under it is water,
/// the cell's side wall reads as a dark line across the water at every ring boundary. That must not
/// happen: a coarse cell is water when any fine column under it is under water.
#[test]
fn coarse_cells_are_water_wherever_fine_water_is() {
    let mut w = World::new(7, 1 << 28, None);
    let mut stats: BTreeMap<&str, u32> = BTreeMap::new();
    for cx in -6..6 {
        for cz in -6..6 {
            let pos = ChunkPos::new(1, cx, 0, cz);
            let (ox, oy, oz) = pos.origin();
            let coarse = w.chunk(pos).clone();
            for i in 0..CS {
                for k in 0..CS {
                    let mut top = None;
                    for j in (0..CS).rev() {
                        let b = coarse.get(idx(i, j, k));
                        if b != 0 {
                            top = Some((oy + (j as i32 + 1) * 2, b));
                            break;
                        }
                    }
                    let Some((ctop, cb)) = top else { continue };
                    // A canopy at level 1 is drawn in 2-block cells, so near the water it can reach over a fine
                    // column that no leaf covers at level 0. That is the trees' detail, not the water's.
                    if terrane_core::block::is_leaf(cb) {
                        continue;
                    }
                    for dx in 0..2 {
                        for dz in 0..2 {
                            let (x, z) = (ox + i as i32 * 2 + dx, oz + k as i32 * 2 + dz);
                            let ft = w.surface_y(x, z, 319) + 1;
                            // Only chunk y = 0 is loaded: a surface above its top belongs to the chunk above it, so a
                            // coarse column full to the top says nothing about it (rivers stand that high in the hills).
                            if ft > oy + CS as i32 * 2 {
                                continue;
                            }
                            let fb = w.get_block(x, ft - 1, z);
                            let water =
                                |b: BlockId| b == terrane_core::block::Block::Water as BlockId;
                            let key = match (water(cb), water(fb)) {
                                (false, true) => "coarse solid over fine water",
                                (true, true) => "water over water",
                                (true, false) => "water over fine solid",
                                (false, false) => "solid over solid",
                            };
                            *stats.entry(key).or_insert(0) += 1;
                            if key == "coarse solid over fine water" {
                                assert_eq!(
                                    ctop, ft,
                                    "water surface must agree at x {x} z {z} (coarse block {cb})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        stats
            .get("coarse solid over fine water")
            .copied()
            .unwrap_or(0),
        0,
        "{stats:?}"
    );
    assert!(
        stats.get("water over water").copied().unwrap_or(0) > 0,
        "no water found to test: {stats:?}"
    );
}
