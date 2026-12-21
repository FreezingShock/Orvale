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
    if crate::continent::on() {
        return crate::continent::climate(seed, x, z);
    }
    let wx = x + (value(seed ^ salt::CLIMATE_WARP_X, x * 0.0035, z * 0.0035) - 0.5) * 220.0;
    let wz = z + (value(seed ^ salt::CLIMATE_WARP_Z, x * 0.0035, z * 0.0035) - 0.5) * 220.0;
    let edge = (value(seed ^ salt::CLIMATE_EDGE, x * 0.045, z * 0.045) - 0.5) * 0.035;
    // A slow latitude-style band: along one seed-chosen direction the country runs warm, temperate, cold, temperate,
    // warm over `LATITUDE_PERIOD` blocks, so cold and hot regions are broad belts instead of random blobs, and a hot
    // region is never beside a cold one without the temperate country between. Moisture follows the same belt as
    // the real world's (wet near the warm centre, dry in the subtropics, wet again in the cool mid-latitudes).
    let ang = rand(seed ^ salt::LATITUDE, 0, 0) * std::f32::consts::TAU;
    let phase = (wx * ang.cos() + wz * ang.sin()) / LATITUDE_PERIOD * std::f32::consts::TAU
        + rand(seed ^ salt::LATITUDE, 1, 1) * std::f32::consts::TAU;
    let temp_noise = fbm(seed ^ salt::TEMPERATURE, wx * 0.00095, wz * 0.00095, 2);
    let moist_noise = fbm(seed ^ salt::MOISTURE, wx * 0.00115, wz * 0.00115, 2);
    Climate {
        temp: 0.5 + (temp_noise - 0.5) * LATITUDE_NOISE + LATITUDE_TEMP * phase.cos() + edge,
        moist: moist_noise + LATITUDE_MOIST * (3.0 * phase).cos() - edge,
    }
}

/// Blocks for one warm-cold-warm cycle of the latitude band.
const LATITUDE_PERIOD: f32 = 8000.0;
/// How much of the old random temperature field stays, and how far the band moves temperature and moisture.
const LATITUDE_NOISE: f32 = 0.55;
const LATITUDE_TEMP: f32 = 0.17;
const LATITUDE_MOIST: f32 = 0.07;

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
    /// The lake's water level, as a height in blocks.
    pub level: f32,
}

/// The strongest lake basin at (x, z), or `None` outside every basin. Lakes lie in the pits of the drainage network
/// (`rivernet`): low ground that drains a fair area and has no lower neighbour. `allowed(x, z, roll)` says whether the
/// basin centred at (x, z) exists, from a roll in 0..1 that belongs to that basin alone.
pub fn lake(seed: u64, x: f32, z: f32, allowed: &dyn Fn(f32, f32, f32) -> bool) -> Option<Lake> {
    crate::rivernet::pit_lake(seed, x, z, allowed).map(|(strength, lx, lz, r, level)| Lake {
        strength,
        x: lx,
        z: lz,
        r,
        level,
    })
}

/// Lake strength alone, 0..=1, for tests and tools.
pub fn lake_strength(seed: u64, x: f32, z: f32) -> f32 {
    lake(seed, x, z, &|_, _, _| true).map_or(0.0, |l| l.strength)
}

/// A river's cut at one column: the water depth on the channel, how strongly the channel holds the column (0..=1),
/// how far the column is past the channel's edge, and the river's water level at the nearest point of its middle
/// line. `carve_river` turns it into a height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiverCut {
    pub depth: f32,
    pub channel: f32,
    /// Blocks past the channel's edge (0 at the edge, `f32::MAX` with no river near).
    pub past: f32,
    /// The valley's half-width on flat ground, in blocks. Higher ground widens it (`carve_river`).
    pub valley: f32,
    pub great: bool,
    /// The water level (a height in blocks) at the nearest point of the middle line, so it is the same right across
    /// the channel and only changes along the river's course, never rising downstream.
    pub level: f32,
    /// The water level a few blocks upstream (`rivernet::Near::lip`): the banks and levees stand over it, so beside a
    /// fall the lower pool's banks still hold the upper pool's water.
    pub lip: f32,
    /// How near the middle line the column is across the channel: 1 on it, 0 at the channel's edge and beyond, on a
    /// round curve, so the bed is a trough deepest in the middle instead of a flat trench.
    pub mid: f32,
    /// The bed's depth along the course, as a multiple: pools (over 1) and riffles (under 1) take turns down the river.
    pub pool: f32,
    /// Lumps of the bed, -0.5 to 0.5 blocks: stones and hollows, strongest in the middle.
    pub rough: f32,
}

impl RiverCut {
    pub const NONE: RiverCut = RiverCut {
        depth: 0.0,
        channel: 0.0,
        past: f32::MAX,
        valley: 1.0,
        great: false,
        level: SEA_F,
        lip: SEA_F,
        mid: 0.0,
        pool: 1.0,
        rough: 0.0,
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

const SEA_F: f32 = crate::SEA as f32;

/// The valley shoulder: 1 at the channel's edge, falling to 0 at `valley` blocks past it.
fn shoulder(past: f32, valley: f32) -> f32 {
    smoothstep(valley, 0.0, past)
}

/// The most a valley widens on high ground, as a multiple of its flat width.
const VALLEY_WIDEN: f32 = crate::rivernet::VALLEY_WIDEN;

/// A small warp, so a river meanders a little between the drainage nodes without leaving its valley.
#[inline]
fn river_warp(seed: u64, x: f32, z: f32) -> (f32, f32) {
    (
        x + (value(seed ^ salt::RIVER_WARP_X, x * 0.03, z * 0.03) - 0.5) * 9.0,
        z + (value(seed ^ salt::RIVER_WARP_Z, x * 0.03, z * 0.03) - 0.5) * 9.0,
    )
}

/// Width of the old valley shoulder in the mountains, where the graded valley takes over (`carve_one`).
const MOUNTAIN_SHOULDER: f32 = 4.0;

/// How far past a channel's edge the current fades out, in blocks (`river_flow`).
pub const FLOW_FADE: f32 = 6.0;

/// Which way river water runs at (x, z), and how strongly: a unit vector in x and z, downstream, and a strength that
/// is 1 on the channel and fades to 0 at `FLOW_FADE` blocks past its edge, so the current eases out into a lake or the
/// sea instead of stopping at a line. The larger river first. None away from rivers. Read by the renderer to move the
/// water's surface with the current.
pub fn river_flow(seed: u64, x: f32, z: f32) -> Option<(f32, f32, f32)> {
    let (wx, wz) = river_warp(seed, x, z);
    crate::rivernet::nearest(seed, wx, wz)
        .into_iter()
        .flatten()
        .find(|n| n.d < n.half + FLOW_FADE)
        .map(|n| {
            (
                n.dir.0,
                n.dir.1,
                smoothstep(n.half + FLOW_FADE, n.half, n.d),
            )
        })
}

/// Rivers at (x, z), from the drainage network (`rivernet`): streams run down from the hills, join at angles into
/// larger rivers, and reach the sea or a lake. Each river is a channel cut under its own water level, which steps
/// down along the course and never rises. A valley slopes down to it from either side.
pub fn river(seed: u64, x: f32, z: f32) -> Rivers {
    river_under(seed, x, z, f32::MAX)
}

/// Half-width of a channel where it runs down a valley side to a lower valley's floor (`river_under`).
const CASCADE_HALF: f32 = 1.0;

/// Whether a channel's water is capped at the valley floor under it (`river_under`). `TERRANE_RIVER_CAP=off` keeps
/// the old levels (for A/B checks). Read once.
fn shapes_capped() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_RIVER_CAP").is_none_or(|v| v != "off"))
}

/// `river`, with the valley floor only looked for under `cap` (`f32::MAX` in `Rivers::1` where none comes under it).
/// The land at height `h` only changes where the floor is under `h + VALLEY_ROUND`, so `shape` passes that and the
/// segments that cannot carve this column are skipped. `f32::NEG_INFINITY` skips the floor: the cuts alone.
pub fn river_under(seed: u64, x: f32, z: f32, cap: f32) -> Rivers {
    let (wx, wz) = river_warp(seed, x, z);
    let (near, floor) = crate::rivernet::sample(seed, wx, wz, cap);
    let mut out = Rivers([RiverCut::NONE; 2], floor);
    for (slot, near) in near.into_iter().enumerate() {
        let Some(mut n) = near else { continue };
        // Water never stands over a lower valley's floor: where another river's valley has cut the land under this
        // channel, the channel's water comes down to that floor and runs down the valley side in small steps, instead
        // of standing in a tall column held up by stone banks (the "rock walls and huge falls" of 13 Dec 2026).
        if floor < f32::MAX && shapes_capped() {
            let top = floor - BANK;
            // Coming down a valley side, the water runs as a narrow creek of small cascades, not a full-width
            // staircase of terraces.
            let drop = n.level - top;
            if drop > 0.0 {
                let w = smoothstep(0.0, 1.5, drop);
                n.half = n.half.min(n.half + (CASCADE_HALF - n.half) * w);
            }
            n.level = n.level.min(top);
            n.lip = n.lip.min(top);
        }
        out.0[slot] = RiverCut {
            depth: n.depth,
            channel: smoothstep(n.half + 2.5 * n.taper, n.half - 0.5 * n.taper, n.d),
            past: (n.d - n.half).max(0.0),
            valley: n.valley,
            great: slot == 0,
            level: n.level,
            lip: n.lip,
            mid: 1.0 - (n.d / (n.half + 1.0)).clamp(0.0, 1.0).powi(2),
            // Pools and riffles about five channel widths apart (a natural river's spacing), from a noise on the
            // ground so both banks and every chunk agree.
            pool: {
                let f = 0.1 / (n.half + 2.0);
                0.75 + 0.6 * value(seed ^ salt::RIVER_POOL, x * f, z * f)
            },
            rough: value(seed ^ salt::RIVER_ROUGH, x * 0.3, z * 0.3) - 0.5,
        };
    }
    out
}

/// Both river classes' cuts at one column, and the valley floor every river and gully carves the land down to
/// (`f32::MAX` where none reaches). Each class carves on its own and the lower ground wins, so where a stream meets a
/// great river the two valleys merge without a seam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rivers(pub [RiverCut; 2], pub f32);

/// The land carved down to a valley floor (`Rivers::1`): the lower of the two, rounded off over `VALLEY_ROUND` blocks
/// where the wall meets the land above, so the top of a valley side is a soft edge, not a crease. Never raises ground.
pub fn carve_valley(h: f32, floor: f32) -> f32 {
    let r = crate::rivernet::VALLEY_ROUND;
    let gap = (h - floor).abs();
    if gap >= r {
        return h.min(floor);
    }
    h.min(floor) - (r - gap).powi(2) / (4.0 * r)
}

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
fn reach(_mountains: f32, _great: bool) -> f32 {
    // Rivers run on up into the ranges (12 Dec 2026): their valleys there are the drainage network's own, carved down
    // to a graded bed (`rivernet::graded_level`), so there is no fade.
    1.0
}

/// Rivers only change ground between these heights (blocks relative to the sea), so the caller can skip the
/// river fields everywhere else: the deep sea and the high peaks.
pub const RIVER_SPAN: (f32, f32) = (-8.0, 260.0);
/// How high a river's banks stand over its water, in blocks.
pub const BANK: f32 = 1.5;

/// Applies the river cuts (from `river`) to height `h`, each under its own water level, scaled by `fade` (0..=1, for
/// trail fords). The valley floor slopes down to banks `BANK` blocks over the level and the channel sinks under the
/// water's top block. Within a few blocks of the channel, ground lower than the water rises to a low levee a block
/// over it, so the river never spills into a dip beside it. The valley widens with the height of the land over the
/// water, so a stream in the hills lies in a broad valley with walkable sides rather than a ravine.
pub fn carve_river(h: f32, rivers: Rivers, mountains: f32, fade: f32) -> f32 {
    let cuts = rivers.0.iter().filter(|c| c.present() && fade > 0.0);
    let carved = cuts
        .clone()
        .map(|&c| carve_one(h, c, mountains, fade))
        .fold(h, f32::min);
    // Inside any channel the carve stands. Outside them all, the highest levee near enough lifts the ground.
    if cuts.clone().any(|c| c.channel > 0.0) {
        return carved;
    }
    cuts.map(|c| levee(carved, c)).fold(carved, f32::max)
}

fn carve_one(h: f32, cut: RiverCut, mountains: f32, fade: f32) -> f32 {
    let level = cut.level;
    let top = crate::terrain::water_top(level);
    let lip_top = crate::terrain::water_top(cut.lip.max(level));
    let a = h - level;
    let valley = cut.valley * (1.0 + a.max(0.0) / 20.0).min(VALLEY_WIDEN);
    // In the mountains the graded valley (`carve_valley`) shapes the valley sides, so this older shoulder keeps only a
    // narrow bank there: both together left a wide second slope the coarse levels could not follow (LOD seams).
    let valley = if crate::terrain::valleys_on() {
        let narrow = valley.min(MOUNTAIN_SHOULDER);
        narrow + (valley - narrow) * (1.0 - smoothstep(0.2, 0.6, mountains))
    } else {
        valley
    };
    let s = shoulder(cut.past, valley);
    let r = reach(mountains, cut.great) * fade;
    // 0.97 at the channel's edge: the bank is a step of a block or two and the valley floor lies low beside it.
    // The banks of the channel itself follow its own water; the lip (the water just upstream, over a fall) only
    // lifts the levee beside it (`levee`), so a channel's bed always lies under its own water.
    let bank = level + BANK;
    let floor = h + (bank - h) * (0.97 * s * s * r);
    // The bed is a trough: shallow at the banks, deepest along the middle line (a stream's middle holds two blocks of
    // water, a great river's six or seven), deeper in the pools and shallower over the riffles, with lumps of stone
    // and hollows in the middle. Never higher than a fifth of a block under the water's top block, so even the
    // shallowest edge holds a block of water.
    let deep = cut.depth * (0.7 + 0.9 * cut.mid) * cut.pool + 0.6 * cut.mid;
    let bed = (top as f32 + 0.5 - deep + 0.9 * cut.rough * cut.mid).min(top as f32 - 0.2);
    let carved = floor + (bed - floor) * (cut.channel * r);
    // The bank may rise over the old ground up to a block over the water, never more.
    carved.min(h.max(lip_top as f32 + 1.2))
}

/// The levee: just outside a channel (where no water stands) the ground rises to a block over the river's water, so
/// a river held above a hollow never spills into it.
///
/// A river at the sea's level needs none: the only ground under its water there is the sea's own bed, which holds the
/// same water. A levee there stood as a thin dry strip between the river and the sea, with foam on both sides.
fn levee(g: f32, cut: &RiverCut) -> f32 {
    let top_block = crate::terrain::water_top(cut.lip.max(cut.level));
    if top_block <= crate::SEA {
        return g;
    }
    let lift = smoothstep(6.0, 2.5, cut.past);
    let top = top_block as f32 + 1.2;
    g + (top - g).max(0.0) * lift
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SEA;

    #[test]
    fn a_river_at_the_sea_level_raises_no_levee_but_a_higher_one_does() {
        // Just outside the channel, over ground a block and a half under the sea (the sea's own bed).
        let at_sea = RiverCut {
            depth: 2.0,
            past: 3.0,
            valley: 30.0,
            level: SEA as f32,
            ..RiverCut::NONE
        };
        let bed = SEA as f32 - 1.5;
        assert_eq!(
            levee(bed, &at_sea),
            bed,
            "no dry strip between a sea-level river and the sea"
        );
        let above = RiverCut {
            level: SEA as f32 + 4.0,
            ..at_sea
        };
        assert!(
            levee(bed, &above) > bed,
            "a river held over a hollow still gets its bank"
        );
    }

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
                    let _ = level;
                    assert!(
                        carve_river(h, cut, 0.0, 1.0)
                            <= h.max(crate::terrain::water_top(cut.0[1].level) as f32 + 1.2)
                    );
                }
            }
        }
    }
}
