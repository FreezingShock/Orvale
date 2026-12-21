//! Orvale's fine-voxel sprite templates: flowers, plants, fungi, autumn bits, village props and small critters.
//! Each template is a list of `Voxel`s on a 10 x 10 x 10 grid (one cell = a tenth of a block, y up, a sprite
//! stands on the floor of its block cell). Colours are flat palette values with no textures, and the shade
//! side is blue-purple, never black. Critters face +x.
//!
//! This is game data. It depends only on `terrane_core::fine` for the `Voxel` type and the `Library`; the
//! drawing is `terrane_props`, wired in `main.rs` after the split (see `docs/engine/FINE_VOXELS.md`).
//! Pictures: `cargo run --release -p orvale_core --bin spritesheet -- <out_dir>`.

use std::collections::BTreeMap;
use terrane_core::fine::{Library, Voxel};

pub const GRID: u8 = 10;
pub(crate) type Rgb = [u8; 3];

// ---- palette (sunset autumn; see docs/game/BRAND_DIRECTIONS.md) ----
pub(crate) const LEAF_D: Rgb = [0x4C, 0x6B, 0x35];
pub(crate) const LEAF: Rgb = [0x6F, 0x8F, 0x3A];
pub(crate) const LEAF_L: Rgb = [0xA3, 0xB5, 0x52];
pub(crate) const DRY_D: Rgb = [0xA8, 0x86, 0x3E];
pub(crate) const DRY: Rgb = [0xCF, 0xAE, 0x58];
pub(crate) const DRY_L: Rgb = [0xE6, 0xCC, 0x7A];
pub(crate) const BRACKEN_D: Rgb = [0xA0, 0x4A, 0x2A];
pub(crate) const BRACKEN: Rgb = [0xC9, 0x6A, 0x30];
pub(crate) const BRACKEN_L: Rgb = [0xE5, 0x92, 0x44];
const WHITE: Rgb = [0xF4, 0xEB, 0xD0];
pub(crate) const CREAM: Rgb = [0xE8, 0xD9, 0xA8];
pub(crate) const GOLD: Rgb = [0xF2, 0xB8, 0x3C];
const EMBER: Rgb = [0xF7, 0xB4, 0x5A];
pub(crate) const ORANGE: Rgb = [0xE0, 0x7A, 0x2C];
pub(crate) const RED: Rgb = [0xC8, 0x3A, 0x32];
pub(crate) const CRIMSON: Rgb = [0x9E, 0x2A, 0x3C];
pub(crate) const PINK: Rgb = [0xE0, 0x8F, 0xA8];
const HEATHER: Rgb = [0xB0, 0x70, 0xA8];
const VIOLET: Rgb = [0x8A, 0x70, 0xC8];
pub(crate) const LILAC: Rgb = [0xB9, 0xA2, 0xE0];
const CORN: Rgb = [0x6E, 0x86, 0xD6];
const CORN_L: Rgb = [0x9A, 0xB0, 0xEA];
pub(crate) const DUSK: Rgb = [0x3B, 0x35, 0x50];
const NIGHT: Rgb = [0x2A, 0x27, 0x40];
const SLATE: Rgb = [0x6B, 0x5A, 0x6E];
pub(crate) const ROSE: Rgb = [0x9A, 0x6F, 0x7A];
const STONE: Rgb = [0x8E, 0x86, 0x92];
pub(crate) const STONE_L: Rgb = [0xB0, 0xA8, 0xB0];
const WOOD: Rgb = [0x8A, 0x5E, 0x3C];
pub(crate) const WOOD_D: Rgb = [0x66, 0x44, 0x3A];
const WOOD_L: Rgb = [0xB0, 0x82, 0x54];
pub(crate) const BARK: Rgb = [0x5E, 0x42, 0x3A];
pub(crate) const TERRA: Rgb = [0xB8, 0x64, 0x42];
const GLOW: Rgb = [0xFD, 0xFC, 0xC1];
const WATER: Rgb = [0x5E, 0x8F, 0xB8];
const FUR_FOX: Rgb = [0xD9, 0x70, 0x2A];
const FUR_RABBIT: Rgb = [0xB8, 0x98, 0x78];
const ROBIN_BACK: Rgb = [0x7A, 0x62, 0x58];
const SPINE: Rgb = [0x5A, 0x44, 0x48];

pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [m(0), m(1), m(2)]
}

/// Deterministic hash for scatter, so a template is the same everywhere.
pub(crate) fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x27D4_EB2F;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// A sprite under construction. Later writes replace earlier ones. Out-of-grid writes panic, so a mistake
/// shows in the tests instead of being clipped.
pub(crate) struct Canvas {
    grid: i32,
    cells: BTreeMap<(u8, u8, u8), Rgb>,
}

impl Canvas {
    pub(crate) fn new() -> Self {
        Self::with_grid(GRID as i32)
    }
    /// A canvas on a `grid` cube. Flying animals use 20 (a twentieth of a block per cell).
    pub(crate) fn with_grid(grid: i32) -> Self {
        Self {
            grid,
            cells: BTreeMap::new(),
        }
    }
    pub(crate) fn set(&mut self, x: i32, y: i32, z: i32, c: Rgb) {
        for v in [x, y, z] {
            assert!(
                (0..self.grid).contains(&v),
                "voxel outside grid: {x},{y},{z}"
            );
        }
        self.cells.insert((x as u8, y as u8, z as u8), c);
    }
    /// Inclusive box.
    fn fill(&mut self, x: (i32, i32), y: (i32, i32), z: (i32, i32), c: Rgb) {
        for yy in y.0..=y.1 {
            for zz in z.0..=z.1 {
                for xx in x.0..=x.1 {
                    self.set(xx, yy, zz, c);
                }
            }
        }
    }
    fn column(&mut self, x: i32, z: i32, y0: i32, y1: i32, c: Rgb) {
        for y in y0..=y1 {
            self.set(x, y, z, c);
        }
    }
    /// A disc of radius `r` (cell centres, grid centre at 4.5) from `y0` to `y1`.
    fn disc(&mut self, cx: f32, cz: f32, r: f32, y0: i32, y1: i32, c: Rgb) {
        for z in 0..self.grid {
            for x in 0..self.grid {
                let (dx, dz) = (x as f32 - cx, z as f32 - cz);
                if dx * dx + dz * dz <= r * r {
                    for y in y0..=y1 {
                        self.set(x, y, z, c);
                    }
                }
            }
        }
    }
    fn ellipsoid(&mut self, c: [f32; 3], r: [f32; 3], col: impl Fn(i32, i32, i32) -> Rgb) {
        for y in 0..self.grid {
            for z in 0..self.grid {
                for x in 0..self.grid {
                    let d = [x as f32 - c[0], y as f32 - c[1], z as f32 - c[2]];
                    let s: f32 = (0..3).map(|i| (d[i] / r[i]).powi(2)).sum();
                    if s <= 1.0 {
                        self.set(x, y, z, col(x, y, z));
                    }
                }
            }
        }
    }
    /// Finishing pass: a small deterministic per-voxel brightness jitter so flat areas are not dead flat, and a
    /// soft pull toward the blue-purple shade for voxels with another voxel directly above them (crevices and
    /// undersides). Glowing colours are left alone.
    /// No jitter: colours stay exactly as set, so runs of one colour merge in the greedy mesh. For thin plants
    /// where every vertex counts.
    pub(crate) fn flat(self) -> Vec<Voxel> {
        self.cells
            .into_iter()
            .map(|((x, y, z), rgb)| Voxel { x, y, z, rgb })
            .collect()
    }

    fn done(self) -> Vec<Voxel> {
        let cells = self.cells;
        cells
            .iter()
            .map(|(&(x, y, z), &rgb)| {
                let lum = rgb.iter().map(|&c| c as u32).sum::<u32>();
                let mut out = rgb;
                if lum < 700 {
                    let j =
                        (hash(x as u32 * 31 + y as u32, z as u32 * 17 + 5) % 9) as f32 / 8.0 - 0.5;
                    out = if j > 0.0 {
                        mix(out, WHITE, j * 0.12)
                    } else {
                        mix(out, DUSK, -j * 0.16)
                    };
                    if cells.contains_key(&(x, y + 1, z)) {
                        out = mix(out, DUSK, 0.14);
                    }
                }
                Voxel { x, y, z, rgb: out }
            })
            .collect()
    }
}

/// One blade in three colour bands (dark foot, mid, light tip), so each band merges into one face.
/// `lean` is the direction the upper part bends; `arch` adds a second step for the top third.
fn banded_blade(
    c: &mut Canvas,
    x: i32,
    z: i32,
    h: i32,
    lean: (i32, i32),
    arch: bool,
    cols: [Rgb; 3],
) {
    for i in 0..h {
        let band = (i * 3 / h.max(1)) as usize;
        let (mut bx, mut bz) = (x, z);
        if i >= h / 2 {
            bx += lean.0;
            bz += lean.1;
        }
        if arch && i >= h * 2 / 3 {
            bx += lean.0;
            bz += lean.1;
        }
        c.set(bx.clamp(0, 9), i, bz.clamp(0, 9), cols[band.min(2)]);
    }
}

/// Tufts spread over the whole 10 x 10 face: a 3 x 3 grid of jittered clumps, each a fan of blades leaning
/// outward from its centre, plus lone blades in the gaps. `h0..=h1` is the height range.
fn tufts(seed: u32, h0: i32, h1: i32, cols: [Rgb; 3]) -> Vec<Voxel> {
    tufts_n(seed, h0, h1, cols, 9)
}

/// `tufts` with only `keep` of the nine clumps and no lone blades: a sparse plant for clump edges.
fn tufts_n(seed: u32, h0: i32, h1: i32, cols: [Rgb; 3], keep: u32) -> Vec<Voxel> {
    tufts_in(Canvas::new(), seed, h0, h1, cols, keep)
}

/// The tufts on a given canvas: a 10 x 10 face drawn up a canvas that may be taller (`TALL_SIDE` for the double-tall
/// plants, which stand two blocks high in one piece, so there is no seam between a lower and an upper half).
fn tufts_in(mut c: Canvas, seed: u32, h0: i32, h1: i32, cols: [Rgb; 3], keep: u32) -> Vec<Voxel> {
    for gz in 0..3i32 {
        for gx in 0..3i32 {
            let r = hash(seed * 7 + gx as u32, seed * 13 + gz as u32 + 3);
            if keep < 9 && (gx * 3 + gz) as u32 * 5 % 9 >= keep {
                continue;
            }
            let cx = (1 + gx * 3 + (r % 3) as i32 - 1).clamp(1, 8);
            let cz = (1 + gz * 3 + ((r >> 4) % 3) as i32 - 1).clamp(1, 8);
            let n = 3 + ((r >> 8) % 3) as i32;
            for k in 0..n {
                let ang =
                    (k as f32 / n as f32 + ((r >> 12) % 7) as f32 / 40.0) * std::f32::consts::TAU;
                let rad = 0.6 + ((hash(r, k as u32) % 3) as f32) * 0.7;
                let (dx, dz) = (ang.cos(), ang.sin());
                let bx = (cx as f32 + dx * rad).round() as i32;
                let bz = (cz as f32 + dz * rad).round() as i32;
                let lean = (dx.round() as i32, dz.round() as i32);
                let hh = h0 + (hash(r + k as u32, 5) % (h1 - h0 + 1) as u32) as i32;
                banded_blade(
                    &mut c,
                    bx.clamp(0, 9),
                    bz.clamp(0, 9),
                    hh,
                    lean,
                    hh >= 6,
                    cols,
                );
            }
        }
    }
    for z in 0..10i32 {
        for x in 0..10i32 {
            if keep < 9 {
                continue;
            }
            let taken = c
                .cells
                .keys()
                .any(|&(cx, _, cz)| cx as i32 == x && cz as i32 == z);
            if !taken && hash(x as u32 + seed * 31, z as u32 + 9) % 100 < 10 {
                let hh = (h0 + (hash(x as u32, z as u32 + seed) % 2) as i32).min(h1);
                banded_blade(&mut c, x, z, hh, (0, 0), false, cols);
            }
        }
    }
    c.flat()
}

/// Cells on each side of the box a double-tall plant lives in: ten across (one block) and twenty up (two blocks), in
/// a cube of 20 because a prop box is a cube (`fine::Library::add_box`). Only x and z up to 9 are used.
pub const TALL_SIDE: u8 = 20;

/// The double-tall plants: the grass and the ferns that stand two blocks high. Each is a family of model variants
/// (`grass_models::is_double` checks a model).
pub const DOUBLE_TALL: [&str; 3] = crate::grass_models::DOUBLE_FAMILIES;

/// The side of the cube a sprite's voxels live in: `TALL_SIDE` for a double-tall plant, its grid for everything else.
pub fn side_of(name: &str, grid: u8) -> u8 {
    if crate::grass_models::is_double(name) {
        TALL_SIDE
    } else if crate::crop_models::is_crop_sprite(name) {
        crate::crop_models::SIDE
    } else {
        grid
    }
}

/// The maple fern's greens turned warm: halfway from the fern's greens toward red, so it is a green fern the maples
/// have reddened, not a red one. Untinted (it keeps its colour all year, like the maple leaves it grows under).
pub(crate) fn maple_cols() -> [Rgb; 3] {
    [
        mix(LEAF_D, CRIMSON, 0.5),
        mix(LEAF, RED, 0.62),
        mix(LEAF_L, RED, 0.55),
    ]
}

/// A fern's shape at any height, for the fern variants (`grass_models`): fronds spring from one crown at the foot and
/// arch outward, with leaflets down both sides. `ranks` are (height, reach, fronds) from the outer low rank to the
/// middle one: the outer rank takes the eight directions (or the first few), the second the four diagonals, the third
/// the four straight ones. A frond climbs to its height as it reaches out `d = R t^1.3` (t from 0 to 1), a steady lean
/// that bows over toward the tip. With `tip`, the frond ends (the last tenth) wear it, and it keeps part of its own hue
/// once the fern is tinted to its biome.
pub(crate) fn fern_fronds_tip(
    mut c: Canvas,
    [dark, mid, light]: [Rgb; 3],
    ranks: &[(f32, f32, usize)],
    top: i32,
    tip: Option<Rgb>,
) -> Vec<Voxel> {
    c.column(4, 4, 0, 2.min(top), dark);
    c.column(5, 5, 0, 1, dark);
    let dirs: [(i32, i32); 8] = [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
    ];
    for (rank, &(h, reach, count)) in ranks.iter().enumerate() {
        for (n, &(dx, dz)) in dirs.iter().take(count).enumerate() {
            let (dx, dz) = if rank == 1 { dirs[4 + n] } else { (dx, dz) };
            let diag = dx != 0 && dz != 0;
            let r = if diag { reach * 0.72 } else { reach };
            let steps = (h * 2.0) as i32;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let y = (h * t * (1.0 - 0.3 * t) / 0.7).round().min(h) as i32;
                let d = r * t.powf(1.3);
                let x = (4.0 + dx as f32 * d).round() as i32;
                let z = (4.0 + dz as f32 * d).round() as i32;
                let col = match tip {
                    Some(tip) if t >= 0.9 => tip,
                    _ if t < 0.3 => mix(dark, mid, t / 0.3),
                    _ => mix(mid, light, (t - 0.3) / 0.7),
                };
                c.set(x.clamp(0, 9), y.clamp(0, top), z.clamp(0, 9), col);
                // Leaflets either side of the rib, on the upper two thirds of the outer and middle fronds.
                if rank < 2 && (0.3..0.95).contains(&t) && k % 2 == 0 {
                    let (px, pz) = if diag { (dx, -dz) } else { (-dz, dx) };
                    for sgn in [-1, 1] {
                        c.set(
                            (x + px * sgn).clamp(0, 9),
                            (y - 1).clamp(0, top),
                            (z + pz * sgn).clamp(0, 9),
                            mid,
                        );
                    }
                }
            }
        }
    }
    c.flat()
}

fn grass_seed() -> Vec<Voxel> {
    let mut v = tufts(3, 4, 8, [DRY_D, DRY, DRY_L]);
    let have: Vec<(u8, u8, u8)> = v.iter().map(|w| (w.x, w.y, w.z)).collect();
    let tops: Vec<Voxel> = v
        .iter()
        .filter(|w| w.y >= 7 && hash(w.x as u32 * 7, w.z as u32 + 31).is_multiple_of(5))
        .map(|w| Voxel {
            y: w.y + 1,
            rgb: DRY_L,
            ..*w
        })
        .filter(|w| w.y < 10 && !have.contains(&(w.x, w.y, w.z)))
        .collect();
    v.extend(tops);
    v
}

/// Ripe wheat, the grandest stage: a dense stand with a second, shorter rank between the tall stalks, long gold ears
/// with grain on both flanks, bright awns at the tips and a head that leans over under its own weight.
fn wheat() -> Vec<Voxel> {
    const EAR: Rgb = [0xFF, 0xC8, 0x3C];
    const EAR_L: Rgb = [0xFF, 0xE2, 0x80];
    const EAR_D: Rgb = [0xD9, 0x9A, 0x2A];
    let mut c = Canvas::new();
    for z in 0..10i32 {
        for x in 0..10i32 {
            let tall = x % 2 == 1 && z % 2 == 1;
            let h = hash(x as u32 + 9, z as u32 + 211);
            if tall {
                if h % 100 >= 88 {
                    continue;
                }
                let ht = 6 + ((h >> 8) % 2) as i32;
                for y in 0..ht {
                    c.set(x, y, z, if y < ht / 2 { DRY_D } else { DRY });
                }
                for k in 0..3 {
                    c.set(x, ht + k, z, if k == 1 { EAR_L } else { EAR });
                }
                // Grain on the flanks of the ear, and a heavy head leaning one way.
                for k in 0..3 {
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (gx, gz) = (x + dx, z + dz);
                        if (0..10).contains(&gx)
                            && (0..10).contains(&gz)
                            && (k + dx.abs() + h as i32) % 2 == 0
                        {
                            c.set(gx, ht + k, gz, if k == 2 { EAR_L } else { EAR_D });
                        }
                    }
                }
                let lean = if h & 1 == 0 { 1 } else { -1 };
                if (0..10).contains(&(x + lean)) && ht + 3 < 10 {
                    c.set(x + lean, ht + 3, z, EAR_L);
                }
            } else if (x + z) % 2 == 0 && h % 100 < 55 {
                // The lower rank, so the field reads full from the side.
                let ht = 3 + (h >> 8) as i32 % 3;
                for y in 0..ht {
                    c.set(x, y, z, if y < 2 { DRY_D } else { DRY });
                }
                c.set(x, ht, z, EAR);
            }
        }
    }
    c.flat()
}

fn reeds() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for &(x, z, h, cat) in &[
        (4, 4, 9, true),
        (3, 5, 8, false),
        (5, 5, 8, true),
        (6, 3, 6, false),
        (3, 3, 7, true),
    ] {
        let top = if cat { h - 2 } else { h };
        for y in 0..top {
            c.set(x, y, z, mix(LEAF_D, LEAF_L, y as f32 / h as f32));
        }
        if cat {
            c.set(x, h - 2, z, BARK);
            c.set(x, h - 1, z, WOOD_D);
        }
    }
    c.done()
}

/// A flower with a stem to `top`, a flat head at y = top + 1.
fn stem(c: &mut Canvas, x: i32, z: i32, top: i32) {
    c.column(x, z, 0, top, LEAF);
    c.set(x, 0, z, LEAF_D);
    c.set(x + 1, 2.min(top), z, LEAF);
    c.set(x + 2, 3.min(top), z, LEAF_L);
}

fn daisy(petal: Rgb) -> Vec<Voxel> {
    let mut c = Canvas::new();
    stem(&mut c, 4, 4, 5);
    for dz in -1..=1 {
        for dx in -1..=1 {
            c.set(4 + dx, 6, 4 + dz, petal);
        }
    }
    for &(dx, dz) in &[(2, 0), (-2, 0), (0, 2), (0, -2)] {
        c.set(4 + dx, 6, 4 + dz, petal);
    }
    c.set(4, 6, 4, GOLD);
    c.set(4, 7, 4, ORANGE);
    c.done()
}

fn marigold() -> Vec<Voxel> {
    let mut c = Canvas::new();
    stem(&mut c, 4, 4, 4);
    c.fill((3, 5), (5, 5), (3, 5), ORANGE);
    c.fill((3, 5), (6, 6), (3, 5), GOLD);
    for &(dx, dz) in &[(2, 0), (-2, 0), (0, 2), (0, -2)] {
        c.set(4 + dx, 5, 4 + dz, GOLD);
    }
    c.set(4, 7, 4, EMBER);
    c.set(4, 6, 4, ORANGE);
    c.done()
}

fn aster() -> Vec<Voxel> {
    let mut c = Canvas::new();
    stem(&mut c, 4, 4, 5);
    c.fill((3, 5), (6, 6), (3, 5), VIOLET);
    for &(dx, dz) in &[(2, 0), (-2, 0), (0, 2), (0, -2)] {
        c.set(4 + dx, 6, 4 + dz, LILAC);
    }
    for &(dx, dz) in &[(1, 1), (-1, -1), (1, -1), (-1, 1)] {
        c.set(4 + dx, 6, 4 + dz, LILAC);
    }
    c.set(4, 6, 4, GOLD);
    c.set(4, 7, 4, GOLD);
    c.done()
}

fn poppy(petal: Rgb) -> Vec<Voxel> {
    let mut c = Canvas::new();
    stem(&mut c, 4, 4, 6);
    // a cup: four petals standing up around a dark centre, with a cap cell
    c.fill((3, 5), (7, 7), (3, 5), petal);
    c.set(4, 7, 4, NIGHT);
    for &(dx, dz) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
        c.set(4 + dx, 8, 4 + dz, mix(petal, EMBER, 0.25));
    }
    c.set(4, 8, 4, DUSK);
    c.set(4, 9, 4, DUSK);
    c.done()
}

fn heather() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for &(x, z, h) in &[(4, 4, 8), (3, 5, 6), (5, 3, 6)] {
        c.column(x, z, 0, h - 3, LEAF_D);
        for y in (h - 3)..=h {
            let col = if y % 2 == 0 { HEATHER } else { PINK };
            c.set(x, y, z, col);
            if y < h {
                c.set(x + 1, y, z, col);
                c.set(x, y, z + 1, mix(col, WHITE, 0.2));
            }
        }
    }
    c.done()
}

fn cornflower() -> Vec<Voxel> {
    let mut c = Canvas::new();
    stem(&mut c, 4, 4, 5);
    c.fill((3, 5), (6, 6), (3, 5), CORN);
    for &(dx, dz) in &[(2, 0), (-2, 0), (0, 2), (0, -2)] {
        c.set(4 + dx, 6, 4 + dz, CORN_L);
    }
    c.set(4, 7, 4, DUSK);
    c.done()
}

fn lavender() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for &(x, z, h) in &[(4, 4, 9), (2, 5, 7), (6, 3, 7), (5, 6, 6)] {
        c.column(x, z, 0, h - 4, LEAF_D);
        for y in (h - 4)..=h {
            c.set(x, y, z, if y % 2 == 0 { VIOLET } else { LILAC });
        }
    }
    c.done()
}

fn buttercup() -> Vec<Voxel> {
    let mut c = Canvas::new();
    stem(&mut c, 4, 4, 3);
    c.fill((3, 5), (4, 4), (3, 5), GOLD);
    c.set(4, 4, 4, ORANGE);
    for &(dx, dz) in &[(2, 0), (-2, 0), (0, 2), (0, -2)] {
        c.set(4 + dx, 4, 4 + dz, GOLD);
    }
    c.set(1, 0, 6, LEAF);
    c.set(1, 1, 6, GOLD);
    c.set(7, 0, 2, LEAF);
    c.set(7, 1, 2, GOLD);
    c.done()
}

/// A small rose bush: three woody stems with paired leaves, each topped by a layered bloom (dark heart, petals
/// curling out lighter), and a bud on the shortest. The rose block's sprite: village flower beds and planters.
fn rose() -> Vec<Voxel> {
    const PETAL: Rgb = [0xBA, 0x42, 0x62];
    let mut c = Canvas::new();
    for &(x, z, h, bloom) in &[(4, 4, 6, true), (2, 6, 4, true), (7, 3, 5, false)] {
        c.column(x, z, 0, h - 1, LEAF_D);
        c.set(x, 0, z, BARK);
        // paired leaves, alternating sides up the stem
        for y in (1..h - 1).step_by(2) {
            let (dx, dz) = if (y / 2) % 2 == 0 { (1, 0) } else { (0, 1) };
            c.set(x + dx, y, z + dz, LEAF);
            c.set(x - dx, y + 1, z - dz, LEAF_L);
        }
        if bloom {
            // a 2x2 cup of petals, lighter at the rim, with the dark heart on top
            c.fill((x - 1, x), (h, h), (z - 1, z), CRIMSON);
            c.fill((x - 1, x), (h + 1, h + 1), (z - 1, z), PETAL);
            c.set(x + 1, h + 1, z, mix(PETAL, PINK, 0.4));
            c.set(x - 2, h + 1, z - 1, mix(PETAL, PINK, 0.4));
            c.set(x, h + 1, z - 2, mix(PETAL, PINK, 0.25));
            c.set(x, h + 2, z, PETAL);
            c.set(x - 1, h + 2, z - 1, CRIMSON);
        } else {
            c.set(x, h, z, LEAF);
            c.set(x, h + 1, z, CRIMSON);
        }
    }
    c.done()
}

fn foxglove() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.column(4, 4, 0, 9, LEAF);
    c.set(4, 0, 4, LEAF_D);
    c.set(3, 1, 4, LEAF_L);
    c.set(5, 1, 4, LEAF_L);
    for y in 3..=9 {
        let col = if y % 2 == 0 { HEATHER } else { PINK };
        c.set(5, y, 4, col);
        if y < 8 {
            c.set(3, y, 4, mix(col, WHITE, 0.15));
        }
    }
    c.set(4, 9, 4, PINK);
    c.done()
}

fn clover() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for &(x, z) in &[(2, 2), (6, 3), (3, 6), (7, 7), (5, 5)] {
        c.fill((x - 1, x), (0, 0), (z - 1, z), LEAF);
        c.set(x, 1, z, LEAF_L);
    }
    for &(x, z, col) in &[(2, 2, WHITE), (6, 3, PINK), (3, 6, WHITE), (7, 7, PINK)] {
        c.column(x, z, 0, 2, LEAF);
        c.set(x, 3, z, col);
    }
    c.done()
}

fn yarrow() -> Vec<Voxel> {
    let mut c = Canvas::new();
    stem(&mut c, 4, 4, 6);
    c.fill((2, 6), (7, 7), (2, 6), CREAM);
    c.fill((3, 5), (8, 8), (3, 5), WHITE);
    c.set(4, 8, 4, GOLD);
    c.done()
}

fn sunflower() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.column(4, 4, 0, 6, LEAF);
    c.set(5, 2, 4, LEAF_L);
    c.set(6, 3, 4, LEAF_L);
    c.set(3, 4, 4, LEAF);
    // head: a disc facing +z at z = 5, petals out to radius 3
    for y in 4..=9 {
        for x in 1..=7 {
            let (dx, dy) = (x as f32 - 4.0, y as f32 - 7.0);
            let d2 = dx * dx + dy * dy;
            if d2 <= 9.5 {
                let col = if d2 <= 2.5 {
                    BARK
                } else if d2 <= 5.0 {
                    WOOD_D
                } else {
                    GOLD
                };
                c.set(x, y, 5, col);
            }
        }
    }
    c.set(4, 7, 6, WOOD_D);
    c.done()
}

fn mushroom_red() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.fill((4, 5), (0, 3), (4, 5), CREAM);
    c.fill((2, 7), (4, 4), (2, 7), RED);
    c.fill((3, 6), (5, 5), (3, 6), RED);
    c.fill((4, 5), (6, 6), (4, 5), mix(RED, ORANGE, 0.3));
    c.set(3, 5, 3, WHITE);
    c.set(6, 5, 5, WHITE);
    c.set(4, 6, 4, WHITE);
    c.set(2, 4, 5, WHITE);
    c.set(5, 5, 6, WHITE);
    c.done()
}

fn mushroom_brown() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for &(x, z, h, w) in &[(3, 3, 3, 1), (6, 4, 2, 0), (4, 6, 4, 1)] {
        c.column(x, z, 0, h - 1, CREAM);
        for dz in -w..=w {
            for dx in -w..=w {
                c.set(x + dx, h, z + dz, mix(WOOD, WOOD_L, 0.4));
            }
        }
        c.set(x, h + 1, z, WOOD_L);
        if w == 1 {
            c.set(x + 1, h, z, WOOD_D);
        }
    }
    c.done()
}

fn pumpkin() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.ellipsoid([4.5, 3.0, 4.5], [4.4, 3.2, 4.4], |x, _y, z| {
        // ribs: darker in a ring of grooves every ~45 degrees
        let (dx, dz) = (x as f32 - 4.5, z as f32 - 4.5);
        let groove = (dx.abs() < 0.6 || dz.abs() < 0.6 || (dx.abs() - dz.abs()).abs() < 0.6)
            && dx * dx + dz * dz > 2.0;
        if groove {
            mix(ORANGE, BRACKEN_D, 0.45)
        } else {
            ORANGE
        }
    });
    c.fill((4, 5), (6, 7), (4, 5), LEAF_D);
    c.set(5, 8, 5, WOOD_D);
    c.set(6, 6, 4, LEAF);
    c.done()
}

fn leaf_pile() -> Vec<Voxel> {
    let mut c = Canvas::new();
    let cols = [RED, ORANGE, GOLD, BRACKEN, CRIMSON, EMBER];
    for z in 0..10i32 {
        for x in 0..10i32 {
            let (dx, dz) = (x as f32 - 4.5, z as f32 - 4.5);
            let r2 = dx * dx + dz * dz;
            if r2 <= 20.0 {
                let h = hash(x as u32, z as u32 + 77);
                let height =
                    if r2 < 6.0 { 2 } else { 1 } + h.is_multiple_of(3) as i32 * (r2 < 12.0) as i32;
                for y in 0..height.min(3) {
                    let col = cols[(hash(x as u32 + y as u32 * 7, z as u32) % 6) as usize];
                    c.set(x, y, z, col);
                }
            }
        }
    }
    c.done()
}

/// Fallen blossom for a carpet of `stage` 1 to 4: flat four-petal flowers and loose petals lying on the ground, one voxel
/// thick, in pale, mid and deep pink. Each stage adds clusters, so stage 4 nearly covers the block. The petals keep to
/// whole voxels on the 10 grid, so a carpet tiles with its neighbours without a seam pattern.
fn cherry_petals(stage: u32) -> Vec<Voxel> {
    const PALE: Rgb = [0xF8, 0xD6, 0xE0];
    const MID: Rgb = [0xF0, 0xAE, 0xC4];
    const DEEP: Rgb = [0xDC, 0x7E, 0xA4];
    const SPOTS: [(i32, i32); 12] = [
        (2, 2),
        (7, 6),
        (3, 7),
        (7, 1),
        (5, 4),
        (1, 5),
        (8, 8),
        (4, 0),
        (0, 8),
        (5, 8),
        (9, 4),
        (0, 1),
    ];
    let mut c = Canvas::new();
    let n = (stage as usize * 3).min(SPOTS.len());
    for (k, &(cx, cz)) in SPOTS.iter().take(n).enumerate() {
        let h = hash(cx as u32 * 13 + 5, cz as u32 * 7 + k as u32);
        let petal = [PALE, MID, MID, DEEP][(h % 4) as usize];
        // A flower: a centre and its four petals. Every third cluster is a loose petal pair instead.
        if k % 3 == 2 {
            c.set(cx, 0, cz, petal);
            c.set((cx + 1).min(9), 0, cz, petal);
            continue;
        }
        c.set(cx, 0, cz, if h.is_multiple_of(3) { DEEP } else { PALE });
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (x, z) = (cx + dx, cz + dz);
            if (0..10).contains(&x) && (0..10).contains(&z) {
                c.set(x, 0, z, petal);
            }
        }
    }
    c.done()
}

/// Fallen maple leaves for a carpet of `stage` 1 to 4: a flat litter of red, crimson and a few amber leaves, one voxel
/// thick, each leaf a small three-lobed cluster. More leaves each stage.
fn maple_leaf_litter(stage: u32) -> Vec<Voxel> {
    let mut c = Canvas::new();
    let cols = [RED, CRIMSON, RED, EMBER, CRIMSON, ORANGE];
    let leaves = 3 + stage as i32 * 3;
    for k in 0..leaves {
        let h = hash(k as u32 * 31 + 11, k as u32 * 17 + 3);
        let (cx, cz) = ((h % 9) as i32, ((h / 9) % 9) as i32);
        let col = cols[((h / 81) % 6) as usize];
        c.set(cx, 0, cz, col);
        c.set(cx + 1, 0, cz, col);
        c.set(cx, 0, cz + 1, col);
        if h.is_multiple_of(2) {
            c.set(cx + 1, 0, cz + 1, CRIMSON);
        }
    }
    c.done()
}

/// A moss carpet: a soft, uneven green mat, one voxel thick with a few raised tufts, in three greens.
fn moss_carpet() -> Vec<Voxel> {
    const MOSS_D: Rgb = [0x4E, 0x6E, 0x3A];
    const MOSS: Rgb = [0x6A, 0x8C, 0x46];
    const MOSS_L: Rgb = [0x8E, 0xAA, 0x56];
    let mut c = Canvas::new();
    for z in 0..10i32 {
        for x in 0..10i32 {
            let h = hash(x as u32 * 7 + 1, z as u32 * 11 + 2);
            if h.is_multiple_of(9) {
                continue;
            }
            c.set(x, 0, z, [MOSS_D, MOSS, MOSS, MOSS_L][(h % 4) as usize]);
            if h.is_multiple_of(13) {
                c.set(x, 1, z, MOSS_L);
            }
        }
    }
    c.done()
}

/// A bluebell: one stem arching over to the right with five bells hanging in a row from it, each a small cup that is
/// pale at the lip, and two long leaves at the foot. The bells are a cell apart so they read as separate.
fn bluebell() -> Vec<Voxel> {
    const BELL: Rgb = [0x78, 0xA8, 0xE0];
    const BELL_D: Rgb = [0x56, 0x80, 0xC4];
    const BELL_L: Rgb = [0xB4, 0xD4, 0xF4];
    let mut c = Canvas::new();
    // the stem: up, then arching to the right and down at the tip
    c.column(2, 4, 0, 6, LEAF);
    c.set(2, 0, 4, LEAF_D);
    c.set(3, 7, 4, LEAF);
    c.set(4, 8, 4, LEAF);
    c.set(5, 8, 4, LEAF);
    c.set(6, 8, 4, LEAF);
    c.set(7, 7, 4, LEAF);
    // two long leaves leaning out at the foot
    c.set(1, 1, 4, LEAF_L);
    c.set(0, 2, 4, LEAF_L);
    c.set(3, 1, 5, LEAF_L);
    c.set(4, 2, 5, LEAF_L);
    // bells: each hangs from the stem on a short pedicel, a cup of three cells with a pale lip that flares wider,
    // alternating front and back of the stem so they read as separate from any side
    for &(x, y, z) in &[(3, 6, 3), (4, 7, 5), (5, 7, 3), (6, 7, 5)] {
        c.set(x, y, 4, LEAF);
        c.set(x, y - 1, z, BELL_D);
        c.set(x, y - 2, z, BELL);
        c.set(x, y - 3, z, BELL_L);
        c.set(x, y - 3, z - 1, BELL_L);
        c.set(x, y - 3, z + 1, BELL_L);
    }
    c.set(7, 6, 4, BELL_D);
    c.set(7, 5, 4, BELL);
    c.set(7, 4, 4, BELL_L);
    c.set(7, 4, 3, BELL_L);
    c.set(7, 4, 5, BELL_L);
    c.done()
}

/// The woven mats of the wool carpets, one per colour of `dyes::COLOURS`: a tenth of a block thick across the whole
/// block, a plain weave (every other cell a shade darker, a lighter fleck now and then) and a darker border so a row
/// of carpets reads as laid cloth. The colours lean toward blue-purple in the shade, never black.
pub fn carpet_sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    crate::dyes::COLOURS
        .iter()
        .enumerate()
        .map(|(i, col)| {
            let base = crate::dyes::rgb(i);
            let dark = mix(base, [0x4A, 0x42, 0x66], 0.22);
            let seam = mix(base, dark, 0.55);
            let fluff = mix(base, [0xFF, 0xF4, 0xE0], 0.22);
            let mut c = Canvas::new();
            let g = GRID as i32;
            for z in 0..g {
                for x in 0..g {
                    let edge = x == 0 || z == 0 || x == g - 1 || z == g - 1;
                    let rgb = if edge {
                        seam
                    } else if (x + z) % 2 == 0 {
                        base
                    } else if hash(x as u32 * 5 + i as u32, z as u32 * 3 + 1).is_multiple_of(7) {
                        fluff
                    } else {
                        mix(base, dark, 0.28)
                    };
                    c.set(x, 0, z, rgb);
                }
            }
            (col.sprite, c.done())
        })
        .collect()
}

fn pebbles() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.fill((1, 4), (0, 2), (4, 7), STONE);
    c.fill((2, 3), (3, 3), (5, 6), STONE_L);
    c.fill((5, 8), (0, 1), (1, 4), SLATE);
    c.fill((6, 7), (2, 2), (2, 3), ROSE);
    c.fill((6, 8), (0, 0), (6, 8), STONE_L);
    c.set(7, 1, 7, ROSE);
    c.done()
}

fn cairn_small() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.fill((1, 8), (0, 1), (2, 7), SLATE);
    c.fill((2, 7), (2, 3), (3, 6), ROSE);
    c.fill((3, 6), (4, 5), (3, 6), SLATE);
    c.fill((4, 5), (6, 7), (4, 5), ROSE);
    // the square sun, a tiny ember on the top stone
    c.set(4, 8, 4, EMBER);
    c.set(5, 8, 4, EMBER);
    c.set(4, 8, 5, GOLD);
    c.set(5, 8, 5, EMBER);
    c.done()
}

fn barrel() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for y in 0..=8 {
        let r: f32 = match y {
            0 | 8 => 3.0,
            1 | 7 => 3.5,
            _ => 3.9,
        };
        let col = if y == 2 || y == 6 { SLATE } else { WOOD };
        c.disc(4.5, 4.5, r, y, y, col);
    }
    c.disc(4.5, 4.5, 2.5, 8, 8, WOOD_D);
    // staves: light vertical strips
    for &(x, z) in &[(1, 4), (8, 5), (4, 1), (5, 8)] {
        for y in 3..=5 {
            c.set(x, y, z, WOOD_L);
        }
    }
    c.done()
}

fn crate_box() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.fill((1, 8), (0, 7), (1, 8), WOOD_L);
    // frame: darker edges and a diagonal brace on the faces
    for y in 0..=7 {
        for z in 1..=8 {
            for x in 1..=8 {
                let edge = [x == 1 || x == 8, y == 0 || y == 7, z == 1 || z == 8]
                    .iter()
                    .filter(|b| **b)
                    .count();
                if edge >= 2 {
                    c.set(x, y, z, WOOD_D);
                }
            }
        }
    }
    for i in 1..=6 {
        c.set(1 + i, i, 8, WOOD);
        c.set(8, i, 1 + i, WOOD);
    }
    c.done()
}

fn hay_bale() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.fill((0, 9), (0, 4), (2, 7), DRY);
    for x in 0..=9 {
        for z in 2..=7 {
            if hash(x as u32, z as u32).is_multiple_of(3) {
                c.set(x, 4, z, DRY_L);
            }
        }
        for y in 0..=3 {
            if hash(x as u32 + 40, y as u32).is_multiple_of(4) {
                c.set(x, y, 2, DRY_D);
                c.set(x, y, 7, DRY_D);
            }
        }
    }
    // twine straps
    for &x in &[2, 7] {
        for y in 0..=4 {
            c.set(x, y, 2, WOOD_D);
            c.set(x, y, 7, WOOD_D);
        }
        for z in 2..=7 {
            c.set(x, 4, z, WOOD_D);
        }
    }
    c.done()
}

fn lantern_post() -> Vec<Voxel> {
    let mut c = Canvas::new();
    // stone footing, a tapered wooden post, an iron bracket and a hanging lantern with a lit core
    c.fill((3, 6), (0, 1), (3, 6), STONE);
    c.fill((3, 6), (1, 1), (3, 6), STONE_L);
    c.fill((4, 5), (2, 2), (4, 5), STONE);
    c.fill((4, 5), (3, 6), (4, 5), WOOD_D);
    c.fill((4, 5), (4, 5), (4, 5), WOOD);
    c.fill((3, 6), (7, 7), (3, 6), SLATE);
    for &(x, z) in &[(3, 3), (6, 3), (3, 6), (6, 6)] {
        c.column(x, z, 8, 8, SLATE);
    }
    c.fill((4, 5), (8, 8), (4, 5), GLOW);
    c.fill((4, 5), (9, 9), (4, 5), SLATE);
    for &(x, z) in &[
        (4, 3),
        (5, 3),
        (4, 6),
        (5, 6),
        (3, 4),
        (3, 5),
        (6, 4),
        (6, 5),
    ] {
        c.set(x, 8, z, mix(GLOW, EMBER, 0.45));
    }
    c.done()
}

fn signpost() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.column(3, 4, 0, 8, WOOD_D);
    c.fill((3, 8), (5, 7), (5, 5), WOOD_L);
    c.set(9, 6, 5, WOOD_L);
    c.fill((1, 2), (3, 4), (5, 5), WOOD);
    // painted marks
    for &x in &[4, 6] {
        c.set(x, 6, 5, WOOD_D);
    }
    c.set(5, 5, 5, WOOD_D);
    c.set(5, 7, 5, WOOD_D);
    c.done()
}

fn fence() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for &x in &[0, 8] {
        c.fill((x, x + 1), (0, 6), (4, 5), WOOD);
        c.fill((x, x + 1), (7, 7), (4, 5), WOOD_L);
    }
    c.fill((2, 7), (2, 3), (4, 4), WOOD_L);
    c.fill((2, 7), (5, 5), (4, 4), WOOD_L);
    c.done()
}

fn bucket() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for y in 0..=4 {
        let r: f32 = if y == 0 { 2.3 } else { 2.8 };
        c.disc(
            4.5,
            4.5,
            r,
            y,
            y,
            if y == 1 || y == 4 { SLATE } else { WOOD },
        );
    }
    c.disc(4.5, 4.5, 2.2, 4, 4, WATER);
    // handle arc
    c.set(2, 5, 4, SLATE);
    c.set(7, 5, 4, SLATE);
    c.fill((2, 7), (6, 6), (4, 4), SLATE);
    c.set(2, 6, 4, SLATE);
    c.done()
}

fn flower_pot() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for y in 0..=3 {
        c.disc(
            4.5,
            4.5,
            if y == 3 { 3.2 } else { 2.6 },
            y,
            y,
            if y == 3 {
                mix(TERRA, WHITE, 0.15)
            } else {
                TERRA
            },
        );
    }
    c.disc(4.5, 4.5, 2.4, 3, 3, BARK);
    for &(x, z, h, col) in &[
        (4, 4, 7, RED),
        (3, 5, 6, GOLD),
        (6, 4, 6, PINK),
        (5, 6, 5, ORANGE),
    ] {
        c.column(x, z, 4, h - 1, LEAF);
        c.set(x, h, z, col);
        c.set(x + 1, h, z, col);
        c.set(x, h, z + 1, mix(col, WHITE, 0.25));
    }
    c.done()
}

fn stump() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.disc(4.5, 4.5, 3.6, 0, 3, BARK);
    c.disc(4.5, 4.5, 3.0, 4, 4, WOOD_L);
    c.disc(4.5, 4.5, 2.0, 4, 4, WOOD);
    c.disc(4.5, 4.5, 1.0, 4, 4, WOOD_L);
    c.set(4, 4, 4, WOOD_D);
    c.set(2, 5, 3, LEAF);
    c.set(3, 5, 3, LEAF_L);
    c.done()
}

fn log_fallen() -> Vec<Voxel> {
    let mut c = Canvas::new();
    for x in 0..=9 {
        for y in 0..=4 {
            for z in 2..=7 {
                let (dy, dz) = (y as f32 - 2.0, z as f32 - 4.5);
                if dy * dy + dz * dz <= 5.4 {
                    c.set(
                        x,
                        y,
                        z,
                        if hash(x as u32, z as u32 + y as u32 * 9).is_multiple_of(5) {
                            WOOD_D
                        } else {
                            BARK
                        },
                    );
                }
            }
        }
    }
    for &(y, z, col) in &[
        (2, 4, WOOD_D),
        (2, 5, WOOD),
        (1, 4, WOOD),
        (3, 4, WOOD),
        (3, 5, WOOD_L),
        (1, 5, WOOD_L),
        (2, 3, WOOD_L),
    ] {
        c.set(9, y, z, col);
    }
    // moss on top
    for x in 2..=6 {
        c.set(x, 4, 4, LEAF);
        if x % 2 == 0 {
            c.set(x, 4, 5, LEAF_L);
        }
    }
    c.done()
}

/// A mossy boulder: a lumpy grey mound about eight voxels across, moss on its top and shaded side, a few lighter chips.
fn mossy_boulder() -> Vec<Voxel> {
    const MOSS_D: Rgb = [0x4E, 0x6E, 0x3A];
    const MOSS: Rgb = [0x6A, 0x8C, 0x46];
    let mut c = Canvas::new();
    c.ellipsoid([4.5, 2.2, 4.5], [4.1, 3.0, 3.7], |x, y, z| {
        let h = hash(x as u32 * 7, z as u32 + y as u32 * 13);
        if y >= 4 {
            if h.is_multiple_of(3) {
                MOSS_D
            } else {
                MOSS
            }
        } else if y == 3 && h.is_multiple_of(2) {
            MOSS_D
        } else if h.is_multiple_of(5) {
            STONE_L
        } else {
            STONE
        }
    });
    c.ellipsoid([7.0, 1.0, 2.5], [2.0, 1.4, 1.8], |x, y, z| {
        if y >= 2 && hash(x as u32, z as u32).is_multiple_of(2) {
            MOSS
        } else {
            STONE
        }
    });
    c.done()
}

fn rabbit() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.ellipsoid([3.5, 2.5, 4.5], [3.2, 2.5, 2.4], |_, y, _| {
        if y == 0 {
            mix(FUR_RABBIT, DUSK, 0.3)
        } else {
            FUR_RABBIT
        }
    });
    // head and ears
    c.fill((6, 8), (3, 5), (4, 5), FUR_RABBIT);
    c.fill((7, 7), (5, 8), (3, 3), FUR_RABBIT);
    c.fill((7, 7), (5, 8), (6, 6), FUR_RABBIT);
    c.set(7, 7, 3, ROSE);
    c.set(7, 7, 6, ROSE);
    c.set(8, 4, 4, NIGHT);
    c.set(8, 4, 5, NIGHT);
    c.set(9, 3, 4, PINK);
    c.set(8, 3, 4, WHITE);
    c.set(8, 3, 5, WHITE);
    // tail and feet
    c.set(0, 2, 4, WHITE);
    c.set(0, 2, 5, WHITE);
    c.set(0, 1, 4, WHITE);
    c.fill((5, 6), (0, 0), (2, 3), mix(FUR_RABBIT, DUSK, 0.2));
    c.fill((5, 6), (0, 0), (6, 7), mix(FUR_RABBIT, DUSK, 0.2));
    c.done()
}

fn robin() -> Vec<Voxel> {
    let mut c = Canvas::new();
    // plump body, orange breast toward +x, brown back, tail up behind, legs and a small gold beak
    c.ellipsoid([4.0, 3.5, 4.5], [3.3, 2.6, 2.4], |x, y, _| {
        if x >= 4 && y <= 4 {
            ORANGE
        } else if y >= 5 {
            ROBIN_BACK
        } else {
            mix(ROBIN_BACK, CREAM, 0.4)
        }
    });
    c.fill((5, 7), (5, 7), (4, 5), ROBIN_BACK);
    c.fill((7, 7), (4, 5), (4, 5), ORANGE);
    c.set(7, 6, 3, NIGHT);
    c.set(7, 6, 6, NIGHT);
    c.set(8, 6, 4, GOLD);
    c.set(8, 6, 5, GOLD);
    c.set(8, 5, 4, mix(GOLD, ORANGE, 0.5));
    // wing and tail
    c.fill((2, 4), (3, 4), (2, 2), SLATE);
    c.fill((2, 4), (3, 4), (7, 7), SLATE);
    c.fill((0, 1), (3, 4), (4, 5), SLATE);
    c.set(0, 5, 4, SLATE);
    c.set(0, 5, 5, SLATE);
    for &z in &[4, 5] {
        c.set(4, 1, z, SPINE);
        c.set(4, 0, z, GOLD);
        c.set(5, 0, z, GOLD);
    }
    c.done()
}

fn hedgehog() -> Vec<Voxel> {
    let mut c = Canvas::new();
    c.ellipsoid([4.0, 2.5, 4.5], [3.8, 2.6, 3.0], |x, y, z| {
        if hash(x as u32, y as u32 * 11 + z as u32).is_multiple_of(3) {
            WOOD_D
        } else {
            SPINE
        }
    });
    c.fill((7, 8), (0, 2), (4, 5), CREAM);
    c.set(9, 1, 4, NIGHT);
    c.set(9, 1, 5, NIGHT);
    c.fill((2, 3), (0, 0), (3, 3), WOOD_D);
    c.fill((2, 3), (0, 0), (6, 6), WOOD_D);
    c.done()
}

fn fox() -> Vec<Voxel> {
    let mut c = Canvas::new();
    // a fox sitting, facing +x
    c.fill((2, 5), (0, 4), (3, 6), FUR_FOX);
    c.fill((3, 4), (0, 2), (3, 6), WHITE); // chest toward +x handled below
    c.fill((2, 2), (0, 4), (3, 6), FUR_FOX);
    c.fill((5, 6), (0, 1), (3, 3), DUSK); // front paws
    c.fill((5, 6), (0, 1), (6, 6), DUSK);
    c.fill((5, 6), (2, 3), (4, 5), WHITE); // chest ruff
                                           // head
    c.fill((5, 8), (5, 7), (3, 6), FUR_FOX);
    c.fill((8, 9), (5, 6), (4, 5), WHITE);
    c.set(9, 6, 4, NIGHT);
    c.set(9, 5, 4, NIGHT);
    // ears
    for &z in &[3, 6] {
        c.set(6, 8, z, FUR_FOX);
        c.set(6, 9, z, DUSK);
    }
    c.set(8, 7, 3, NIGHT);
    c.set(8, 7, 6, NIGHT);
    // tail curling along the ground behind
    c.fill((0, 1), (0, 2), (4, 5), FUR_FOX);
    c.fill((0, 0), (0, 1), (6, 7), FUR_FOX);
    c.set(0, 0, 7, WHITE);
    c.set(0, 1, 7, WHITE);
    c.done()
}

/// Grid of the flying animals: twenty cells per block edge, a twentieth of a block per cell.
pub const FLY_GRID: u8 = 20;

/// A songbird in flight, facing +x, wings spread along z. `up` raises the wing tips (the top of the flap).
fn bird(up: bool) -> Vec<Voxel> {
    let mut c = Canvas::with_grid(FLY_GRID as i32);
    // plump body: cream belly underneath, brown back, orange breast toward +x
    c.ellipsoid([10.0, 9.0, 10.0], [5.8, 3.6, 3.3], |x, y, _| {
        if y <= 7 {
            CREAM
        } else if x >= 13 && y <= 9 {
            ORANGE
        } else {
            ROBIN_BACK
        }
    });
    // head, dark crown, pale throat
    c.ellipsoid([14.5, 11.5, 10.0], [2.9, 2.7, 2.7], |_, y, _| {
        if y >= 12 {
            mix(ROBIN_BACK, DUSK, 0.25)
        } else {
            ROBIN_BACK
        }
    });
    c.fill((16, 17), (10, 10), (9, 10), GOLD); // beak
    c.set(15, 11, 8, NIGHT); // eyes on the head sides
    c.set(15, 11, 12, NIGHT);
    // forked tail at -x
    c.fill((2, 4), (7, 8), (8, 9), SLATE);
    c.fill((2, 4), (7, 8), (11, 12), SLATE);
    // wings: eight chords each side. A chord moves out along z, sweeps back toward -x, narrows toward the
    // tip, and rises (up) or drops (down) with the flap.
    for side in [-1i32, 1] {
        for d in 0..8i32 {
            let z = if side < 0 { 7 - d } else { 12 + d };
            let fd = d as f32;
            let cx = 10.0 - 0.6 * fd;
            let half = (4.2 - fd * 0.35).max(1.5);
            let y = if up {
                10 + (fd * 0.7).round() as i32
            } else {
                10 - (fd * 0.6).round() as i32
            };
            let col = if d >= 5 {
                DUSK // primary tips
            } else if d % 2 == 0 {
                SLATE
            } else {
                mix(SLATE, CREAM, 0.2) // a pale row of secondaries
            };
            let lo = (cx - half).round() as i32;
            let hi = (cx + half).round() as i32;
            for x in lo..=hi {
                c.set(x, y, z, col);
                if d <= 2 {
                    c.set(x, y - 1, z, mix(col, ROBIN_BACK, 0.3)); // thicker at the root
                }
            }
        }
    }
    c.done()
}

/// A bat in flight, facing +x. Its wings are leathery membrane between long finger bones, so it is
/// violet-dark with a scalloped trailing edge, large ears, and no feathers or beak. Distinct from the bird.
fn bat(up: bool) -> Vec<Voxel> {
    let mut c = Canvas::with_grid(FLY_GRID as i32);
    let fur = mix(NIGHT, DUSK, 0.5);
    let membrane = mix(DUSK, VIOLET, 0.4);
    let bone = mix(NIGHT, DUSK, 0.2);
    // body and head
    c.ellipsoid([10.0, 9.0, 10.0], [2.6, 2.6, 2.2], |_, _, _| fur);
    c.ellipsoid([13.0, 11.0, 10.0], [1.6, 1.6, 1.6], |_, _, _| fur);
    // ears: tall and pointed, a dark rim
    for z in [9, 11] {
        c.fill((12, 12), (13, 15), (z, z), fur);
        c.set(12, 16, z, bone);
    }
    c.set(14, 11, 9, GOLD); // eyes
    c.set(14, 11, 11, GOLD);
    // wings: a shoulder at the body, a finger bone to each of four tips, membrane between them with
    // a scalloped lower edge. The membrane is two cells thick in x.
    let y_tip = if up { 17.0 } else { 7.0 };
    for side in [-1i32, 1] {
        for k in 0..8i32 {
            let z = if side < 0 { 8 - k } else { 12 + k };
            let t = (k as f32 + 1.0) / 8.0;
            let top = (12.0 + (y_tip - 12.0) * t).round() as i32;
            let sag = if k % 2 == 1 { 1 } else { 0 };
            let bottom = (9.0 + (top as f32 - 12.0) * 0.4).round() as i32 - sag;
            for y in bottom.max(0)..=top {
                let edge = y == bottom || y == top;
                let col = if edge {
                    mix(membrane, LILAC, 0.25)
                } else {
                    membrane
                };
                for x in 9..=10 {
                    c.set(x, y, z, col);
                }
            }
            // finger bone along the leading edge
            c.set(10, top, z, bone);
        }
    }
    c.done()
}

/// A butterfly with its wings open, facing +x. `up` raises the wings' tips; the flap alternates the two poses.
fn butterfly(up: bool) -> Vec<Voxel> {
    let mut c = Canvas::with_grid(FLY_GRID as i32);
    // body and head, a dark thorax with a pale stripe
    c.fill((8, 11), (9, 10), (9, 10), DUSK);
    c.fill((12, 12), (10, 11), (9, 10), NIGHT);
    c.set(9, 10, 9, CREAM);
    c.set(9, 10, 10, CREAM);
    // antennae with gold tips
    c.set(13, 12, 9, DUSK);
    c.set(14, 13, 8, DUSK);
    c.set(15, 14, 8, GOLD);
    c.set(13, 12, 10, DUSK);
    c.set(14, 13, 11, DUSK);
    c.set(15, 14, 11, GOLD);
    for side in [-1i32, 1] {
        // forewing: long, rounded at the tip, orange with cream spots and a dark edge
        for d in 0..8i32 {
            let z = if side < 0 { 9 - d } else { 10 + d };
            let fd = d as f32;
            let cx = 10.5 - 0.3 * fd;
            let half = 3.5 - fd * 0.25;
            let y = if up {
                10 + (fd * 0.9).round() as i32
            } else {
                10 - (fd * 0.4).round() as i32
            };
            for x in (cx - half).round() as i32..=(cx + half).round() as i32 {
                let col = if d >= 6 {
                    DUSK
                } else if (x + d) % 3 == 0 {
                    CREAM
                } else if (x + d) % 2 == 0 {
                    ORANGE
                } else {
                    EMBER
                };
                c.set(x, y, z, col);
            }
        }
        // hindwing: smaller, darker orange, sitting behind the forewing
        for d in 0..5i32 {
            let z = if side < 0 { 9 - d } else { 10 + d };
            let fd = d as f32;
            let cx = 9.0 - 0.2 * fd;
            let half = 2.5 - fd * 0.3;
            let y = if up {
                10 + (fd * 0.6).round() as i32
            } else {
                10 - (fd * 0.3).round() as i32
            };
            for x in (cx - half).round() as i32..=(cx + half).round() as i32 {
                let col = if d >= 3 { DUSK } else { BRACKEN };
                c.set(x, y, z, col);
            }
        }
    }
    c.done()
}

/// What a template is for, so the game can group them when it places them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Grass,
    Flower,
    Fungus,
    Debris,
    Prop,
    Critter,
}

pub struct Sprite {
    pub name: &'static str,
    pub kind: Kind,
    /// Cells per block edge: `GRID` (10) for most templates, 20 for the flying animals.
    pub grid: u8,
    pub voxels: Vec<Voxel>,
}

/// Every template, in a fixed order. The index in this list is the sprite's stable id in the game.
pub fn all() -> Vec<Sprite> {
    use Kind::*;
    let s = |name, kind, voxels| Sprite {
        name,
        kind,
        grid: GRID,
        voxels,
    };
    let fine = |name, kind, voxels| Sprite {
        name,
        kind,
        grid: FLY_GRID,
        voxels,
    };
    vec![
        s("grass_seed", Grass, grass_seed()),
        s("wheat", Grass, wheat()),
        s("reeds", Grass, reeds()),
        s("daisy_white", Flower, daisy(WHITE)),
        s("daisy_pink", Flower, daisy(PINK)),
        s("marigold", Flower, marigold()),
        s("aster", Flower, aster()),
        s("poppy_red", Flower, poppy(RED)),
        s("poppy_orange", Flower, poppy(ORANGE)),
        s("heather", Flower, heather()),
        s("sunflower", Flower, sunflower()),
        s("cornflower", Flower, cornflower()),
        s("lavender", Flower, lavender()),
        s("buttercup", Flower, buttercup()),
        s("foxglove", Flower, foxglove()),
        s("rose", Flower, rose()),
        s("clover", Flower, clover()),
        s("yarrow", Flower, yarrow()),
        s("mushroom_red", Fungus, mushroom_red()),
        s("mushroom_brown", Fungus, mushroom_brown()),
        s("pumpkin", Debris, pumpkin()),
        s("leaf_pile", Debris, leaf_pile()),
        s("pebbles", Debris, pebbles()),
        s("mossy_boulder", Debris, mossy_boulder()),
        s("petal_drift_1", Debris, cherry_petals(1)),
        s("petal_drift_2", Debris, cherry_petals(2)),
        s("petal_drift_3", Debris, cherry_petals(3)),
        s("petal_drift_4", Debris, cherry_petals(4)),
        s("litter_drift_1", Debris, maple_leaf_litter(1)),
        s("litter_drift_2", Debris, maple_leaf_litter(2)),
        s("litter_drift_3", Debris, maple_leaf_litter(3)),
        s("litter_drift_4", Debris, maple_leaf_litter(4)),
        s("moss_mat", Debris, moss_carpet()),
        s("cairn_small", Debris, cairn_small()),
        s("stump", Debris, stump()),
        s("log_fallen", Debris, log_fallen()),
        s("barrel", Prop, barrel()),
        s("crate", Prop, crate_box()),
        s("hay_bale", Prop, hay_bale()),
        s("lantern_post", Prop, lantern_post()),
        s("signpost", Prop, signpost()),
        s("fence", Prop, fence()),
        s("bucket", Prop, bucket()),
        s("flower_pot", Prop, flower_pot()),
        s("rabbit", Critter, rabbit()),
        s("robin", Critter, robin()),
        s("hedgehog", Critter, hedgehog()),
        s("fox", Critter, fox()),
        // Flying animals, on the 1/20 grid. Ids appended at the end so earlier ids stay put. Each has two
        // wing poses (flap up, flap down) to swap between in the game.
        fine("bird_flap_up", Critter, bird(true)),
        fine("bird_flap_down", Critter, bird(false)),
        fine("bat_flap_up", Critter, bat(true)),
        fine("bat_flap_down", Critter, bat(false)),
        fine("butterfly_up", Critter, butterfly(true)),
        fine("butterfly_down", Critter, butterfly(false)),
    ]
    .into_iter()
    // The crops, wheat and barley, eight stages and two variants each (`crop_models`), on a 20 grid in a box one and a
    // half blocks high.
    .chain(
        crate::crop_models::all()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Grass,
                grid: crate::crop_models::GRID,
                voxels,
            }),
    )
    // The lantern's states (`models`), on a 16 grid. Appended last so earlier ids stay put.
    .chain(
        crate::models::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The fences' posts and rails (`carpentry`), on the same grid.
    .chain(
        crate::carpentry::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The beds: every colour, facing and half, on the same grid.
    .chain(
        crate::beds::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The doors: every wood, shape and half, on the same grid.
    .chain(
        crate::doors::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The banners: every colour and state, a sprite per cell.
    .chain(
        crate::banners::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The signs: every wood and state.
    .chain(
        crate::signs::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The cactus: the capped top and the plain stem.
    .chain(
        crate::cactus::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The sugarcane: the bladed top and the plain stem.
    .chain(
        crate::sugarcane::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The bluebell and the woven carpets (13 Dec 2026), after every older sprite so earlier ids stay put.
    .chain(std::iter::once(Sprite {
        name: "bluebell",
        kind: Flower,
        grid: GRID,
        voxels: bluebell(),
    }))
    .chain(carpet_sprites().into_iter().map(|(name, voxels)| Sprite {
        name,
        kind: Debris,
        grid: GRID,
        voxels,
    }))
    // The trapdoors: every wood and state.
    .chain(
        crate::trapdoors::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The fence gates: every wood and state.
    .chain(
        crate::fence_gates::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The cherry bush: one model per stage.
    .chain(
        crate::cherry_bush::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The saplings: a sprout and a young tree for each kind.
    .chain(
        crate::saplings::sprites()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The iron bars' rods and links (17 Dec 2026), and the chain and lantern pieces drawn turned (`chains`), last so
    // earlier ids stay put.
    .chain(
        crate::iron_bars::sprites()
            .into_iter()
            .chain(crate::chains::extra_sprites())
            .map(|(name, voxels)| Sprite {
                name,
                kind: Prop,
                grid: crate::models::GRID,
                voxels,
            }),
    )
    // The grass, ferns, dry grass and red shrub in their model variants (`grass_models`, 17 Dec 2026).
    .chain(
        crate::grass_models::models()
            .into_iter()
            .map(|(name, voxels)| Sprite {
                name,
                kind: Grass,
                grid: GRID,
                voxels,
            }),
    )
    .collect()
}

/// Adds every template to a `Library` (full detail and half detail via `fine::coarse`), in `all()` order.
/// Returns the library and each sprite's name and library id.
pub fn build_library() -> (Library, Vec<(&'static str, u32)>) {
    let mut lib = Library::new();
    let ids = all()
        .into_iter()
        .map(|s| {
            (
                s.name,
                lib.add_box(&s.voxels, side_of(s.name, s.grid), s.grid),
            )
        })
        .collect();
    (lib, ids)
}

/// One entry of the world's sprite library: a template, and the ground colour it is tinted to (None for
/// the untinted original).
pub struct Entry {
    pub name: &'static str,
    pub tint: Option<[u8; 3]>,
    /// Lightness step of a tinted plant: 0 darker, 1 as the ground, 2 lighter.
    pub step: u8,
    pub voxels: Vec<Voxel>,
    pub grid: u8,
}

/// Recolours a plant: each voxel keeps its brightness relative to the template's mid green, and takes the hue
/// of `ground`. Brightness steps stay (dark foot, mid, light tip), so faces still merge.
fn tinted(voxels: &[Voxel], ground: Rgb, step: u8) -> Vec<Voxel> {
    let shift = [0.94f32, 1.0, 1.06][step as usize % 3];
    let lum = |c: Rgb| (c[0] as f32 + c[1] as f32 + c[2] as f32) / 3.0;
    let base = lum(LEAF);
    voxels
        .iter()
        .map(|v| {
            let tip = crate::grass_models::TIPS.contains(&v.rgb);
            // A variant's coloured tip takes the tint between the mid and light bands' brightness (brighter read as
            // pale pebbles in the headless captures), then keeps part of its own hue.
            let l = if tip {
                (lum(LEAF) + lum(LEAF_L)) / 2.0
            } else {
                lum(v.rgb)
            };
            let k = (l / base * 1.15).clamp(0.8, 1.5) * shift;
            let m = |i: usize| (ground[i] as f32 * k).round().clamp(0.0, 255.0) as u8;
            let rgb = [m(0), m(1), m(2)];
            Voxel {
                rgb: if tip {
                    mix(rgb, v.rgb, crate::grass_models::TIP_KEEP)
                } else {
                    rgb
                },
                ..*v
            }
        })
        .collect()
}

/// Everything the world draws, in library order: the templates, then the grassy ones again in each biome's
/// ground colour (`placement::TINTED`, `placement::tints`). The index in this list is the prop id.
pub fn world_entries() -> &'static [Entry] {
    static ENTRIES: std::sync::OnceLock<Vec<Entry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(build_world_entries)
}

/// Builds `world_entries` (once: the library, the sprite index, sway, heavy and seasonal tables all read it).
fn build_world_entries() -> Vec<Entry> {
    let base = all();
    let mut out: Vec<Entry> = base
        .iter()
        .map(|s| Entry {
            name: s.name,
            tint: None,
            step: 1,
            voxels: s.voxels.clone(),
            grid: s.grid,
        })
        .collect();
    for t in crate::placement::tints() {
        for s in base.iter().filter(|s| crate::placement::is_tinted(s.name)) {
            for step in crate::placement::STEPS {
                out.push(Entry {
                    name: s.name,
                    tint: Some(t),
                    step,
                    voxels: tinted(&s.voxels, t, step),
                    grid: s.grid,
                });
            }
        }
    }
    out
}

/// How far a plant bends in the wind, 0 (stiff) to 1, for a sprite of `kind`.
///
/// Wind is automatic: the explicit table below tunes known plants, and anything else that is a plant by kind (every
/// `Grass` and `Flower` sprite) or by name (saplings, cane tops, bushes, garden weeds) gets a default sway, so a new
/// plant model moves without anyone remembering to list it. Only a name in `STIFF_PLANTS`, or a thing that is not a
/// plant, stays still. Blocks stacked in a column (cane stems, cactus) stay still: each block's foot is fixed, so a
/// swaying stem would tear from the one above it; only the free top moves.
fn sway_of(name: &str, kind: Kind) -> f32 {
    let t = tuned_sway(name);
    if t > 0.0 {
        return t;
    }
    if STIFF_PLANTS.contains(&name) {
        return 0.0;
    }
    match kind {
        Kind::Grass | Kind::Flower => return 0.6,
        _ => {}
    }
    // Plants made as model blocks or garden props, by a word in the name.
    if name.starts_with("model_sapling_") {
        0.45
    } else if name == "model_cane_top" {
        0.5
    } else if name.starts_with("model_cherry_bush") {
        0.3
    } else if matches!(
        name,
        "garden_tall_weeds"
            | "garden_sunflower_stalk"
            | "garden_thornbush"
            | "garden_bramble_patch"
    ) {
        0.4
    } else {
        0.0
    }
}

/// Plants that must not sway (none yet): a name here keeps the default from applying.
const STIFF_PLANTS: &[&str] = &[];

fn tuned_sway(name: &str) -> f32 {
    match crate::grass_models::family_of(name) {
        "grass_tall" | "grass_tall_sparse" | "grass_dry" | "grass_seed" | "wheat" | "reeds" => 1.0,
        // The crops stand straight on the grid (Nate, 14 Dec 2026): a gentle sway only. One and a half blocks high,
        // and the lean grows with the square of the height, so this keeps the tips within a cell or two.
        // Root crops are under a block high (carrot tops 0.95), and the lean grows with the square of the height and is
        // cut to voxel steps (0.1), so at 0.22 their tips rounded to no movement: they get more (Nate, 18 Dec).
        n if n.starts_with("crop_carrot_") || n.starts_with("crop_potato_") => 0.55,
        n if crate::crop_models::is_crop_sprite(n) => 0.22,
        "grass_short" | "grass_short_sparse" | "fern" | "fern_maple" | "bracken" => 0.55,
        "red_shrub" => 0.3,
        // Twice the height, and the lean grows with the square of it (fine.wgsl), so less sway keeps the tip at about
        // twice the reach of a block-high plant rather than four times.
        "grass_double" => 0.5,
        "fern_double" | "fern_maple_double" => 0.35,
        "daisy_white" | "daisy_pink" | "aster" | "poppy_red" | "poppy_orange" | "heather"
        | "marigold" | "sunflower" | "bluebell" => 0.8,
        _ => 0.0,
    }
}

/// The wind sway of every prop in `world_library`, by prop id.
pub fn world_sway() -> Vec<f32> {
    let kinds: std::collections::HashMap<&str, Kind> =
        all().iter().map(|s| (s.name, s.kind)).collect();
    let mut out: Vec<f32> = world_entries()
        .iter()
        .map(|e| sway_of(e.name, kinds.get(e.name).copied().unwrap_or(Kind::Prop)))
        .collect();
    out.extend(crate::sea_props::sways());
    out
}

/// Whether each prop in `world_library` is costly enough to drop to half detail sooner (the ferns and the double-tall
/// plants and the cherry bushes, a few thousand vertices each; see `terrane_props::PropTraits::heavy`), by prop id.
pub fn world_heavy() -> Vec<bool> {
    let heavy = |n: &str| {
        crate::grass_models::is_double(n)
            || matches!(
                crate::grass_models::family_of(n),
                "fern" | "fern_maple" | "bracken"
            )
            || n.starts_with("model_cherry_bush_")
            || crate::crop_models::is_crop_sprite(n)
    };
    let mut out: Vec<bool> = world_entries().iter().map(|e| heavy(e.name)).collect();
    out.extend(std::iter::repeat_n(false, crate::sea_props::forms().len()));
    out
}

/// Whether each prop in `world_library` takes the season's colours (the biome-tinted grasses and ferns, like the
/// ground they grow on), by prop id.
pub fn world_seasonal() -> Vec<bool> {
    let mut out: Vec<bool> = world_entries().iter().map(|e| e.tint.is_some()).collect();
    out.extend(std::iter::repeat_n(false, crate::sea_props::forms().len()));
    out
}

/// The world's library: `world_entries` added in order, so entry `i` is prop id `i`.
///
/// The meshes are built on several threads (`Library::from_boxes`; the ids and meshes are the same as one at a time):
/// the grass variants (17 Dec 2026) made the library about a third bigger, and this keeps its start-up time below what
/// it was. `TERRANE_LIB_THREADS=<n>` sets the thread count (1 builds them on one thread, as before).
pub fn world_library() -> Library {
    let forms = crate::sea_props::forms();
    let mut items: Vec<(&[Voxel], u8, u8)> = world_entries()
        .iter()
        .map(|e| (e.voxels.as_slice(), side_of(e.name, e.grid), e.grid))
        .collect();
    // The seabed's pool follows the sprites, so its ids come after every sprite id (`sea_props::first_id`).
    items.extend(forms.iter().map(|f| {
        (
            f.voxels.as_slice(),
            crate::sea_props::BOX,
            crate::sea_props::GRID,
        )
    }));
    let threads = std::env::var("TERRANE_LIB_THREADS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get().min(8))
                .unwrap_or(1)
        });
    Library::from_boxes(&items, threads)
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::fine::{coarse, mesh_greedy_box};

    #[test]
    fn every_plant_sprite_sways() {
        for s in all() {
            let plant = matches!(s.kind, Kind::Grass | Kind::Flower)
                || s.name.starts_with("model_sapling_")
                || s.name.starts_with("crop_")
                || s.name.starts_with("model_cherry_bush");
            if plant && !STIFF_PLANTS.contains(&s.name) {
                assert!(
                    sway_of(s.name, s.kind) > 0.0,
                    "{} is a plant but stiff in wind",
                    s.name
                );
            }
        }
    }

    #[test]
    fn templates_fit_and_are_nonempty() {
        for s in all() {
            assert!(!s.voxels.is_empty(), "{} is empty", s.name);
            for v in &s.voxels {
                assert!(
                    v.x < s.grid && v.z < s.grid && v.y < side_of(s.name, s.grid),
                    "{} outside grid",
                    s.name
                );
            }
        }
    }

    #[test]
    fn names_are_unique_and_count_is_stable() {
        let all = all();
        let mut names: Vec<_> = all.iter().map(|s| s.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all.len());
        // 275 before the beds (the chest adds eight), then 16 colours x 8 shapes of bed (`beds::sprites`). The cherry
        // wood adds 16 door halves and 9 fence shapes; the petal and litter drifts (4 stages each) and the moss mat 9; the 15 stone walls 135 (9 pieces each); the 2 cactus and 2 sugarcane sprites; the 4 cherry bush stages; the bluebell and the 16 carpet mats.
        let beds = crate::blocks::BEDS.len() * terrane_core::bed::Bed::COUNT;
        let trapdoors = crate::blocks::TRAPDOORS.len() * 16; // 16 states a wood (`trapdoors::sprites`)
        let signs = crate::blocks::SIGNS.len() * 8;
        let gates = crate::blocks::FENCE_GATES.len() * 6; // 6 states a wood (`fence_gates::sprites`)
        let banners = crate::blocks::BANNERS.len() * 16; // 8 states a colour, a sprite per cell
        assert_eq!(
            all.len(),
            279 + 16
                + 9
                + 9
                + crate::blocks::WALLS.len() * 9 // the stone walls, 9 pieces each
                + 2
                + 2
                + 4
                + 18
                + 1
                + 16
                + 1
                + beds
                + trapdoors
                + signs
                + gates
                + banners
                // The barrel's eight states and the ladder's four (15 Dec 2026, `models::voxels_of`).
                + crate::barrel::BARREL.len()
                + crate::ladder::LADDER.len()
                + crate::chains::CHAIN.len() // the chain's six states
                + crate::iron_bars::SPRITES // the iron bars' rods and links
                + crate::chains::EXTRA_SPRITES // the turned chain and lantern pieces
                + crate::candles::CANDLES.len() * 8 // the candles: 17 waxes x 8 states
                + crate::cooking::BOARD_SPRITES.len() // the cutting board's four facings
                + crate::cake::SPRITES.len() // the carrot cake's four states
                + crate::garden_blocks::SPRITES.len() // the Garden's models
                + crate::flower_pots::SPRITES.len() // the flower pots' shapes
                + crate::plates::COUNT // the pressure plates, up and pressed
                + crate::villagers::stations::SPRITES.len() // the villager job blocks' facings
                // The crop models (`crop_models`) replace the seven old wheat stage sprites.
                + crate::crop_models::all().len()
                - 7
                // The grass, fern, dry grass and red shrub variants (`grass_models`) replace the 11 single sprites.
                + crate::grass_models::models().len()
                - 11
        );
    }

    #[test]
    fn vertex_budget_full_and_half() {
        for s in all() {
            let side = side_of(s.name, s.grid);
            let full = mesh_greedy_box(&s.voxels, side, s.grid).len();
            let half =
                mesh_greedy_box(&coarse(&s.voxels), side.div_ceil(2), s.grid.div_ceil(2)).len();
            // Ripe barley's hanging heads, dry leaves and long beards get a larger budget (Nate, 14 Dec: "draw
            // budget is fine"); it still drops to half detail early as a world-heavy sprite.
            let cap = if crate::crop_models::is_crop_sprite(s.name) {
                8000
            } else {
                6000
            };
            assert!(full > 0 && full < cap, "{} full {full}", s.name);
            assert!(
                half > 0 && half <= full,
                "{} half {half} vs full {full}",
                s.name
            );
        }
    }

    #[test]
    fn shade_is_never_black() {
        for s in all() {
            for v in &s.voxels {
                let sum: u32 = v.rgb.iter().map(|&c| c as u32).sum();
                assert!(sum >= 90, "{} has a near-black voxel {:?}", s.name, v.rgb);
            }
        }
    }

    #[test]
    fn sprites_touch_the_ground_and_are_deterministic() {
        for s in all() {
            // the flying animals are meant to hover
            if !s.name.starts_with("bird")
                && !s.name.starts_with("bat")
                && !s.name.starts_with("butterfly")
                // a hanging lantern reaches the top of its cell, not the floor
                && s.name != "model_lantern_hanging"
                // a lying chain runs through the middle of its cell
                && !s.name.starts_with("model_chain_wall")
                // rails and the corner rails run beside the post, at rail height
                && !(s.name.starts_with("model_fence_") && !s.name.ends_with("_post"))
                // a pane is cut off at its top and bottom rows; `panes` tests those rows
                && !s.name.starts_with("glass_pane_")
                // a trapdoor hung from the ceiling, or open, has its own box (`trapdoors` tests it)
                && !s.name.contains("_trapdoor")
                // a gate is two leaves of rails, at rail height like a fence's rails
                && !s.name.contains("_fence_gate")
                // a wall sign hangs on its wall at board height
                && !s.name.contains("_sign")
            {
                assert!(s.voxels.iter().any(|v| v.y == 0), "{} floats", s.name);
            }
        }
        let a: Vec<_> = all().into_iter().map(|s| s.voxels).collect();
        let b: Vec<_> = all().into_iter().map(|s| s.voxels).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn library_holds_all() {
        let (lib, ids) = build_library();
        assert_eq!(lib.prop_count(), ids.len());
    }
}
