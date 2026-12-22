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

/// Which cells of a column set are solid from the layer at the sea upward, one bit a layer, `words` words a column.
pub(crate) struct Cells {
    words: usize,
    bits: Vec<u64>,
}

impl Cells {
    /// Empty cells for `columns` columns that reach up to `layers` layers over the base.
    pub fn new(columns: usize, layers: i32) -> Self {
        let words = (layers.max(1) as usize).div_ceil(64);
        Self {
            words,
            bits: vec![0; columns * words],
        }
    }

    pub fn set(&mut self, column: usize, layer: i32, solid: bool) {
        let (word, bit) = (layer as usize / 64, 1u64 << (layer % 64));
        if layer < 0 || word >= self.words {
            return;
        }
        let w = &mut self.bits[column * self.words + word];
        *w = if solid { *w | bit } else { *w & !bit };
    }

    pub fn get(&self, column: usize, layer: i32) -> bool {
        let word = layer as usize / 64;
        layer >= 0
            && word < self.words
            && self.bits[column * self.words + word] >> (layer % 64) & 1 == 1
    }
}

/// The cells of the middle column set of `around` (3 by 3 sets of `set` by `set` columns, row by row) that are held
/// up: the unbroken ground of each column from the base layer, any upright run of `mass` cells or more (a body of
/// mountain over a wide hollow, which stands on its far walls), and every solid cell at most `set - 1` face-to-face
/// steps through solid cells from those. The rest is taken out. A path that short never leaves the nine sets, so every
/// chunk gets the same answer, and each kept cell keeps the cell one step nearer the ground, so nothing hangs in air.
pub(crate) fn joined(around: &[std::sync::Arc<Cells>], set: usize, mass: usize) -> Cells {
    let side = 3 * set;
    let words = around.iter().map(|c| c.words).max().unwrap_or(1);
    let mut solid = vec![0u64; side * side * words];
    for (n, cells) in around.iter().enumerate() {
        for k in 0..set {
            for i in 0..set {
                let to = ((n / 3 * set + k) * side + n % 3 * set + i) * words;
                let from = (k * set + i) * cells.words;
                solid[to..to + cells.words].copy_from_slice(&cells.bits[from..from + cells.words]);
            }
        }
    }
    // Where the steps start: the run of ones at the bottom of each column, and every long run over it.
    let mut reach = vec![0u64; solid.len()];
    for (r, s) in reach.chunks_mut(words).zip(solid.chunks(words)) {
        let on = |l: usize| s[l / 64] >> (l % 64) & 1 == 1;
        let mut l = 0;
        while l < words * 64 {
            let from = l;
            while l < words * 64 && on(l) {
                l += 1;
            }
            if l > from && (from == 0 || l - from >= mass) {
                for b in from..l {
                    r[b / 64] |= 1 << (b % 64);
                }
            }
            l += 1;
        }
    }
    let mut next = reach.clone();
    for _ in 1..set {
        let mut moved = false;
        for c in 0..side * side {
            let (x, z) = (c % side, c / side);
            for w in 0..words {
                let at = c * words + w;
                if reach[at] == solid[at] {
                    continue;
                }
                let mut near = reach[at] << 1 | reach[at] >> 1;
                if w > 0 {
                    near |= reach[at - 1] >> 63;
                }
                if w + 1 < words {
                    near |= reach[at + 1] << 63;
                }
                if x > 0 {
                    near |= reach[at - words];
                }
                if x + 1 < side {
                    near |= reach[at + words];
                }
                if z > 0 {
                    near |= reach[at - side * words];
                }
                if z + 1 < side {
                    near |= reach[at + side * words];
                }
                next[at] = reach[at] | (near & solid[at]);
                moved |= next[at] != reach[at];
            }
        }
        if !moved {
            break;
        }
        reach.copy_from_slice(&next);
    }
    let mut out = Cells {
        words,
        bits: Vec::with_capacity(set * set * words),
    };
    for k in 0..set {
        let at = ((set + k) * side + set) * words;
        out.bits.extend_from_slice(&reach[at..at + set * words]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn only_rock_with_a_way_to_the_ground_is_kept() {
        // One column in the middle set holds ground, a gap, and a block that floats; its neighbour holds a ledge
        // joined to a taller pillar, across a word edge.
        let set = 4;
        let mut middle = Cells::new(set * set, 130);
        for layer in 0..3 {
            middle.set(7, layer, true);
        }
        middle.set(7, 10, true);
        for layer in 0..=70 {
            middle.set(9, layer, true);
        }
        middle.set(10, 70, true);
        // A ledge as long as the steps allowed (`set - 1`) is kept whole.
        for i in 0..4 {
            middle.set(i, 90, true);
        }
        for layer in 0..=90 {
            middle.set(0, layer, true);
        }
        let empty = Arc::new(Cells::new(set * set, 1));
        let middle = Arc::new(middle);
        let around: Vec<_> = (0..9)
            .map(|n| {
                if n == 4 {
                    middle.clone()
                } else {
                    empty.clone()
                }
            })
            .collect();
        let kept = joined(&around, set, 40);
        assert!(kept.get(7, 2) && !kept.get(7, 10));
        assert!(kept.get(9, 70) && kept.get(10, 70));
        assert!(kept.get(3, 90));
        // A long upright body stays even over a gap: it is a mountain standing on walls further off.
        let mut high = Cells::new(set * set, 130);
        for layer in 20..80 {
            high.set(5, layer, true);
        }
        let high = Arc::new(high);
        let around: Vec<_> = (0..9)
            .map(|n| if n == 4 { high.clone() } else { empty.clone() })
            .collect();
        assert!(joined(&around, set, 40).get(5, 79));
        assert!(!joined(&around, set, 70).get(5, 79));
    }
}
