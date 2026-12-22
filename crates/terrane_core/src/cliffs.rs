//! Three-dimensional cliffs for the continent layout: a column of land can only be solid up to one height, so the
//! forms a cliff is made of are added here, block by block, after the columns are filled. Rims jut out over the drop
//! with spikes of rock under them, ledges stick out of the face at the rock beds, and the foot of the face is eaten
//! back into hollows hung with stalactites. Every block is a pure function of the seed, its position and the ground
//! heights on a world-aligned grid, so chunks agree whatever order they load in.
use crate::{
    block::{Block as B, BlockId},
    continent::{bed, bed_tilt},
    noise::{rand, smoothstep, value},
    salt,
};

/// Spacing of the ground samples, in blocks. The grid is aligned to the world, not to the chunk.
const STEP: i32 = 3;
/// How many rings of samples are read round a column: nothing reaches further than `STEP * RINGS`.
const RINGS: usize = 6;
/// The smallest drop, in blocks, that counts as a cliff.
pub(crate) const DROP: i32 = 14;
/// How far past a chunk's footprint the samples go.
const MARGIN: i32 = STEP * (RINGS as i32 + 1);

/// The ground heights round one chunk footprint that has a cliff in or beside it.
pub(crate) struct Field {
    x0: i32,
    z0: i32,
    side: usize,
    heights: Vec<i32>,
    /// Lowest and highest sample.
    pub min: i32,
    pub max: i32,
}

/// What stands round one column: the highest and lowest ground on each ring of samples.
pub(crate) struct Ring {
    high: [i32; RINGS],
    low: [i32; RINGS],
    /// Which way the ground falls, so rock beds and spikes can follow it.
    top: i32,
    foot: i32,
}

impl Ring {
    pub fn top(&self) -> i32 {
        self.top
    }
    pub fn foot(&self) -> i32 {
        self.foot
    }
}

impl Field {
    /// The field for the footprint of `span` blocks from (`ox`, `oz`), or None where the ground is too even to hold
    /// a cliff. `ground` gives the top of the land at a column.
    pub fn build(ox: i32, oz: i32, span: i32, ground: impl Fn(i32, i32) -> i32) -> Option<Self> {
        let x0 = (ox - MARGIN).div_euclid(STEP) * STEP;
        let z0 = (oz - MARGIN).div_euclid(STEP) * STEP;
        let side = ((span + 2 * MARGIN) / STEP + 2) as usize;
        // A sparse look first: most ground is even, and every sample costs a whole surface.
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for k in (0..side).step_by(4) {
            for i in (0..side).step_by(4) {
                let h = ground(x0 + i as i32 * STEP, z0 + k as i32 * STEP);
                (lo, hi) = (lo.min(h), hi.max(h));
            }
        }
        if hi - lo < DROP - 4 {
            return None;
        }
        let mut heights = Vec::with_capacity(side * side);
        for k in 0..side {
            for i in 0..side {
                heights.push(ground(x0 + i as i32 * STEP, z0 + k as i32 * STEP));
            }
        }
        let min = *heights.iter().min()?;
        let max = *heights.iter().max()?;
        (max - min >= DROP).then_some(Self {
            x0,
            z0,
            side,
            heights,
            min,
            max,
        })
    }

    /// The ground at (x, z), blended from the four samples round it, so shapes do not step in threes.
    fn at(&self, x: i32, z: i32) -> i32 {
        let last = self.side as i32 - 2;
        let i = (x - self.x0).div_euclid(STEP).clamp(0, last);
        let k = (z - self.z0).div_euclid(STEP).clamp(0, last);
        let fx = (x - self.x0 - i * STEP).clamp(0, STEP);
        let fz = (z - self.z0 - k * STEP).clamp(0, STEP);
        let h = |i: i32, k: i32| self.heights[k as usize * self.side + i as usize];
        let near = h(i, k) * (STEP - fx) + h(i + 1, k) * fx;
        let far = h(i, k + 1) * (STEP - fx) + h(i + 1, k + 1) * fx;
        (near * (STEP - fz) + far * fz).div_euclid(STEP * STEP)
    }

    /// The ground round (x, z), or None where no cliff is near.
    pub fn ring(&self, x: i32, z: i32, own: i32) -> Option<Ring> {
        let mut high = [own; RINGS];
        let mut low = [own; RINGS];
        for r in 0..RINGS {
            let d = (r as i32 + 1) * STEP;
            let e = (d * 7 + 5) / 10;
            for (dx, dz) in [
                (d, 0),
                (-d, 0),
                (0, d),
                (0, -d),
                (e, e),
                (-e, e),
                (e, -e),
                (-e, -e),
            ] {
                let h = self.at(x + dx, z + dz);
                high[r] = high[r].max(h);
                low[r] = low[r].min(h);
            }
            if r > 0 {
                high[r] = high[r].max(high[r - 1]);
                low[r] = low[r].min(low[r - 1]);
            }
        }
        let (top, foot) = (high[RINGS - 1], low[RINGS - 1]);
        (top - own >= DROP || own - foot >= DROP).then_some(Ring {
            high,
            low,
            top,
            foot,
        })
    }
}

/// Smooth noise in three dimensions, 0..=1: layers of the flat noise, blended by height.
fn value3(seed: u64, x: f32, y: f32, z: f32) -> f32 {
    let layer = y.floor();
    let t = smoothstep(0.0, 1.0, y - layer);
    let at = |l: i32| {
        value(
            seed.wrapping_add((l as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
            x,
            z,
        )
    };
    let a = at(layer as i32);
    a + (at(layer as i32 + 1) - a) * t
}

/// How far out, in blocks, the ground first reaches height `y` (rising for `sign` 1, falling for -1), judged
/// between the rings, or None within reach.
fn reach_to(rings: &[i32; RINGS], own: i32, y: i32, sign: i32) -> Option<f32> {
    let mut before = own;
    for (r, &h) in rings.iter().enumerate() {
        if (h - y) * sign >= 0 {
            let part = ((y - before) as f32 / (h - before) as f32).clamp(0.0, 1.0);
            let part = if h == before { 1.0 } else { part };
            return Some((r as f32 + part) * STEP as f32);
        }
        before = h;
    }
    None
}

/// Whether `TERRANE_CLIFFS=off` leaves the columns bare, for an A/B bench.
pub(crate) fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("TERRANE_CLIFFS").is_some_and(|v| v == "off"))
}

/// Whether `TERRANE_CLIFFS=detailed` asks for the busier style: thin ledges at many heights and spikes all along.
/// The default is a few deep overhangs, broken blocks and calm rock between them. Both stay until one is picked.
fn detailed() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_CLIFFS").is_some_and(|v| v == "detailed"))
}

/// The default style's rule, same contract as `block`.
fn block_big(
    seed: u64,
    ring: &Ring,
    (x, y, z): (i32, i32, i32),
    own: i32,
    floor: i32,
) -> Option<BlockId> {
    let (xf, yf, zf) = (x as f32, y as f32, z as f32);
    let ragged = value3(seed ^ salt::CONT_EDGE_X, xf * 0.11, yf * 0.14, zf * 0.11) - 0.5;
    // Where the great lips are, how deep, and how far under the cliff top each one sits.
    let bay = value(seed ^ salt::CONT_VALLEY, xf * 0.024, zf * 0.024);
    let lip = ((bay - 0.5) * 70.0).clamp(0.0, 18.0);
    let sag = (value(seed ^ salt::CONT_Z, xf * 0.019, zf * 0.019) * 26.0 - 6.0).max(0.0) as i32;
    // Stalactites hang in clusters, only under the big lips.
    let cluster = value(seed ^ salt::CONT_X, xf * 0.075, zf * 0.075);
    let tooth = rand(seed ^ salt::CONT_X, x, z);
    let spike = if cluster > 0.6 && tooth > 0.45 {
        2 + ((cluster - 0.6) * 34.0 + (tooth - 0.45) * 14.0) as i32
    } else {
        0
    };
    if y > own {
        if ring.top - own < DROP || y > ring.top || y < own + 3 {
            return None;
        }
        let out = reach_to(&ring.high, own, y, 1)? + ragged * 2.0;
        let under = ring.top - sag - y;
        let thick = 6 + ((lip - out) * 0.45) as i32 + (ragged * 6.0) as i32;
        let hang = if lip > 8.0 && out < lip - 2.0 {
            spike
        } else {
            0
        };
        let brow = lip > 3.0 && out <= lip && under >= 0 && under <= thick + hang;
        // Large broken blocks standing out of the face, few and far between.
        let (bx, by, bz) = (
            (x + y / 3).div_euclid(7),
            y.div_euclid(6),
            (z - y / 4).div_euclid(7),
        );
        let lot = rand(seed ^ salt::CONT_BRIDGE ^ by as u64, bx, bz);
        let boulder = lot > 0.86 && out <= 3.0 + (lot - 0.86) * 45.0 + ragged * 3.0;
        let tilt = bed_tilt(seed, xf, zf);
        return (brow || boulder).then(|| bed(y + tilt, B::Stone as BlockId));
    }
    if ring.top - own >= DROP && own - ring.foot < DROP {
        return None;
    }
    let roof = 5 + (ragged * 4.0) as i32;
    if y <= floor || y <= ring.foot + 1 || y > own - roof - spike {
        return None;
    }
    let inside = reach_to(&ring.low, own, y - 1, -1)? + ragged * 2.0;
    let hollow = value3(seed ^ salt::CONT_ARETE, xf * 0.033, yf * 0.055, zf * 0.033);
    (inside <= (hollow - 0.5) * 80.0).then_some(B::Air as BlockId)
}

/// What the cliff does to the block at (x, y, z) of a column whose land reaches `own`: Some(rock) adds a block
/// over the ground, Some(air) eats one out of the face, None leaves it. `floor` is the highest water or sea level
/// that nothing is carved at or under.
pub(crate) fn block(
    seed: u64,
    ring: &Ring,
    (x, y, z): (i32, i32, i32),
    own: i32,
    floor: i32,
) -> Option<BlockId> {
    // Most blocks of a column are out of every rule's reach: leave before any noise is sampled.
    let open_air = y > own && (ring.top - own < DROP || y > ring.top || y < own + 3);
    let buried = y <= own && (y <= floor || y <= ring.foot + 1 || y > own - 3);
    if open_air || buried {
        return None;
    }
    if !detailed() {
        return block_big(seed, ring, (x, y, z), own, floor);
    }
    let (xf, yf, zf) = (x as f32, y as f32, z as f32);
    // Spikes: some columns carry a long tooth of rock down from whatever hangs over them, thin ones between.
    let tooth = rand(seed ^ salt::CONT_X, x, z);
    let spike = if tooth > 0.9 {
        3 + ((tooth - 0.9) * 150.0) as i32
    } else {
        0
    };
    let ragged = value3(seed ^ salt::CONT_EDGE_X, xf * 0.09, yf * 0.11, zf * 0.09);
    if y > own {
        // Over the ground: does a wall beside this column stand at least this high?
        if ring.top - own < DROP || y > ring.top || y < own + 3 {
            return None;
        }
        let out = reach_to(&ring.high, own, y, 1)? + (ragged - 0.5) * 1.5;
        let tilt = bed_tilt(seed, xf, zf);
        let under_rim = ring.top - y;
        // The rim: a thick brow that thins toward its tip, reaching out further in some bays than others.
        let lip = 4.0 + 19.0 * value(seed ^ salt::CONT_VALLEY, xf * 0.033, zf * 0.033).powf(1.5);
        let thick = ((lip - out) * 0.6) as i32 + 3 + (ragged * 3.0) as i32;
        let brow = out <= lip && under_rim <= thick + spike;
        // Ledges at some of the rock beds, each its own length.
        let shelf = value3(seed ^ salt::CONT_BRIDGE, xf * 0.055, yf * 0.045, zf * 0.055);
        let ledge = (y + tilt).rem_euclid(12) <= 1 && out <= (shelf - 0.4) * 32.0;
        return (brow || ledge).then(|| bed(y + tilt, B::Stone as BlockId));
    }
    // In the ground: eat the face back under a roof, so what stays above hangs over.
    if ring.top - own >= DROP && own - ring.foot < DROP {
        return None;
    }
    let roof = 3 + (ragged * 3.0) as i32;
    if y <= floor || y <= ring.foot + 1 || y > own - roof - spike {
        return None;
    }
    let inside = reach_to(&ring.low, own, y - 1, -1)? + (ragged - 0.5) * 1.5;
    let hollow = value3(seed ^ salt::CONT_ARETE, xf * 0.052, yf * 0.085, zf * 0.052);
    let grooves = value3(seed ^ salt::CONT_Z, xf * 0.16, yf * 0.03, zf * 0.16);
    let depth = (hollow - 0.32) * 46.0 + (grooves - 0.5) * 3.0;
    (inside <= depth).then_some(B::Air as BlockId)
}
