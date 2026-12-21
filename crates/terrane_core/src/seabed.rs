//! Things on the sea floor: the depth of the water over each column, and the rocks and seagrass that
//! stand on the seabed. Everything here is a pure function of the seed and the column, so a chunk
//! never needs to read a neighbour and the result does not depend on load order.
//! No graphics here: the app turns these placements into fine voxels.
use crate::{
    block::Block,
    gen::Generator,
    noise::{hash, perlin, rand},
    ChunkPos, CS,
};
use std::collections::BTreeMap;

/// Salt for the prop rolls, so they do not repeat the terrain's noise.
const SALT: u64 = crate::salt::SEABED_PROPS;
/// Rocks gather in patches: a column in a rocky patch and at least 2 blocks of water gets a rock
/// with this chance. Bare sand stretches are left between the patches.
const ROCK_CHANCE: f32 = 0.06;
const ROCK_PATCH_SCALE: f32 = 0.05;
const ROCK_PATCH_LEVEL: f32 = 0.62;
/// Seagrass gathers in meadows. Inside a meadow a sandy column in the depth band gets a clump with
/// this chance.
const GRASS_CHANCE: f32 = 0.22;
const MEADOW_SCALE: f32 = 0.04;
const MEADOW_LEVEL: f32 = 0.56;
/// Seagrass grows only where the water is at least this deep, so the tallest blade (about 2.4 blocks)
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

/// Blocks of water above the seabed at each grid corner of a chunk, indexed x + z * (CS + 1) for corners
/// x and z in 0..=CS. Zero means no water over that corner.
///
/// The corners on the chunk's border are read at that exact world point whatever the level, so where two chunks or
/// two levels meet, both read the same depth at their shared corners, and the water colour (which follows the depth)
/// has no seam at a ring boundary. Inside a coarse chunk a corner takes the mean depth of the four columns round it,
/// which the generator has already made: sampling every corner exactly cost more than half a million height calls
/// on one view (5.6G instructions). `TERRANE_EXACT_WATER_DEPTH=1` samples every corner exactly, as before.
pub fn water_depths(gen: &Generator, pos: ChunkPos) -> Vec<u8> {
    let cell = pos.cell();
    let (ox, _, oz) = pos.origin();
    let n = CS + 1;
    // Level 0's columns sit on the same points as its corners, so their heights are reused. Coarser levels'
    // columns sit at cell centres, between the corners.
    let cols = gen.columns(pos.lod, pos.x, pos.z);
    let from_cols = pos.lod > 0 && !exact_depths();
    let depth = |c: &crate::terrain::Column| (c.water - c.height).clamp(0, 255);
    let mut out = vec![0u8; n * n];
    let mut border = Vec::new();
    for z in 0..n {
        for x in 0..n {
            let d = if pos.lod == 0 && x < CS && z < CS {
                depth(&cols[x + z * CS])
            } else if from_cols && (1..CS).contains(&x) && (1..CS).contains(&z) {
                let sum: i32 = [(x - 1, z - 1), (x, z - 1), (x - 1, z), (x, z)]
                    .iter()
                    .map(|&(i, k)| depth(&cols[i + k * CS]))
                    .sum();
                (sum + 2) / 4
            } else {
                border.push((ox + x as i32 * cell, oz + z as i32 * cell));
                continue;
            };
            out[x + z * n] = d as u8;
        }
    }
    // The exact corners, read through the generator's shared corner cache: each border point is shared with the
    // chunk beside it, and level 0's points were already sampled by the column ring.
    let exact = gen.corner_depths(&border);
    for (&(wx, wz), d) in border.iter().zip(exact) {
        let (x, z) = (((wx - ox) / cell) as usize, ((wz - oz) / cell) as usize);
        out[x + z * n] = d;
    }
    out
}

/// Whether `water_depths` samples every corner exactly (`TERRANE_EXACT_WATER_DEPTH=1`), read once.
fn exact_depths() -> bool {
    static EXACT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *EXACT.get_or_init(|| std::env::var_os("TERRANE_EXACT_WATER_DEPTH").is_some_and(|v| v == "1"))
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
            let depth = c.water - c.height;
            // Water only: no water over the column, no props. A trail column is land.
            if depth < 1 || c.top == Block::Path {
                continue;
            }
            let base_y = c.height + 1; // top of the seabed block
            if base_y < oy || base_y >= oy + CS as i32 {
                continue;
            }
            let (wx, wz) = (ox + i as i32, oz + k as i32);
            let (fx, fz) = (wx as f32, wz as f32);
            let roll = rand(seed ^ SALT, wx, wz);
            let rocky = perlin(
                seed ^ SALT ^ 9,
                fx * ROCK_PATCH_SCALE,
                fz * ROCK_PATCH_SCALE,
            ) > ROCK_PATCH_LEVEL;
            let meadow =
                perlin(seed ^ SALT ^ 10, fx * MEADOW_SCALE, fz * MEADOW_SCALE) > MEADOW_LEVEL;
            let kind = if depth >= 2 && rocky && roll < ROCK_CHANCE {
                Kind::Rock
            } else if (GRASS_MIN_DEPTH..=GRASS_MAX_DEPTH).contains(&depth)
                && c.top == Block::Sand
                && meadow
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

/// A rock is one of three forms: a boulder, a flat slab, or a cluster of pebbles. Warm stone colours,
/// and some rocks carry a moss cap on top.
fn rock(seed: u32) -> Vec<Voxel> {
    let s = seed as u64;
    let stone = [Block::Path, Block::Dirt, Block::Cobble][(rand(s, 0, 2) * 3.0) as usize % 3];
    let moss = (rand(s ^ 77, 0, 6) < 0.4).then(|| {
        if rand(s ^ 78, 0, 7) < 0.5 {
            Block::ForestGrass
        } else {
            Block::PineGrass
        }
    });
    let form = rand(s, 0, 4);
    let r = 0.4 + 0.3 * rand(s, 0, 1); // blocks
    let mut cells = BTreeMap::new();
    if form < 0.5 {
        // Boulder: a rounded lump about a block across.
        blob(&mut cells, s, 0, 0, r * 10.0, r * 7.5, stone, moss);
    } else if form < 0.8 {
        // Flat slab: wide and low.
        blob(&mut cells, s, 0, 0, r * 14.0, r * 4.0, stone, moss);
    } else {
        // Pebble cluster: three to five stones close together.
        let n = 3 + (rand(s, 0, 3) * 3.0) as u64;
        for p in 0..n {
            let a = rand(s ^ (p + 100), 1, 1) * std::f32::consts::TAU;
            let d = 2.0 + rand(s ^ (p + 200), 2, 2) * 4.0; // voxels from the centre
            let pr = 2.0 + rand(s ^ (p + 300), 3, 3) * 2.0; // voxel radius
            blob(
                &mut cells,
                s ^ (p + 1),
                (a.cos() * d) as i32,
                (a.sin() * d) as i32,
                pr,
                pr * 0.8,
                stone,
                moss,
            );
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

/// One lumpy ellipsoid of voxels, centred on (cx, cz) with its base low. `rx` and `ry` are in voxels.
/// The top of the blob takes the moss block when there is one; the rest takes the stone.
#[allow(clippy::too_many_arguments)]
fn blob(
    cells: &mut BTreeMap<[i32; 3], Voxel>,
    s: u64,
    cx: i32,
    cz: i32,
    rx: f32,
    ry: f32,
    stone: Block,
    moss: Option<Block>,
) {
    let (nx, ny) = (rx.ceil() as i32, ry.ceil() as i32);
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
                let block = match moss {
                    Some(m) if y / ry > 0.45 && rand(s ^ 6, i, k) < 0.7 => m,
                    _ => stone,
                };
                let shade = 0.9 + 0.2 * rand(s ^ 9, i * 13 + k, j * 7 + 3);
                let at = [cx + i, j, cz + k];
                cells.entry(at).or_insert(Voxel {
                    at,
                    block,
                    shade,
                    sway: 0.0,
                });
            }
        }
    }
}

/// A clump of blades rooted within a small patch. Each blade is green at the root and olive toward
/// the tip, and blades vary in height, lean and width.
fn seagrass(seed: u32) -> Vec<Voxel> {
    let s = seed as u64;
    let lush = 0.35 + 0.4 * rand(s ^ 90, 0, 3); // how much of the clump is green rather than olive
    let blades = 4 + (rand(s ^ 91, 4, 4) * 3.0) as u64; // 4 to 6
    let spread = 2.0 + rand(s ^ 92, 5, 5) * 2.0; // clump radius, in voxels
    let mut cells = BTreeMap::new();
    for b in 0..blades {
        let salt = s ^ (b * 16 + 11);
        let root_i = ((rand(salt, 1, 0) - 0.5) * 2.0 * spread) as i32;
        let root_k = ((rand(salt ^ 1, 0, 1) - 0.5) * 2.0 * spread) as i32;
        let height = 14 + (rand(salt ^ 2, 2, 2) * 11.0) as i32; // 14 to 24 voxels: 1.4 to 2.4 blocks
        let lean = rand(salt ^ 3, 3, 3) - 0.5;
        let wide = rand(salt ^ 4, 4, 4) < 0.5;
        let green = if rand(salt ^ 5, 5, 5) < lush {
            Block::ForestGrass
        } else {
            Block::PineGrass
        };
        // The blade tips are green too: the forest and pine light greens (no olive block).
        let tip = if rand(salt ^ 6, 6, 6) < 0.5 {
            Block::ForestLight
        } else {
            Block::PineLight
        };
        for j in 0..height {
            let t = j as f32 / height as f32;
            // The blade bends: the top moves sideways by up to about one and a half voxels.
            let bend = (lean * 3.0 * t * t).round() as i32;
            let block = if t < 0.55 { green } else { tip };
            let shade = 0.88 + 0.24 * rand(salt ^ 7, j, b as i32);
            let x = root_i + bend;
            let mut put = |at: [i32; 3]| {
                cells.entry(at).or_insert(Voxel {
                    at,
                    block,
                    shade,
                    sway: t,
                });
            };
            put([x, j, root_k]);
            if wide && t < 0.6 {
                put([x + 1, j, root_k]);
            }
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
            assert!(
                rock.iter().all(|v| v.block != Block::Leaf),
                "rock {seed} is not stone"
            );

            let grass = shape(Kind::Seagrass, seed);
            assert!(!grass.is_empty());
            assert!(grass
                .iter()
                .all(|v| v.at[1] >= 0 && (0.0..=1.0).contains(&v.sway)));
            assert!(grass.iter().all(|v| matches!(
                v.block,
                Block::ForestGrass | Block::PineGrass | Block::ForestLight | Block::PineLight
            )));
        }
    }

    #[test]
    fn rocks_are_bigger_than_before() {
        // A boulder should be about a block across, not a pebble.
        let widest = (0..40u32)
            .map(|s| {
                let v = shape(Kind::Rock, s);
                let lo = v.iter().map(|v| v.at[0]).min().unwrap();
                let hi = v.iter().map(|v| v.at[0]).max().unwrap();
                hi - lo
            })
            .max()
            .unwrap();
        assert!(widest >= 10, "widest rock is {widest} tenths of a block");
    }

    #[test]
    fn water_depths_match_the_seabed() {
        let w = World::new(7, 1 << 28, None);
        let pos = ChunkPos::new(0, 0, 0, 0);
        let d = water_depths(&w.gen, pos);
        let n = CS + 1;
        assert_eq!(d.len(), n * n);
        let cols = w.gen.columns(0, 0, 0);
        // Level 0's corner (x, z) is the low corner of column (x, z), the same point its height samples.
        for z in 0..CS {
            for x in 0..CS {
                let c = &cols[x + z * CS];
                assert_eq!(d[x + z * n] as i32, (c.water - c.height).clamp(0, 255));
            }
        }
    }

    #[test]
    fn border_corners_are_exact_after_the_cache() {
        // Neighbouring chunks at two levels, so later chunks read corners that earlier ones and level 0's ring cached.
        let w = World::new(7, 64 << 20, None);
        for lod in [0u8, 2] {
            for (x, z) in [(0, 0), (1, 0), (0, 1), (-1, 0)] {
                let pos = ChunkPos { x, y: 1, z, lod };
                let _ = w.gen.generate(pos);
                let d = water_depths(&w.gen, pos);
                let cell = pos.cell();
                let (ox, _, oz) = pos.origin();
                for k in 0..=CS {
                    for i in 0..=CS {
                        if (1..CS).contains(&i) && (1..CS).contains(&k) {
                            continue;
                        }
                        let s = w
                            .gen
                            .terrain
                            .surface((ox + i as i32 * cell) as f32, (oz + k as i32 * cell) as f32);
                        let want = (s.water - s.h.floor() as i32).clamp(0, 255) as u8;
                        assert_eq!(
                            d[i + k * (CS + 1)],
                            want,
                            "lod {lod} chunk {x},{z} corner {i},{k}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn coarse_and_fine_levels_agree_at_shared_corners() {
        // Level 1's corner (x, z) is the world point of level 0's corner (2x, 2z). Both read the same sea floor
        // there, so the water colour matches across the ring boundary.
        let w = World::new(7, 1 << 28, None);
        let fine = water_depths(&w.gen, ChunkPos::new(0, 0, 0, 0));
        let coarse = water_depths(&w.gen, ChunkPos::new(1, 0, 0, 0));
        let n = CS + 1;
        // The chunk's own border corners are exact (inner corners of a coarse chunk average its columns). This read
        // chunk (0, 0, 1) of level 0 as the coarse one until 17 Dec 2026, so it passed by chance.
        for k in 0..=CS / 2 {
            assert_eq!(coarse[k], fine[2 * k], "top edge corner {k}");
            assert_eq!(coarse[k * n], fine[2 * k * n], "left edge corner {k}");
        }
    }
}
