//! Cacti: tall green plants that stand in open desert sand, one block thick, some with arms.
//!
//! Generic on purpose, like `tree`: the engine knows a plant that grows from a block id the game gives it
//! (`set_block_id`), and the game decides what that block looks like and what it does to whoever touches it.
//! Everything is a pure function of the seed and the column under the plant, so a cactus comes out the same from
//! any chunk, in any load order. Cacti are grown at the finest level only: they are a block thick and a few blocks
//! tall, so a coarse level would only draw them as specks.
use crate::{
    block::BlockId,
    noise::{fbm, rand, smoothstep},
    plan::WorldPlan,
    salt,
    terrain::{Biome, Column},
    SEA,
};
use std::sync::atomic::{AtomicU16, Ordering};

/// Side of the cell that holds one possible cactus. Larger than a tree cell: the desert is sparse.
pub const GRID: i32 = 6;
/// How far an arm reaches from the trunk, in blocks. Planting looks this far beyond a chunk's edge.
pub const REACH: i32 = 1;
/// Tallest cactus above its base block, in blocks.
pub const MAX_HEIGHT: i32 = 5;
/// Chance a cell holds a cactus outside a stand, and in the heart of one.
const SPARSE: f32 = 0.05;
const STAND: f32 = 0.55;
/// A cactus keeps this far (blocks) from a trail's centre line, so a path is never prickly.
const TRAIL_CLEAR: f32 = 3.5;

static BLOCK: AtomicU16 = AtomicU16::new(0);

/// Gives cacti their block id. Called once at start, before any chunk is generated. 0 (the default) grows none.
pub fn set_block_id(id: BlockId) {
    BLOCK.store(id, Ordering::Relaxed);
}

/// The block cacti grow as, or 0 when the game gave none.
pub fn block_id() -> BlockId {
    BLOCK.load(Ordering::Relaxed)
}

/// Whether the ground under a candidate can hold a cactus: dry, plain desert sand, off the shore.
pub fn ground_ok(c: &Column) -> bool {
    c.biome == Biome::Desert
        && c.top == crate::block::Block::Sand
        && c.cover == 0
        && c.height > SEA + 1
        && c.height > c.water + 1
}

/// The cells of the cactus planted in cell (`gx`, `gz`) at the column (`x`, `z`) whose ground block is `base`, as
/// offsets from that column's ground: (dx, up, dz), `up` counted from 1 (the block on top of the ground). The trunk
/// comes first. Height runs 1 to 5, short ones most common; a tall one may carry an arm or two, each going out one
/// block and then up, never past the trunk's top.
pub fn shape(seed: u64, gx: i32, gz: i32) -> Vec<(i32, i32, i32)> {
    let r = |salt: u64| {
        rand(
            seed ^ salt::CACTUS_SHAPE,
            gx.wrapping_mul(7).wrapping_add(salt as i32 & 0xff),
            gz,
        )
    };
    let h = match (r(1) * 100.0) as i32 {
        0..=13 => 1,
        14..=42 => 2,
        43..=72 => 3,
        73..=91 => 4,
        _ => 5,
    };
    let mut out: Vec<(i32, i32, i32)> = (1..=h).map(|y| (0, y, 0)).collect();
    if h >= 4 {
        let arms = match (r(2) * 100.0) as i32 {
            0..=39 => 0,
            40..=84 => 1,
            _ => 2,
        };
        let first = (r(3) * 4.0) as usize % 4;
        let dirs = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        for a in 0..arms {
            // The second arm is on the opposite side, so the plant is a candelabra and never a cluster.
            let (dx, dz) = dirs[(first + 2 * a) % 4];
            let y = 2 + (r(4 + a as u64) * (h - 2) as f32) as i32; // 2 ..= h - 1
            let y = y.min(h - 1);
            let top = (y + 1 + (r(6 + a as u64) * 2.0) as i32).min(h);
            for up in y..=top {
                out.push((dx, up, dz));
            }
        }
    }
    out
}

/// Plants the cacti that reach the chunk whose finest cells start at (`ox`, `oy`, `oz`), `span` blocks wide. `column`
/// answers the ground of any candidate (cached by the caller); `put` gets each block's world position, and the caller
/// decides what it may overwrite. No-op when the game has given no block (`set_block_id`).
pub fn plant(
    plan: &WorldPlan,
    (ox, _oy, oz): (i32, i32, i32),
    span: i32,
    column: &dyn Fn(i32, i32) -> Column,
    put: &mut dyn FnMut(i32, i32, i32),
) {
    if block_id() == 0 {
        return;
    }
    let seed = plan.seed;
    for gz in (oz - REACH).div_euclid(GRID)..=(oz + span + REACH).div_euclid(GRID) {
        for gx in (ox - REACH).div_euclid(GRID)..=(ox + span + REACH).div_euclid(GRID) {
            let (x, z) = (
                gx * GRID + (rand(seed ^ salt::CACTUS_CELL_X, gx, gz) * GRID as f32) as i32,
                gz * GRID + (rand(seed ^ salt::CACTUS_CELL_Z, gx, gz) * GRID as f32) as i32,
            );
            // The cheap test first: a hash against the highest chance a cell can have.
            let roll = rand(seed ^ salt::CACTUS_ROLL, gx, gz);
            if roll >= STAND {
                continue;
            }
            // Stands: a slow field gathers cacti into groups with open sand between them.
            let stand = smoothstep(
                0.46,
                0.60,
                fbm(
                    seed ^ salt::CACTUS_FIELD,
                    x as f32 * 0.035,
                    z as f32 * 0.035,
                    2,
                ),
            );
            if roll >= SPARSE + (STAND - SPARSE) * stand {
                continue;
            }
            let c = column(x, z);
            if !ground_ok(&c) || c.tree_density > 0.0 {
                continue;
            }
            let keep = rand(seed ^ salt::TREE_KEEP, gx, gz);
            if plan.landmarks.iter().any(|l| !l.tree_allowed(x, z, keep)) {
                continue;
            }
            if plan.trail_distance_within(x as f32, z as f32, TRAIL_CLEAR) < TRAIL_CLEAR {
                continue;
            }
            for (dx, up, dz) in shape(seed, gx, gz) {
                put(x + dx, c.height + up, z + dz);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cactus_is_one_connected_plant_of_one_to_five_blocks_of_trunk() {
        let mut heights = [0usize; 6];
        let mut arms = 0;
        for gx in -40..40 {
            for gz in -40..40 {
                let cells = shape(77, gx, gz);
                let trunk = cells.iter().filter(|c| c.0 == 0 && c.2 == 0).count();
                assert!((1..=MAX_HEIGHT as usize).contains(&trunk));
                heights[trunk] += 1;
                for &(dx, up, dz) in &cells {
                    assert!(
                        dx.abs() <= REACH && dz.abs() <= REACH && (1..=MAX_HEIGHT).contains(&up)
                    );
                    // Every block touches another by a face, the ground included for the lowest.
                    let touches = up == 1
                        || cells.iter().any(|&(ax, ay, az)| {
                            (ax - dx).abs() + (ay - up).abs() + (az - dz).abs() == 1
                        });
                    assert!(touches, "floating block {dx} {up} {dz}");
                    if dx != 0 || dz != 0 {
                        arms += 1;
                        assert!(
                            trunk >= 4 && up >= 2 && up <= trunk as i32,
                            "arm outside the trunk"
                        );
                    }
                }
            }
        }
        assert!(
            heights[1..].iter().all(|&n| n > 0),
            "every height 1 to 5 grows: {heights:?}"
        );
        assert!(arms > 0, "tall cacti grow arms");
    }

    #[test]
    fn the_same_cell_always_grows_the_same_cactus() {
        assert_eq!(shape(5, 3, -9), shape(5, 3, -9));
        assert_ne!(
            (0..50).map(|i| shape(5, i, 0).len()).collect::<Vec<_>>(),
            vec![shape(5, 0, 0).len(); 50]
        );
    }
}
