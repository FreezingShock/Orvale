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
        for z in 0..SIDE {
            for y in 0..SIDE {
                for x in 0..SIDE {
                    if coll.occludes_at(origin[0] + x, origin[1] + y, origin[2] + z) {
                        let i = (x + SIDE * y + SIDE * SIDE * z) as usize;
                        let bit = i % WORD_BITS;
                        self.bits[i / WORD_BITS][bit / 32] |= 1 << (bit % 32);
                    }
                }
            }
        }
    }
}

/// The grid's corner for a camera at `eye`: the cube sits `BEHIND` blocks back from the camera's block, snapped
/// down to a multiple of `STEP`.
fn origin_for(eye: Vec3) -> [i32; 3] {
    let snap = |v: f32| (v.floor() as i32 - BEHIND).div_euclid(STEP) * STEP;
    [snap(eye.x), snap(eye.y), snap(eye.z)]
}
