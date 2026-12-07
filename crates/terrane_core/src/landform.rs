//! Landforms: generic height-field shapes the terrain is built from. Climate fields, terrain styles that read the
//! climate (open plains, rolling woods, stepped dry country, wet flats), ridged mountains, and rare features placed
//! one per grid cell (rock tors, flat-topped buttes, stone spires, lakes), plus winding rivers.
//!
//! Every function here is a pure function of (seed, x, z): no neighbour, no cache, no order. A cell feature looks
//! only at the 3 by 3 cells around the point, and each cell is a hash of its own position, so any chunk computes the
//! same answer for the same column.
use crate::{noise::*, salt};

/// Climate at a column, before height. Both fields are 0..=1 and centred near 0.5 like `fbm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    /// Temperature at sea level. The terrain takes off a little per block of height for the biome choice.
    pub temp: f32,
    pub moist: f32,
}

/// Temperature and moisture fields. The coordinates are warped first, so a border between two climates wanders and
/// interlocks (fingers, bays, outliers) instead of following a round noise blob, and a fine jitter breaks the very
/// edge so biomes mix along a ragged seam. The fields are broad (biomes about 1.5 times wider than the first climate).
pub fn climate(seed: u64, x: f32, z: f32) -> Climate {
    // The height and the column both ask for the climate of the same whole-block points, one after the other, so
    // a small direct-mapped memo answers the second ask. It only changes speed: the value is a pure function.
    let (xi, zi) = (x as i32, z as i32);
    if xi as f32 != x || zi as f32 != z {
        return climate_raw(seed, x, z);
    }
    let slot =
        ((xi as u32).wrapping_mul(0x9E37_79B1) ^ (zi as u32).wrapping_mul(0x85EB_CA77)) >> 18;
    CLIMATE_MEMO.with(|m| {
        let mut m = m.borrow_mut();
        let e = &mut m[slot as usize & (CLIMATE_MEMO_SIZE - 1)];
        if e.0 == seed && e.1 == xi && e.2 == zi {
            return e.3;
        }
        let c = climate_raw(seed, x, z);
        *e = (seed, xi, zi, c);
        c
    })
}

const CLIMATE_MEMO_SIZE: usize = 16384;
type ClimateSlot = (u64, i32, i32, Climate);
thread_local! {
    static CLIMATE_MEMO: std::cell::RefCell<Vec<ClimateSlot>> = std::cell::RefCell::new(vec![
        (u64::MAX, i32::MIN, i32::MIN, Climate { temp: 0.0, moist: 0.0 });
        CLIMATE_MEMO_SIZE
    ]);
}

fn climate_raw(seed: u64, x: f32, z: f32) -> Climate {
    let wx = x + (value(seed ^ salt::CLIMATE_WARP_X, x * 0.0035, z * 0.0035) - 0.5) * 220.0;
    let wz = z + (value(seed ^ salt::CLIMATE_WARP_Z, x * 0.0035, z * 0.0035) - 0.5) * 220.0;
    let edge = (value(seed ^ salt::CLIMATE_EDGE, x * 0.045, z * 0.045) - 0.5) * 0.035;
    Climate {
        temp: fbm(seed ^ salt::TEMPERATURE, wx * 0.00095, wz * 0.00095, 2) + edge,
        moist: fbm(seed ^ salt::MOISTURE, wx * 0.00115, wz * 0.00115, 2) - edge,
    }
}

/// How much each terrain style applies at a column. The weights come from smooth climate ramps, so the land changes
/// shape gradually across a border and never steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Styles {
    /// Open, flat country (meadow and steppe): the hills are pressed down into long low swells.
    pub plains: f32,
    /// Wet country (forests): fuller rolling hills.
    pub woods: f32,
    /// Hot and dry country (desert, dry steppe): stepped ground and buttes.
    pub arid: f32,
    /// Wet lowland (marsh): the ground near the sea flattens into wet flats with pools.
    pub wet: f32,
    /// Cold country: rougher, higher ground with spires.
    pub cold: f32,
}

pub fn styles(c: Climate) -> Styles {
    let woods = smoothstep(0.42, 0.50, c.moist);
    let dry = 1.0 - smoothstep(0.36, 0.46, c.moist);
    let hot = smoothstep(0.50, 0.60, c.temp);
    let arid = dry * hot;
    let cold = 1.0 - smoothstep(0.27, 0.37, c.temp);
    Styles {
        plains: (1.0 - woods) * (1.0 - arid) * (1.0 - cold),
        woods,
        arid,
        wet: smoothstep(0.51, 0.58, c.moist),
        cold,
    }
}

/// Ridged noise, 0..=1: sharp crests where the noise crosses its middle, with each octave weighted by the one
/// before, so the fine ridges sit on the big crests and the valleys between stay smooth.
pub fn ridged(seed: u64, x: f32, z: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut total, mut weight) = (0.0, 0.5, 1.0, 0.0, 1.0f32);
    for i in 0..octaves {
        let n = value(seed.wrapping_add(i as u64 * 7919), x * freq, z * freq);
        let r = 1.0 - (n * 2.0 - 1.0).abs();
        let r = r * r * weight;
        weight = (r * 1.6).clamp(0.0, 1.0);
        sum += r * amp;
        total += amp;
        amp *= 0.5;
        freq *= 2.1;
    }
    sum / total
}

/// Soft terraces: ground is cut into flat benches of `step` blocks with short risers between them.
/// Returns the terraced height for height `h` (in blocks above the sea).
pub fn terrace(a: f32, step: f32) -> f32 {
    let t = a / step;
    let f = t - t.floor();
    (t.floor() + smoothstep(0.55, 0.92, f)) * step
}

/// One feature per grid cell: the cell's roll, centre and two shape rolls. `None` when the cell holds nothing.
/// `chance` is the share of cells that hold one; the centre is kept in the middle 70% of its cell.
#[inline]
fn cell_site(seed: u64, ix: i32, iz: i32, size: f32, chance: f32) -> Option<(f32, f32, f32, f32)> {
    if rand(seed, ix, iz) >= chance {
        return None;
    }
    let cx = (ix as f32 + 0.15 + 0.7 * rand(seed ^ 0x1, ix, iz)) * size;
    let cz = (iz as f32 + 0.15 + 0.7 * rand(seed ^ 0x2, ix, iz)) * size;
    Some((cx, cz, rand(seed ^ 0x3, ix, iz), rand(seed ^ 0x4, ix, iz)))
}

/// Calls `f(dx, dz, roll_a, roll_b)` for each feature site within `reach` blocks of (x, z) on both axes, where
/// (dx, dz) is the point's offset from the site. Only the cells that box can touch are hashed, usually one, and an
/// empty cell costs a single hash.
#[inline]
fn near_sites(
    seed: u64,
    x: f32,
    z: f32,
    size: f32,
    chance: f32,
    reach: f32,
    f: &mut dyn FnMut(f32, f32, f32, f32),
) {
    // A site sits at least 15% of a cell inside its own cell, so a cell farther than that is out of reach.
    let margin = (reach - 0.15 * size).max(0.0);
    let (x0, x1) = (
        ((x - margin) / size).floor() as i32,
        ((x + margin) / size).floor() as i32,
    );
    let (z0, z1) = (
        ((z - margin) / size).floor() as i32,
        ((z + margin) / size).floor() as i32,
    );
    for iz in z0..=z1 {
        for ix in x0..=x1 {
            if let Some((sx, sz, a, b)) = cell_site(seed, ix, iz, size, chance) {
                let (dx, dz) = (x - sx, z - sz);
                if dx.abs() < reach && dz.abs() < reach {
                    f(dx, dz, a, b);
                }
            }
        }
    }
}

/// Cell sizes and shares of the rare features. A share is the chance that a cell holds one where its style is full.
const TOR_CELL: f32 = 150.0;
const TOR_CHANCE: f32 = 0.35;
const BUTTE_CELL: f32 = 230.0;
const BUTTE_CHANCE: f32 = 0.55;
const SPIRE_CELL: f32 = 190.0;
const SPIRE_CHANCE: f32 = 0.35;
const LAKE_CELL: f32 = 340.0;
const LAKE_CHANCE: f32 = 0.42;

/// Rock tors: knolls of a few blocks topped with bare stone, in open grass country. Steep sides make them stone,
/// so they read as outcrops from far off. A cluster of two or three lumps per site.
pub fn tors(seed: u64, x: f32, z: f32) -> f32 {
    let mut best = 0.0f32;
    near_sites(
        seed ^ salt::TOR,
        x,
        z,
        TOR_CELL,
        TOR_CHANCE,
        20.0,
        &mut |dx, dz, a, b| {
            // Two lumps: the main one at the site and a smaller one beside it, so the outcrop is not a cone.
            let r = 5.0 + 6.0 * a;
            let hgt = 5.0 + 8.0 * b;
            let ang = b * std::f32::consts::TAU;
            for (ox, oz, rr, hh) in [
                (0.0, 0.0, r, hgt),
                (ang.cos() * r, ang.sin() * r, r * 0.7, hgt * 0.6),
            ] {
                let d = ((dx - ox).powi(2) + (dz - oz).powi(2)).sqrt() / rr;
                if d < 1.0 {
                    best = best.max(hh * smoothstep(1.0, 0.35, d));
                }
            }
        },
    );
    best
}

/// Buttes and mesas: flat-topped stone hills with cliff sides, in dry country. The outline is warped so it is not a
/// circle, and the top is flat so it takes the ground block (straw) while the cliffs turn to stone.
pub fn buttes(seed: u64, x: f32, z: f32) -> f32 {
    let mut best = 0.0f32;
    let mut warp: Option<f32> = None;
    near_sites(
        seed ^ salt::BUTTE,
        x,
        z,
        BUTTE_CELL,
        BUTTE_CHANCE,
        48.0,
        &mut |dx, dz, a, b| {
            let r = 12.0 + 22.0 * a;
            let hgt = 10.0 + 18.0 * b;
            let w = *warp
                .get_or_insert_with(|| fbm(seed ^ salt::BUTTE_WARP, x * 0.06, z * 0.06, 2) - 0.5);
            let d = (dx * dx + dz * dz).sqrt() / r + w * 0.45;
            if d < 1.0 {
                // Two tiers on the bigger ones: a flat cap and a ledge round it.
                let cap = smoothstep(0.98, 0.84, d);
                let ledge = smoothstep(1.0, 0.92, d) * 0.35;
                best = best.max(hgt * (cap * 0.65 + ledge).min(1.0));
            }
        },
    );
    best
}

/// Stone spires: tall narrow pinnacles in cold high country, rare enough to steer by.
pub fn spires(seed: u64, x: f32, z: f32) -> f32 {
    let mut best = 0.0f32;
    near_sites(
        seed ^ salt::SPIRE,
        x,
        z,
        SPIRE_CELL,
        SPIRE_CHANCE,
        12.0,
        &mut |dx, dz, a, b| {
            let r = 3.5 + 4.0 * a;
            let hgt = 18.0 + 26.0 * b;
            let d = (dx * dx + dz * dz).sqrt() / r;
            if d < 1.0 {
                let s = 1.0 - d;
                best = best.max(hgt * s.powf(0.55));
            }
        },
    );
    best
}

/// A lake basin near a column: how strongly it pulls the ground down to its bed (0..=1), and the basin's centre and
/// radius. The terrain gives each lake one flat water level from the land round its rim (`terrain::lake_level`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lake {
    pub strength: f32,
    pub x: f32,
    pub z: f32,
    pub r: f32,
}

/// The strongest lake basin at (x, z), or `None` outside every basin. `allowed(x, z, roll)` says whether the basin
/// centred at (x, z) exists, from a roll in 0..1 that belongs to that basin alone.
pub fn lake(seed: u64, x: f32, z: f32, allowed: &dyn Fn(f32, f32, f32) -> bool) -> Option<Lake> {
    let mut best: Option<Lake> = None;
    let mut warp: Option<f32> = None;
    near_sites(
        seed ^ salt::LAKE,
        x,
        z,
        LAKE_CELL,
        LAKE_CHANCE,
        120.0,
        &mut |dx, dz, a, roll| {
            let r = 40.0 + 55.0 * a;
            let w = *warp
                .get_or_insert_with(|| fbm(seed ^ salt::LAKE_WARP, x * 0.012, z * 0.012, 3) - 0.5);
            let d = (dx * dx + dz * dz).sqrt() / r + w * 0.7;
            if d < 1.0 {
                let strength = smoothstep(1.0, 0.35, d);
                if best.is_none_or(|b| strength > b.strength) && allowed(x - dx, z - dz, roll) {
                    best = Some(Lake {
                        strength,
                        x: x - dx,
                        z: z - dz,
                        r,
                    });
                }
            }
        },
    );
    best
}

/// Lake strength alone, 0..=1, for tests and tools.
pub fn lake_strength(seed: u64, x: f32, z: f32) -> f32 {
    lake(seed, x, z, &|_, _, _| true).map_or(0.0, |l| l.strength)
}

/// One river class: how often its rivers run, how wide the channel is, how far the valley reaches and how deep the
/// water is. Widths are in blocks, measured across the channel.
struct RiverClass {
    salt: u64,
    /// Frequency of the field whose middle line is the river. Lower means fewer, longer rivers.
    freq: f32,
    /// Half-width of the channel in blocks, narrowest and widest along its course.
    half: (f32, f32),
    /// Half-width of the valley the river cuts, in blocks.
    valley: f32,
    /// Water depth on the channel, shallowest and deepest. A depth under 1.5 is a ford you can walk across.
    depth: (f32, f32),
}

/// Streams: narrow and shallow, many of them, fordable almost everywhere. They cut small valleys into the hills.
const STREAMS: RiverClass = RiverClass {
    salt: salt::RIVER,
    freq: 0.0019,
    half: (1.2, 3.0),
    valley: 22.0,
    depth: (0.6, 1.8),
};
/// Great rivers: few, wide and deep, with lake pockets along them and broad valleys. They run from the hills to the
/// sea, and a trail fords them where it crosses.
const GREAT: RiverClass = RiverClass {
    salt: salt::RIVER_GREAT,
    freq: 0.00072,
    half: (5.0, 10.0),
    valley: 60.0,
    depth: (2.5, 5.0),
};

/// A river's cut at one column: the water depth on the channel, how strongly the channel holds the column (0..=1),
/// how far the column is past the channel's edge, and the nearest point on the river's middle line. `carve_river`
/// turns it into a height, under the water level the terrain picks for the river (`terrain::river_level`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiverCut {
    pub depth: f32,
    pub channel: f32,
    /// Blocks past the channel's edge (0 at the edge, `f32::MAX` with no river near).
    pub past: f32,
    /// The valley's half-width on flat ground, in blocks. Higher ground widens it (`carve_river`).
    pub valley: f32,
    pub great: bool,
    /// The nearest point on the middle line, for columns in or beside the channel (`None` farther out). The water
    /// level is read there, so it is the same right across the channel and only steps along the river's course.
    pub centre: Option<(f32, f32)>,
}

impl RiverCut {
    pub const NONE: RiverCut = RiverCut {
        depth: 0.0,
        channel: 0.0,
        past: f32::MAX,
        valley: 1.0,
        great: false,
        centre: None,
    };
    /// Whether a river is near enough to shape this column at all.
    pub fn present(&self) -> bool {
        self.past != f32::MAX
    }
    /// How strongly the river shapes this column on flat ground, 0..=1. The vegetation reads it.
    pub fn strength(&self) -> f32 {
        if self.past == f32::MAX {
            return self.channel;
        }
        self.channel
            .max(0.97 * shoulder(self.past, self.valley).powi(2))
    }
}

/// The valley shoulder: 1 at the channel's edge, falling to 0 at `valley` blocks past it.
fn shoulder(past: f32, valley: f32) -> f32 {
    smoothstep(valley, 0.0, past)
}

/// The most a valley widens on high ground, as a multiple of its flat width.
const VALLEY_WIDEN: f32 = 3.0;
/// Columns this many blocks past the channel's edge or closer find their nearest middle-line point.
const CENTRE_REACH: f32 = 6.0;

/// The signed river field of one class at warped point (wx, wz): zero on the river's middle line.
#[inline]
fn river_field(seed: u64, class: &RiverClass, (wx, wz): (f32, f32)) -> f32 {
    perlin(seed ^ class.salt, wx * class.freq, wz * class.freq) - 0.5
}

/// Two warps: a broad one for the big bends and a tighter one for meanders along them. Shared by both classes.
#[inline]
fn river_warp(seed: u64, x: f32, z: f32) -> (f32, f32) {
    (
        x + (value(seed ^ salt::RIVER_WARP_X, x * 0.005, z * 0.005) - 0.5) * 110.0
            + (value(seed ^ salt::RIVER_WARP_Z, x * 0.017, z * 0.017) - 0.5) * 24.0,
        z + (value(seed ^ salt::RIVER_WARP_Z, x * 0.005, z * 0.005) - 0.5) * 110.0
            + (value(seed ^ salt::RIVER_WARP_X, x * 0.017, z * 0.017) - 0.5) * 24.0,
    )
}

/// Rivers at (x, z). Each river line is the middle line of a warped gradient-noise field: long, winding and
/// branching, a pure function of (seed, x, z). A river is a channel cut under its own water level, which the terrain
/// picks from the land it crosses (`terrain::river_level`): high in the hills, stepping down a block at a time in
/// short rapids, and at the sea's level where it meets the coast. A valley slopes down to it from either side.
pub fn river(seed: u64, x: f32, z: f32) -> Rivers {
    let warped = river_warp(seed, x, z);
    // The warped points one block along x and z, for the middle-line search. Both classes share them.
    let mut steps: Option<((f32, f32), (f32, f32))> = None;
    let mut out = Rivers([RiverCut::NONE; 2]);
    for (slot, class) in [&GREAT, &STREAMS].into_iter().enumerate() {
        let f = river_field(seed, class, warped);
        // Distance from the river's middle line in blocks: the field changes by about 0.8 * freq per block.
        let d = f.abs() / (class.freq * 0.8);
        if d > class.half.1 * 5.0 + class.valley * VALLEY_WIDEN {
            continue;
        }
        // Width and depth wander along the course. A great river opens into a lake pocket now and then.
        let along = value(seed ^ salt::RIVER_WIDTH ^ class.salt, x * 0.004, z * 0.004);
        let mut half = class.half.0 + (class.half.1 - class.half.0) * along;
        let great = class.salt == salt::RIVER_GREAT;
        if great {
            let pocket = smoothstep(
                0.62,
                0.80,
                fbm(seed ^ salt::RIVER_POCKET, x * 0.003, z * 0.003, 2),
            );
            half *= 1.0 + 4.0 * pocket;
        }
        let deep = value(seed ^ salt::RIVER_DEPTH ^ class.salt, x * 0.02, z * 0.02);
        let past = (d - half).max(0.0);
        // One Newton step along the field's gradient finds the nearest middle-line point. Near the channel the field
        // is close to linear, so one step lands within a block or so of the line.
        let centre = (past <= CENTRE_REACH).then(|| {
            let (sx, sz) = *steps.get_or_insert_with(|| {
                (river_warp(seed, x + 1.0, z), river_warp(seed, x, z + 1.0))
            });
            let gx = river_field(seed, class, sx) - f;
            let gz = river_field(seed, class, sz) - f;
            let g2 = (gx * gx + gz * gz).max(1e-12);
            (x - f * gx / g2, z - f * gz / g2)
        });
        out.0[slot] = RiverCut {
            depth: class.depth.0 + (class.depth.1 - class.depth.0) * deep,
            channel: smoothstep(half + 2.5, half - 0.5, d),
            past,
            valley: class.valley,
            great,
            centre,
        };
    }
    out
}

/// Both river classes' cuts at one column. Each class carves on its own and the lower ground wins, so where a
/// stream meets a great river the two valleys merge without a seam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rivers(pub [RiverCut; 2]);

impl Rivers {
    /// How strongly any river shapes this column, 0..=1.
    pub fn strength(&self) -> f32 {
        self.0[0].strength().max(self.0[1].strength())
    }
    /// The great river's cut (slot 0) and the stream's (slot 1).
    pub fn great(&self) -> &RiverCut {
        &self.0[0]
    }
    pub fn stream(&self) -> &RiverCut {
        &self.0[1]
    }
}

/// How far a river's carve reaches into mountain country. `mountains` is the smooth mountain mask (0 in the
/// lowland and hills, 1 in the ranges). It is a broad field, not the local height, so the fade never makes a cliff:
/// a stream thins to a spring and then a dry gully as the ranges begin, and a great river runs a little farther in.
fn reach(mountains: f32, great: bool) -> f32 {
    if great {
        1.0 - smoothstep(0.35, 0.85, mountains)
    } else {
        1.0 - smoothstep(0.15, 0.6, mountains)
    }
}

/// Rivers only change ground between these heights (blocks relative to the sea), so the caller can skip the
/// river fields everywhere else: the deep sea and the high peaks.
pub const RIVER_SPAN: (f32, f32) = (-8.0, 140.0);
/// How high a river's banks stand over its water, in blocks.
pub const BANK: f32 = 1.5;

/// Applies a river cut (from `river`) to height `h`, under the water level `level` (a height in blocks) whose highest
/// water block is `top`, scaled by `fade` (0..=1, for trail fords). The valley floor slopes down to banks `BANK`
/// blocks over the level and the channel sinks under the water's top. The valley widens with the height of the land over
/// the water, so a stream in the hills lies in a broad valley with walkable sides rather than a ravine. The result is
/// never above `h`.
pub fn carve_river(h: f32, rivers: Rivers, mountains: f32, fade: f32, level: f32, top: i32) -> f32 {
    rivers
        .0
        .iter()
        .map(|&cut| carve_one(h, cut, mountains, fade, level, top))
        .fold(h, f32::min)
}

fn carve_one(h: f32, cut: RiverCut, mountains: f32, fade: f32, level: f32, top: i32) -> f32 {
    if !cut.present() || fade <= 0.0 {
        return h;
    }
    let a = h - level;
    let valley = cut.valley * (1.0 + a.max(0.0) / 20.0).min(VALLEY_WIDEN);
    let s = shoulder(cut.past, valley);
    let r = reach(mountains, cut.great) * fade;
    // 0.97 at the channel's edge: the bank is a step of a block or two and the valley floor lies low beside it.
    let bank = level + BANK;
    let floor = h + (bank - h) * (0.97 * s * s * r);
    // Half a block under the top block's middle, so even the shallowest ford holds a block of water.
    let bed = top as f32 + 0.5 - cut.depth;
    let carved = floor + (bed - floor) * (cut.channel * r);
    carved.min(h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SEA;

    #[test]
    fn terraces_keep_the_order_of_heights() {
        let mut prev = terrace(0.0, 7.0);
        for i in 1..400 {
            let t = terrace(i as f32 * 0.1, 7.0);
            assert!(t >= prev - 1e-4, "terrace dips at {i}");
            prev = t;
        }
    }

    #[test]
    fn features_are_bounded_and_repeatable() {
        for i in 0..2000 {
            let (x, z) = (
                (i * 37 % 3000) as f32 - 1500.0,
                (i * 91 % 3000) as f32 - 1500.0,
            );
            for f in [tors, buttes, spires, lake_strength] {
                let v = f(7, x, z);
                assert_eq!(v, f(7, x, z));
                assert!((0.0..=60.0).contains(&v), "{v}");
            }
            let r = river(7, x, z);
            assert!(lake_strength(7, x, z) <= 1.0 && (0.0..=1.0).contains(&r.strength()));
            assert!(
                r.0.iter().all(|c| c.depth >= 0.0),
                "a river's water depth is never negative"
            );
        }
    }

    #[test]
    fn a_river_never_raises_ground() {
        for i in 0..200 {
            let h = SEA as f32 - 10.0 + i as f32;
            for k in 0..40 {
                let cut = river(7, k as f32 * 3.0, 11.0);
                for level in [SEA as f32, SEA as f32 + 20.5] {
                    assert!(carve_river(h, cut, 0.0, 1.0, level, level as i32) <= h);
                }
            }
        }
    }
}
