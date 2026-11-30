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
