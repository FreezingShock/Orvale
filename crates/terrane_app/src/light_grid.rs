//! The occupancy grid that lantern light is tested against. The shaders cannot read the chunks, so the blocks
//! around the camera are packed into one bit per block and sent with the frame's globals. A lantern's light
//! reaches a surface only when the cells between them are open (see `lamp_visible` in shader.wgsl).
//!
//! The grid is a cube `SIDE` blocks wide, with its corner at `origin`. It is centred on the camera, and the
//! origin snaps to `STEP` blocks, so it is packed again only when the camera moves a step or a chunk changes.
//! Surfaces outside the cube count as open, so lanterns past its edge light as they did before the grid.
use crate::player::Collision;
use glam::Vec3;

/// Blocks along each side of the grid: 32 cubed is 32768 bits, which is 256 `vec4<u32>` in the shader.
pub(crate) const SIDE: i32 = 32;
/// Bits per `vec4<u32>` word, in the packed layout the shader reads.
const WORD_BITS: usize = 128;
/// Words in the grid: 32768 bits divided by 128 bits per word.
pub(crate) const WORDS: usize = (SIDE * SIDE * SIDE) as usize / WORD_BITS;
/// The origin moves in steps of this many blocks, so the grid is not packed again for every block walked.
const STEP: i32 = 4;
/// How far the grid's centre sits behind the camera's block, in blocks. The grid reaches at least this far in
/// every direction from the camera: 14 blocks each way, because the cube is 32 wide and the origin snaps to
/// steps of 4. The fragments lanterns light are within reach of the camera in practice.
const BEHIND: i32 = SIDE / 2 - STEP / 2;

pub(crate) struct LightGrid {
    /// The block at the grid's (0, 0, 0) corner.
    origin: [i32; 3],
    /// One bit per block, index `x + SIDE * y + SIDE * SIDE * z`. Bit `i` sits in word `i / 128`, component
    /// `(i % 128) / 32`, bit `i % 32`. The shader reads the same layout.
    pub(crate) bits: Box<[[u32; 4]; WORDS]>,
    /// Set when a chunk arrives or leaves, so the grid is packed again on the next frame.
    dirty: bool,
    /// False until the first pack, so the first frame always packs.
    packed: bool,
}

impl Default for LightGrid {
    fn default() -> Self {
        LightGrid {
            origin: [0; 3],
            bits: Box::new([[0; 4]; WORDS]),
            dirty: true,
            packed: false,
        }
    }
}

impl LightGrid {
    /// A chunk changed near the grid, so it must be packed again.
    pub(crate) fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// The corner of the grid as floats, in the `grid` slot of the globals.
    pub(crate) fn origin(&self) -> [f32; 4] {
        let [x, y, z] = self.origin;
        [x as f32, y as f32, z as f32, 0.0]
    }

    /// Pack the grid around `eye`, if the camera has moved to another step or a chunk has changed since the
    /// last pack. `coll` holds the blocks the world has sent so far.
    pub(crate) fn update(&mut self, coll: &Collision, eye: Vec3) {
        let origin = origin_for(eye);
        if self.packed && !self.dirty && origin == self.origin {
            return;
        }
        self.origin = origin;
        self.dirty = false;
        self.packed = true;
        for word in self.bits.iter_mut() {
            *word = [0; 4];
        }
        // Eight chunk lookups, then whole rows: a chunk stores x fastest, like the grid, so 32 blocks in x are one
        // `u32` (two chunks' rows spliced when the cube is not aligned to a chunk). The old pack asked the chunk
        // map for each of the 32768 blocks.
        let c = terrane_core::CS as i32;
        let base = origin.map(|o| o.div_euclid(c));
        let shift = origin[0].rem_euclid(c) as u32;
        let mut chunks: [Option<&[u64; crate::player::WORDS]>; 8] = [None; 8];
        for (k, slot) in chunks.iter_mut().enumerate() {
            let (dx, dy, dz) = ((k & 1) as i32, ((k >> 1) & 1) as i32, ((k >> 2) & 1) as i32);
            *slot = coll.occ_bits(terrane_core::ChunkPos::new(
                0,
                base[0] + dx,
                base[1] + dy,
                base[2] + dz,
            ));
        }
        // The 32 bits of x for one (y, z) row of a chunk: bits `lz * 32 + ly * 1024` of its `occ`.
        let row = |occ: &[u64; crate::player::WORDS], ly: usize, lz: usize| -> u32 {
            let bit = lz * 32 + ly * 1024;
            (occ[bit / 64] >> (bit % 64)) as u32
        };
        for gz in 0..SIDE {
            let wz = origin[2] + gz;
            let (dz, lz) = (
                (wz.div_euclid(c) - base[2]) as usize,
                wz.rem_euclid(c) as usize,
            );
            for gy in 0..SIDE {
                let wy = origin[1] + gy;
                let (dy, ly) = (
                    (wy.div_euclid(c) - base[1]) as usize,
                    wy.rem_euclid(c) as usize,
                );
                let k = dy << 1 | dz << 2;
                let lo = chunks[k].map_or(0, |o| row(o, ly, lz));
                let word = if shift == 0 {
                    lo
                } else {
                    let hi = chunks[k | 1].map_or(0, |o| row(o, ly, lz));
                    (lo >> shift) | (hi << (32 - shift))
                };
                let i = (SIDE * gy + SIDE * SIDE * gz) as usize;
                self.bits[i / WORD_BITS][(i % WORD_BITS) / 32] = word;
            }
        }
    }

    /// The chunk at `pos` arrived or left: the grid is packed again only if the chunk overlaps the cube. A chunk
    /// outside it cannot change a bit, and during streaming most of them are.
    pub(crate) fn chunk_changed(&mut self, pos: terrane_core::ChunkPos) {
        if self.dirty || !self.packed {
            return;
        }
        let c = terrane_core::CS as i32;
        let hit = |p: i32, o: i32| p * c < o + SIDE && (p + 1) * c > o;
        if hit(pos.x, self.origin[0]) && hit(pos.y, self.origin[1]) && hit(pos.z, self.origin[2]) {
            self.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The old pack: one chunk-map lookup per block. The new pack must set exactly the same bits.
    fn slow(coll: &Collision, origin: [i32; 3]) -> Vec<[u32; 4]> {
        let mut bits = vec![[0u32; 4]; WORDS];
        for z in 0..SIDE {
            for y in 0..SIDE {
                for x in 0..SIDE {
                    if coll.occludes_at(origin[0] + x, origin[1] + y, origin[2] + z) {
                        let i = (x + SIDE * y + SIDE * SIDE * z) as usize;
                        let bit = i % WORD_BITS;
                        bits[i / WORD_BITS][bit / 32] |= 1 << (bit % 32);
                    }
                }
            }
        }
        bits
    }

    #[test]
    fn fast_pack_matches_per_block_lookups() {
        let mut coll = Collision::default();
        let mut s = 12345u64;
        for cx in -2..=2 {
            for cy in -1..=2 {
                for cz in -2..=2 {
                    if (cx + cy + cz) % 4 == 3 {
                        continue; // a hole: chunks not arrived read as open
                    }
                    coll.insert_test_chunk(terrane_core::ChunkPos::new(0, cx, cy, cz), &mut s);
                }
            }
        }
        for eye in [
            [3.0, 20.0, 5.0],
            [-31.5, 40.2, 33.0],
            [0.0, 0.0, 0.0],
            [47.0, 63.0, -17.0],
        ] {
            let mut g = LightGrid::default();
            g.update(&coll, Vec3::from_array(eye));
            assert_eq!(g.bits.to_vec(), slow(&coll, g.origin), "eye {eye:?}");
        }
        // Timing for the session log (release only means anything).
        let eye = Vec3::new(3.0, 20.0, 5.0);
        let t = std::time::Instant::now();
        for _ in 0..200 {
            let mut g = LightGrid::default();
            g.update(&coll, eye);
        }
        let fast = t.elapsed().as_secs_f64() * 1e6 / 200.0;
        let t = std::time::Instant::now();
        for _ in 0..200 {
            std::hint::black_box(slow(&coll, origin_for(eye)));
        }
        let old = t.elapsed().as_secs_f64() * 1e6 / 200.0;
        eprintln!("light grid pack: old {old:.0} us, new {fast:.0} us");
    }
}

/// The grid's corner for a camera at `eye`: the cube sits `BEHIND` blocks back from the camera's block, snapped
/// down to a multiple of `STEP`.
fn origin_for(eye: Vec3) -> [i32; 3] {
    let snap = |v: f32| (v.floor() as i32 - BEHIND).div_euclid(STEP) * STEP;
    [snap(eye.x), snap(eye.y), snap(eye.z)]
}
