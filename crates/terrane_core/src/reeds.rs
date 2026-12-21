//! Reeds: a tall plant that stands on the sand or dirt of a shore, with water against the foot of it. Stands of one to
//! three stalks gather along beaches and riverbanks, a few here and there, never everywhere.
//!
//! Generic on purpose, like `cactus`: the engine knows a plant that grows from a block id the game gives it
//! (`set_block_id`), and the game decides what that block looks like and what it does. Everything is a pure function
//! of the seed and the columns under the plant, so a stand comes out the same from any chunk, in any load order. Reeds
//! are grown at the finest level only.
use crate::{
    block::{Block, BlockId},
    noise::{fbm, rand, smoothstep},
    plan::WorldPlan,
    salt,
    terrain::Column,
};
use std::sync::atomic::{AtomicU16, Ordering};

/// Side of the cell that holds one possible stalk. Small: reeds stand close, so a stand is a tight clump.
pub const GRID: i32 = 3;
/// Tallest stand above its base block, in blocks.
pub const MAX_HEIGHT: i32 = 3;
/// Chance a shore cell holds a stalk outside a stand, and in the heart of one.
const SPARSE: f32 = 0.04;
const STAND: f32 = 0.75;
/// A stand keeps this far (blocks) from a trail's centre line.
const TRAIL_CLEAR: f32 = 2.5;

static BLOCK: AtomicU16 = AtomicU16::new(0);

/// Gives reeds their block id. Called once at start, before any chunk is generated. 0 (the default) grows none.
pub fn set_block_id(id: BlockId) {
    BLOCK.store(id, Ordering::Relaxed);
}

/// The block reeds grow as, or 0 when the game gave none.
pub fn block_id() -> BlockId {
    BLOCK.load(Ordering::Relaxed)
}

/// Whether the ground of a column can hold a stalk: dry sand or dirt (bare, or under a cover block).
pub fn ground_ok(c: &Column) -> bool {
    matches!(c.top, Block::Sand | Block::Dirt) && c.height >= c.water
}

/// Whether `n`, a neighbour of the planted column `c`, has water against the foot of the stalk: its water stands at
/// least as high as the planted ground's top block, over a bed lower than that.
pub fn wet_beside(c: &Column, n: &Column) -> bool {
    n.height < n.water && n.water >= c.height
}

/// The height of the stand in cell (`gx`, `gz`), in blocks: 1 to 3, two commonest.
pub fn height(seed: u64, gx: i32, gz: i32) -> i32 {
    match (rand(seed ^ salt::REEDS_SHAPE, gx, gz) * 100.0) as i32 {
        0..=29 => 1,
        30..=74 => 2,
        _ => 3,
    }
}

/// Where cell (`gx`, `gz`) would plant a stalk, if the ground allows. `None` when the cell's roll or the stands' field
/// says no. The ground is not looked at, so a neighbour's answer costs a few hashes.
fn candidate(seed: u64, gx: i32, gz: i32) -> Option<(i32, i32)> {
    let (x, z) = (
        gx * GRID + (rand(seed ^ salt::REEDS_CELL_X, gx, gz) * GRID as f32) as i32,
        gz * GRID + (rand(seed ^ salt::REEDS_CELL_Z, gx, gz) * GRID as f32) as i32,
    );
    let roll = rand(seed ^ salt::REEDS_ROLL, gx, gz);
    if roll >= STAND {
        return None;
    }
    // Stands: a slow field gathers stalks into clumps with bare shore between them.
    let stand = smoothstep(
        0.52,
        0.64,
        fbm(
            seed ^ salt::REEDS_FIELD,
            x as f32 * 0.05,
            z as f32 * 0.05,
            2,
        ),
    );
    (roll < SPARSE + (STAND - SPARSE) * stand).then_some((x, z))
}

/// Plants the reeds that reach the chunk whose finest cells start at (`ox`, `oz`), `span` blocks wide. `column` answers
/// the ground of any column (cached by the caller); `put` gets each block's world position, and the caller decides
/// what it may overwrite. No-op when the game has given no block.
pub fn plant(
    plan: &WorldPlan,
    (ox, oz): (i32, i32),
    span: i32,
    column: &dyn Fn(i32, i32) -> Column,
    put: &mut dyn FnMut(i32, i32, i32),
) {
    if block_id() == 0 {
        return;
    }
    let seed = plan.seed;
    for gz in oz.div_euclid(GRID)..=(oz + span).div_euclid(GRID) {
        for gx in ox.div_euclid(GRID)..=(ox + span).div_euclid(GRID) {
            let Some((x, z)) = candidate(seed, gx, gz) else {
                continue;
            };
            let c = column(x, z);
            if !ground_ok(&c) {
                continue;
            }
            if ![(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dz)| wet_beside(&c, &column(x + dx, z + dz)))
            {
                continue;
            }
            let keep = rand(seed ^ salt::TREE_KEEP, gx, gz);
            if plan.landmarks.iter().any(|l| !l.tree_allowed(x, z, keep)) {
                continue;
            }
            if plan.trail_distance_within(x as f32, z as f32, TRAIL_CLEAR) < TRAIL_CLEAR {
                continue;
            }
            for up in 1..=height(seed, gx, gz) {
                put(x, c.height + up, z);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_run_one_to_three_and_every_one_grows() {
        let mut seen = [0usize; 4];
        for gx in -40..40 {
            for gz in -40..40 {
                seen[height(77, gx, gz) as usize] += 1;
            }
        }
        assert_eq!(seen[0], 0);
        assert!(seen[1..].iter().all(|&n| n > 0), "{seen:?}");
    }

    #[test]
    fn stands_are_clumps_not_a_carpet() {
        // Over a wide patch some cells hold a candidate and most do not, and the same cell always answers the same.
        let n = (-60..60)
            .flat_map(|gx| (-60..60).map(move |gz| (gx, gz)))
            .filter(|&(gx, gz)| candidate(5, gx, gz).is_some())
            .count();
        assert!(n > 200 && n < 120 * 120 / 3, "{n}");
        assert_eq!(candidate(5, 3, 4), candidate(5, 3, 4));
    }
}
