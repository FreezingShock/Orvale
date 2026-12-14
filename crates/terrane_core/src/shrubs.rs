//! Shrubs: a low growing plant with stages (young, grown, fruiting) that stands in scattered patches on the floor of
//! one kind of forest. A patch is three to seven shrubs within a few blocks of its middle, and patches lie tens of
//! blocks apart, so a walk through the forest finds a few clusters, not a carpet.
//!
//! Generic on purpose, like `reeds`: the engine knows a plant with up to four stage block ids the game gives it
//! (`set_block_ids`), and the biome it grows in (`set_biome`). The game decides what each stage looks like, how it
//! grows and what it drops. Every choice is a pure function of the seed and the column under the shrub, so a patch
//! comes out the same from any chunk, in any load order. Shrubs are grown at the finest level only.
use crate::{
    block::{Block, BlockId},
    noise::rand,
    plan::WorldPlan,
    salt,
    terrain::{Biome, Column},
};
use std::sync::atomic::{AtomicU16, AtomicU8, Ordering};

/// Side of the cell that may hold one patch, in blocks.
pub const PATCH_GRID: i32 = 26;
/// Farthest a shrub stands from its patch's middle, in blocks (each axis).
pub const PATCH_REACH: i32 = 4;
/// Chance a cell holds a patch at all.
const PATCH_CHANCE: f32 = 0.55;
/// Shrubs a patch tries to place (some land on ground that refuses them).
const COUNT_MIN: u32 = 3;
const COUNT_MAX: u32 = 7;
/// A patch keeps this far (blocks) from a trail's centre line.
const TRAIL_CLEAR: f32 = 2.5;
/// How often a wild shrub starts at each stage, in percent: young, grown, fruiting, fully fruiting.
pub const STAGE_SHARE: [u32; 4] = [15, 40, 30, 15];

static IDS: [AtomicU16; 4] = [
    AtomicU16::new(0),
    AtomicU16::new(0),
    AtomicU16::new(0),
    AtomicU16::new(0),
];
/// The biome shrubs grow in, as `Biome as u8`; 255 grows none.
static BIOME: AtomicU8 = AtomicU8::new(Biome::PineForest as u8);

/// Gives shrubs their four stage ids, youngest first. Called once at start, before any chunk is generated. All 0 (the
/// default) grows none.
pub fn set_block_ids(ids: [BlockId; 4]) {
    for (slot, id) in IDS.iter().zip(ids) {
        slot.store(id, Ordering::Relaxed);
    }
}

/// The block of stage `s` (0 to 3), or 0 when the game gave none.
pub fn block_id(s: usize) -> BlockId {
    IDS.get(s).map_or(0, |a| a.load(Ordering::Relaxed))
}

/// Picks the biome shrubs grow in (default: the spruce forest).
pub fn set_biome(b: Biome) {
    BIOME.store(b as u8, Ordering::Relaxed);
}

/// Whether a column can hold a shrub: dry grass (or pine grass) in the shrubs' biome.
pub fn ground_ok(c: &Column) -> bool {
    c.biome as u8 == BIOME.load(Ordering::Relaxed)
        && matches!(c.top, Block::Grass | Block::PineGrass)
        && c.height >= c.water
}

/// The stage a wild shrub at (`x`, `z`) starts at, from `STAGE_SHARE`.
pub fn wild_stage(seed: u64, x: i32, z: i32) -> usize {
    let roll = (rand(seed ^ salt::SHRUB_STAGE, x, z) * 100.0) as u32;
    let mut acc = 0;
    for (s, share) in STAGE_SHARE.iter().enumerate() {
        acc += share;
        if roll < acc {
            return s;
        }
    }
    STAGE_SHARE.len() - 1
}

/// The middle of the patch in cell (`gx`, `gz`), or `None` when the cell holds none. The ground is not looked at.
pub fn patch(seed: u64, gx: i32, gz: i32) -> Option<(i32, i32)> {
    if rand(seed ^ salt::SHRUB_PATCH, gx, gz) >= PATCH_CHANCE {
        return None;
    }
    // Kept off the cell's edge so a whole patch stays in its cell and two patches never touch.
    let inner = (PATCH_GRID - 2 * PATCH_REACH) as f32;
    Some((
        gx * PATCH_GRID + PATCH_REACH + (rand(seed ^ salt::SHRUB_PATCH_X, gx, gz) * inner) as i32,
        gz * PATCH_GRID + PATCH_REACH + (rand(seed ^ salt::SHRUB_PATCH_Z, gx, gz) * inner) as i32,
    ))
}

/// The columns patch (`gx`, `gz`) tries to put a shrub in, before the ground is looked at. Distinct, within
/// `PATCH_REACH` of the middle on each axis.
pub fn spots(seed: u64, gx: i32, gz: i32) -> Vec<(i32, i32)> {
    let Some((cx, cz)) = patch(seed, gx, gz) else {
        return Vec::new();
    };
    let span = COUNT_MAX - COUNT_MIN + 1;
    let n = COUNT_MIN + (rand(seed ^ salt::SHRUB_COUNT, gx, gz) * span as f32) as u32 % span;
    let side = (2 * PATCH_REACH + 1) as f32;
    let mut out: Vec<(i32, i32)> = Vec::with_capacity(n as usize);
    for i in 0..n as i32 {
        let k = gx.wrapping_mul(31).wrapping_add(i);
        let dx = (rand(seed ^ salt::SHRUB_SPOT, k, gz) * side) as i32 - PATCH_REACH;
        let dz = (rand(seed ^ salt::SHRUB_SPOT ^ 0x55, gz, k) * side) as i32 - PATCH_REACH;
        let at = (cx + dx, cz + dz);
        if !out.contains(&at) {
            out.push(at);
        }
    }
    out
}

/// Plants the shrubs that reach the chunk whose finest cells start at (`ox`, `oz`), `span` blocks wide. `column`
/// answers the ground of any column; `put` gets each shrub's world position and stage block, and the caller decides
/// what it may overwrite. No-op when the game has given no blocks.
pub fn plant(
    plan: &WorldPlan,
    (ox, oz): (i32, i32),
    span: i32,
    column: &dyn Fn(i32, i32) -> Column,
    put: &mut dyn FnMut(i32, i32, i32, BlockId),
) {
    if block_id(0) == 0 {
        return;
    }
    let seed = plan.seed;
    for gz in
        (oz - PATCH_REACH).div_euclid(PATCH_GRID)..=(oz + span + PATCH_REACH).div_euclid(PATCH_GRID)
    {
        for gx in (ox - PATCH_REACH).div_euclid(PATCH_GRID)
            ..=(ox + span + PATCH_REACH).div_euclid(PATCH_GRID)
        {
            for (x, z) in spots(seed, gx, gz) {
                if x < ox || x >= ox + span || z < oz || z >= oz + span {
                    continue;
                }
                let c = column(x, z);
                if !ground_ok(&c) {
                    continue;
                }
                let keep = rand(seed ^ salt::TREE_KEEP, x, z);
                if plan.landmarks.iter().any(|l| !l.tree_allowed(x, z, keep)) {
                    continue;
                }
                if plan.trail_distance_within(x as f32, z as f32, TRAIL_CLEAR) < TRAIL_CLEAR {
                    continue;
                }
                let id = block_id(wild_stage(seed, x, z));
                if id != 0 {
                    put(x, c.height + 1, z, id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_are_scattered_groups_that_stay_in_their_cell() {
        let mut held = 0;
        for gx in -30..30 {
            for gz in -30..30 {
                let s = spots(11, gx, gz);
                if s.is_empty() {
                    continue;
                }
                held += 1;
                assert!(!s.is_empty() && s.len() <= COUNT_MAX as usize, "{s:?}");
                for (x, z) in s {
                    assert_eq!(x.div_euclid(PATCH_GRID), gx);
                    assert_eq!(z.div_euclid(PATCH_GRID), gz);
                }
            }
        }
        // Roughly half the cells hold a patch: groups, with forest floor between them.
        assert!(held > 60 * 60 / 3 && held < 60 * 60 * 3 / 4, "{held}");
        assert_eq!(spots(11, 2, -3), spots(11, 2, -3));
    }

    #[test]
    fn every_stage_starts_somewhere_in_the_wild() {
        let mut seen = [0usize; 4];
        for x in -50..50 {
            for z in -50..50 {
                seen[wild_stage(3, x, z)] += 1;
            }
        }
        assert!(seen.iter().all(|&n| n > 500), "{seen:?}");
    }
}
