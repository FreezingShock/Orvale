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
    /// High ground stands close on two facing sides.
    slot: bool,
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
        let mut slot = false;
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
                if r < 2 && !slot {
                    slot = self.at(x + dx, z + dz).min(self.at(x - dx, z - dz)) >= own + DROP;
                }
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
            slot,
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

/// What the default style needs of a column that does not change with height, worked out once.
pub(crate) struct Lay {
    lip: f32,
    sag: i32,
    /// Saw-toothed edge and underside: blocks further out, and thicker.
    out: f32,
    thick: i32,
}

impl Lay {
    pub fn new(seed: u64, x: i32, z: i32) -> Self {
        if detailed() {
            return Self {
                lip: 0.0,
                sag: 0,
                out: 0.0,
                thick: 0,
            };
        }
        let (xf, zf) = (x as f32, z as f32);
        let bay = value(seed ^ salt::CONT_VALLEY, xf * 0.024, zf * 0.024);
        let sag = value(seed ^ salt::CONT_Z, xf * 0.019, zf * 0.019) * 26.0 - 6.0;
        let knot = value(seed ^ salt::CONT_EDGE_X, xf * 0.21, zf * 0.21) - 0.5;
        let nick = rand(seed ^ salt::CONT_EDGE_Z, x, z) - 0.5;
        Self {
            lip: ((bay - 0.5) * 70.0).clamp(0.0, 18.0),
            sag: sag.max(0.0) as i32,
            out: knot * 6.0 + nick * 1.5,
            thick: (knot * -5.0 + nick * 4.0).round() as i32,
        }
    }
}

/// The patch a stalactite's middle stands in, in blocks. No cone is wider than this to either side of its middle.
const PATCH: i32 = 6;

/// How far rock hangs at (x, z) under whatever ceiling is over it, in blocks. Each patch may hold one cone, thick at
/// the root and drawn to a point: stubs of a few blocks or long ones up to twenty, more of them in some stretches.
pub(crate) fn stalactite(seed: u64, x: i32, z: i32) -> i32 {
    let mut hang = 0.0f32;
    let (cx, cz) = (x.div_euclid(PATCH), z.div_euclid(PATCH));
    for (i, k) in (-1..=1).flat_map(|i| (-1..=1).map(move |k| (cx + i, cz + k))) {
        let cluster = value(seed ^ salt::CONT_X, i as f32 * 0.23, k as f32 * 0.23);
        if rand(seed ^ salt::CONT_X, i, k) > (cluster - 0.3) * 2.2 {
            continue;
        }
        let px = i * PATCH + (rand(seed ^ salt::CONT_Z, i, k) * PATCH as f32) as i32;
        let pz = k * PATCH + (rand(seed ^ salt::CONT_SIZE, i, k) * PATCH as f32) as i32;
        let pick = rand(seed ^ salt::CONT_EDGE_Z, i, k);
        let long = if pick < 0.5 {
            3.0 + pick * 8.0
        } else {
            8.0 + 14.0 * ((pick - 0.5) * 2.0).powf(1.4)
        };
        let wide = (1.6 + long * 0.2).min(PATCH as f32 - 0.5);
        let d = (((x - px).pow(2) + (z - pz).pow(2)) as f32).sqrt();
        hang = hang.max(long * (1.0 - d / wide).max(0.0).powf(1.5));
    }
    hang.round() as i32
}

/// The default style's rule, same contract as `block`.
fn block_big(
    seed: u64,
    ring: &Ring,
    lay: &Lay,
    (x, y, z): (i32, i32, i32),
    own: i32,
    floor: i32,
) -> Option<BlockId> {
    let (xf, yf, zf) = (x as f32, y as f32, z as f32);
    let ragged = value3(seed ^ salt::CONT_EDGE_X, xf * 0.11, yf * 0.14, zf * 0.11) - 0.5;
    let Lay { lip, sag, .. } = *lay;
    if y > own {
        // A narrow slot stays open: rock over it would only close it into a crack.
        if ring.top - own < DROP || y > ring.top || y < own + 3 {
            return None;
        }
        let out = reach_to(&ring.high, own, y, 1)? + ragged * 3.0 + lay.out;
        let under = ring.top - sag - y;
        let thick = 6 + ((lip - out) * 0.45) as i32 + (ragged * 9.0) as i32 + lay.thick;
        // A narrow slot gets no lip: rock over it would only close it into a crack.
        let brow = !ring.slot && lip > 3.0 && out <= lip && under >= 0 && under <= thick.max(1);
        // Large broken blocks standing out of the face, few and far between, their sides knocked crooked.
        let (wx, wy) = (
            x + y / 3 + (ragged * 7.0) as i32,
            y + lay.thick + (ragged * 4.0) as i32,
        );
        let (bx, by, bz) = (
            wx.div_euclid(7),
            wy.div_euclid(6),
            (z - y / 4 + lay.thick).div_euclid(7),
        );
        let lot = rand(seed ^ salt::CONT_BRIDGE ^ by as u64, bx, bz);
        let boulder = lot > 0.8 && out <= 2.0 + (lot - 0.8) * 32.0 + ragged * 4.0 + lay.out * 0.5;
        let tilt = bed_tilt(seed, xf, zf);
        return (brow || boulder).then(|| bed(seed, (x, y + tilt, z), B::Stone as BlockId));
    }
    if ring.top - own >= DROP && own - ring.foot < DROP {
        return None;
    }
    let roof = 5 + (ragged * 4.0) as i32 + lay.thick;
    if y <= floor || y <= ring.foot + 1 || y > own - roof.max(3) {
        return None;
    }
    let inside = reach_to(&ring.low, own, y - 1, -1)? + ragged * 3.0 + lay.out * 0.5;
    let hollow = value3(seed ^ salt::CONT_ARETE, xf * 0.033, yf * 0.055, zf * 0.033);
    // Broken relief all over a face, so no wall stays a flat sheet: bites a few blocks deep between the hollows.
    let bite = value3(seed ^ salt::CONT_BRIDGE, xf * 0.13, yf * 0.17, zf * 0.13);
    (inside <= ((hollow - 0.5) * 80.0).max((bite - 0.42) * 16.0)).then_some(B::Air as BlockId)
}

/// What the cliff does to the block at (x, y, z) of a column whose land reaches `own`: Some(rock) adds a block
/// over the ground, Some(air) eats one out of the face, None leaves it. `floor` is the highest water or sea level
/// that nothing is carved at or under.
pub(crate) fn block(
    seed: u64,
    ring: &Ring,
    lay: &Lay,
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
        return block_big(seed, ring, lay, (x, y, z), own, floor);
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
        return (brow || ledge).then(|| bed(seed, (x, y + tilt, z), B::Stone as BlockId));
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

    /// Hangs `length` cells of rock under every ceiling of the column that is two cells thick or more and has room
    /// beneath: at least 4 cells stay open under each.
    pub fn hang(&mut self, column: usize, length: i32) {
        let mut open = 0;
        for layer in 0..(self.words * 64) as i32 {
            if !self.get(column, layer) {
                open += 1;
                continue;
            }
            if open >= 7 && self.get(column, layer + 1) {
                for under in 1..=length.min(open - 4) {
                    self.set(column, layer - under, true);
                }
            }
            open = 0;
        }
    }

    pub fn get(&self, column: usize, layer: i32) -> bool {
        let word = layer as usize / 64;
        layer >= 0
            && word < self.words
            && self.bits[column * self.words + word] >> (layer % 64) & 1 == 1
    }
}

/// Marks in `reach` the runs of one column the steps start from: the run at the bottom, and any run of `mass` or
/// more.
fn held(reach: &mut [u64], column: &[u64], mass: usize) {
    let end = column.len() * 64;
    let mut at = 0;
    while at < end {
        let ahead = column[at / 64] >> (at % 64);
        if ahead == 0 {
            at = (at / 64 + 1) * 64;
            continue;
        }
        at += ahead.trailing_zeros() as usize;
        let from = at;
        while at < end {
            let ones = (!(column[at / 64] >> (at % 64))).trailing_zeros() as usize;
            at += ones;
            if ones == 0 || at % 64 != 0 {
                break;
            }
        }
        if from == 0 || at - from >= mass {
            for l in from..at {
                reach[l / 64] |= 1 << (l % 64);
            }
        }
    }
}

/// Takes out the thin parts of overhanging rock: a cell over a gap that is in no solid 2 by 2 square on its level
/// and in no upright run of three or more (a stalactite's tip) goes, so no one-block webs, fins or combs are left.
/// Ground that stands unbroken from the base is not touched.
fn trim(solid: &mut [u64], side: usize, words: usize) {
    let at = |x: usize, z: usize, w: usize| (z * side + x) * words + w;
    let was = solid.to_vec();
    for z in 1..side - 1 {
        for x in 1..side - 1 {
            let mut ground = true;
            for w in 0..words {
                let s = was[at(x, z, w)];
                let run = if ground { s & !s.wrapping_add(1) } else { 0 };
                ground &= s == u64::MAX;
                let over = s & !run;
                if over == 0 {
                    continue;
                }
                let n = |dx: usize, dz: usize| was[at(x + dx - 1, z + dz - 1, w)];
                let square = (n(0, 0) & n(1, 0) & n(0, 1))
                    | (n(1, 0) & n(2, 0) & n(2, 1))
                    | (n(0, 1) & n(0, 2) & n(1, 2))
                    | (n(2, 1) & n(1, 2) & n(2, 2));
                // Three in a row upright, carried over the word edges.
                let below = if w > 0 { was[at(x, z, w - 1)] } else { 0 };
                let above = if w + 1 < words {
                    was[at(x, z, w + 1)]
                } else {
                    0
                };
                let (d1, d2) = (s << 1 | below >> 63, s << 2 | below >> 62);
                let (u1, u2) = (s >> 1 | above << 63, s >> 2 | above << 62);
                let upright = (d1 & d2) | (d1 & u1) | (u1 & u2);
                solid[at(x, z, w)] = s & !(over & !square & !upright);
            }
        }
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
    trim(&mut solid, side, words);
    // Where the steps start: the run of ones at the bottom of each column, and every long run over it.
    let mut reach = vec![0u64; solid.len()];
    // Columns with rock not reached yet: all a step has to look at.
    let mut todo = Vec::new();
    for (c, (r, s)) in reach.chunks_mut(words).zip(solid.chunks(words)).enumerate() {
        held(r, s, mass);
        if r != s {
            todo.push(c);
        }
    }
    let mut next = Vec::new();
    for _ in 1..set {
        next.clear();
        for &c in &todo {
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
                let grown = reach[at] | (near & solid[at]);
                if grown != reach[at] {
                    next.push((at, grown));
                }
            }
        }
        if next.is_empty() {
            break;
        }
        // Applied together, so one pass is one step whatever the order.
        for &(at, grown) in &next {
            reach[at] = grown;
        }
        todo.retain(|&c| reach[c * words..(c + 1) * words] != solid[c * words..(c + 1) * words]);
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
        for c in [10, 11, 14, 15] {
            middle.set(c, 70, true);
        }
        // A ledge as long as the steps allowed (`set - 1`) is kept whole.
        for i in 0..8 {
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
