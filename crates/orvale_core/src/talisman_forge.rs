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

/// The Sigil: a round slate stone with an attribute glyph inlaid in its colour. `rank` 1 has a rough stone rim, 2 a
/// silver rim, 3 a gold rim with studs and a bail.
pub fn sigil(glyph: &[&str; 14], glow: Rgb, rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let rim = match rank {
        0 | 1 => STONE,
        2 => SILVER,
        _ => GOLD,
    };
    let r = 11.6_f32;
    for x in -12..=12i32 {
        for y in -12..=12i32 {
            let d = ((x * x + y * y) as f32).sqrt();
            if d > r {
                continue;
            }
            let rough = rank <= 1 && d > r - 1.2 && hash(x, y, 0, 3) < 0.35;
            if rough {
                continue;
            }
            if d > r - 1.6 {
                for z in -2..=2i32 {
                    b.put([x, y, z], Fill::Ramp(rim));
                }
            } else {
                for z in -1..=1i32 {
                    b.put([x, y, z], Fill::Ramp(SLATE));
                }
            }
        }
    }
    for (row, line) in glyph.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            if ch != b'.' {
                let (x, y) = (col as i32 - 7, 6 - row as i32);
                for z in [2, -2] {
                    b.put([x, y, z], Fill::Glow(glow));
                }
            }
        }
    }
    if rank >= 3 {
        for (x, y) in [(0, 11), (0, -11), (11, 0), (-11, 0)] {
            for z in [-3, 3] {
                b.put([x, y, z], Fill::Ramp(GOLD));
            }
        }
        bail(&mut b, 0, 12, Fill::Ramp(GOLD));
    }
    b.finish()
}

/// The Crest: a small heater shield in a skill's colour with the skill's glyph in gold. `rank` 3 adds a crown.
pub fn crest(glyph: &[&str; 14], field: Rgb, rank: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let w = |t: f32| -> Rgb {
        [0, 1, 2].map(|i| (field[i] as f32 + (255.0 - field[i] as f32) * t) as u8)
    };
    let d = |t: f32| -> Rgb {
        [0, 1, 2]
            .map(|i| (field[i] as f32 + ([0x2A, 0x24, 0x48][i] as f32 - field[i] as f32) * t) as u8)
    };
    let field: Ramp = [d(0.45), d(0.1), w(0.2), w(0.5)];
    let trim = if rank >= 2 { GOLD } else { SILVER };
    // The outline: straight sides to the middle, then curving in to a point.
    let inside = |x: i32, y: i32| -> Option<bool> {
        let (fx, fy) = (x as f32, y as f32);
        if !(-11..=10).contains(&y) {
            return None;
        }
        let half = if y >= -1 {
            9.5
        } else {
            9.5 * (1.0 - ((-1.0 - fy) / 10.5).powf(1.6))
        };
        if fx.abs() > half {
            return None;
        }
        let edge = fx.abs() > half - 1.5 || y >= 9 || (y < -1 && fx.abs() > half - 2.0);
        Some(edge)
    };
    for x in -10..=10i32 {
        for y in -12..=10i32 {
            match inside(x, y) {
                Some(true) => {
                    for z in -2..=2i32 {
                        b.put([x, y, z], Fill::Ramp(trim));
                    }
                }
                Some(false) => {
                    for z in -1..=1i32 {
                        b.put([x, y, z], Fill::Ramp(field));
                    }
                }
                None => {}
            }
        }
    }
    for (row, line) in glyph.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            if ch != b'.' {
                let (x, y) = (col as i32 - 7, 7 - row as i32);
                for z in [2, -2] {
                    let f = if rank >= 3 {
                        Fill::Glow([0xFF, 0xF2, 0xC0])
                    } else {
                        Fill::Ramp(WHITE)
                    };
                    b.put([x, y, z], f);
                }
            }
        }
    }
    if rank >= 3 {
        // A three-point crown on the top edge, with a gem in the middle point.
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
            for y in 11..11 + h {
                b.put([x, y, 0], Fill::Ramp(GOLD));
                b.put([x, y, 1], Fill::Ramp(GOLD));
            }
        }
        b.put([0, 13, 2], Fill::Glow(field[2]));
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
        Model::Sigil(stat) => (
            sigil(
                crate::glyphs::glyph(stat_code(stat)),
                crate::stats::colour(stat),
                2,
            ),
            Form::Plant,
        ),
        Model::Crest(of) => (
            crest(crate::glyphs::glyph(of.glyph()), of.colour(), r),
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
