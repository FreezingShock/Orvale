//! Grass colour for the renderer. A grass top takes its color from the terrain columns around each
//! corner instead of from its block, so the color changes smoothly across a biome border.
//!
//! Each corner is the average of the four columns that meet at it. Two faces that share a corner
//! share that color, so the color is continuous across the border with no hard edge. The columns come
//! from the same level of detail as the chunk, so the far levels blend the same way.
use std::sync::Arc;
use terrane_core::{block::Block, gen::Generator, terrain::Column, ChunkPos, CS};

/// True for the blocks whose color is blended: the grass tops the biomes lay down, and the broadleaf
/// foliage that takes the same color (every face of those blocks is one or the other).
pub fn is_blended(block: usize) -> bool {
    [
        Block::Grass,
        Block::ForestGrass,
        Block::OliveGrass,
        Block::PineGrass,
        Block::LeafMeadow,
        Block::LeafForest,
        Block::LeafOlive,
        Block::LeafPine,
    ]
    .iter()
    .any(|&b| b as usize == block)
}

/// Looks up grass colors for the corners of one chunk, caching the column sets it touches.
pub struct GroundColor<'a> {
    gen: &'a Generator,
    pos: ChunkPos,
    sets: Vec<((i32, i32), Arc<Vec<Column>>)>,
}

impl<'a> GroundColor<'a> {
    pub fn new(gen: &'a Generator, pos: ChunkPos) -> Self {
        Self {
            gen,
            pos,
            sets: Vec::with_capacity(4),
        }
    }

    /// The color at a corner. `p` is the corner in this chunk's cell units (0 to CS on each axis).
    pub fn corner_rgb(&mut self, p: [f32; 3]) -> [u8; 3] {
        let i = self.pos.x * CS as i32 + p[0] as i32;
        let k = self.pos.z * CS as i32 + p[2] as i32;
        let mut sum = [0u32; 3];
        for (di, dk) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            let c = self.column(i + di, k + dk);
            for (s, &v) in sum.iter_mut().zip(c.grass.iter()) {
                *s += v as u32;
            }
        }
        sum.map(|v| (v / 4) as u8)
    }

    /// The column at lod-cell (i, k), read from the chunk that holds it.
    fn column(&mut self, i: i32, k: i32) -> Column {
        let span = CS as i32;
        let (cx, cz) = (i.div_euclid(span), k.div_euclid(span));
        let set = match self.sets.iter().find(|(key, _)| *key == (cx, cz)) {
            Some((_, set)) => set.clone(),
            None => {
                let set = self.gen.columns(self.pos.lod, cx, cz);
                self.sets.push(((cx, cz), set.clone()));
                set
            }
        };
        let (li, lk) = ((i - cx * span) as usize, (k - cz * span) as usize);
        set[li + lk * CS]
    }
}
