//! Talisman models: small carved, cast and grown charms in the Orvale item style, built from fine voxels on the
//! forge grid (`item_forge::CELL`). Each family has its own model, and a family's ranks add detail and better metal
//! to the same shape, so an upgrade reads at a glance. Two shapes are shared on purpose and tinted instead: the Sigil
//! (a round stone with an attribute's glyph inlaid in that attribute's colour) and the Crest (a small shield in a
//! skill's colour with the skill's glyph).
//!
//! Shading is the forge's: a voxel open to the upper left (or the front) takes its material's light and shine tones,
//! one open to the lower right its deep tone, so every model has rim light from the same side as the tools. Glow
//! voxels are drawn unlit and the icon baker spills their colour into a halo.
//!
//! No textures: every voxel is one palette colour.
use std::collections::HashMap;

use crate::gameplay::talisman::{self, Model};
use crate::item_look::{Form, Look, Piece, Rgb};

/// A material's four tones: deep, base, light, shine.
pub type Ramp = [Rgb; 4];

pub const GOLD: Ramp = [
    [0xA8, 0x74, 0x2A],
    [0xD9, 0xA4, 0x41],
    [0xF0, 0xC0, 0x60],
    [0xFF, 0xF0, 0xB0],
];
pub const SILVER: Ramp = [
    [0x66, 0x70, 0x8A],
    [0x9A, 0xA3, 0xB5],
    [0xC6, 0xCD, 0xD9],
    [0xEE, 0xF2, 0xF8],
];
pub const COPPER: Ramp = [
    [0x7E, 0x40, 0x2E],
    [0xB0, 0x62, 0x3A],
    [0xD8, 0x8A, 0x56],
    [0xF5, 0xBC, 0x8A],
];
pub const IRON_DARK: Ramp = [
    [0x3A, 0x36, 0x52],
    [0x52, 0x50, 0x6E],
    [0x6E, 0x6E, 0x8C],
    [0x98, 0x9A, 0xB4],
];
pub const BONE: Ramp = [
    [0x9C, 0x86, 0x6A],
    [0xC8, 0xB6, 0x92],
    [0xE6, 0xD8, 0xB6],
    [0xFF, 0xF6, 0xDE],
];
pub const STONE: Ramp = [
    [0x5A, 0x5E, 0x70],
    [0x86, 0x8A, 0x96],
    [0xAE, 0xB2, 0xBC],
    [0xCE, 0xD1, 0xD8],
];
pub const SLATE: Ramp = [
    [0x34, 0x32, 0x4C],
    [0x4C, 0x4A, 0x68],
    [0x68, 0x66, 0x88],
    [0x8C, 0x8A, 0xAA],
];
pub const MOSS_STONE: Ramp = [
    [0x4A, 0x58, 0x5A],
    [0x6E, 0x80, 0x76],
    [0x94, 0xA6, 0x92],
    [0xBC, 0xCC, 0xB2],
];
pub const SAND_STONE: Ramp = [
    [0x8A, 0x6E, 0x5A],
    [0xB4, 0x96, 0x78],
    [0xD2, 0xB8, 0x96],
    [0xEC, 0xD8, 0xB6],
];
pub const WOOD: Ramp = [
    [0x70, 0x4A, 0x32],
    [0xB2, 0x7E, 0x4A],
    [0xCC, 0x96, 0x5C],
    [0xE6, 0xBA, 0x84],
];
pub const BARK: Ramp = [
    [0x3E, 0x2C, 0x2C],
    [0x5E, 0x42, 0x3A],
    [0x7A, 0x5A, 0x44],
    [0x9A, 0x76, 0x56],
];
pub const CORD: Ramp = [
    [0x4A, 0x30, 0x30],
    [0x6E, 0x48, 0x3A],
    [0x8E, 0x64, 0x4C],
    [0xAE, 0x86, 0x64],
];
pub const LEAF: Ramp = [
    [0x2F, 0x6A, 0x34],
    [0x4F, 0x9A, 0x48],
    [0x74, 0xC0, 0x60],
    [0xA8, 0xE0, 0x8A],
];
pub const WHEAT: Ramp = [
    [0xA8, 0x7A, 0x34],
    [0xD6, 0xAE, 0x52],
    [0xEE, 0xCC, 0x74],
    [0xFF, 0xEC, 0xAA],
];
pub const STRAW: Ramp = [
    [0x8E, 0x76, 0x3E],
    [0xB8, 0x9C, 0x56],
    [0xD4, 0xBC, 0x74],
    [0xEC, 0xDA, 0x9C],
];
pub const RED: Ramp = [
    [0x8A, 0x26, 0x30],
    [0xC2, 0x3A, 0x3C],
    [0xE6, 0x5E, 0x58],
    [0xFF, 0x9A, 0x8A],
];
pub const WHITE: Ramp = [
    [0x9C, 0xA0, 0xB8],
    [0xCE, 0xD2, 0xE0],
    [0xEA, 0xEC, 0xF4],
    [0xFF, 0xFF, 0xFF],
];
pub const CLAY: Ramp = [
    [0x8A, 0x46, 0x36],
    [0xB8, 0x62, 0x44],
    [0xD6, 0x82, 0x5A],
    [0xEE, 0xA8, 0x80],
];
pub const SOIL: Ramp = [
    [0x3E, 0x2A, 0x2E],
    [0x56, 0x3A, 0x36],
    [0x6E, 0x4C, 0x40],
    [0x86, 0x60, 0x4C],
];
pub const SHELL: Ramp = [
    [0x9A, 0x7C, 0x86],
    [0xD0, 0xAE, 0xB0],
    [0xEC, 0xD0, 0xCC],
    [0xFF, 0xEE, 0xE6],
];
pub const GLASS: Ramp = [
    [0x7C, 0x9C, 0xC0],
    [0xA6, 0xC6, 0xE2],
    [0xC8, 0xE2, 0xF4],
    [0xF0, 0xFA, 0xFF],
];
pub const AMETHYST: Ramp = [
    [0x5A, 0x34, 0x8A],
    [0x86, 0x54, 0xC0],
    [0xB0, 0x7E, 0xE6],
    [0xE0, 0xC0, 0xFF],
];
pub const SKY: Ramp = [
    [0x3C, 0x7C, 0xA8],
    [0x5E, 0xAE, 0xD6],
    [0x8C, 0xD6, 0xF0],
    [0xD0, 0xF6, 0xFF],
];

pub const EMBER_GLOW: Rgb = [0xFF, 0x8A, 0x3A];
pub const FLAME_GLOW: Rgb = [0xFF, 0xC8, 0x5A];

/// A four-tone ramp built round one colour: a deep shade toward blue-purple (never black), the colour itself as the
/// light tone, a base between, and a shine toward white.
pub fn ramp_of(c: Rgb) -> Ramp {
    let mix = |a: Rgb, b: Rgb, t: f32| -> Rgb {
        [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
    };
    const SHADE: Rgb = [0x2A, 0x24, 0x48];
    [
        mix(c, SHADE, 0.55),
        mix(c, SHADE, 0.25),
        c,
        mix(c, [0xFF, 0xFF, 0xFF], 0.45),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fill {
    /// Shaded by exposure from the material's four tones.
    Ramp(Ramp),
    /// One colour, lit by the renderer only.
    Flat(Rgb),
    /// Drawn unlit; the baker spills it into a halo.
    Glow(Rgb),
}

/// A model being built: voxels on the forge grid, later ones over earlier ones.
#[derive(Default)]
pub(crate) struct Build {
    v: HashMap<[i32; 3], Fill>,
}

impl Build {
    pub(crate) fn put(&mut self, at: [i32; 3], f: Fill) {
        self.v.insert(at, f);
    }

    pub(crate) fn cut(&mut self, at: [i32; 3]) {
        self.v.remove(&at);
    }

    /// Whether a grid cell is filled.
    pub(crate) fn has(&self, at: [i32; 3]) -> bool {
        self.v.contains_key(&at)
    }

    /// Fills every grid cell inside an ellipsoid at `c` with radii `r`.
    pub(crate) fn blob(&mut self, c: [f32; 3], r: [f32; 3], f: Fill) {
        let lo = [0, 1, 2].map(|i| (c[i] - r[i]).floor() as i32);
        let hi = [0, 1, 2].map(|i| (c[i] + r[i]).ceil() as i32);
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    let d = [x, y, z]
                        .iter()
                        .enumerate()
                        .map(|(i, &p)| {
                            let k = (p as f32 - c[i]) / r[i].max(0.01);
                            k * k
                        })
                        .sum::<f32>();
                    if d <= 1.0 {
                        self.put([x, y, z], f);
                    }
                }
            }
        }
    }

    /// Fills a box, both corners included.
    pub(crate) fn cube(&mut self, lo: [i32; 3], hi: [i32; 3], f: Fill) {
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    self.put([x, y, z], f);
                }
            }
        }
    }

    /// A ring standing in the front plane (x, y) round `c`: outer radius `r`, thickness about one voxel, `depth`
    /// voxels deep from `z0`.
    pub(crate) fn ring_xy(
        &mut self,
        c: [f32; 2],
        r: f32,
        width: f32,
        z: std::ops::RangeInclusive<i32>,
        f: Fill,
    ) {
        let n = r.ceil() as i32 + 1;
        for x in -n..=n {
            for y in -n..=n {
                let d = ((x * x + y * y) as f32).sqrt();
                if d <= r && d > r - width {
                    for zz in z.clone() {
                        self.put([x + c[0] as i32, y + c[1] as i32, zz], f);
                    }
                }
            }
        }
    }

    /// A ring lying flat (x, z) round a vertical axis at height `y`.
    pub(crate) fn ring_xz(&mut self, c: [f32; 2], y: i32, r: f32, width: f32, f: Fill) {
        let n = r.ceil() as i32 + 1;
        for x in -n..=n {
            for z in -n..=n {
                let d = (((x as f32) - c[0]).powi(2) + ((z as f32) - c[1]).powi(2)).sqrt();
                if d <= r && d > r - width {
                    self.put([x, y, z], f);
                }
            }
        }
    }

    /// A pattern of rows (row 0 at the top) laid in the front plane, its top-left cell at `(x0, y0)`, filling `z`.
    /// `map` turns a pattern character into a fill (or `None` to skip it).
    pub(crate) fn pattern(
        &mut self,
        rows: &[&str],
        x0: i32,
        y0: i32,
        z: std::ops::RangeInclusive<i32>,
        map: impl Fn(u8) -> Option<Fill>,
    ) {
        for (r, line) in rows.iter().enumerate() {
            for (c, ch) in line.bytes().enumerate() {
                if let Some(f) = map(ch) {
                    for zz in z.clone() {
                        self.put([x0 + c as i32, y0 - r as i32, zz], f);
                    }
                }
            }
        }
    }

    /// A short chain: alternating links from `top` going down `links` links.
    pub(crate) fn chain(&mut self, top: [i32; 3], links: i32, f: Fill) {
        for i in 0..links {
            let y = top[1] - i * 3;
            if i % 2 == 0 {
                // A link seen face on: a small square ring in x, y.
                for (dx, dy) in [(-1, 0), (1, 0), (-1, -1), (1, -1), (0, 1), (0, -2)] {
                    self.put([top[0] + dx, y + dy, top[2]], f);
                }
            } else {
                // A link seen edge on: a short bar in y, one voxel wide, with its front and back.
                for (dz, dy) in [(-1, 0), (1, 0), (-1, -1), (1, -1), (0, 1), (0, -2)] {
                    self.put([top[0], y + dy, top[2] + dz], f);
                }
            }
        }
    }

    /// Shades every voxel and turns it into pieces, centred on the origin.
    pub(crate) fn finish(self) -> Vec<Piece> {
        let filled = |p: [i32; 3]| self.v.contains_key(&p);
        let mut keys: Vec<&[i32; 3]> = self.v.keys().collect();
        keys.sort();
        let mut out = Vec::with_capacity(keys.len());
        for &at in keys {
            let [x, y, z] = at;
            let (rgb, glow) = match self.v[&at] {
                Fill::Flat(c) => (c, false),
                Fill::Glow(c) => (c, true),
                Fill::Ramp(r) => {
                    let up = !filled([x, y + 1, z]);
                    let left = !filled([x - 1, y, z]);
                    let front = !filled([x, y, z + 1]);
                    let down = !filled([x, y - 1, z]);
                    let right = !filled([x + 1, y, z]);
                    let back = !filled([x, y, z - 1]);
                    let mut s = 0i32;
                    s += i32::from(up) * 2 + i32::from(left);
                    s -= i32::from(down) * 2 + i32::from(right);
                    let open = up || left || front || down || right || back;
                    let tone = if !open {
                        1
                    } else if s >= 2 {
                        3
                    } else if s >= 1 || (front && s >= 0 && up) {
                        2
                    } else if s < 0 {
                        0
                    } else {
                        1
                    };
                    (r[tone], false)
                }
            };
            let c = crate::item_forge::CELL;
            let lo = [x as f32 * c, y as f32 * c, z as f32 * c];
            out.push(Piece {
                min: lo,
                max: [lo[0] + c, lo[1] + c, lo[2] + c],
                rgb,
                glow,
            });
        }
        crate::item_look::centre(&mut out);
        out
    }
}

/// A stable pseudo-random number in 0..1 for a grid cell.
pub(crate) fn hash(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ (z as u32).wrapping_mul(0xC2B2_AE3D)
        ^ seed.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// A loop on top of a pendant, for the cord: a small ring standing side on at `(x, y)`.
fn bail(b: &mut Build, x: i32, y: i32, f: Fill) {
    for (dx, dy) in [(-1, 0), (1, 0), (-1, 1), (1, 1), (0, 2), (-1, 2), (1, 2)] {
        b.put([x + dx, y + dy, 0], f);
    }
}

/// A sigil's family decides its silhouette and its ornaments. Each attribute family has its own shape, so a bag of
/// sigils reads as a set of different objects, and a family's three ranks add metal and ornament to one shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SigilFamily {
    /// Health and Regeneration: a teardrop vial plate with leaf curls.
    Vitality,
    /// Defense: a chamfered tower plate with four proud rivets.
    Aegis,
    /// Strength: a spiked kite.
    Fury,
    /// Crit Chance: a target ring with four compass points.
    Precision,
    /// Crit Damage: a splintered burst.
    Ruin,
    /// Every speed: a ring with wings.
    Swift,
    /// Mining Fortune: a rough ore chunk with crystals.
    Delve,
    /// Farming Fortune: a sun disc with rays.
    Harvest,
    /// Foraging Fortune: a four-lobed clover.
    Grove,
    /// Intelligence: a tall crystal with floating shards.
    Arcane,
}

impl SigilFamily {
    pub fn of(stat: crate::stats::Stat) -> SigilFamily {
        use crate::stats::Stat::*;
        match stat {
            Health | Regeneration => SigilFamily::Vitality,
            Defense => SigilFamily::Aegis,
            Strength => SigilFamily::Fury,
            CritChance => SigilFamily::Precision,
            CritDamage => SigilFamily::Ruin,
            Speed | AttackSpeed | MiningSpeed | FishingSpeed => SigilFamily::Swift,
            MiningFortune => SigilFamily::Delve,
            FarmingFortune => SigilFamily::Harvest,
            ForagingFortune => SigilFamily::Grove,
            _ => SigilFamily::Arcane,
        }
    }
}

/// Signed distance (in grid cells, negative inside) from `(x, y)` to a polygon's edge.
fn poly_sd(pts: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let mut inside = false;
    let mut best = f32::MAX;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let (px, py) = (a.0 + t * dx - x, a.1 + t * dy - y);
        best = best.min((px * px + py * py).sqrt());
    }
    if inside {
        -best
    } else {
        best
    }
}

fn circle_sd(x: f32, y: f32, cx: f32, cy: f32, r: f32) -> f32 {
    ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r
}

/// A regular polygon with `n` corners, radius `r`, first corner at angle `a0`.
fn ngon(n: usize, r: f32, a0: f32) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let a = a0 + i as f32 * std::f32::consts::TAU / n as f32;
            (r * a.cos(), r * a.sin())
        })
        .collect()
}

/// A plate with depth, from a signed-distance function: a proud rim (5 cells thick), a stepped lip inside it (3
/// thick) and a recessed face (2 thick), so the glyph stands out of a real bowl. `rough` chips the rim.
fn plate(b: &mut Build, sd: impl Fn(f32, f32) -> f32, metal: Ramp, face: Ramp, rough: bool) {
    for x in -18..=18i32 {
        for y in -18..=18i32 {
            let d = sd(x as f32, y as f32);
            if d > 0.0 {
                continue;
            }
            if d > -1.7 {
                if rough && d > -1.1 && hash(x, y, 0, 3) < 0.3 {
                    continue;
                }
                for z in -2..=2i32 {
                    b.put([x, y, z], Fill::Ramp(metal));
                }
            } else if d > -3.0 {
                for z in -1..=1i32 {
                    b.put([x, y, z], Fill::Ramp(metal));
                }
            } else {
                for z in -1..=0i32 {
                    b.put([x, y, z], Fill::Ramp(face));
                }
            }
        }
    }
}

/// The glyph, raised two cells off the front in the glyph's own lit ramp with a glowing crown, and carved into the
/// back where it shows as a glowing groove.
fn glyph_relief(b: &mut Build, glyph: &[&str; 14], dy: i32, colour: Rgb, glow: bool) {
    let ramp = ramp_of(colour);
    for (row, line) in glyph.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            if ch == b'.' {
                continue;
            }
            let (x, y) = (col as i32 - 7, dy - row as i32);
            b.put([x, y, 1], Fill::Ramp(ramp));
            b.put([x, y, 2], Fill::Ramp(ramp));
            b.put(
                [x, y, 3],
                if glow {
                    Fill::Glow(colour)
                } else {
                    Fill::Ramp(ramp)
                },
            );
            b.put([x, y, -1], Fill::Glow(ramp[1]));
        }
    }
}

/// A raised stud (a short column) at a cell, `h` cells off the front.
fn stud(b: &mut Build, x: i32, y: i32, h: i32, f: Fill) {
    for z in 0..=h {
        b.put([x, y, z], f);
    }
}

/// The Sigil: a stone plate in its family's silhouette, with an attribute glyph raised off the front in that
/// attribute's colour and carved into the back. `rank` 1 has a rough stone rim, 2 a silver rim, 3 a gold rim with
/// glowing ornament. A bail at the top lets it hang on the bag's cord like the other charms.
pub fn sigil(family: SigilFamily, glyph: &[&str; 14], colour: Rgb, rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let metal = match rank {
        0 | 1 => STONE,
        2 => SILVER,
        _ => GOLD,
    };
    let rim = Fill::Ramp(metal);
    let rough = rank <= 1;
    let gold = rank >= 3;
    let crown = Fill::Glow(colour);
    let top;
    let dy;
    match family {
        SigilFamily::Vitality => {
            let drop = [
                (0.0, 15.0),
                (5.0, 9.0),
                (10.0, 2.0),
                (10.0, -5.0),
                (5.0, -11.0),
                (0.0, -12.0),
                (-5.0, -11.0),
                (-10.0, -5.0),
                (-10.0, 2.0),
                (-5.0, 9.0),
            ];
            plate(&mut b, |x, y| poly_sd(&drop, x, y), metal, SLATE, rough);
            // Leaf curls climbing the shoulders, one more pair per rank.
            for k in 0..i32::from(rank.clamp(1, 3)) {
                for s in [-1, 1] {
                    for (x, y) in [(11, -2 + k * 3), (12, -1 + k * 3), (12, k * 3)] {
                        b.put([s * x, y, 0], Fill::Ramp(MOSS_STONE));
                        b.put([s * x, y, 1], Fill::Ramp(MOSS_STONE));
                    }
                }
            }
            top = 15;
            dy = 4;
        }
        SigilFamily::Aegis => {
            let pts = [
                (-8.0, 12.0),
                (8.0, 12.0),
                (12.0, 8.0),
                (12.0, -8.0),
                (8.0, -12.0),
                (-8.0, -12.0),
                (-12.0, -8.0),
                (-12.0, 8.0),
            ];
            plate(&mut b, |x, y| poly_sd(&pts, x, y), metal, SLATE, rough);
            for (x, y) in [(-9, 9), (9, 9), (-9, -9), (9, -9)] {
                stud(&mut b, x, y, 3, rim);
            }
            // A bar along each edge, proud of the rim, on silver and gold.
            if rank >= 2 {
                for t in -4..=4 {
                    for z in 3..=3 {
                        b.put([t, 11, z], rim);
                        b.put([t, -11, z], rim);
                        b.put([11, t, z], rim);
                        b.put([-11, t, z], rim);
                    }
                }
            }
            top = 12;
            dy = 6;
        }
        SigilFamily::Fury => {
            let kite = [
                (0.0, 14.0),
                (10.0, 3.0),
                (7.0, -12.0),
                (-7.0, -12.0),
                (-10.0, 3.0),
            ];
            plate(&mut b, |x, y| poly_sd(&kite, x, y), metal, SLATE, rough);
            // Thorns on both flanks, a longer set for each rank.
            for k in 0..i32::from(rank.clamp(1, 3)) {
                for s in [-1, 1] {
                    for t in 0..(5 - k) {
                        for z in -1..=1i32 {
                            for dy in 0..=(2 - t.min(4) / 2).max(0) {
                                b.put([s * (10 + t), 1 + k * 3 + t / 2 + dy, z], rim);
                            }
                        }
                    }
                }
            }
            // A raised blade ridge down the top point.
            for y in 8..=14i32 {
                b.put([0, y, 3], rim);
            }
            top = 14;
            dy = 5;
        }
        SigilFamily::Precision => {
            plate(
                &mut b,
                |x, y| circle_sd(x, y, 0.0, 0.0, 11.0),
                metal,
                SLATE,
                rough,
            );
            // Four compass points, and a target ring standing off the face.
            for s in 0..4 {
                let (ux, uy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][s];
                for t in 0..4i32 {
                    let w = 2 - t / 2 + i32::from(t == 0);
                    for q in -w..=w {
                        let (x, y) = (ux * (11 + t) - uy * q, uy * (11 + t) + ux * q);
                        for z in -1..=1i32 {
                            b.put([x, y, z], rim);
                        }
                    }
                }
            }
            for x in -9..=9i32 {
                for y in -9..=9i32 {
                    let d = ((x * x + y * y) as f32).sqrt();
                    if (7.2..8.4).contains(&d) {
                        b.put([x, y, 1], rim);
                        b.put([x, y, 2], rim);
                    }
                }
            }
            top = 14;
            dy = 6;
        }
        SigilFamily::Ruin => {
            let burst = [
                (0.0, 13.0),
                (4.0, 8.0),
                (11.0, 7.0),
                (8.0, 1.0),
                (13.0, -6.0),
                (5.0, -6.0),
                (3.0, -13.0),
                (-2.0, -7.0),
                (-11.0, -9.0),
                (-8.0, -1.0),
                (-13.0, 6.0),
                (-5.0, 7.0),
            ];
            plate(&mut b, |x, y| poly_sd(&burst, x, y), metal, SLATE, true);
            top = 13;
            dy = 6;
        }
        SigilFamily::Swift => {
            plate(
                &mut b,
                |x, y| circle_sd(x, y, 0.0, 0.0, 10.5),
                metal,
                SLATE,
                rough,
            );
            let wing = if gold { WHITE } else { SILVER };
            for s in [-1i32, 1] {
                for k in 0..(2 + i32::from(rank.clamp(1, 3))) {
                    let len = 5 - k / 2;
                    for t in 0..len {
                        let y = 1 + k * 2 + t / 4;
                        for z in -1..=1i32 {
                            b.put([s * (11 + t), y, z], Fill::Ramp(wing));
                            b.put([s * (11 + t), y + 1, z], Fill::Ramp(wing));
                        }
                    }
                }
            }
            top = 11;
            dy = 6;
        }
        SigilFamily::Delve => {
            let rock = [
                (-11.0, 4.0),
                (-7.0, 11.0),
                (3.0, 12.0),
                (11.0, 8.0),
                (12.0, -4.0),
                (6.0, -11.0),
                (-6.0, -11.0),
                (-12.0, -5.0),
            ];
            plate(&mut b, |x, y| poly_sd(&rock, x, y), metal, SLATE, true);
            // Ore crystals pushing out of the rim, more on higher ranks.
            let crystals = [(-9, 8), (9, 9), (-10, -7), (10, -6)];
            for (i, (x, y)) in crystals.iter().enumerate() {
                if (i as u8) < rank.clamp(1, 3) + 1 {
                    for z in 0..=3i32 {
                        b.put([*x, *y, z], crown);
                        b.put([*x + 1, *y, z.min(2)], crown);
                    }
                }
            }
            top = 12;
            dy = 6;
        }
        SigilFamily::Harvest => {
            plate(
                &mut b,
                |x, y| circle_sd(x, y, 0.0, 0.0, 9.5),
                metal,
                SLATE,
                rough,
            );
            // Eight rays, long at the compass points, standing proud like wheat awns.
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let len = if i % 2 == 0 { 4 } else { 3 };
                for t in 0..len {
                    let r = 10.0 + t as f32;
                    let (x, y) = ((r * a.cos()).round() as i32, (r * a.sin()).round() as i32);
                    for z in -1..=1i32 {
                        b.put([x, y, z], rim);
                        if t < 3 {
                            b.put([x + 1, y, z], rim);
                            b.put([x, y + 1, z], rim);
                        }
                    }
                }
            }
            top = 14;
            dy = 6;
        }
        SigilFamily::Grove => {
            let lobes = |x: f32, y: f32| {
                circle_sd(x, y, 5.5, 5.5, 6.5)
                    .min(circle_sd(x, y, -5.5, 5.5, 6.5))
                    .min(circle_sd(x, y, 5.5, -5.5, 6.5))
                    .min(circle_sd(x, y, -5.5, -5.5, 6.5))
                    .min(circle_sd(x, y, 0.0, 0.0, 8.0))
            };
            plate(&mut b, lobes, metal, SLATE, rough);
            // A curled stem at the foot.
            for (x, y) in [(0, -12), (1, -13), (2, -14), (3, -14)] {
                for z in 0..=1i32 {
                    b.put([x, y, z], Fill::Ramp(MOSS_STONE));
                }
            }
            top = 12;
            dy = 6;
        }
        SigilFamily::Arcane => {
            let gem = [
                (0.0, 13.0),
                (10.0, 5.0),
                (10.0, -5.0),
                (0.0, -13.0),
                (-10.0, -5.0),
                (-10.0, 5.0),
            ];
            plate(&mut b, |x, y| poly_sd(&gem, x, y), metal, SLATE, rough);
            for (x, y) in [(-14, 8), (14, 8), (-14, -8), (14, -8)] {
                for z in 0..=1i32 {
                    b.put([x, y, z], crown);
                }
            }
            top = 13;
            dy = 6;
        }
    }
    glyph_relief(&mut b, glyph, dy, colour, true);
    if gold {
        // Four glowing studs on the front of the rim, and a glowing bail.
        for (x, y) in [(-6, 0), (6, 0), (0, 6), (0, -6)] {
            b.put([x, y - 1, 3], Fill::Ramp(GOLD));
        }
    }
    bail(&mut b, 0, top + 1, rim);
    b.finish()
}

/// The Crest: a small emblem in a skill's colour with the skill's glyph, each skill in its own silhouette (a shield,
/// a rock slab, a leaf, a pennant, a scale, a hearth arch). `rank` 1 has a silver trim, 2 gold, 3 gold with a crown.
/// The glyph stands off the front and is carved into the back, like the Sigil's.
pub fn crest(of: talisman::CrestOf, glyph: &[&str; 14], field: Rgb, rank: u8) -> Vec<Piece> {
    use talisman::CrestOf;
    let mut b = Build::default();
    let metal = if rank >= 2 { GOLD } else { SILVER };
    let face = ramp_of(field);
    let rim = Fill::Ramp(metal);
    let top;
    match of {
        CrestOf::Combat => {
            let shield = [
                (-10.0, 10.0),
                (10.0, 10.0),
                (10.0, -1.0),
                (6.0, -7.0),
                (0.0, -12.0),
                (-6.0, -7.0),
                (-10.0, -1.0),
            ];
            plate(&mut b, |x, y| poly_sd(&shield, x, y), metal, face, false);
            // A blade standing out of the top, and a cross-guard.
            for y in 11..=14i32 {
                for z in 0..=1i32 {
                    b.put([0, y, z], Fill::Ramp(SILVER));
                    if y <= 12 {
                        b.put([-1, y, z], Fill::Ramp(SILVER));
                        b.put([1, y, z], Fill::Ramp(SILVER));
                    }
                }
            }
            top = 14;
        }
        CrestOf::Mining => {
            let slab = [
                (-11.0, 4.0),
                (-7.0, 11.0),
                (3.0, 12.0),
                (11.0, 7.0),
                (12.0, -4.0),
                (5.0, -11.0),
                (-6.0, -10.0),
                (-12.0, -4.0),
            ];
            plate(&mut b, |x, y| poly_sd(&slab, x, y), metal, face, true);
            top = 12;
        }
        CrestOf::Foraging => {
            let leaf = [
                (0.0, 13.0),
                (9.0, 6.0),
                (11.0, -2.0),
                (6.0, -9.0),
                (0.0, -12.0),
                (-6.0, -9.0),
                (-11.0, -2.0),
                (-9.0, 6.0),
            ];
            plate(&mut b, |x, y| poly_sd(&leaf, x, y), metal, face, false);
            for y in -14..=-12i32 {
                b.put([0, y, 0], rim);
                b.put([0, y, 1], rim);
            }
            top = 13;
        }
        CrestOf::Farming => {
            let flag = [
                (-11.0, 9.0),
                (11.0, 9.0),
                (11.0, -6.0),
                (0.0, -12.0),
                (-11.0, -6.0),
            ];
            plate(&mut b, |x, y| poly_sd(&flag, x, y), metal, face, false);
            b.cube([-13, 10, -1], [13, 11, 1], rim);
            top = 11;
        }
        CrestOf::Fishing => {
            plate(
                &mut b,
                |x, y| ((x / 10.5).powi(2) + (y / 12.0).powi(2)).sqrt() * 10.5 - 10.5,
                metal,
                face,
                false,
            );
            for x in (-8..=8i32).step_by(4) {
                for y in -15..=-13i32 {
                    for z in 0..=1i32 {
                        b.put([x, y, z], rim);
                    }
                }
            }
            top = 12;
        }
        CrestOf::General => {
            plate(
                &mut b,
                |x, y| {
                    if y > 1.0 {
                        (x * x + (y - 1.0) * (y - 1.0)).sqrt() - 11.0
                    } else {
                        let half = 11.0 - (1.0 - y).max(0.0) * 0.45;
                        (x.abs() - half).max(-12.0 - y)
                    }
                },
                metal,
                face,
                false,
            );
            top = 12;
        }
    }
    let gold_glyph: Rgb = [0xFF, 0xF2, 0xC0];
    glyph_relief(
        &mut b,
        glyph,
        7,
        if rank >= 3 {
            gold_glyph
        } else {
            [0xEE, 0xF2, 0xF8]
        },
        rank >= 3,
    );
    if rank >= 3 {
        for (x, h) in [
            (-7, 3),
            (-6, 2),
            (-4, 1),
            (-2, 2),
            (0, 4),
            (2, 2),
            (4, 1),
            (6, 2),
            (7, 3),
        ] {
            for y in top + 1..top + 1 + h {
                b.put([x, y, 0], Fill::Ramp(GOLD));
                b.put([x, y, 1], Fill::Ramp(GOLD));
            }
        }
        b.put([0, top + 3, 2], Fill::Glow(face[2]));
    }
    b.finish()
}

/// The Hearth family: rank 1 an Ember Shard (a cracked coal on a chain), 2 a Hearth Lantern (an iron cage with the
/// ember inside), 3 an Undying Hearth (a gold lantern with a crowned cap and a tall flame).
pub fn hearth(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    if rank <= 1 {
        for x in -5..=5i32 {
            for y in -6..=4i32 {
                for z in -4..=4i32 {
                    let k = (x as f32 / 5.0).powi(2)
                        + ((y as f32 + 1.0) / 5.5).powi(2)
                        + (z as f32 / 4.0).powi(2);
                    let bump = hash(x, y, z, 11) * 0.35;
                    if k <= 1.0 - bump * 0.5 {
                        let crack = hash(x / 2, y, z / 2, 5) < 0.22
                            || (x + y).rem_euclid(5) == 0 && hash(x, y, z, 9) < 0.6;
                        b.put(
                            [x, y, z],
                            if crack {
                                Fill::Glow(EMBER_GLOW)
                            } else {
                                Fill::Ramp(SLATE)
                            },
                        );
                    }
                }
            }
        }
        // A silver cap and the chain.
        b.cube([-2, 4, -1], [2, 5, 1], Fill::Ramp(SILVER));
        b.chain([0, 8, 0], 3, Fill::Ramp(SILVER));
        return b.finish();
    }
    let metal = if rank >= 3 { GOLD } else { IRON_DARK };
    // Base and lid plates.
    b.cube([-5, -9, -5], [5, -8, 5], Fill::Ramp(metal));
    b.cube([-5, 4, -5], [5, 5, 5], Fill::Ramp(metal));
    // A sloped cap.
    for (i, y) in (6..=8).enumerate() {
        let r = 4 - i as i32;
        b.cube([-r, y, -r], [r, y, r], Fill::Ramp(metal));
    }
    // Four corner posts and a bar across the middle of each face.
    for (x, z) in [(-5, -5), (5, -5), (-5, 5), (5, 5)] {
        b.cube([x, -7, z], [x, 3, z], Fill::Ramp(metal));
    }
    {
        let y = -2;
        b.cube([-5, y, -5], [5, y, -5], Fill::Ramp(metal));
        b.cube([-5, y, 5], [5, y, 5], Fill::Ramp(metal));
        b.cube([-5, y, -5], [-5, y, 5], Fill::Ramp(metal));
        b.cube([5, y, -5], [5, y, 5], Fill::Ramp(metal));
    }
    // The ember and its flame.
    b.blob([0.0, -5.0, 0.0], [2.6, 2.0, 2.6], Fill::Glow(EMBER_GLOW));
    let flame_top = if rank >= 3 { 3 } else { 1 };
    for y in -3..=flame_top {
        let r = if y < 0 { 1 } else { 0 };
        b.cube([-r, y, -r], [r, y, r], Fill::Glow(FLAME_GLOW));
    }
    bail(&mut b, 0, 9, Fill::Ramp(metal));
    if rank >= 3 {
        // A crown of points round the cap and a ruby on top.
        for (x, z) in [
            (-5, -5),
            (5, -5),
            (-5, 5),
            (5, 5),
            (0, -5),
            (0, 5),
            (-5, 0),
            (5, 0),
        ] {
            b.put([x, 6, z], Fill::Ramp(GOLD));
        }
        b.cube([-1, -10, -1], [1, -10, 1], Fill::Ramp(GOLD));
        b.put([0, 9, 0], Fill::Glow([0xFF, 0x55, 0x55]));
    }
    b.finish()
}

/// The Cairn family: stacked stones, the Orvale mark. Rank 1 three stones, 2 four with moss, 3 five with a glowing
/// ward band round the middle stone.
pub fn cairn(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let stones: &[([f32; 3], [f32; 3], Ramp)] = match rank {
        0 | 1 => &[
            ([0.0, -6.0, 0.0], [7.0, 2.6, 5.5], STONE),
            ([0.6, -1.4, 0.3], [5.2, 2.2, 4.2], SAND_STONE),
            ([-0.4, 2.8, 0.0], [3.4, 2.0, 3.0], STONE),
        ],
        2 => &[
            ([0.0, -8.0, 0.0], [7.5, 2.6, 6.0], STONE),
            ([0.8, -3.4, 0.3], [6.0, 2.2, 4.6], MOSS_STONE),
            ([-0.6, 0.8, 0.0], [4.4, 2.0, 3.6], SAND_STONE),
            ([0.3, 4.4, 0.2], [2.8, 1.7, 2.4], STONE),
        ],
        _ => &[
            ([0.0, -9.0, 0.0], [8.0, 2.4, 6.0], SLATE),
            ([0.8, -4.8, 0.3], [6.4, 2.2, 5.0], STONE),
            ([-0.6, -0.6, 0.0], [5.2, 2.1, 4.2], MOSS_STONE),
            ([0.4, 3.4, 0.2], [3.8, 1.8, 3.2], STONE),
            ([-0.2, 6.6, 0.0], [2.2, 1.5, 2.0], SAND_STONE),
        ],
    };
    for (i, &(c, r, ramp)) in stones.iter().enumerate() {
        b.blob(c, r, Fill::Ramp(ramp));
        // Chip a few cells off each stone so it reads as rough.
        let keys: Vec<[i32; 3]> = b.v.keys().copied().collect();
        for at in keys {
            let k = [0, 1, 2]
                .iter()
                .map(|&j| ((at[j] as f32 - c[j]) / r[j]).powi(2))
                .sum::<f32>();
            if k > 0.75 && k <= 1.0 && hash(at[0], at[1], at[2], 40 + i as u32) < 0.18 {
                b.cut(at);
            }
        }
        if rank >= 2 && ramp == MOSS_STONE {
            for x in -6..=6i32 {
                for z in -5..=5i32 {
                    let y = (c[1] + r[1] * 0.75).round() as i32;
                    if b.v.contains_key(&[x, y, z])
                        && !b.v.contains_key(&[x, y + 1, z])
                        && hash(x, y, z, 7) < 0.5
                    {
                        b.put([x, y, z], Fill::Ramp(LEAF));
                    }
                }
            }
        }
    }
    if rank >= 3 {
        // The ward band: a glowing ring round the middle stone.
        let y = -1;
        for x in -7..=7i32 {
            for z in -6..=6i32 {
                if b.v.contains_key(&[x, y, z])
                    && (!b.v.contains_key(&[x, y, z + 1])
                        || !b.v.contains_key(&[x + 1, y, z])
                        || !b.v.contains_key(&[x - 1, y, z])
                        || !b.v.contains_key(&[x, y, z - 1]))
                    && (x + z).rem_euclid(3) != 0
                {
                    b.put([x, y, z], Fill::Glow([0x55, 0xFF, 0x55]));
                }
            }
        }
    }
    b.finish()
}

/// One fang: a tapering, curving tooth hanging from `(x, top)`, `len` voxels long.
fn fang_at(b: &mut Build, x: f32, top: f32, len: f32, width: f32, ramp: Ramp) {
    let steps = (len * 2.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let r = width * (1.0 - t * 0.85);
        // Curves to the right as it goes down.
        let cx = x + (t * t) * len * 0.35;
        let cy = top - t * len;
        b.blob([cx, cy, 0.0], [r, 0.8, r * 0.8], Fill::Ramp(ramp));
    }
}

/// The Fang family: rank 1 a Wolf Fang on a cord loop, 2 a Fang Necklace of three, 3 a Moon Fang (a silver-capped
/// fang with a glowing crescent).
pub fn fang(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    match rank {
        0 | 1 => {
            fang_at(&mut b, 0.0, 4.0, 13.0, 2.6, BONE);
            b.cube([-3, 4, -2], [3, 5, 2], Fill::Ramp(CORD));
            b.ring_xy([0.0, 9.0], 4.0, 1.2, 0..=0, Fill::Ramp(CORD));
        }
        2 => {
            // A sagging cord with three fangs, the middle one longest.
            for x in -11..=11i32 {
                let y = (8.0 - (1.0 - (x as f32 / 11.0).powi(2)) * 4.0).round() as i32;
                b.put([x, y, 0], Fill::Ramp(CORD));
                b.put([x, y + 1, 0], Fill::Ramp(CORD));
                if x % 4 == 0 {
                    b.put([x, y, 1], Fill::Ramp(GOLD));
                    b.put([x, y, -1], Fill::Ramp(GOLD));
                }
            }
            fang_at(&mut b, -6.0, 4.0, 9.0, 1.8, BONE);
            fang_at(&mut b, 0.0, 3.0, 13.0, 2.4, BONE);
            fang_at(&mut b, 6.0, 4.0, 9.0, 1.8, BONE);
        }
        _ => {
            fang_at(&mut b, 0.0, 4.0, 14.0, 2.8, BONE);
            b.cube([-3, 3, -3], [3, 6, 3], Fill::Ramp(SILVER));
            for x in [-3, 3] {
                b.put([x, 5, 0], Fill::Glow([0x8A, 0xE8, 0xFF]));
            }
            bail(&mut b, 0, 7, Fill::Ramp(SILVER));
            // A crescent moon beside the fang.
            for x in -11..=-3i32 {
                for y in -6..=4i32 {
                    let (fx, fy) = (x as f32 + 7.0, y as f32 + 1.0);
                    let a = fx * fx + fy * fy <= 25.0;
                    let c = (fx - 2.2).powi(2) + (fy + 0.6).powi(2) <= 18.0;
                    if a && !c {
                        b.put([x, y, 0], Fill::Glow([0xD0, 0xF0, 0xFF]));
                        b.put([x, y, 1], Fill::Glow([0xD0, 0xF0, 0xFF]));
                    }
                }
            }
        }
    }
    b.finish()
}

/// The Stag Charm: a pair of antlers (a beam with three tines each) standing on a bone burr, hung from a cord loop.
pub fn antler() -> Vec<Piece> {
    let mut b = Build::default();
    for s in [-1.0f32, 1.0] {
        // The main beam sweeps up and out, then back in at the top.
        for i in 0..=26 {
            let t = i as f32 / 26.0;
            let x = s * (2.5 + 8.0 * t - 3.0 * t * t * t);
            let y = -7.0 + 17.0 * t;
            b.blob(
                [x, y, 0.0],
                [1.6 - t * 0.6, 1.0, 1.4 - t * 0.5],
                Fill::Ramp(BONE),
            );
        }
        // Three tines leave the beam and point up.
        for (t0, len) in [(0.25f32, 6.0f32), (0.5, 7.0), (0.75, 5.0)] {
            let bx = s * (2.5 + 8.0 * t0 - 3.0 * t0 * t0 * t0);
            let by = -7.0 + 17.0 * t0;
            for k in 0..=(len as i32 * 2) {
                let u = k as f32 / (len * 2.0);
                b.blob(
                    [bx - s * 1.2 * u * len * 0.3, by + u * len, 0.0],
                    [1.0 - u * 0.3, 0.9, 0.9 - u * 0.3],
                    Fill::Ramp(BONE),
                );
            }
        }
    }
    // The burr both beams grow from, and the cord loop to hang it by.
    b.cube([-4, -10, -2], [4, -7, 2], Fill::Ramp(BARK));
    b.cube([-2, -8, -2], [2, -7, 2], Fill::Ramp(WOOD));
    b.ring_xy([0.0, 15.0], 3.5, 1.2, 0..=0, Fill::Ramp(CORD));
    b.cube([-1, 10, 0], [1, 12, 0], Fill::Ramp(CORD));
    b.finish()
}

/// The Fox Tail Charm: a brush that swells in the middle and tapers to a white tip, bound with a cord at the root.
pub fn tail() -> Vec<Piece> {
    let mut b = Build::default();
    for i in 0..=44 {
        let t = i as f32 / 44.0;
        let x = -5.0 + 11.0 * t + 2.5 * (t * 3.1).sin();
        let y = -11.0 + 22.0 * t;
        let r = 1.8 + 3.6 * (t.powf(0.7) * std::f32::consts::PI).sin();
        let ramp = if t > 0.8 { WHITE } else { COPPER };
        b.blob([x, y, 0.0], [r, 1.3, r * 0.85], Fill::Ramp(ramp));
    }
    // The cord binding at the root and the loop above it.
    b.cube([-8, -12, -3], [-3, -10, 3], Fill::Ramp(CORD));
    b.ring_xy([-6.0, -8.0], 3.0, 1.2, 0..=0, Fill::Ramp(CORD));
    b.finish()
}

/// The Geode family: a stone split open, lined with crystals. Rank 1 amethyst, 2 a bigger one with a silver band, 3
/// a Heart Geode with a gold band and a glowing core.
pub fn geode(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let r = if rank <= 1 { 7.5 } else { 9.0 };
    let n = r as i32 + 1;
    for x in -n..=n {
        for y in -n..=n {
            for z in -n..=1i32 {
                let d = ((x * x + y * y + z * z) as f32).sqrt();
                if d > r - hash(x, y, z, 2) * 0.8 {
                    continue;
                }
                let shell = d > r - 2.2;
                if z == 1 && !shell {
                    continue;
                }
                if shell {
                    b.put(
                        [x, y, z],
                        Fill::Ramp(if hash(x, y, z, 8) < 0.3 { SLATE } else { STONE }),
                    );
                } else if z >= -1 || d > r - 3.6 {
                    // The cut face and the lining just behind it: crystal points.
                    let core = rank >= 3 && d < 2.6;
                    let spark = hash(x, y, z, 21) < 0.12;
                    b.put(
                        [x, y, z],
                        if core || spark {
                            Fill::Glow(if core {
                                [0xFF, 0x7A, 0xE6]
                            } else {
                                AMETHYST[3]
                            })
                        } else {
                            Fill::Ramp(AMETHYST)
                        },
                    );
                }
            }
        }
    }
    // Crystal points standing proud of the cut face.
    for x in -n..=n {
        for y in -n..=n {
            let d = ((x * x + y * y) as f32).sqrt();
            if d < r - 3.0 && hash(x, y, 0, 33) < 0.22 {
                b.put([x, y, 2], Fill::Ramp(AMETHYST));
            }
        }
    }
    if rank >= 2 {
        let band = if rank >= 3 { GOLD } else { SILVER };
        b.ring_xy([0.0, 0.0], r + 0.4, 1.4, 0..=1, Fill::Ramp(band));
    }
    b.finish()
}

/// The Delver's Pick: a little pickaxe pendant. Rank 1 copper, 2 silver with a gem, 3 gold with a glowing edge.
pub fn pick(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let metal = match rank {
        0 | 1 => COPPER,
        2 => SILVER,
        _ => GOLD,
    };
    let head = [
        "....MMMMMMMMM....",
        "..MMMMMMMMMMMMM..",
        ".MMMM..MHM..MMMM.",
        "MMM....MHM....MMM",
        "MM.....MHM.....MM",
        "M.......H.......M",
    ];
    b.pattern(&head, -8, 4, -1..=1, |c| match c {
        b'M' => Some(Fill::Ramp(metal)),
        b'H' => Some(Fill::Ramp(WOOD)),
        _ => None,
    });
    for y in -11..=-2i32 {
        b.put([0, y, 0], Fill::Ramp(WOOD));
        b.put([0, y, -1], Fill::Ramp(BARK));
        if y % 3 == 0 {
            b.put([0, y, 1], Fill::Ramp(CORD));
        }
    }
    bail(&mut b, 0, 5, Fill::Ramp(metal));
    if rank >= 2 {
        for z in [-2, 2] {
            b.put([0, 2, z], Fill::Glow([0xFF, 0xAA, 0x00]));
            b.put([0, 3, z], Fill::Glow([0xFF, 0xAA, 0x00]));
        }
    }
    if rank >= 3 {
        for (x, y) in [(-8, -1), (8, -1), (-8, 0), (8, 0), (-7, -1), (7, -1)] {
            b.put([x, y, 0], Fill::Glow([0xFF, 0xE0, 0x7A]));
        }
    }
    b.finish()
}

/// The Acorn family: rank 1 an acorn, 2 an oak-leaf acorn, 3 an Elder Seed (gold cap, glowing seam).
pub fn acorn(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    b.blob([0.0, -3.0, 0.0], [5.0, 6.5, 5.0], Fill::Ramp(WOOD));
    // A point at the foot.
    b.cube([0, -10, 0], [0, -9, 0], Fill::Ramp(WOOD));
    let cap = if rank >= 3 { GOLD } else { BARK };
    for x in -6..=6i32 {
        for y in 0..=5i32 {
            for z in -6..=6i32 {
                let k = (x as f32 / 6.2).powi(2)
                    + ((y as f32 - 0.5) / 4.6).powi(2)
                    + (z as f32 / 6.2).powi(2);
                if k <= 1.0 && y >= 1 {
                    let check = (x + y + z).rem_euclid(2) == 0;
                    let tone = if check {
                        cap
                    } else {
                        [cap[0], cap[0], cap[1], cap[2]]
                    };
                    b.put([x, y, z], Fill::Ramp(tone));
                }
            }
        }
    }
    b.cube([0, 6, 0], [0, 8, 0], Fill::Ramp(BARK));
    b.put([1, 8, 0], Fill::Ramp(BARK));
    if rank >= 2 {
        // An oak leaf off the stem.
        let leaf = [
            "..LL.....",
            ".LLLL.LL.",
            "LLLLLLLLL",
            ".LLLLLLL.",
            "..LL.LL..",
        ];
        b.pattern(&leaf, 1, 11, 0..=0, |c| {
            (c == b'L').then_some(Fill::Ramp(LEAF))
        });
    }
    if rank >= 3 {
        for x in -6..=6i32 {
            for z in -6..=6i32 {
                if b.v.contains_key(&[x, -3, z]) && !b.v.contains_key(&[x, -3, z + 1])
                    || b.v.contains_key(&[x, -3, z]) && !b.v.contains_key(&[x + 1, -3, z])
                {
                    b.put([x, -3, z], Fill::Glow([0x55, 0xFF, 0x7A]));
                }
            }
        }
    }
    b.finish()
}

/// The Sheaf family: wheat stalks bound with twine. Rank 1 straw twine, 2 a red ribbon, 3 a Golden Sheaf with glowing
/// grain.
pub fn sheaf(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let grain = if rank >= 3 { GOLD } else { WHEAT };
    for i in 0..13 {
        let a = i as f32 / 13.0 * std::f32::consts::TAU;
        let (sx, sz) = (a.cos() * 2.2, a.sin() * 2.2);
        let lean = (i as f32 - 6.0) / 6.0;
        for y in -11..=6i32 {
            // Straight through the tie, fanning out above and below it.
            let t = (y as f32 + 2.0) / 8.0;
            let x = sx * (1.0 + t.abs() * 1.4) + lean * t.max(0.0) * 4.0;
            let z = sz * (1.0 + t.abs() * 1.0);
            b.put([x.round() as i32, y, z.round() as i32], Fill::Ramp(STRAW));
        }
        // The grain head on top.
        let t = 1.0;
        let hx = (sx * (1.0 + t * 1.4) + lean * 4.0).round() as i32;
        let hz = (sz * 2.0).round() as i32;
        for y in 7..=11i32 {
            b.put([hx, y, hz], Fill::Ramp(grain));
            if y % 2 == 0 {
                b.put([hx - 1, y, hz], Fill::Ramp(grain));
                b.put([hx + 1, y, hz], Fill::Ramp(grain));
            }
        }
        if rank >= 3 && i % 3 == 0 {
            b.put([hx, 12, hz], Fill::Glow([0xFF, 0xFF, 0x8A]));
        }
    }
    let tie = match rank {
        0 | 1 => CORD,
        2 => RED,
        _ => RED,
    };
    for y in [-3, -2] {
        b.ring_xz([0.0, 0.0], y, 3.6, 1.4, Fill::Ramp(tie));
    }
    if rank >= 2 {
        // A bow at the front.
        b.pattern(&["RR.RR", "RRRRR", ".R.R.", "R...R"], -2, -1, 3..=3, |c| {
            (c == b'R').then_some(Fill::Ramp(tie))
        });
    }
    b.finish()
}

/// The Bobber: a fishing float, red over white, with a quill on top.
pub fn bobber(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let top = if rank >= 2 { GOLD } else { RED };
    for x in -6..=6i32 {
        for y in -6..=6i32 {
            for z in -6..=6i32 {
                if x * x + y * y + z * z <= 30 {
                    b.put([x, y, z], Fill::Ramp(if y >= 0 { top } else { WHITE }));
                }
            }
        }
    }
    b.ring_xz(
        [0.0, 0.0],
        0,
        5.8,
        1.2,
        Fill::Ramp(if rank >= 2 { SKY } else { BARK }),
    );
    for y in 6..=11i32 {
        b.put([0, y, 0], Fill::Ramp(WHITE));
    }
    b.put([0, 12, 0], Fill::Ramp(top));
    for y in -9..=-6i32 {
        b.put([0, y, 0], Fill::Ramp(BARK));
    }
    b.ring_xy([0.0, -10.0], 1.6, 1.0, 0..=0, Fill::Ramp(SILVER));
    if rank >= 2 {
        b.put([0, 12, 0], Fill::Glow([0x55, 0xFF, 0xFF]));
    }
    b.finish()
}

/// The Tidal Pearl: an open scallop shell holding a glowing pearl.
pub fn pearl(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    // Lower shell: a fan of ridges lying back, a hinge at the foot.
    for x in -9..=9i32 {
        for y in -8..=2i32 {
            let (fx, fy) = (x as f32, y as f32 + 8.0);
            let d = (fx * fx + fy * fy).sqrt();
            if d > 10.0 || fy < 0.0 {
                continue;
            }
            let ang = fx.atan2(fy);
            let ridge = ((ang * 9.0).sin() > 0.3) as i32;
            for z in -2..=-1 + ridge {
                b.put([x, y, z], Fill::Ramp(SHELL));
            }
        }
    }
    // Upper shell, tipped back and up.
    for x in -9..=9i32 {
        for y in 0..=10i32 {
            let (fx, fy) = (x as f32, y as f32);
            if (fx * fx + (fy - 0.0).powi(2)).sqrt() > 10.0 {
                continue;
            }
            let z = -3 - y / 3;
            let ang = fx.atan2(fy + 1.0);
            let ridge = (ang * 9.0).sin() > 0.3;
            b.put([x, y, z], Fill::Ramp(SHELL));
            if ridge {
                b.put([x, y, z - 1], Fill::Ramp(SHELL));
            }
        }
    }
    b.cube([-2, -9, -3], [2, -8, -1], Fill::Ramp(SHELL));
    let pearl = if rank >= 2 {
        [0xF0, 0x9A, 0xFF]
    } else {
        [0xF4, 0xF4, 0xFF]
    };
    b.blob(
        [0.0, -1.0, 2.0],
        [3.2, 3.2, 3.2],
        Fill::Ramp(ramp_of(pearl)),
    );
    b.put([-1, 1, 4], Fill::Glow([0xFF, 0xFF, 0xFF]));
    b.put([0, 1, 5], Fill::Glow([0xFF, 0xFF, 0xFF]));
    if rank >= 2 {
        b.blob([0.0, -1.0, 2.0], [1.4, 1.4, 1.4], Fill::Glow(pearl));
    }
    b.finish()
}

/// The Feather family: rank 1 a Swift Feather, 2 a Wind Plume (sky blue, silver quill), 3 a Gale Wing (three
/// glowing plumes fanned on a gold clasp).
pub fn feather(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let one = |b: &mut Build, x0: i32, lean: f32, len: i32, vane: Ramp, shaft: Fill| {
        for i in 0..len {
            let t = i as f32 / len as f32;
            let x = x0 as f32 + lean * t * t * len as f32;
            let y = -len / 2 + i;
            let cx = x.round() as i32;
            b.put([cx, y, 0], shaft);
            b.put([cx, y, 1], shaft);
            // Vanes: widest a third of the way up, notched here and there.
            let w = ((t * std::f32::consts::PI).sin() * 4.2 * (1.0 - t * 0.3)).round() as i32;
            for dx in 1..=w {
                if hash(cx, y, dx, 4) < 0.08 && dx == w {
                    continue;
                }
                let lift = dx / 3;
                for z in 0..=i32::from(dx < w) {
                    b.put([cx - dx, y - lift, z], Fill::Ramp(vane));
                    b.put([cx + dx, y - lift, z], Fill::Ramp(vane));
                }
            }
        }
    };
    match rank {
        0 | 1 => one(&mut b, 0, 0.18, 22, WHITE, Fill::Ramp(BONE)),
        2 => one(&mut b, 0, 0.18, 22, SKY, Fill::Ramp(SILVER)),
        _ => {
            one(&mut b, -6, -0.35, 18, SKY, Fill::Glow([0xC0, 0xFF, 0xFF]));
            one(&mut b, 6, 0.35, 18, SKY, Fill::Glow([0xC0, 0xFF, 0xFF]));
            one(&mut b, 0, 0.0, 22, WHITE, Fill::Glow([0xFF, 0xFF, 0xFF]));
            b.blob([0.0, -11.0, 0.0], [3.0, 2.0, 2.0], Fill::Ramp(GOLD));
            b.put([0, -11, 2], Fill::Glow([0x55, 0xFF, 0xFF]));
        }
    }
    b.finish()
}

/// The Lucky Die: a rounded die. Rank 1 bone with dark pips, 2 a Gilded Die with glowing blue pips.
pub fn die(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let body = if rank >= 2 { GOLD } else { BONE };
    let n: i32 = 5;
    for x in -n..=n {
        for y in -n..=n {
            for z in -n..=n {
                let edges = (x.abs() == n) as i32 + (y.abs() == n) as i32 + (z.abs() == n) as i32;
                if edges >= 2 {
                    continue;
                }
                b.put([x, y, z], Fill::Ramp(body));
            }
        }
    }
    let pip = if rank >= 2 {
        Fill::Glow([0x55, 0x55, 0xFF])
    } else {
        Fill::Flat([0x3A, 0x30, 0x4C])
    };
    // Front five, top one, right three (in pairs of voxels).
    let fives = [(-3, 3), (3, 3), (0, 0), (-3, -3), (3, -3)];
    for (a, c) in fives {
        for (da, dc) in [(0, 0), (1, 0), (0, -1), (1, -1)] {
            b.put([a + da, c + dc, n], pip);
        }
    }
    for (da, dc) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        b.put([da, n, dc], pip);
    }
    for (a, c) in [(3, -3), (0, 0), (-3, 3)] {
        for (da, dc) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            b.put([n, a + da, c + dc], pip);
        }
    }
    b.finish()
}

/// The Compass: a round case with a needle, red end north. Rank 1 is copper, 2 silver with glowing bearings, 3 gold with a
/// glowing star at the pivot.
pub fn compass(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let metal = match rank {
        0 | 1 => COPPER,
        2 => SILVER,
        _ => GOLD,
    };
    for x in -10..=10i32 {
        for y in -10..=10i32 {
            let d = ((x * x + y * y) as f32).sqrt();
            if d > 10.0 {
                continue;
            }
            if d > 8.2 {
                for z in -2..=2i32 {
                    b.put([x, y, z], Fill::Ramp(metal));
                }
            } else {
                for z in -1..=0i32 {
                    b.put([x, y, z], Fill::Ramp(SLATE));
                }
            }
        }
    }
    // Bearings at the four points, raised off the face.
    for (x, y) in [(0, 7), (0, -7), (7, 0), (-7, 0)] {
        let f = if rank >= 2 {
            Fill::Glow([0xFF, 0xE0, 0x90])
        } else {
            Fill::Ramp(BONE)
        };
        b.put([x, y, 1], f);
        b.put([x, y, 2], f);
    }
    // The needle: red north-east half, pale south-west half, standing off the face.
    for t in 1..=6i32 {
        for z in 1..=2i32 {
            b.put([t, t, z], Fill::Flat([0xD8, 0x40, 0x3C]));
            b.put([t - 1, t, z], Fill::Flat([0xD8, 0x40, 0x3C]));
            b.put([-t, -t, z], Fill::Ramp(BONE));
            b.put([-t + 1, -t, z], Fill::Ramp(BONE));
        }
    }
    let pivot = if rank >= 3 {
        Fill::Glow([0xFF, 0xF2, 0xC0])
    } else {
        Fill::Ramp(GOLD)
    };
    b.cube([-1, -1, 1], [0, 0, 3], pivot);
    bail(&mut b, 0, 11, Fill::Ramp(metal));
    b.finish()
}

/// The Warding Bell: a flared bell with a clapper. Rank 1 is copper, 2 silver, 3 gold with a glowing clapper and a
/// glowing ring round the lip.
pub fn bell(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let metal = match rank {
        0 | 1 => COPPER,
        2 => SILVER,
        _ => GOLD,
    };
    for y in -8..=7i32 {
        let t = (y + 8) as f32 / 15.0;
        let r = 3.2 + 5.0 * (1.0 - t).powf(1.9);
        for x in -9..=9i32 {
            for z in -9..=9i32 {
                let d = ((x * x + z * z) as f32).sqrt();
                let shell = d <= r && (d > r - 2.0 || y >= 6);
                if shell {
                    let lip = y <= -7;
                    b.put([x, y, z], Fill::Ramp(if lip { GOLD } else { metal }));
                }
            }
        }
    }
    if rank >= 3 {
        b.ring_xz([0.0, 0.0], -7, 8.6, 1.0, Fill::Glow([0xFF, 0xE0, 0x90]));
    }
    // The clapper hangs inside, its tip just below the lip.
    for y in -9..=-4i32 {
        b.put([0, y, 0], Fill::Ramp(IRON_DARK));
    }
    b.cube(
        [-1, -10, -1],
        [0, -9, 0],
        if rank >= 3 {
            Fill::Glow([0xFF, 0xE0, 0x90])
        } else {
            Fill::Ramp(IRON_DARK)
        },
    );
    bail(&mut b, 0, 8, Fill::Ramp(metal));
    b.finish()
}

/// The War Horn: a curved horn of bone, wide at the mouth. Rank 2 adds a silver band, 3 gold bands and a glowing tip.
pub fn horn(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let band = if rank >= 3 { GOLD } else { SILVER };
    let steps = 40;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        // A quarter arc from the tip (lower left) up to the mouth (upper right).
        let a = t * std::f32::consts::FRAC_PI_2;
        let (cx, cy) = (-9.0 + 18.0 * a.sin(), -9.0 + 15.0 * (1.0 - a.cos()));
        let r = 1.3 + 3.6 * t.powf(1.5);
        let n = r.ceil() as i32 + 1;
        for dx in -n..=n {
            for dy in -n..=n {
                for z in -n..=n {
                    let d = ((dx * dx + dy * dy + z * z) as f32).sqrt();
                    // The last few steps are a hollow cup: the mouth is open.
                    if d <= r && !(i >= 35 && d < r - 1.3) {
                        let at = [cx as i32 + dx, cy as i32 + dy, z];
                        let banded = (rank >= 2 && (i == 30 || (rank >= 3 && i == 20)))
                            || (rank >= 2 && i >= 38);
                        b.put(at, Fill::Ramp(if banded { band } else { BONE }));
                    }
                }
            }
        }
    }
    if rank >= 3 {
        b.put([-9, -9, 0], Fill::Glow([0xFF, 0xE0, 0x90]));
        b.put([-8, -9, 0], Fill::Glow([0xFF, 0xE0, 0x90]));
    }
    // A cord loop at the tip for hanging.
    bail(&mut b, -10, -8, Fill::Ramp(CORD));
    b.finish()
}

/// The Skep: a straw beehive in coiled layers with a dark doorway. Rank 2 has a honey drip, 3 glowing honey and a
/// golden ring round the base.
pub fn skep(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    for y in -7..=7i32 {
        let t = (y + 7) as f32 / 14.0;
        let r = 8.0 * (1.0 - t.powf(2.4)).max(0.0).sqrt() + 0.8;
        for x in -9..=9i32 {
            for z in -9..=9i32 {
                let d = ((x * x + z * z) as f32).sqrt();
                if d <= r && (d > r - 2.2 || y == 7) {
                    b.put(
                        [x, y, z],
                        Fill::Ramp(if y.rem_euclid(3) == 0 { WHEAT } else { STRAW }),
                    );
                }
            }
        }
    }
    // The doorway, a dark arch on the front.
    for (x, y) in [
        (-1, -5),
        (0, -5),
        (1, -5),
        (-1, -4),
        (0, -4),
        (1, -4),
        (0, -3),
    ] {
        b.put([x, y, 8], Fill::Flat([0x2A, 0x24, 0x48]));
        b.put([x, y, 7], Fill::Flat([0x2A, 0x24, 0x48]));
    }
    if rank >= 2 {
        let honey = if rank >= 3 {
            Fill::Glow([0xFF, 0xC8, 0x5A])
        } else {
            Fill::Flat([0xE0, 0xA0, 0x30])
        };
        for (x, y) in [(-4, -2), (-4, -3), (3, -1), (3, -2), (3, -3), (-1, 1)] {
            b.put([x, y, 8], honey);
        }
    }
    if rank >= 3 {
        b.ring_xz([0.0, 0.0], -8, 8.0, 1.0, Fill::Ramp(GOLD));
    }
    bail(&mut b, 0, 8, Fill::Ramp(CORD));
    b.finish()
}

/// The Pine Cone: overlapping scales round a rounded cone, bark brown. Rank 2 has a green sprig on top, rank 3 golden
/// scale tips and a glowing seed in the crown.
pub fn cone(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    for y in -9..=8i32 {
        let t = (y + 9) as f32 / 17.0;
        // Widest a third of the way up, tapering to a point at the top and a blunt base.
        let r = 6.4
            * (1.0 - ((t - 0.35) / 0.65).powi(2).min(1.0))
                .max(0.0)
                .sqrt()
                .max(0.25);
        for x in -7..=7i32 {
            for z in -7..=7i32 {
                let d = ((x * x + z * z) as f32).sqrt();
                if d > r {
                    continue;
                }
                // Scale rows: every other ring sits a little proud.
                let row = y.rem_euclid(3);
                let proud = d > r - 1.4 && row == 0;
                let tip = rank >= 3 && proud && hash(x, y, z, 7) < 0.5;
                let f = if tip {
                    Fill::Ramp(GOLD)
                } else if proud {
                    Fill::Ramp(WOOD)
                } else {
                    Fill::Ramp(BARK)
                };
                if d > r - 2.2 || y >= 7 {
                    b.put([x, y, z], f);
                }
            }
        }
    }
    if rank >= 2 {
        for (x, y, z) in [(0, 9, 0), (1, 10, 0), (2, 10, 0), (-1, 10, 1), (-2, 11, 1)] {
            b.put([x, y, z], Fill::Ramp(LEAF));
        }
    }
    if rank >= 3 {
        b.put([0, 8, 0], Fill::Glow([0xFF, 0xE0, 0x90]));
        b.put([0, 7, 1], Fill::Glow([0xFF, 0xE0, 0x90]));
    }
    b.finish()
}

/// The Hammer Charm: a stout head on a short haft. Rank 1 is iron, 2 silver banded, 3 gold with a glowing gem set in
/// the face.
pub fn hammer(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let head = match rank {
        0 | 1 => IRON_DARK,
        2 => SILVER,
        _ => GOLD,
    };
    // The haft, wrapped near the grip.
    for y in -11..=6i32 {
        for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let wrap = y < -5 && y.rem_euclid(2) == 0;
            b.put([x, y, z], Fill::Ramp(if wrap { CORD } else { WOOD }));
        }
    }
    // The head: a block with chamfered corners, striking faces left and right.
    for x in -8..=9i32 {
        for y in 4..=11i32 {
            for z in -3..=4i32 {
                let corner = (x == -8 || x == 9) as i32
                    + (y == 4 || y == 11) as i32
                    + (z == -3 || z == 4) as i32;
                if corner >= 2 {
                    continue;
                }
                b.put([x, y, z], Fill::Ramp(head));
            }
        }
    }
    if rank >= 2 {
        for y in 4..=11i32 {
            for z in -3..=4i32 {
                if (y + z) % 2 == 0 {
                    continue;
                }
                b.put(
                    [-4, y, z],
                    Fill::Ramp(if rank >= 3 { SILVER } else { GOLD }),
                );
                b.put([5, y, z], Fill::Ramp(if rank >= 3 { SILVER } else { GOLD }));
            }
        }
    }
    if rank >= 3 {
        for (x, y) in [(0, 7), (1, 7), (0, 8), (1, 8)] {
            b.put([x, y, 5], Fill::Glow([0x7A, 0xD8, 0xFF]));
        }
    }
    bail(&mut b, 0, -13, Fill::Ramp(CORD));
    b.finish()
}

/// The Lure: a painted fish with a tail fin, a glass eye and a hook. Rank 1 is red and white, 2 silver striped, 3 gold
/// with a glowing eye.
pub fn lure(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let back = match rank {
        0 | 1 => RED,
        2 => SILVER,
        _ => GOLD,
    };
    for x in -9..=8i32 {
        let t = (x + 9) as f32 / 17.0;
        // A fish: deep at the shoulder, narrowing to the tail.
        let h = 4.2 * (1.0 - ((t - 0.35) / 0.65).powi(2).min(1.0)).max(0.0).sqrt();
        let hz = (h * 0.75).max(0.5);
        for y in -5..=5i32 {
            for z in -4..=4i32 {
                if (y as f32 / h.max(0.5)).powi(2) + (z as f32 / hz).powi(2) <= 1.0 {
                    let belly = y < 0;
                    let stripe = rank >= 2 && x.rem_euclid(4) == 0;
                    b.put(
                        [x, y, z],
                        Fill::Ramp(if stripe {
                            GOLD
                        } else if belly {
                            WHITE
                        } else {
                            back
                        }),
                    );
                }
            }
        }
    }
    // The tail fin, two blades.
    for t in 0..4i32 {
        for z in -1..=1i32 {
            b.put([-10 - t, 3 + t, z], Fill::Ramp(back));
            b.put([-10 - t, -3 - t, z], Fill::Ramp(back));
            b.put([-10 - t, t / 2, z], Fill::Ramp(back));
        }
    }
    // The eye, on both sides.
    let eye = if rank >= 3 {
        Fill::Glow([0xFF, 0xF2, 0xC0])
    } else {
        Fill::Flat([0x2A, 0x24, 0x48])
    };
    for z in [-3, 3] {
        b.put([5, 1, z], eye);
        b.put([5, 2, z], eye);
    }
    // The hook under the belly.
    for y in -9..=-6i32 {
        b.put([0, y, 0], Fill::Ramp(SILVER));
    }
    for (x, y) in [(1, -9), (2, -9), (3, -8), (3, -7)] {
        b.put([x, y, 0], Fill::Ramp(SILVER));
    }
    bail(&mut b, 4, 3, Fill::Ramp(SILVER));
    b.finish()
}

/// The Seer's Eye: a glass orb with a glowing iris, held in gold claws on a short stem. Rank 2 adds a ring of
/// stars.
pub fn eye(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    b.blob([0.0, 2.0, 0.0], [5.6, 5.6, 5.6], Fill::Ramp(WHITE));
    b.blob(
        [0.0, 2.0, 4.6],
        [3.0, 3.0, 1.2],
        Fill::Glow([0x55, 0xFF, 0xFF]),
    );
    b.cube([-1, 1, 6], [0, 3, 6], Fill::Flat([0x2A, 0x24, 0x48]));
    // Four claws round the orb's lower half.
    for (x, z) in [(-5, 0), (5, 0), (0, -5), (0, 5)] {
        for y in -4..=1i32 {
            let k = (y + 4) as f32 / 5.0;
            let px = (x as f32 * (0.7 + k * 0.45)).round() as i32;
            let pz = (z as f32 * (0.7 + k * 0.45)).round() as i32;
            b.put([px, y, pz], Fill::Ramp(GOLD));
        }
    }
    b.cube([-3, -5, -3], [3, -4, 3], Fill::Ramp(GOLD));
    b.cube([-1, -8, -1], [1, -6, 1], Fill::Ramp(GOLD));
    b.cube([-3, -9, -3], [3, -9, 3], Fill::Ramp(GOLD));
    if rank >= 2 {
        for i in 0..8 {
            let a = i as f32 / 8.0 * std::f32::consts::TAU;
            let (x, y) = (
                (a.cos() * 9.0).round() as i32,
                (2.0 + a.sin() * 9.0).round() as i32,
            );
            b.put([x, y, 0], Fill::Glow([0xAA, 0xEE, 0xFF]));
        }
    }
    b.finish()
}

/// The Sandglass: an hourglass in a frame, its sand glowing. Rank 1 wood frame, 2 gold.
pub fn sandglass(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let frame = if rank >= 2 { GOLD } else { WOOD };
    b.cube([-6, 9, -6], [6, 10, 6], Fill::Ramp(frame));
    b.cube([-6, -10, -6], [6, -9, 6], Fill::Ramp(frame));
    for (x, z) in [(-5, -5), (5, -5), (-5, 5), (5, 5)] {
        b.cube([x, -8, z], [x, 8, z], Fill::Ramp(frame));
    }
    let sand = [0x55, 0xCC, 0xCC];
    for y in -8..=8i32 {
        let r = 1.0 + (y.abs() as f32 / 8.0).powf(0.8) * 3.4;
        for x in -4..=4i32 {
            for z in -4..=4i32 {
                let d = ((x * x + z * z) as f32).sqrt();
                if d > r {
                    continue;
                }
                let skin = d > r - 1.0;
                let filled = (y < -3 && y > -9) || (y > 0 && y < 5) || (y.abs() <= 1 && d < 1.0);
                if filled && !(skin && z > 0) {
                    b.put([x, y, z], Fill::Glow(sand));
                } else if skin {
                    b.put([x, y, z], Fill::Ramp(GLASS));
                }
            }
        }
    }
    b.finish()
}

/// The Seedling: a sprout in a little clay pot.
pub fn seedling() -> Vec<Piece> {
    let mut b = Build::default();
    for y in -9..=-1i32 {
        let r = 4.0 + (y + 9) as f32 * 0.22;
        for x in -6..=6i32 {
            for z in -6..=6i32 {
                let d = ((x * x + z * z) as f32).sqrt();
                if d <= r && (d > r - 1.2 || y == -9) {
                    b.put([x, y, z], Fill::Ramp(CLAY));
                }
            }
        }
    }
    b.ring_xz([0.0, 0.0], 0, 6.4, 2.0, Fill::Ramp(CLAY));
    for x in -5..=5i32 {
        for z in -5..=5i32 {
            if x * x + z * z <= 22 {
                b.put([x, -1, z], Fill::Ramp(SOIL));
            }
        }
    }
    for y in 0..=6i32 {
        b.put([0, y, 0], Fill::Ramp(LEAF));
    }
    let leaves = ["LLLL...LLLL", "LLLLL.LLLLL", ".LLLLLLLLL.", "...LLLLL..."];
    b.pattern(&leaves, -5, 10, 0..=0, |c| {
        (c == b'L').then_some(Fill::Ramp(LEAF))
    });
    b.finish()
}

/// The Spyglass: a brass telescope lying across, drawn out in three stages, its lens glowing.
pub fn spyglass(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let brass = if rank >= 2 { GOLD } else { COPPER };
    for (x0, x1, r, ramp) in [
        (-11, -5, 4.2, brass),
        (-5, 2, 3.4, CORD),
        (2, 8, 2.8, brass),
        (8, 11, 2.2, brass),
    ] {
        for x in x0..=x1 {
            for y in -5..=5i32 {
                for z in -5..=5i32 {
                    if ((y * y + z * z) as f32).sqrt() <= r {
                        b.put([x, y, z], Fill::Ramp(ramp));
                    }
                }
            }
        }
    }
    for y in -3..=3i32 {
        for z in -3..=3i32 {
            if y * y + z * z <= 10 {
                b.put([-12, y, z], Fill::Glow([0xFF, 0x66, 0x66]));
            }
        }
    }
    b.finish()
}

/// The Blade Shard: the broken tip of a sword with a glowing edge, wrapped where it is held.
pub fn shard(rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let edge = if rank >= 2 {
        [0x55, 0x55, 0xFF]
    } else {
        [0xCE, 0xD8, 0xFF]
    };
    let blade = [
        "......S......",
        ".....MSM.....",
        ".....MGM.....",
        "....MMGMM....",
        "....MMGMM....",
        "....MMGMM....",
        "...MMMGMMM...",
        "...MMMGMMM...",
        "...MMMGMMM...",
        "...MMMGMMM...",
        "...MMMGMMM...",
        "...MM.GMMM...",
        "...M...MM....",
        "..WWWWWWWW...",
        "..WWWWWWWW...",
        "...WWWWWW....",
    ];
    b.pattern(&blade, -6, 9, 0..=0, |c| match c {
        b'M' => Some(Fill::Ramp(SILVER)),
        b'S' => Some(Fill::Ramp(SILVER)),
        b'G' => Some(Fill::Glow(edge)),
        b'W' => Some(Fill::Ramp(CORD)),
        _ => None,
    });
    // Thicken the middle of the blade and the wrap.
    b.pattern(&blade, -6, 9, -1..=-1, |c| match c {
        b'M' | b'G' => Some(Fill::Ramp(SILVER)),
        b'W' => Some(Fill::Ramp(CORD)),
        _ => None,
    });
    if rank >= 2 {
        b.pattern(&["G.G.G.G"], -3, -5, 1..=1, |c| {
            (c == b'G').then_some(Fill::Ramp(GOLD))
        });
    }
    b.finish()
}

/// A talisman's model, how it is shown, and its drop glow (its rarity colour), by item key. `None` for any key that
/// is not a talisman.
pub fn look(key: &str) -> Option<Look> {
    let t = talisman::of(key)?;
    let r = t.rank;
    let (pieces, form) = match t.model {
        Model::Hearth => (hearth(r), Form::Small),
        Model::Cairn => (cairn(r), Form::Small),
        Model::Fang => (fang(r), Form::Plant),
        Model::Antler => (antler(), Form::Plant),
        Model::Tail => (tail(), Form::Plant),
        Model::Geode => (geode(r), Form::Plant),
        Model::Pick => (pick(r), Form::Plant),
        Model::Acorn => (acorn(r), Form::Small),
        Model::Sheaf => (sheaf(r), Form::Small),
        Model::Bobber => (bobber(r), Form::Small),
        Model::Pearl => (pearl(r), Form::Plant),
        Model::Feather => (feather(r), Form::Plant),
        Model::Die => (die(r), Form::Small),
        Model::Eye => (eye(r), Form::Small),
        Model::Sandglass => (sandglass(r), Form::Small),
        Model::Seedling => (seedling(), Form::Small),
        Model::Spyglass => (spyglass(r), Form::Small),
        Model::Shard => (shard(r), Form::Plant),
        Model::Compass => (compass(r), Form::Plant),
        Model::Bell => (bell(r), Form::Small),
        Model::Horn => (horn(r), Form::Plant),
        Model::Skep => (skep(r), Form::Small),
        Model::Cone => (cone(r), Form::Small),
        Model::Hammer => (hammer(r), Form::Plant),
        Model::Lure => (lure(r), Form::Plant),
        Model::Sigil(stat) => (
            sigil(
                SigilFamily::of(stat),
                crate::glyphs::glyph(stat_code(stat)),
                crate::stats::colour(stat),
                r,
            ),
            Form::Plant,
        ),
        Model::Crest(of) => (
            crest(of, crate::glyphs::glyph(of.glyph()), of.colour(), r),
            Form::Plant,
        ),
    };
    Some(Look {
        pieces,
        form,
        glow: t.rarity.colour(),
    })
}

/// A stat's glyph code (`stats::ICONS`).
fn stat_code(stat: crate::stats::Stat) -> &'static str {
    crate::stats::ICONS
        .iter()
        .find(|(s, _)| *s == stat)
        .map_or("E000", |(_, c)| c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_talisman_has_a_model_inside_one_unit() {
        for t in talisman::ALL {
            let look = look(t.key).unwrap_or_else(|| panic!("{} has no model", t.key));
            assert!(look.pieces.len() > 40, "{} is too sparse", t.key);
            let (lo, hi) = crate::item_look::bounds(&look.pieces);
            for i in 0..3 {
                assert!(hi[i] - lo[i] <= 2.0, "{} is too big on axis {i}", t.key);
            }
        }
    }

    #[test]
    fn models_are_the_same_every_time() {
        for t in talisman::ALL.iter().take(12) {
            assert_eq!(
                look(t.key).unwrap().pieces,
                look(t.key).unwrap().pieces,
                "{}",
                t.key
            );
        }
    }
}
