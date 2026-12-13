//! The rain height grid: for each column around the camera, the top of the highest cell that stops rain and snow
//! (anything solid, leaves included, or water). The weather pass draws each column's rain only down to that top,
//! so nothing falls under a roof, a tree or an overhang, and the world shader keeps the wet look to surfaces the sky
//! can reach. It is packed into the frame's globals like the lantern grid (`light_grid.rs`).
//!
//! The grid is `SIDE` columns square, centred on the camera, its corner snapped to `STEP` blocks, so it is packed
//! again only when the camera moves a step or a chunk under it changes. A column whose chunks have not arrived reads
//! as open sky.
use crate::player::{Collision, TOP_LEAF, TOP_WATER};
use glam::Vec3;

/// Columns along each side: 48 by 48 reaches about 22 blocks from the camera every way.
pub(crate) const SIDE: i32 = 48;
/// Heights are 16 bits, two to a `u32`, four `u32` to a `vec4<u32>`.
pub(crate) const WORDS: usize = (SIDE * SIDE) as usize / 8;
/// Columns in the grid: the weather pass draws one quad each.
pub(crate) const COLUMNS: u32 = (SIDE * SIDE) as u32;
const STEP: i32 = 4;
/// In a packed height: the top cell is leaves.
pub(crate) const H_LEAF: u16 = 1 << 14;
/// In a packed height: the top cell is water.
pub(crate) const H_WATER: u16 = 1 << 15;
const H_MASK: u16 = (1 << 14) - 1;

/// What is over and around the eye, for the rain's sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Cover {
    /// Something stops the rain over the eye.
    pub(crate) covered: bool,
    /// What is over the eye is leaves (a tree), not a roof.
    pub(crate) leafy: bool,
    /// Share of the columns within 6 blocks where the rain falls past the eye's height: 1 out in the open.
    pub(crate) open: f32,
    /// Share of the columns within 6 blocks whose top is leaves.
    pub(crate) leaves: f32,
    /// Share of the columns within 6 blocks whose top is water.
    pub(crate) water: f32,
}

pub(crate) struct RainGrid {
    origin: [i32; 2],
    heights: Box<[u16; (SIDE * SIDE) as usize]>,
    dirty: bool,
    packed: bool,
    /// Chunk columns (x, z) changed since the last pack, while fewer than a full repack is worth.
    pending: Vec<(i32, i32)>,
}

impl Default for RainGrid {
    fn default() -> Self {
        RainGrid {
            origin: [0; 2],
            heights: Box::new([0; (SIDE * SIDE) as usize]),
            dirty: true,
            packed: false,
            pending: Vec::new(),
        }
    }
}

fn origin_for(eye: Vec3) -> [i32; 2] {
    let snap = |v: f32| (v.floor() as i32 - SIDE / 2 + STEP / 2).div_euclid(STEP) * STEP;
    [snap(eye.x), snap(eye.z)]
}

impl RainGrid {
    /// Pack the grid around `eye` if the camera moved a step or a chunk changed since the last pack. When only a few
    /// chunks changed (streaming), only the columns under those chunks are packed again; the result is the same as a
    /// full pack.
    pub(crate) fn update(&mut self, coll: &Collision, eye: Vec3) {
        let origin = origin_for(eye);
        let moved = origin != self.origin;
        if self.packed && !self.dirty && !moved {
            if self.pending.is_empty() {
                return;
            }
            let c = terrane_core::CS as i32;
            for (px, pz) in std::mem::take(&mut self.pending) {
                for gz in (pz * c - origin[1]).max(0)..((pz + 1) * c - origin[1]).min(SIDE) {
                    for gx in (px * c - origin[0]).max(0)..((px + 1) * c - origin[0]).min(SIDE) {
                        self.heights[(gx + gz * SIDE) as usize] =
                            Self::column(coll, origin[0] + gx, origin[1] + gz);
                    }
                }
            }
            return;
        }
        self.origin = origin;
        self.dirty = false;
        self.packed = true;
        self.pending.clear();
        for gz in 0..SIDE {
            for gx in 0..SIDE {
                self.heights[(gx + gz * SIDE) as usize] =
                    Self::column(coll, origin[0] + gx, origin[1] + gz);
            }
        }
    }

    /// The packed height of one world column.
    fn column(coll: &Collision, x: i32, z: i32) -> u16 {
        coll.rain_top(x, z).map_or(0, |(y, f)| {
            let mut v = (y.clamp(0, H_MASK as i32)) as u16;
            if f & TOP_LEAF != 0 {
                v |= H_LEAF;
            }
            if f & TOP_WATER != 0 {
                v |= H_WATER;
            }
            v
        })
    }

    /// The chunk at `pos` arrived or left: repack if it lies under the grid.
    pub(crate) fn chunk_changed(&mut self, pos: terrane_core::ChunkPos) {
        if self.dirty || !self.packed {
            return;
        }
        let c = terrane_core::CS as i32;
        let hit = |p: i32, o: i32| p * c < o + SIDE && (p + 1) * c > o;
        if hit(pos.x, self.origin[0]) && hit(pos.z, self.origin[1]) {
            // Chunks stack in y: one column of chunks is one entry. Past a handful, pack the whole grid.
            if !self.pending.contains(&(pos.x, pos.z)) {
                self.pending.push((pos.x, pos.z));
            }
            if self.pending.len() > 6 {
                self.dirty = true;
            }
        }
    }

    pub(crate) fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// The packed height at world column (x, z), if it lies in the grid.
    pub(crate) fn height(&self, x: i32, z: i32) -> Option<u16> {
        let (gx, gz) = (x - self.origin[0], z - self.origin[1]);
        ((0..SIDE).contains(&gx) && (0..SIDE).contains(&gz))
            .then(|| self.heights[(gx + gz * SIDE) as usize])
    }

    /// The rain top at (x, z) in blocks (0 open) and whether it is water.
    pub(crate) fn top(&self, x: i32, z: i32) -> Option<(f32, bool)> {
        self.height(x, z)
            .map(|h| ((h & H_MASK) as f32, h & H_WATER != 0))
    }

    /// The globals' `rain_grid` slot: the corner, and w 1 once packed.
    pub(crate) fn origin(&self) -> [f32; 4] {
        [
            self.origin[0] as f32,
            self.origin[1] as f32,
            SIDE as f32,
            if self.packed { 1.0 } else { 0.0 },
        ]
    }

    /// The heights in the shader's layout: column `i` is the low half of `u32` `i / 2` when even, the high half when
    /// odd; `u32` `j` sits in word `j / 4`, component `j % 4`.
    pub(crate) fn packed(&self) -> [[u32; 4]; WORDS] {
        let mut out = [[0u32; 4]; WORDS];
        for (j, pair) in self.heights.chunks_exact(2).enumerate() {
            out[j / 4][j % 4] = pair[0] as u32 | (pair[1] as u32) << 16;
        }
        out
    }

    /// What is over and around the eye, from the packed grid.
    pub(crate) fn cover(&self, eye: Vec3) -> Cover {
        let (ex, ez) = (eye.x.floor() as i32, eye.z.floor() as i32);
        let mut out = Cover::default();
        if let Some(h) = self.height(ex, ez) {
            out.covered = (h & H_MASK) as f32 > eye.y;
            out.leafy = out.covered && h & H_LEAF != 0;
        }
        let (mut n, mut open, mut leaves, mut water) = (0.0f32, 0.0, 0.0, 0.0);
        for dz in -6..=6 {
            for dx in -6..=6 {
                if dx * dx + dz * dz > 36 {
                    continue;
                }
                let Some(h) = self.height(ex + dx, ez + dz) else {
                    continue;
                };
                n += 1.0;
                if ((h & H_MASK) as f32) < eye.y + 0.5 {
                    open += 1.0;
                }
                if h & H_LEAF != 0 {
                    leaves += 1.0;
                }
                if h & H_WATER != 0 {
                    water += 1.0;
                }
            }
        }
        if n > 0.0 {
            out.open = open / n;
            out.leaves = leaves / n;
            out.water = water / n;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_two_heights_per_word() {
        let mut g = RainGrid::default();
        g.heights[0] = 70;
        g.heights[1] = 80 | H_LEAF;
        g.heights[9] = 48 | H_WATER;
        let p = g.packed();
        assert_eq!(p[0][0], 70 | ((80 | H_LEAF as u32) << 16));
        assert_eq!(p[1][0] >> 16, 48 | H_WATER as u32);
    }

    #[test]
    fn grid_surrounds_the_eye() {
        for x in [-100.3f32, -1.0, 0.0, 7.9, 1234.5] {
            let o = origin_for(Vec3::new(x, 60.0, -x));
            assert!(o[0] as f32 <= x - 20.0 && (o[0] + SIDE) as f32 >= x + 20.0);
            assert!(o[1] as f32 <= -x - 20.0 && (o[1] + SIDE) as f32 >= -x + 20.0);
        }
    }

    #[test]
    fn the_highest_stopper_wins_and_says_what_it_is() {
        use terrane_core::block::{Block, AIR};
        use terrane_core::chunk::{idx, Chunk};
        let mut chunk = Chunk::uniform(AIR);
        chunk.set(idx(3, 5, 4), Block::Stone as terrane_core::block::BlockId);
        chunk.set(idx(3, 9, 4), Block::Water as terrane_core::block::BlockId);
        chunk.set(idx(6, 2, 6), Block::Stone as terrane_core::block::BlockId);
        let mut coll = Collision::default();
        coll.insert(
            terrane_core::ChunkPos::new(0, 0, 1, 0),
            crate::player::Bits::from_chunk(&chunk),
        );
        assert_eq!(coll.rain_top(3, 4), Some((32 + 10, TOP_WATER)));
        assert_eq!(coll.rain_top(6, 6), Some((32 + 3, 0)));
        assert_eq!(coll.rain_top(1, 1), None);
        let mut g = RainGrid::default();
        let eye = Vec3::new(5.0, 40.0, 5.0);
        g.update(&coll, eye);
        assert_eq!(g.top(3, 4), Some((42.0, true)));
        assert_eq!(g.top(6, 6), Some((35.0, false)));
        // A roof over the eye: covered.
        let mut roof = Chunk::uniform(AIR);
        roof.set(idx(5, 20, 5), Block::Stone as terrane_core::block::BlockId);
        coll.insert(
            terrane_core::ChunkPos::new(0, 0, 1, 0),
            crate::player::Bits::from_chunk(&roof),
        );
        g.mark_dirty();
        g.update(&coll, eye);
        assert!(g.cover(eye).covered && !g.cover(eye).leafy);
    }

    #[test]
    fn an_empty_world_is_open_sky() {
        let coll = Collision::default();
        let mut g = RainGrid::default();
        g.update(&coll, Vec3::new(3.0, 70.0, 3.0));
        let c = g.cover(Vec3::new(3.0, 70.0, 3.0));
        assert!(!c.covered);
        assert_eq!(c.open, 1.0);
    }

    #[test]
    fn a_partial_repack_equals_a_full_one() {
        let mut coll = Collision::default();
        let mut seed = 11u64;
        let eye = Vec3::new(0.0, 60.0, 0.0);
        for cx in -3..4 {
            for cz in -3..4 {
                for cy in 0..terrane_core::WORLD_CHUNKS_Y {
                    coll.insert_test_chunk(terrane_core::ChunkPos::new(0, cx, cy, cz), &mut seed);
                }
            }
        }
        let mut a = RainGrid::default();
        a.update(&coll, eye);
        // One chunk changes; `a` repacks only under it, `b` packs everything.
        let pos = terrane_core::ChunkPos::new(0, 0, 3, -1);
        coll.insert_test_chunk(pos, &mut seed);
        a.chunk_changed(pos);
        a.update(&coll, eye);
        let mut b = RainGrid::default();
        b.update(&coll, eye);
        assert_eq!(a.heights[..], b.heights[..]);
    }

    /// Cost of one full repack of the grid over a loaded world (the work done each time a chunk under it changes).
    /// Ignored by default: `cargo test --release -p terrane_app --lib -- --ignored rain_grid_bench --nocapture`.
    #[test]
    #[ignore]
    fn rain_grid_bench() {
        let mut coll = Collision::default();
        let mut seed = 7u64;
        for cx in -3..4 {
            for cz in -3..4 {
                for cy in 0..terrane_core::WORLD_CHUNKS_Y {
                    coll.insert_test_chunk(terrane_core::ChunkPos::new(0, cx, cy, cz), &mut seed);
                }
            }
        }
        let mut g = RainGrid::default();
        let eye = Vec3::new(0.0, 60.0, 0.0);
        let n = 2000;
        let t = std::time::Instant::now();
        for _ in 0..n {
            g.mark_dirty();
            g.update(&coll, eye);
        }
        let repack = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let t = std::time::Instant::now();
        let mut sink = 0u32;
        for _ in 0..n {
            sink ^= g.packed()[7][1];
        }
        let pack = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let t = std::time::Instant::now();
        for _ in 0..n {
            g.update(&coll, eye);
        }
        let idle = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        println!("rain_grid_bench: repack {repack:.4} ms, packed() copy {pack:.4} ms, idle update {idle:.6} ms ({sink})");
    }
}
