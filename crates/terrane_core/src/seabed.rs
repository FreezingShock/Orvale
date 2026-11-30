//! Things on the sea floor: the depth of the water over each column, and the rocks and seagrass that
//! stand on the seabed. Everything here is a pure function of the seed and the column, so a chunk
//! never needs to read a neighbour and the result does not depend on load order.
//! No graphics here: the app turns these placements into fine voxels.
use crate::{
    block::Block,
    gen::Generator,
    noise::{hash, rand},
    ChunkPos, CS, SEA,
};
use std::collections::BTreeMap;

/// Salt for the prop rolls, so they do not repeat the terrain's noise.
const SALT: u64 = 0x5EA_BED;
/// Chance that a column in at least 2 blocks of water gets a rock.
const ROCK_CHANCE: f32 = 0.012;
/// Chance that a sandy column in 3 to 12 blocks of water gets a seagrass clump.
const GRASS_CHANCE: f32 = 0.035;
/// Seagrass grows only where the water is at least this deep, so a blade (up to about 2 blocks)
/// stays under the surface.
const GRASS_MIN_DEPTH: i32 = 3;
/// ...and only this shallow, in blocks of water above the seabed.
const GRASS_MAX_DEPTH: i32 = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Rock,
    Seagrass,
}

/// One prop. `base` is the point it stands on: the top of the seabed block, inside the column.
/// `seed` drives the app's shape for the prop, so the same rock is always the same rock.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prop {
    pub kind: Kind,
    pub base: [f32; 3],
    pub seed: u32,
}

/// Blocks of water above the seabed for each column of a chunk, indexed x + z * CS.
/// Water is drawn from the top of the water down to the seabed, so this is also its depth.
/// Zero means no water over that column.
pub fn water_depths(gen: &Generator, pos: ChunkPos) -> Vec<u8> {
    gen.columns(pos.lod, pos.x, pos.z)
        .iter()
        .map(|c| (SEA - c.height).clamp(0, 255) as u8)
        .collect()
}

/// The props that stand on this chunk's columns. Only the finest level has props: at coarser
/// levels a cell is too big for them to read. A prop belongs to the one chunk whose height range
/// holds its base, so no prop is drawn twice or missed.
pub fn props(gen: &Generator, pos: ChunkPos) -> Vec<Prop> {
    if pos.lod != 0 {
        return Vec::new();
    }
    let seed = gen.terrain.plan.seed;
    let cols = gen.columns(0, pos.x, pos.z);
    let (ox, oy, oz) = pos.origin();
    let mut out = Vec::new();
    for k in 0..CS {
        for i in 0..CS {
            let c = cols[i + k * CS];
            let depth = SEA - c.height;
            // Water only: no water over the column, no props. A trail column is land.
            if depth < 1 || c.top == Block::Path {
                continue;
            }
            let base_y = c.height + 1; // top of the seabed block
            if base_y < oy || base_y >= oy + CS as i32 {
                continue;
            }
            let (wx, wz) = (ox + i as i32, oz + k as i32);
            let roll = rand(seed ^ SALT, wx, wz);
            let kind = if depth >= 2 && roll < ROCK_CHANCE {
                Kind::Rock
            } else if (GRASS_MIN_DEPTH..=GRASS_MAX_DEPTH).contains(&depth)
                && c.top == Block::Sand
                && roll < GRASS_CHANCE
            {
                Kind::Seagrass
            } else {
                continue;
            };
            // Place it inside the column, not on its corner, so neighbouring props do not line up.
            let jx = rand(seed ^ SALT ^ 1, wx, wz);
            let jz = rand(seed ^ SALT ^ 2, wx, wz);
            out.push(Prop {
                kind,
                base: [
                    wx as f32 + 0.2 + 0.6 * jx,
                    base_y as f32,
                    wz as f32 + 0.2 + 0.6 * jz,
                ],
                seed: hash(seed ^ SALT ^ 3, wx, wz),
            });
        }
    }
    out
}

/// One fine voxel of a prop's shape, in tenths of a block from the prop's base.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Voxel {
    pub at: [i32; 3],
    /// The block whose palette colour this voxel takes.
    pub block: Block,
    /// Brightness, around 1.0. Each voxel varies a little, so a rock is not one flat colour.
    pub shade: f32,
    /// 0 at a blade's root, 1 at its tip. Rocks use 0.
    pub sway: f32,
}

/// The fine-voxel shape of a prop. Pure: the same kind and seed always give the same voxels, in the
/// same order, with no duplicates. A rock's lowest voxel is at y = 0, so it sits on the floor; seagrass
/// grows up from y = 0. The app draws these; the foliage layer can draw them too.
pub fn shape(kind: Kind, seed: u32) -> Vec<Voxel> {
    match kind {
        Kind::Rock => rock(seed),
        Kind::Seagrass => seagrass(seed),
    }
}

fn rock(seed: u32) -> Vec<Voxel> {
    let s = seed as u64;
    let r = 0.20 + 0.15 * rand(s, 0, 1); // radius in blocks
    let (rx, ry) = (r / 0.1, r * 0.8 / 0.1); // radius in tenths of a block, across and up
    let ny = ry.ceil() as i32;
    let nx = rx.ceil() as i32;
    let stones = [Block::Stone, Block::DarkStone, Block::Cobble];
    let block = stones[(rand(s, 0, 2) * 3.0) as usize % 3];
    let mut cells = BTreeMap::new();
    for j in -ny..=ny {
        for k in -nx..=nx {
            for i in -nx..=nx {
                let (x, y, z) = (i as f32, j as f32, k as f32);
                let d = (x / rx).powi(2) + (y / ry).powi(2) + (z / rx).powi(2);
                // Lumpy edge: each voxel nudges the surface a little in or out.
                let lump = (rand(s, i * 31 + k, j * 17 + 5) - 0.5) * 0.35;
                if d + lump >= 1.0 {
                    continue;
                }
                let shade = 0.94 + 0.12 * rand(s ^ 9, i * 13 + k, j * 7 + 3);
                cells.insert(
                    [i, j, k],
                    Voxel {
                        at: [i, j, k],
                        block,
                        shade,
                        sway: 0.0,
                    },
                );
            }
        }
    }
    // Shift the rock up so its lowest voxel sits exactly on the floor (y = 0).
    let lowest = cells.keys().map(|k| k[1]).min().unwrap_or(0);
    cells
        .into_values()
        .map(|mut v| {
            v.at[1] -= lowest;
            v
        })
        .collect()
}

fn seagrass(seed: u32) -> Vec<Voxel> {
    let s = seed as u64;
    let mut cells = BTreeMap::new();
    for b in 0..3u64 {
        // A tight clump: the three blades root within a 3 by 3 voxel patch.
        let root_i = (rand(s ^ (b + 11), 1, 0) * 3.0) as i32 - 1;
        let root_k = (rand(s ^ (b + 21), 0, 1) * 3.0) as i32 - 1;
        // Short blades, about half a block to just under a block tall.
        let height = 5 + (rand(s ^ (b + 31), 2, 2) * 5.0) as i32;
        let lean = rand(s ^ (b + 41), 3, 3) - 0.5;
        for j in 0..height {
            let t = j as f32 / height as f32;
            // The blade bends: the top moves sideways by up to about one voxel.
            let bend = (lean * 2.0 * t * t).round() as i32;
            let at = [root_i + bend, j, root_k];
            // Green at the root, olive toward the tip. Sea-grass reads as grass, not as a leaf.
            let block = if t < 0.5 {
                Block::ForestGrass
            } else {
                Block::OliveGrass
            };
            cells.insert(
                at,
                Voxel {
                    at,
                    block,
                    shade: 1.0,
                    sway: t,
                },
            );
        }
    }
    cells.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn props_are_stable_and_stand_inside_their_chunk() {
        let w = World::new(7, 1 << 28, None);
        let mut found = 0;
        for x in -8..8 {
            for z in -8..8 {
                for y in 0..2 {
                    let pos = ChunkPos::new(0, x, y, z);
                    let a = props(&w.gen, pos);
                    assert_eq!(a, props(&w.gen, pos));
                    let (ox, oy, oz) = pos.origin();
                    let span = CS as f32;
                    for p in &a {
                        found += 1;
                        assert!(p.base[0] >= ox as f32 && p.base[0] < ox as f32 + span);
                        assert!(p.base[1] >= oy as f32 && p.base[1] < oy as f32 + span);
                        assert!(p.base[2] >= oz as f32 && p.base[2] < oz as f32 + span);
                    }
                }
            }
        }
        assert!(
            found > 0,
            "seed 7 has no seabed props in view; pick another seed"
        );
    }

    #[test]
    fn only_the_finest_level_has_props() {
        let w = World::new(7, 1 << 28, None);
        for x in -4..4 {
            for z in -4..4 {
                assert!(props(&w.gen, ChunkPos::new(1, x, 0, z)).is_empty());
            }
        }
    }

    #[test]
    fn prop_shapes_are_data_that_sits_on_the_floor() {
        for seed in 0..40u32 {
            let rock = shape(Kind::Rock, seed);
            assert!(!rock.is_empty());
            assert_eq!(rock, shape(Kind::Rock, seed));
            assert_eq!(
                rock.iter().map(|v| v.at[1]).min(),
                Some(0),
                "rock {seed} floats"
            );
            let mut seen: Vec<[i32; 3]> = rock.iter().map(|v| v.at).collect();
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), rock.len(), "rock {seed} repeats a voxel");

            let grass = shape(Kind::Seagrass, seed);
            assert!(!grass.is_empty());
            assert!(grass
                .iter()
                .all(|v| v.at[1] >= 0 && (0.0..=1.0).contains(&v.sway)));
            assert!(grass
                .iter()
                .all(|v| v.block == Block::ForestGrass || v.block == Block::OliveGrass));
        }
    }

    #[test]
    fn water_depths_match_the_seabed() {
        let w = World::new(7, 1 << 28, None);
        let pos = ChunkPos::new(0, 0, 0, 0);
        let d = water_depths(&w.gen, pos);
        assert_eq!(d.len(), CS * CS);
        let cols = w.gen.columns(0, 0, 0);
        for (i, c) in cols.iter().enumerate() {
            assert_eq!(d[i] as i32, (SEA - c.height).clamp(0, 255));
        }
    }
}
