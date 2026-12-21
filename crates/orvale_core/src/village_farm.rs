//! The village's crop fields: tilled dirt in rows, water channels that reach every row, and wheat or barley already
//! growing at mixed stages when the world is made. The village decides where a field sits (`village::FIELDS`);
//! this file decides what is inside its rectangle. Everything is a pure function of the seed and the cell, so a
//! field comes out the same whatever order chunks load in. The crops are ordinary crop blocks, so they keep
//! growing through `crops::grow` like a player's own.

use crate::crops::{self, Crop};
use crate::farming;
use terrane_core::block::{Block as B, BlockId};

/// What a field is sown with.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sowing {
    Wheat,
    Barley,
    /// Wheat on the north half, barley on the south half.
    Split,
    /// Intercropping: the field's crop rows alternate between two different crops, first crop on the first crop row.
    Rows(Crop, Crop),
}

/// A field's rectangle (inclusive), the z of the row its gate opens on, and what it is sown with.
#[derive(Clone, Copy)]
pub struct Plot {
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
    pub gate_z: i32,
    pub sowing: Sowing,
}

/// What a row of the field is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    /// Bare dirt walked on: the gate's row, so a farmer can cross the field.
    Path,
    /// A one-block water channel.
    Water,
    /// Tilled dirt with a crop.
    Crop,
}

fn row_of(p: &Plot, z: i32) -> Row {
    if z == p.gate_z {
        return Row::Path;
    }
    // A channel three rows north of the path and two south of it: with the 4-block reach, every row of a field up
    // to eight rows deep is wet (checked by `every_crop_is_hydrated`).
    let north = p.gate_z - 3;
    let south = p.gate_z + 2;
    if (z == north && north >= p.z0) || (z == south && south <= p.z1) {
        return Row::Water;
    }
    Row::Crop
}

/// Which crop row `z` is, counting the crop rows from the field's north edge (the path and water rows do not count).
fn crop_row_index(p: &Plot, z: i32) -> i32 {
    (p.z0..z).filter(|&r| row_of(p, r) == Row::Crop).count() as i32
}

fn crop_for(p: &Plot, z: i32) -> Crop {
    match p.sowing {
        Sowing::Rows(a, b) => {
            if crop_row_index(p, z) % 2 == 0 {
                a
            } else {
                b
            }
        }
        Sowing::Wheat => Crop::Wheat,
        Sowing::Barley => Crop::Barley,
        Sowing::Split => {
            if z <= p.gate_z {
                Crop::Wheat
            } else {
                Crop::Barley
            }
        }
    }
}

/// The growth stage a cell starts at: patches three blocks across sown at about the same time, a stage of jitter
/// between neighbours, so the field is mixed and some of it is ripe.
fn stage_at(x: i32, z: i32, seed: u64) -> u8 {
    let patch = crops::hash(x.div_euclid(3), 0, z.div_euclid(3), 0, seed ^ 0xFA23) % 8;
    let jitter = (crops::hash(x, 1, z, 0, seed ^ 0xFA24) % 3) as i64 - 1;
    (patch as i64 + jitter).clamp(0, crops::RIPE as i64) as u8
}

/// The block at a cell of the field in the village frame: water, wet tilled dirt and crops. `None` outside the
/// rectangle, on the path row, and where the cell is left to the village's own ground and fence.
pub fn cell(p: &Plot, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    if dx < p.x0 || dx > p.x1 || dz < p.z0 || dz > p.z1 || !(0..=1).contains(&dy) {
        return None;
    }
    match (row_of(p, dz), dy) {
        (Row::Path, _) => None,
        (Row::Water, 0) => Some(B::Water as BlockId),
        (Row::Water, _) => None,
        (Row::Crop, 0) => Some(farming::tilled_for(true)),
        (Row::Crop, _) => farming::crop_block(crop_for(p, dz), stage_at(dx, dz, seed)),
    }
}

/// A scarecrow in the middle of each plot's path row: a fence post two high, fence arms out to each side at the
/// top, a hay bale for the head. The fence joins its own arms, so it reads as a cross.
pub fn scarecrow(
    p: &Plot,
    dx: i32,
    dy: i32,
    dz: i32,
    fence: BlockId,
    head: BlockId,
) -> Option<BlockId> {
    let cx = (p.x0 + p.x1) / 2;
    if dz != p.gate_z || (dx - cx).abs() > 1 {
        return None;
    }
    match (dx == cx, dy) {
        (true, 1) | (_, 2) => Some(fence),
        (true, 3) => Some(head),
        _ => None,
    }
}

/// A compost bin and a small hay stack just outside a plot's gate side, off the road: the bin three rows north of
/// the gate row, a stack of three bales (two below, one on top) three rows south. `side_x` is the column outside the
/// ring on the gate's side.
pub fn yard(
    p: &Plot,
    side_x: i32,
    dx: i32,
    dy: i32,
    dz: i32,
    [bin, hay, barrel]: [BlockId; 3],
) -> Option<BlockId> {
    if dx != side_x {
        return None;
    }
    match (dz - p.gate_z, dy) {
        (-3, 1) => Some(bin),
        // The Growers' barrel, one row further from the gate, facing the field.
        (-4, 1) => Some(barrel),
        (3, 1) | (4, 1) | (3, 2) => Some(hay),
        _ => None,
    }
}

/// The blocks a plot's ring is built from: the village wood's fence, its log for the corner posts, and the lantern
/// on each post.
#[derive(Clone, Copy)]
pub struct RingBlocks {
    pub fence: BlockId,
    pub log: BlockId,
    pub lantern: BlockId,
    /// The closed fence gate in the village wood, running along x (`[0]`) or along z (`[1]`).
    pub gate: [BlockId; 2],
}

/// The block at a cell of a plot's ring and the posts' tops: a fence all round, a log post with a fence post on it at each
/// corner, and a lantern on top. The gate's cell is a fence gate (`gate_cell`). `None` anywhere else.
pub fn ring(
    p: &Plot,
    gate: (i32, i32),
    dx: i32,
    dy: i32,
    dz: i32,
    b: RingBlocks,
) -> Option<BlockId> {
    let on_x = dx == p.x0 - 1 || dx == p.x1 + 1;
    let on_z = dz == p.z0 - 1 || dz == p.z1 + 1;
    let inside_x = (p.x0 - 1..=p.x1 + 1).contains(&dx);
    let inside_z = (p.z0 - 1..=p.z1 + 1).contains(&dz);
    if !(inside_x && inside_z && (on_x || on_z)) || !(1..=3).contains(&dy) {
        return None;
    }
    if (dx, dz) == gate {
        return gate_cell(dy, if on_x { b.gate[1] } else { b.gate[0] });
    }
    if on_x && on_z {
        return match dy {
            1 => Some(b.log),
            // A fence post under the lantern: a floor lantern never stands on a log, and in an oak village the
            // log is the plain trunk that rule (`no_lantern_sits_on_top_of_a_log`) looks for.
            2 => Some(b.fence),
            _ => Some(b.lantern),
        };
    }
    (dy == 1).then_some(b.fence)
}

/// The entrance's cell at height `dy`: a closed fence gate in the fence line, its neighbours being fence posts.
fn gate_cell(dy: i32, gate: BlockId) -> Option<BlockId> {
    (dy == 1).then_some(gate)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plots() -> [Plot; 3] {
        let mk = |x0, x1, z0, z1, sowing| Plot {
            x0,
            x1,
            z0,
            z1,
            gate_z: z0 + 4,
            sowing,
        };
        [
            mk(-28, -20, -30, -23, Sowing::Wheat),
            mk(20, 30, 20, 27, Sowing::Barley),
            mk(-30, -22, 20, 28, Sowing::Split),
        ]
    }

    #[test]
    fn every_crop_is_hydrated() {
        for p in plots() {
            let water = |c: [i32; 3]| cell(&p, c[0], c[1], c[2], 7) == Some(B::Water as BlockId);
            for x in p.x0..=p.x1 {
                for z in p.z0..=p.z1 {
                    if row_of(&p, z) == Row::Crop {
                        assert!(crops::hydrated([x, 0, z], water), "dry cell {x},{z}");
                    }
                }
            }
        }
    }

    #[test]
    fn fields_are_mixed_and_deterministic() {
        for p in plots() {
            let mut seen = [0u32; 8];
            for x in p.x0..=p.x1 {
                for z in p.z0..=p.z1 {
                    let a = cell(&p, x, 1, z, 7);
                    assert_eq!(a, cell(&p, x, 1, z, 7));
                    if let Some(s) = a.and_then(farming::crop_stage) {
                        seen[s as usize] += 1;
                    }
                }
            }
            assert!(seen.iter().filter(|&&n| n > 0).count() >= 4, "{seen:?}");
        }
    }

    #[test]
    fn gate_and_fence_woods_match() {
        use crate::blocks::{FENCES, FENCE_GATES};
        assert_eq!(FENCES.len(), FENCE_GATES.len());
        for (f, g) in FENCES.iter().zip(FENCE_GATES.iter()) {
            assert_eq!(f.0, g.0, "gate and fence woods differ in order");
        }
    }
}
