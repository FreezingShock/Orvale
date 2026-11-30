//! Level of detail as nested rings around the camera. Level 0 is full detail; each level out
//! doubles the cell size and the distance covered, for about the same number of chunks.
use crate::{ChunkPos, CS, WORLD_CHUNKS_Y};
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
                        let inside = |v: i32, r: (i32, i32)| 2 * v >= r.0 && 2 * v + 1 <= r.1;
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
