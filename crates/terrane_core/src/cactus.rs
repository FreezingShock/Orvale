//! Cacti: tall green plants that stand in open desert sand, one block thick, each alone: none stands beside another
//! cactus or beside a block of ground.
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
/// Two cacti keep at least this many blocks between them on each axis (so never side by side, nor diagonal).
pub const APART: i32 = 2;
/// Tallest cactus above its base block, in blocks.
pub const MAX_HEIGHT: i32 = 5;
/// Chance a cell holds a cactus outside a stand, and in the heart of one.
const SPARSE: f32 = 0.10;
const STAND: f32 = 0.85;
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

/// The height of the cactus planted in cell (`gx`, `gz`), in blocks: 1 to 5, short ones commonest. Its cells are
/// (0, 1, 0) up to (0, height, 0) from the ground column.
pub fn height(seed: u64, gx: i32, gz: i32) -> i32 {
    match (rand(seed ^ salt::CACTUS_SHAPE, gx, gz) * 100.0) as i32 {
        0..=13 => 1,
        14..=42 => 2,
        43..=72 => 3,
        73..=91 => 4,
        _ => 5,
    }
}

/// Where cell (`gx`, `gz`) would plant a cactus, if the ground allows: its column and its roll. `None` when the cell's
/// roll or the stands' field says no. The ground is not looked at, so a neighbour's answer costs a few hashes.
fn candidate(seed: u64, gx: i32, gz: i32) -> Option<(i32, i32, f32)> {
    let (x, z) = (
        gx * GRID + (rand(seed ^ salt::CACTUS_CELL_X, gx, gz) * GRID as f32) as i32,
        gz * GRID + (rand(seed ^ salt::CACTUS_CELL_Z, gx, gz) * GRID as f32) as i32,
    );
    // The cheap test first: a hash against the highest chance a cell can have.
    let roll = rand(seed ^ salt::CACTUS_ROLL, gx, gz);
    if roll >= STAND {
        return None;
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
    (roll < SPARSE + (STAND - SPARSE) * stand).then_some((x, z, roll))
}

/// Plants the cacti that reach the chunk whose finest cells start at (`ox`, `oz`), `span` blocks wide. `column` answers
/// the ground of any candidate (cached by the caller); `put` gets each block's world position, and the caller decides
/// what it may overwrite. A cactus never stands within `APART` blocks of another (the lower roll wins, a pure function of
/// the seed) and never beside higher ground, so no side of it touches a block. No-op when the game has given no block.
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
            let Some((x, z, roll)) = candidate(seed, gx, gz) else {
                continue;
            };
            // A neighbour cell's candidate this close, with a lower roll (or an earlier cell on a tie), wins the spot.
            let crowded = (-1..=1).any(|dz| {
                (-1..=1).any(|dx| {
                    (dx, dz) != (0, 0)
                        && candidate(seed, gx + dx, gz + dz).is_some_and(|(ox, oz, r)| {
                            (ox - x).abs() < APART + 1
                                && (oz - z).abs() < APART + 1
                                && (r < roll || (r == roll && (dz, dx) < (0, 0)))
                        })
                })
            });
            if crowded {
                continue;
            }
            let c = column(x, z);
            if !ground_ok(&c) || c.tree_density > 0.0 {
                continue;
            }
            // No higher ground on a side: a block there would touch the cactus's foot.
            if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dz)| column(x + dx, z + dz).height > c.height)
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
    fn heights_run_one_to_five_and_every_one_grows() {
        let mut seen = [0usize; 6];
        for gx in -40..40 {
            for gz in -40..40 {
                seen[height(77, gx, gz) as usize] += 1;
            }
        }
        assert_eq!(seen[0], 0);
        assert!(seen[1..].iter().all(|&n| n > 0), "{seen:?}");
        assert!(
            seen[1] < seen[3],
            "short ones are not commonest of all: {seen:?}"
        );
    }

    #[test]
    fn no_two_kept_candidates_stand_near_each_other() {
        // Replays the crowding rule over a patch of cells: of every pair within reach, only one survives.
        let seed = 9;
        let kept = |gx: i32, gz: i32| -> Option<(i32, i32)> {
            let (x, z, roll) = candidate(seed, gx, gz)?;
            let crowded = (-1..=1).any(|dz| {
                (-1..=1).any(|dx| {
                    (dx, dz) != (0, 0)
                        && candidate(seed, gx + dx, gz + dz).is_some_and(|(ox, oz, r)| {
                            (ox - x).abs() < APART + 1
                                && (oz - z).abs() < APART + 1
                                && (r < roll || (r == roll && (dz, dx) < (0, 0)))
                        })
                })
            });
            (!crowded).then_some((x, z))
        };
        let mut all = Vec::new();
        for gx in -60..60 {
            for gz in -60..60 {
                all.extend(kept(gx, gz));
            }
        }
        assert!(all.len() > 100);
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!(
                    (a.0 - b.0).abs() > APART || (a.1 - b.1).abs() > APART,
                    "{a:?} and {b:?} are too close"
                );
            }
        }
    }
}
