//! Level of detail as nested rings around the camera. Level 0 is full detail; each level out
//! doubles the cell size and the distance covered, for about the same number of chunks.
use crate::{ChunkPos, CS, WORLD_CHUNKS_Y};
use std::collections::HashSet;
/// Chunks to show for a camera at block position `cam`. `radius` is in chunks and must be even.
/// With radius 6 and 5 levels the view reaches about 3,000 blocks.
pub fn select(cam: (i32, i32, i32), radius: i32, levels: u8) -> Vec<ChunkPos> {
    rings(&snapped(cam, levels), radius, levels)
}

/// Ring centres for a camera at `cam`, one per level, in that level's chunk units. Each is the
/// camera's chunk index rounded down to an even number, so every ring edge lies on a pair of
/// chunks of the level above. `rings` relies on that alignment.
fn snapped(cam: (i32, i32, i32), levels: u8) -> Vec<[i32; 3]> {
    (0..levels)
        .map(|lod| {
            let size = (CS as i32) << lod;
            [
                cam.0.div_euclid(size) & !1,
                cam.1.div_euclid(size) & !1,
                cam.2.div_euclid(size) & !1,
            ]
        })
        .collect()
}

/// Ring membership for the given centres (see `snapped`). Shared by `select` and `Hold`.
fn rings(centers: &[[i32; 3]], radius: i32, levels: u8) -> Vec<ChunkPos> {
    let mut out = Vec::new();
    let mut finer: Option<[(i32, i32); 3]> = None;
    let ry = 2;
    for lod in 0..levels {
        let size = (CS as i32) << lod;
        let c = centers[lod as usize];
        let range = [
            (c[0] - radius, c[0] + radius + 1),
            (c[1] - ry, c[1] + ry + 1),
            (c[2] - radius, c[2] + radius + 1),
        ];
        let top = (WORLD_CHUNKS_Y * CS as i32 - 1) / size;
        for y in range[1].0.max(0)..=range[1].1.min(top) {
            for z in range[2].0..=range[2].1 {
                for x in range[0].0..=range[0].1 {
                    // Skip a chunk when the finer level already draws all of it.
                    if let Some(f) = finer {
                        let inside = |v: i32, r: (i32, i32)| 2 * v >= r.0 && 2 * v < r.1;
                        if inside(x, f[0]) && inside(y, f[1]) && inside(z, f[2]) {
                            continue;
                        }
                    }
                    out.push(ChunkPos::new(lod, x, y, z));
                }
            }
        }
        finer = Some(range);
    }
    out
}

/// Ring selection with hysteresis. `select` moves a ring the moment the camera crosses an even chunk
/// boundary, so a camera that jitters or walks back and forth across one rebuilds a whole edge of
/// chunks each time. `Hold` keeps each level's centre until the camera is half a chunk of that level
/// past the ring's edge. Centres stay even, so the nesting in `rings` still holds. The rings can lag
/// the camera by up to half a chunk, which the view distance easily absorbs.
#[derive(Default)]
pub struct Hold {
    centers: Vec<[i32; 3]>,
}

impl Hold {
    /// Chunks to show for `cam`, keeping the previous centres while the camera stays inside the band.
    pub fn select(&mut self, cam: (i32, i32, i32), radius: i32, levels: u8) -> Vec<ChunkPos> {
        let fresh = snapped(cam, levels);
        if self.centers.len() != fresh.len() {
            self.centers = fresh;
        } else {
            let c = [cam.0, cam.1, cam.2];
            for (lod, held_centers) in self.centers.iter_mut().enumerate() {
                let size = (CS as i32) << lod;
                let margin = size / 2;
                for (axis, held) in held_centers.iter_mut().enumerate() {
                    let lo = *held * size - margin;
                    let hi = (*held + 2) * size + margin;
                    if c[axis] < lo || c[axis] >= hi {
                        *held = fresh[lod][axis];
                    }
                }
            }
        }
        rings(&self.centers, radius, levels)
    }
}

/// Chunks whose centre lies within this many blocks (horizontally) of the camera build first, nearest first.
/// Inside this radius a missing chunk shows as a hole in the ground, so it is filled before the horizon.
pub const NEAR_BLOCKS: i64 = 208;

/// The order to build `chunks` in, first to build first, for a camera at block position `cam`.
///
/// Two tiers. First, every chunk within `NEAR_BLOCKS` of the camera, nearest first, whatever its level, so the
/// ground around the player has no hole. Then the rest, coarsest level first, so the horizon fills while the
/// finer rings are still queued; within a level, nearest first. The result depends only on the chunk set and
/// the camera, so the same view always builds in the same order.
pub fn load_order(cam: (i32, i32, i32), chunks: Vec<ChunkPos>) -> Vec<ChunkPos> {
    load_order_within(cam, chunks, NEAR_BLOCKS)
}

/// `load_order` with the near radius given in blocks. `0` builds coarse-first with no near tier.
pub fn load_order_within(
    cam: (i32, i32, i32),
    mut chunks: Vec<ChunkPos>,
    near_blocks: i64,
) -> Vec<ChunkPos> {
    let key = |p: &ChunkPos| {
        // Chunk centre in blocks, relative to the camera, squared horizontally and in full.
        let s = (CS as i64) << p.lod;
        let half = s / 2;
        let dx = p.x as i64 * s + half - cam.0 as i64;
        let dy = p.y as i64 * s + half - cam.1 as i64;
        let dz = p.z as i64 * s + half - cam.2 as i64;
        let horiz2 = dx * dx + dz * dz;
        let near = horiz2 <= near_blocks * near_blocks;
        // Equal distances fall back to position, so the order never depends on the input order.
        (
            !near,
            if near { 0 } else { -(p.lod as i32) },
            dx * dx + dy * dy + dz * dz,
            (p.x, p.y, p.z),
        )
    };
    chunks.sort_by_key(key);
    chunks
}
/// Which of a chunk's six faces get side walls. Face order matches `mesh`: -x, +x, -y, +y, -z, +z.
/// A face is open (walled) unless the chunk beyond it is drawn at the same level, because only
/// level boundaries can show a crack. Two drawn chunks at the same level have identical data
/// across their shared face, so their faces stay closed and no wall is built inside the terrain.
/// The world floor (y below 0) is always solid, so the bottom face is never opened there.
pub fn open_faces(selected: &HashSet<ChunkPos>, pos: ChunkPos) -> [bool; 6] {
    let mut open = [true; 6];
    for (f, o) in open.iter_mut().enumerate() {
        let (axis, step) = (f / 2, if f % 2 == 0 { -1 } else { 1 });
        let mut n = [pos.x, pos.y, pos.z];
        n[axis] += step;
        if axis == 1 && step < 0 && n[1] < 0 {
            *o = false;
            continue;
        }
        if selected.contains(&ChunkPos::new(pos.lod, n[0], n[1], n[2])) {
            *o = false;
        }
    }
    open
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many selected chunks contain the block at `p`. Nesting means exactly one.
    fn covered_once(sel: &[ChunkPos], p: (i32, i32, i32)) -> usize {
        sel.iter()
            .filter(|c| {
                let (ox, oy, oz) = c.origin();
                let s = CS as i32 * c.cell();
                p.0 >= ox && p.0 < ox + s && p.1 >= oy && p.1 < oy + s && p.2 >= oz && p.2 < oz + s
            })
            .count()
    }

    #[test]
    fn hold_matches_select_on_its_first_frame() {
        let cam = (1234, 70, -987);
        assert_eq!(Hold::default().select(cam, 6, 4), select(cam, 6, 4));
    }

    #[test]
    fn jitter_across_a_boundary_keeps_the_rings() {
        // Chunk boundaries at level 0 are every 64 blocks on x; the camera walks 60 to 68 across x = 64.
        let mut hold = Hold::default();
        let first = hold.select((70, 64, 0), 6, 4);
        let mut changes = 0;
        for x in (60..=68).cycle().take(200) {
            if hold.select((x, 64, 0), 6, 4) != first {
                changes += 1;
            }
        }
        assert_eq!(
            changes, 0,
            "rings moved while the camera stayed in the band"
        );
        // Without hysteresis the same walk does move the rings, so the test is not vacuous.
        assert!((60..=68).any(|x| select((x, 64, 0), 6, 4) != first));
    }

    #[test]
    fn ring_moves_once_the_camera_leaves_the_band() {
        let mut hold = Hold::default();
        hold.select((70, 64, 0), 6, 4);
        assert_eq!(hold.select((40, 64, 0), 6, 4), select((40, 64, 0), 6, 4));
    }

    #[test]
    fn hold_keeps_rings_nested_on_a_random_walk() {
        let mut seed = 7u64;
        let mut rnd = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut cam = (0i32, 64i32, 0i32);
        let mut hold = Hold::default();
        for _ in 0..300 {
            let span: i32 = if rnd(20) == 0 { 400 } else { 40 };
            cam.0 += rnd(2 * span as u64 + 1) as i32 - span;
            cam.2 += rnd(2 * span as u64 + 1) as i32 - span;
            cam.1 = (cam.1 + rnd(9) as i32 - 4).clamp(40, 200);
            let sel = hold.select(cam, 6, 4);
            // Sample inside the finest ring, where the view is guaranteed to reach for any hold lag.
            for _ in 0..12 {
                let p = (
                    cam.0 + rnd(257) as i32 - 128,
                    cam.1 + rnd(33) as i32 - 16,
                    cam.2 + rnd(257) as i32 - 128,
                );
                assert_eq!(covered_once(&sel, p), 1, "point {p:?} with camera {cam:?}");
            }
        }
    }
}
