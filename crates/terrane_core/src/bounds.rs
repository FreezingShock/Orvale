//! A square limit on the world, centred on the origin. Blocks with `|x| < half` and `|z| < half` are inside. The
//! engine knows only the number. The game picks it and passes it in.

use crate::{ChunkPos, CS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    /// Half the width of the square, in blocks at full detail.
    pub half: i32,
}

impl Limit {
    pub const fn square(half: i32) -> Self {
        Self { half }
    }

    /// Whether block column (x, z) is inside.
    pub fn contains_block(&self, x: i32, z: i32) -> bool {
        (-self.half..self.half).contains(&x) && (-self.half..self.half).contains(&z)
    }

    /// Whether a chunk at any level of detail overlaps the square, so an edge chunk still loads.
    pub fn contains_chunk(&self, p: ChunkPos) -> bool {
        let (x0, _, z0) = p.origin();
        let size = CS as i32 * p.cell();
        x0 < self.half && x0 + size > -self.half && z0 < self.half && z0 + size > -self.half
    }

    /// Clamps a point's x and z to the square: a point on the edge stays a half block inside, so a body of
    /// width 0.6 never sticks out of it.
    pub fn clamp_xz(&self, x: f32, z: f32) -> [f32; 2] {
        let lo = -self.half as f32 + 0.5;
        let hi = self.half as f32 - 0.5;
        [x.clamp(lo, hi), z.clamp(lo, hi)]
    }

    /// Whether a square of `size` blocks, whose low corner is (x0, z0), overlaps the limit.
    pub fn overlaps_square(&self, x0: f32, z0: f32, size: f32) -> bool {
        let h = self.half as f32;
        x0 < h && x0 + size > -h && z0 < h && z0 + size > -h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_inside_and_outside() {
        let l = Limit::square(25_000);
        assert!(l.contains_block(-25_000, 24_999));
        assert!(!l.contains_block(25_000, 0));
        assert!(!l.contains_block(0, -25_001));
    }

    #[test]
    fn edge_chunks_load_and_far_chunks_do_not() {
        let l = Limit::square(64);
        // Chunks are 32 blocks at level 0. x = 1 covers 32..64: inside. x = 2 covers 64..96: outside.
        assert!(l.contains_chunk(ChunkPos::new(0, 1, 0, 0)));
        assert!(!l.contains_chunk(ChunkPos::new(0, 2, 0, 0)));
        // The chunk at x = -2 covers -64..-32: inside. x = -3 covers -96..-64: outside.
        assert!(l.contains_chunk(ChunkPos::new(0, -2, 0, 0)));
        assert!(!l.contains_chunk(ChunkPos::new(0, -3, 0, 0)));
        // At level 2 a chunk is 128 blocks wide: x = 0 covers 0..128 and x = -1 covers -128..0, so both overlap
        // the 128-wide square and load. x = 1 covers 128..256, past the edge.
        assert!(l.contains_chunk(ChunkPos::new(2, 0, 0, 0)));
        assert!(l.contains_chunk(ChunkPos::new(2, -1, 0, 0)));
        assert!(!l.contains_chunk(ChunkPos::new(2, 1, 0, 0)));
    }

    #[test]
    fn clamp_keeps_a_half_block_inside() {
        let l = Limit::square(100);
        assert_eq!(l.clamp_xz(500.0, -500.0), [99.5, -99.5]);
        assert_eq!(l.clamp_xz(3.0, 4.0), [3.0, 4.0]);
    }
}
