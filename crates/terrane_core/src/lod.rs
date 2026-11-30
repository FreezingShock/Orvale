//! Level of detail as nested rings around the camera. Level 0 is full detail; each level out
//! doubles the cell size and the distance covered, for about the same number of chunks.
use crate::{ChunkPos, CS, WORLD_CHUNKS_Y};
use std::collections::HashSet;
/// Chunks to show for a camera at block position `cam`. `radius` is in chunks and must be even.
/// With radius 6 and 5 levels the view reaches about 3,000 blocks.
pub fn select(cam: (i32, i32, i32), radius: i32, levels: u8) -> Vec<ChunkPos> {
    let mut out = Vec::new();
    let mut finer: Option<[(i32, i32); 3]> = None;
    let ry = 2;
    for lod in 0..levels {
        let size = (CS as i32) << lod;
        let c = [
            cam.0.div_euclid(size) & !1,
            cam.1.div_euclid(size) & !1,
            cam.2.div_euclid(size) & !1,
        ];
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

/// The order to build `chunks` in, first to build first, for a camera at block position `cam`.
///
/// Three tiers. First, the full-detail chunks in the 3 by 3 columns around the camera, so the ground under
/// the player is there early. Then the coarsest level down to level 1, so the whole horizon fills in while
/// the finer rings are still queued. Within a tier, nearest first. The result depends only on the chunk
/// set and the camera, so the same view always builds in the same order.
pub fn load_order(cam: (i32, i32, i32), mut chunks: Vec<ChunkPos>) -> Vec<ChunkPos> {
    let cam_cell = (cam.0.div_euclid(CS as i32), cam.2.div_euclid(CS as i32));
    let key = |p: &ChunkPos| {
        let near_ground =
            p.lod == 0 && (p.x - cam_cell.0).abs() <= 1 && (p.z - cam_cell.1).abs() <= 1;
        // Chunk centre in blocks, relative to the camera, squared. Only ever compared within one level.
        let s = (CS as i64) << p.lod;
        let half = s / 2;
        let dx = p.x as i64 * s + half - cam.0 as i64;
        let dy = p.y as i64 * s + half - cam.1 as i64;
        let dz = p.z as i64 * s + half - cam.2 as i64;
        // Equal distances fall back to position, so the order never depends on the input order.
        (
            !near_ground,
            std::cmp::Reverse(p.lod),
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
