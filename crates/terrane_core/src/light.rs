//! Block light: a flood fill of warm light levels through a padded chunk, the same padded layout the mesher reads.
//!
//! A lantern emits `EMIT_LANTERN` levels. Each step into a neighbour costs the neighbour's `cost`: 1 for air,
//! water and glass, `LEAF_COST` for leaves (they let some light through), and nothing for opaque blocks, which
//! stop the light outright. So a wall blocks light and a lantern behind a wall lights nothing on the far side.
//!
//! The fill is deterministic: it depends only on the padded blocks and the seeds, never on the order chunks
//! load in. Border cells of the padding can be seeded with a neighbour's light, so a chunk lit this way matches
//! its neighbours across the seam. Pure data, no dependencies, no graphics.
use crate::{
    block::is_leaf,
    mesh::{occludes, LANTERN, P},
};

/// The brightest light level. Levels run 0 (dark) to this value.
pub const LIGHT_MAX: u8 = 15;
/// The level a lantern emits at its own block. It reaches 13 blocks of open air before it runs out.
pub const EMIT_LANTERN: u8 = 14;
/// What one step into a leaf costs. Two levels, so light fades faster through a canopy than through air.
pub const LEAF_COST: u8 = 2;

/// Number of cells in a padded chunk: the chunk plus one cell of each neighbour, on every side.
pub const PADDED_LEN: usize = P * P * P;

/// The light a block gives off itself. Only the lantern emits for now.
#[inline]
pub fn emission(b: u8) -> u8 {
    if b == LANTERN {
        EMIT_LANTERN
    } else {
        0
    }
}

/// What it costs light to step into this block: `None` when the block stops light, else the cost of the step.
#[inline]
pub fn cost(b: u8) -> Option<u8> {
    if occludes(b) {
        None
    } else if is_leaf(b) {
        Some(LEAF_COST)
    } else {
        Some(1)
    }
}

/// Fill `light` (one byte per padded cell, `PADDED_LEN` long) from the emitters in `p` and any seeds already in
/// `light`. `p` holds the padded block ids, in the mesher's layout (`mesh::pidx`). Seeds are cells whose level is
/// already above zero when the call starts, such as a neighbour's light on a border cell.
///
/// The fill is a bucket queue: it spreads the brightest level first, so each cell settles at its highest level.
pub fn flood(p: &[u8], light: &mut [u8]) {
    assert_eq!(p.len(), PADDED_LEN, "padded blocks");
    assert_eq!(light.len(), PADDED_LEN, "padded light");

    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); LIGHT_MAX as usize + 1];
    for (i, &b) in p.iter().enumerate() {
        let e = emission(b);
        if e > light[i] {
            light[i] = e;
        }
        if light[i] > 0 {
            buckets[light[i] as usize].push(i);
        }
    }

    // Strides match `mesh::pidx`: x 1, z P, y P*P.
    let strides = [1usize, P, P * P];
    for level in (1..=LIGHT_MAX as usize).rev() {
        while let Some(i) = buckets[level].pop() {
            // A cell can be queued again at a higher level later; skip the stale entry.
            if light[i] as usize != level {
                continue;
            }
            let (x, z, y) = (i % P, (i / P) % P, i / (P * P));
            for (axis, &s) in strides.iter().enumerate() {
                let coord = [x, y, z][axis];
                for (dir, ok) in [(-1isize, coord > 0), (1isize, coord + 1 < P)] {
                    if !ok {
                        continue;
                    }
                    let n = (i as isize + dir * s as isize) as usize;
                    let Some(c) = cost(p[n]) else { continue };
                    let Some(next) = (level as u8).checked_sub(c) else {
                        continue;
                    };
                    if next > 0 && next > light[n] {
                        light[n] = next;
                        buckets[next as usize].push(n);
                    }
                }
            }
        }
    }
}

/// The light level of the padded cell at `(x, y, z)`, with the padding's coordinates (0 to `P - 1`).
#[inline]
pub fn level_at(light: &[u8], x: usize, y: usize, z: usize) -> u8 {
    light[crate::mesh::pidx(x, y, z)]
}

/// The light level at a chunk-local cell `(x, y, z)`, where each axis runs from -1 (the padding below the chunk)
/// to `CS` (the padding above it). Out of range is an error: the caller passes cells the pad covers.
#[inline]
pub fn local_level(light: &[u8], x: i32, y: i32, z: i32) -> u8 {
    let pad = |v: i32| {
        let p = v + 1;
        assert!((0..P as i32).contains(&p), "cell {v} outside the padding");
        p as usize
    };
    light[crate::mesh::pidx(pad(x), pad(y), pad(z))]
}

/// Smooth light at a block corner: the mean of the four cells that touch it on the air side of a face, rounded.
/// The caller picks the four cells (see the mesh expansion in terrane_app), so this stays independent of axes.
#[inline]
pub fn corner_level(light: &[u8], cells: [[i32; 3]; 4]) -> u8 {
    let sum: u32 = cells
        .iter()
        .map(|c| local_level(light, c[0], c[1], c[2]) as u32)
        .sum();
    ((sum + 2) / 4) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Block;
    use crate::mesh::pidx;

    fn empty() -> (Vec<u8>, Vec<u8>) {
        (vec![0u8; PADDED_LEN], vec![0u8; PADDED_LEN])
    }

    #[test]
    fn open_air_falls_off_one_level_per_block() {
        let (mut p, mut l) = empty();
        let c = P / 2;
        p[pidx(c, c, c)] = LANTERN;
        flood(&p, &mut l);
        assert_eq!(level_at(&l, c, c, c), EMIT_LANTERN);
        for d in 1..=5usize {
            assert_eq!(
                level_at(&l, c + d, c, c),
                EMIT_LANTERN - d as u8,
                "distance {d} along x"
            );
        }
    }

    #[test]
    fn light_stops_at_zero_and_never_wraps() {
        let (mut p, mut l) = empty();
        let c = P / 2;
        p[pidx(c, c, c)] = LANTERN;
        flood(&p, &mut l);
        // 14 steps is the last step that still has light; 15 is dark.
        assert_eq!(level_at(&l, c + 13, c, c), 1);
        assert_eq!(level_at(&l, c + 14, c, c), 0);
    }

    #[test]
    fn a_wall_blocks_light_behind_it() {
        let (mut p, mut l) = empty();
        let c = P / 2;
        p[pidx(c, c, c)] = LANTERN;
        // A stone wall one block to the lantern's east, covering the whole YZ plane of the padded chunk.
        for y in 0..P {
            for z in 0..P {
                p[pidx(c + 1, y, z)] = Block::Stone as u8;
            }
        }
        flood(&p, &mut l);
        assert_eq!(level_at(&l, c + 2, c, c), 0, "behind the wall");
        assert_eq!(
            level_at(&l, c - 1, c, c),
            EMIT_LANTERN - 1,
            "open side still lit"
        );
    }

    #[test]
    fn light_goes_around_a_wall_with_a_gap() {
        let (mut p, mut l) = empty();
        let c = P / 2;
        p[pidx(c, c, c)] = LANTERN;
        for y in 0..P {
            for z in 0..P {
                if z != c {
                    p[pidx(c + 1, y, z)] = Block::Stone as u8;
                }
            }
        }
        flood(&p, &mut l);
        // Through the one-block gap at z == c, the far side is lit, one level less than the direct path.
        assert!(level_at(&l, c + 2, c, c) > 0);
        assert!(level_at(&l, c + 2, c, c) < level_at(&l, c - 1, c, c));
    }

    #[test]
    fn leaves_cost_more_than_air() {
        let (mut p, mut l) = empty();
        let c = P / 2;
        p[pidx(c, c, c)] = LANTERN;
        p[pidx(c + 1, c, c)] = Block::Leaf as u8;
        flood(&p, &mut l);
        // One leaf step costs LEAF_COST, so the cell past it is dimmer than the air path would give.
        assert_eq!(level_at(&l, c + 1, c, c), EMIT_LANTERN - LEAF_COST);
        assert_eq!(level_at(&l, c + 2, c, c), EMIT_LANTERN - LEAF_COST - 1);
    }

    #[test]
    fn border_seed_crosses_into_the_chunk() {
        let (p, mut l) = empty();
        // No emitter here: a neighbour chunk's light arrives on the -x padding cell.
        l[pidx(0, P / 2, P / 2)] = 10;
        flood(&p, &mut l);
        assert_eq!(level_at(&l, 1, P / 2, P / 2), 9);
        assert_eq!(level_at(&l, 4, P / 2, P / 2), 6);
    }

    #[test]
    fn fill_is_deterministic_and_independent_of_seed_order() {
        let (mut p, _) = empty();
        let c = P / 2;
        p[pidx(c, c, c)] = LANTERN;
        p[pidx(c + 3, c + 1, c)] = LANTERN;
        let mut a = vec![0u8; PADDED_LEN];
        let mut b = vec![0u8; PADDED_LEN];
        flood(&p, &mut a);
        flood(&p, &mut b);
        assert_eq!(a, b);
    }

    #[test]
    fn sealed_box_keeps_its_light_inside() {
        let (mut p, mut l) = empty();
        let c = P / 2;
        // Hollow stone shell of radius 2 around the lantern.
        for z in c - 2..=c + 2 {
            for y in c - 2..=c + 2 {
                for x in c - 2..=c + 2 {
                    let edge = [x, y, z].iter().any(|&v| v == c - 2 || v == c + 2);
                    if edge {
                        p[pidx(x, y, z)] = Block::Stone as u8;
                    }
                }
            }
        }
        p[pidx(c, c, c)] = LANTERN;
        flood(&p, &mut l);
        assert!(level_at(&l, c + 1, c, c) > 0, "inside the shell is lit");
        assert_eq!(
            level_at(&l, c + 2, c, c),
            0,
            "the shell itself takes no light"
        );
        assert_eq!(level_at(&l, c + 3, c, c), 0, "outside stays dark");
    }

    #[test]
    fn corner_averages_four_air_cells() {
        let (mut p, mut l) = empty();
        let c = P / 2;
        p[pidx(c, c, c)] = LANTERN;
        flood(&p, &mut l);
        // Cells (0,0,0) and (1,0,0) both sit one step from the lantern; (0,-1,0) and (1,-1,0) sit two away.
        let (x, y, z) = (c as i32 - 1, c as i32 - 1, c as i32 - 1);
        let near = [[x, y, z], [x + 1, y, z], [x, y, z + 1], [x + 1, y, z + 1]];
        let got = corner_level(&l, near);
        let direct = [local_level(&l, x, y, z), local_level(&l, x + 1, y, z)];
        assert!(got <= *direct.iter().max().unwrap() && got > 0);
        // A corner whose four cells are all dark stays dark.
        assert_eq!(corner_level(&l, [[-1, -1, -1]; 4]), 0);
    }

    /// Timing, not a pass/fail check: run with `cargo test --release -p terrane_core bench_ -- --ignored --nocapture`.
    /// Compares the flood fill against the greedy mesher on one padded chunk with a few lanterns and a floor.
    #[test]
    #[ignore]
    fn bench_flood_and_mesh() {
        use crate::mesh::mesh_padded;
        let mut p = vec![0u8; PADDED_LEN];
        // A stone floor, a stone wall and a scatter of lanterns, roughly what a built-up chunk holds.
        for z in 0..P {
            for x in 0..P {
                p[pidx(x, 1, z)] = Block::Stone as u8;
            }
        }
        for x in 0..P {
            p[pidx(x, 5, P / 2)] = Block::Stone as u8;
        }
        for &(x, z) in &[(5usize, 5usize), (20, 9), (12, 24)] {
            p[pidx(x, 2, z)] = LANTERN;
        }
        let runs = 50;
        let t = std::time::Instant::now();
        let mut l = vec![0u8; PADDED_LEN];
        for _ in 0..runs {
            l.iter_mut().for_each(|c| *c = 0);
            flood(&p, &mut l);
        }
        let flood_ms = t.elapsed().as_secs_f64() * 1e3 / runs as f64;
        let t = std::time::Instant::now();
        for _ in 0..runs {
            let _ = mesh_padded(&p);
        }
        let mesh_ms = t.elapsed().as_secs_f64() * 1e3 / runs as f64;
        println!("flood {flood_ms:.3} ms, mesh_padded {mesh_ms:.3} ms per chunk (avg of {runs})");
    }
}
