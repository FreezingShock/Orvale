//! Orvale's gear models and inventory icons, made at run time from rules, so nothing is stored as an image.
//!
//! A piece of gear is a shape times a material palette, with a grade on top:
//! - The **shape** is one hand-drawn template per kind of gear (axe, cloak, locket). Shapes are fine voxels on
//!   the sprite system's 10-cell grid (one cell is a tenth of a block), so they share its `Canvas`, its colour
//!   jitter and its blue-purple shade.
//! - The **palette** is one per stat family (Oak, Iron, Honey, Pearl, Elements, Clay, Gems, Wool). Each item's
//!   material is its family, so a new tier of an existing shape is a new family and no new drawing.
//! - The **grade** (1 to 3, the item's tier) adds a rim light on exposed tops at grade 2, and a few glints at
//!   grade 3. Grade 1 is the plain piece.
//!
//! Two pictures come from one model:
//! - `model` is the voxel list for drops and held items. Pass it to `terrane_core::fine::mesh_greedy` or
//!   `build_library`.
//! - `icon` is the inventory picture: the same voxels ray-cast in one fixed isometric view into a grid of flat
//!   palette cells. No textures: each cell is a colour, or `None` for empty space around the piece.
//!
//! Pictures of every piece: `cargo run --release -p orvale --bin gearsheet -- <out_dir>`.

use crate::gameplay::stat::Family;
use crate::sprites::Canvas;
use std::f32::consts::PI;
use terrane_core::fine::{Library, Voxel};

/// Cells per block edge, as the sprite templates use.
pub const GRID: u8 = 10;
/// Side of the inventory icon, in cells (one pixel each).
pub const ICON_SIZE: usize = 32;

type Rgb = [u8; 3];

// Shared colours. The family palettes are in `mat`.
const DUSK: Rgb = [0x3B, 0x35, 0x50];
// Brighter than the sprites' GLOW (#FDFCC1): Canvas::done only leaves colours with channel sum >= 700
// alone, and #FDFCC1 sums to 698, so it would be jittered. This one sums to 739.
const GLOW: Rgb = [0xFF, 0xFE, 0xE8];
const HANDLE: Rgb = [0x66, 0x44, 0x3A];
const HANDLE_L: Rgb = [0x8A, 0x5E, 0x3C];

/// What a piece of gear looks like. One template per variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Axe,
    Pickaxe,
    Sickle,
    Rod,
    Blade,
    Paddle,
    Cloak,
    Vest,
    Boots,
    Charm,
    Ring,
    Locket,
    Lantern,
}

/// One piece of gear's art: its id (the same as `gameplay::data`), its shape and its material family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GearArt {
    pub key: &'static str,
    pub shape: Shape,
    pub family: Family,
}

/// Every piece of gear that has art. Tools, armour and accessories, in the order of the design doc
/// (`docs/game/STAT_GEAR_LOOP.md`). Add a row to add a piece; the shape must exist in `build`.
pub const GEAR: &[GearArt] = &[
    GearArt {
        key: "oak_axe",
        shape: Shape::Axe,
        family: Family::Oak,
    },
    GearArt {
        key: "iron_pickaxe",
        shape: Shape::Pickaxe,
        family: Family::Iron,
    },
    GearArt {
        key: "honey_sickle",
        shape: Shape::Sickle,
        family: Family::Honey,
    },
    GearArt {
        key: "pearl_rod",
        shape: Shape::Rod,
        family: Family::Pearl,
    },
    GearArt {
        key: "ember_blade",
        shape: Shape::Blade,
        family: Family::Elements,
    },
    GearArt {
        key: "clay_paddle",
        shape: Shape::Paddle,
        family: Family::Clay,
    },
    GearArt {
        key: "hearth_cloak",
        shape: Shape::Cloak,
        family: Family::Wool,
    },
    GearArt {
        key: "mossweave_vest",
        shape: Shape::Vest,
        family: Family::Wool,
    },
    GearArt {
        key: "lantern_boots",
        shape: Shape::Boots,
        family: Family::Iron,
    },
    GearArt {
        key: "seedling_charm",
        shape: Shape::Charm,
        family: Family::Oak,
    },
    GearArt {
        key: "pearl_ring",
        shape: Shape::Ring,
        family: Family::Pearl,
    },
    GearArt {
        key: "gem_locket",
        shape: Shape::Locket,
        family: Family::Gems,
    },
    GearArt {
        key: "moth_lantern",
        shape: Shape::Lantern,
        family: Family::Elements,
    },
];

/// The art for a gear id, or `None` if it has none.
pub fn art(key: &str) -> Option<&'static GearArt> {
    GEAR.iter().find(|g| g.key == key)
}

/// A piece's voxels on the 10-cell grid, ready for the mesher.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub key: &'static str,
    pub grade: u8,
    pub grid: u8,
    pub voxels: Vec<Voxel>,
}

/// An inventory picture: `size` by `size` cells, row by row from the top. `None` is empty space.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    pub size: usize,
    pub cells: Vec<Option<Rgb>>,
}

impl Icon {
    /// The colour at (`x`, `y`), counted from the top left, or `None` if it is empty or off the icon.
    pub fn at(&self, x: usize, y: usize) -> Option<Rgb> {
        if x < self.size && y < self.size {
            self.cells[y * self.size + x]
        } else {
            None
        }
    }
}

/// One family's palette: the body's dark, mid and light, and the trim used for rims and glints.
#[derive(Clone, Copy, Debug)]
pub struct Mat {
    pub dark: Rgb,
    pub mid: Rgb,
    pub light: Rgb,
    pub trim: Rgb,
}

/// The palette for a stat family. Colours come from the Orvale look (sunset autumn, no black).
pub fn mat(family: Family) -> Mat {
    match family {
        // Wood with autumn gold trim.
        Family::Oak => Mat {
            dark: [0x5E, 0x42, 0x3A],
            mid: [0x8A, 0x5E, 0x3C],
            light: [0xB0, 0x82, 0x54],
            trim: [0xE6, 0xCC, 0x7A],
        },
        // Blue-grey bar metal with a bright edge.
        Family::Iron => Mat {
            dark: [0x4A, 0x4E, 0x62],
            mid: [0x7E, 0x84, 0x94],
            light: [0xC4, 0xC8, 0xD2],
            trim: [0xF4, 0xEB, 0xD0],
        },
        // Amber comb.
        Family::Honey => Mat {
            dark: [0xA8, 0x6A, 0x1E],
            mid: [0xE0, 0x9A, 0x2E],
            light: [0xF7, 0xD0, 0x6A],
            trim: [0xFD, 0xF0, 0xB0],
        },
        // Nacre: cream with a pink sheen.
        Family::Pearl => Mat {
            dark: [0x8F, 0x9A, 0xB8],
            mid: [0xD8, 0xCF, 0xE0],
            light: [0xF4, 0xEE, 0xF6],
            trim: [0xF0, 0xC8, 0xD8],
        },
        // Ember red-orange, frost trim.
        Family::Elements => Mat {
            dark: [0x9E, 0x2A, 0x3C],
            mid: [0xE0, 0x7A, 0x2C],
            light: [0xF7, 0xB4, 0x5A],
            trim: [0xC8, 0xE8, 0xF0],
        },
        // Fired clay, glaze trim.
        Family::Clay => Mat {
            dark: [0x8A, 0x4A, 0x2E],
            mid: [0xB8, 0x64, 0x42],
            light: [0xD9, 0x90, 0x66],
            trim: [0xE8, 0xD9, 0xA8],
        },
        // Amethyst: violet body with a light facet.
        Family::Gems => Mat {
            dark: [0x4A, 0x2A, 0x7A],
            mid: [0x8A, 0x70, 0xC8],
            light: [0xB9, 0xA2, 0xE0],
            trim: [0xFD, 0xFC, 0xC1],
        },
        // Undyed wool with moss-green trim (the mossweave).
        Family::Wool => Mat {
            dark: [0xB8, 0xA8, 0x94],
            mid: [0xE8, 0xD9, 0xA8],
            light: [0xF4, 0xEB, 0xD0],
            trim: [0x6F, 0x8F, 0x3A],
        },
    }
}

// ---- drawing helpers ----

/// A straight run of cells from `a` to `b`, in cell coordinates. Both ends are included.
fn line(c: &mut Canvas, a: [f32; 3], b: [f32; 3], col: Rgb) {
    let span = (0..3).map(|i| (b[i] - a[i]).abs()).fold(0.0f32, f32::max);
    let steps = (span * 2.0).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let p = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        c.set(
            p[0].round() as i32,
            p[1].round() as i32,
            p[2].round() as i32,
            col,
        );
    }
}

/// Runs of `line`s through each point in turn.
fn polyline(c: &mut Canvas, pts: &[[f32; 3]], col: Rgb) {
    for w in pts.windows(2) {
        line(c, w[0], w[1], col);
    }
}

/// A closed ring in the plane z = `z`, centred on (`cx`, `cy`).
fn ring_xy(c: &mut Canvas, cx: f32, cy: f32, r: f32, z: f32, col: Rgb) {
    let pts: Vec<[f32; 3]> = (0..=48)
        .map(|i| {
            let a = 2.0 * PI * i as f32 / 48.0;
            [cx + r * a.cos(), cy + r * a.sin(), z]
        })
        .collect();
    polyline(c, &pts, col);
}

// ---- shapes: each draws one piece, standing on the floor, facing +x ----

fn axe(c: &mut Canvas, m: &Mat) {
    line(c, [4.0, 0.0, 4.0], [4.0, 7.0, 4.0], HANDLE);
    c.fill((3, 6), (6, 8), (4, 4), m.mid); // head
    c.fill((7, 7), (5, 8), (4, 4), m.light); // cutting edge
    c.set(2, 7, 4, m.dark); // poll
}

fn pickaxe(c: &mut Canvas, m: &Mat) {
    line(c, [4.0, 0.0, 4.0], [4.0, 7.0, 4.0], HANDLE);
    c.fill((2, 7), (7, 8), (4, 4), m.mid); // bar across the top
    for p in [(1, 7, 4), (8, 7, 4), (0, 6, 4), (9, 6, 4)] {
        c.set(p.0, p.1, p.2, m.light); // two pointed tips
    }
}

fn sickle(c: &mut Canvas, m: &Mat) {
    line(c, [1.0, 0.0, 4.0], [3.5, 6.0, 4.0], HANDLE_L);
    // A hooked blade: an arc from the handle's top, over and down to the right.
    let pts: Vec<[f32; 3]> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            let a = PI - 1.25 * PI * t;
            [6.0 + 2.5 * a.cos(), 6.5 + 2.5 * a.sin(), 4.0]
        })
        .collect();
    polyline(c, &pts, m.mid);
}

fn rod(c: &mut Canvas, m: &Mat) {
    line(c, [1.0, 0.0, 4.0], [8.0, 8.0, 4.0], m.mid); // the rod
    line(c, [1.0, 0.0, 4.0], [2.0, 2.0, 4.0], HANDLE); // grip
    line(c, [8.0, 8.0, 4.0], [8.0, 2.0, 4.0], m.light); // line down from the tip
    c.set(8, 1, 4, m.trim); // lure
}

fn blade(c: &mut Canvas, m: &Mat) {
    c.fill((4, 4), (0, 2), (4, 4), HANDLE); // grip
    c.fill((2, 6), (3, 3), (4, 4), HANDLE_L); // guard
    c.fill((4, 5), (4, 8), (4, 4), m.mid); // blade
    c.set(4, 9, 4, m.light);
    c.set(5, 9, 4, m.light);
}

fn paddle(c: &mut Canvas, m: &Mat) {
    line(c, [4.0, 0.0, 4.0], [4.0, 4.0, 4.0], HANDLE);
    c.ellipsoid([4.5, 6.5, 4.5], [2.6, 2.0, 0.9], |_, _, _| m.mid);
}

fn cloak(c: &mut Canvas, m: &Mat) {
    // A cloak that flares toward the hem.
    for y in 0..=6 {
        let half = 1.6 + (6 - y) as f32 * 0.35;
        for x in 0..GRID as i32 {
            if (x as f32 - 4.5).abs() <= half {
                for z in 3..=5 {
                    c.set(x, y, z, m.mid);
                }
            }
        }
    }
    c.ellipsoid([4.5, 8.0, 4.5], [1.9, 1.6, 1.9], |_, _, _| m.mid); // hood
    for x in 1..=8 {
        c.set(x, 0, 4, m.dark); // dark hem, so the bottom edge reads as cloth
    }
    for y in 1..=5 {
        c.set(4, y, 5, m.dark); // front fold
    }
    c.set(4, 5, 5, m.trim); // clasp
    c.set(5, 5, 5, m.trim);
}

fn vest(c: &mut Canvas, m: &Mat) {
    for y in 1..=7 {
        for x in 2..=7 {
            // Armholes: the top corners are open.
            if (x == 2 || x == 7) && y >= 6 {
                continue;
            }
            // The neck: the middle of the top is open.
            if (4..=5).contains(&x) && y == 7 {
                continue;
            }
            for z in 3..=5 {
                c.set(x, y, z, m.mid);
            }
        }
    }
    // A V of shirt showing at the front, with buttons down it.
    for y in 2..=7 {
        for x in 4..=5 {
            c.set(x, y, 5, m.light);
        }
    }
    for y in [3, 5] {
        c.set(4, y, 6, m.trim);
    }
}

fn boots(c: &mut Canvas, m: &Mat) {
    // Two boots side by side along z, joined by a lantern bar.
    for z0 in [1, 6] {
        c.fill((2, 6), (0, 1), (z0, z0 + 2), m.mid); // sole and toe
        c.fill((2, 4), (2, 6), (z0, z0 + 2), m.mid); // shaft
    }
    c.fill((2, 4), (7, 7), (4, 5), m.light);
    c.set(3, 6, 4, GLOW);
    c.set(3, 6, 5, GLOW);
}

fn charm(c: &mut Canvas, m: &Mat) {
    c.ellipsoid([4.5, 4.5, 4.5], [3.2, 3.2, 0.9], |_, _, _| m.mid); // seed disc
    line(c, [4.0, 2.0, 5.0], [4.0, 4.0, 5.0], HANDLE); // stem
    c.fill((3, 5), (5, 6), (5, 5), m.trim); // leaves
    c.set(4, 8, 4, HANDLE);
    c.set(4, 9, 4, HANDLE);
}

fn ring(c: &mut Canvas, m: &Mat) {
    ring_xy(c, 4.5, 4.0, 3.0, 4.0, m.mid);
    ring_xy(c, 4.5, 4.0, 3.0, 5.0, m.mid);
    c.ellipsoid([4.5, 7.4, 4.5], [1.3, 1.3, 1.3], |_, _, _| m.light); // pearl on top
}

fn locket(c: &mut Canvas, m: &Mat) {
    c.ellipsoid([4.5, 4.0, 4.5], [3.3, 3.3, 1.0], |_, _, _| m.dark); // frame
    c.ellipsoid([4.5, 4.0, 4.5], [2.0, 2.0, 1.4], |_, _, _| m.mid); // gem
    c.set(3, 5, 5, m.light); // facet
    line(c, [4.0, 7.0, 4.0], [4.0, 9.0, 4.0], m.light); // bail
}

fn lantern(c: &mut Canvas, m: &Mat) {
    // A cage: four corner posts, a lid and a base. The sides are open, so the glow shows.
    for x in [2, 7] {
        for z in [2, 7] {
            line(
                c,
                [x as f32, 1.0, z as f32],
                [x as f32, 7.0, z as f32],
                m.mid,
            );
        }
    }
    c.fill((2, 7), (8, 8), (2, 7), m.dark);
    c.fill((2, 7), (0, 0), (2, 7), m.dark);
    c.fill((4, 5), (2, 6), (4, 5), GLOW); // the flame
}

/// Draws one shape into `c` with palette `m`.
fn build(shape: Shape, c: &mut Canvas, m: &Mat) {
    match shape {
        Shape::Axe => axe(c, m),
        Shape::Pickaxe => pickaxe(c, m),
        Shape::Sickle => sickle(c, m),
        Shape::Rod => rod(c, m),
        Shape::Blade => blade(c, m),
        Shape::Paddle => paddle(c, m),
        Shape::Cloak => cloak(c, m),
        Shape::Vest => vest(c, m),
        Shape::Boots => boots(c, m),
        Shape::Charm => charm(c, m),
        Shape::Ring => ring(c, m),
        Shape::Locket => locket(c, m),
        Shape::Lantern => lantern(c, m),
    }
}

/// The grade pass. Grade 2 gives every body surface the view can see (top, +x, +z) the trim colour, so the
/// edges catch the light. Grade 3 adds a glint on every third of those surfaces.
fn grade_pass(c: &mut Canvas, m: &Mat, grade: u8) {
    if grade < 2 {
        return;
    }
    let mut tops: Vec<(u8, u8, u8)> = c
        .cells
        .iter()
        .filter(|(&(x, y, z), &col)| {
            // Exposed on a face the view can see: top, +x or +z.
            col == m.mid
                && (!c.cells.contains_key(&(x, y + 1, z))
                    || !c.cells.contains_key(&(x + 1, y, z))
                    || !c.cells.contains_key(&(x, y, z + 1)))
        })
        .map(|(&k, _)| k)
        .collect();
    tops.sort();
    for &k in &tops {
        c.cells.insert(k, m.trim);
    }
    if grade >= 3 {
        for (i, &k) in tops.iter().enumerate() {
            if i % 3 == 1 {
                c.cells.insert(k, GLOW);
            }
        }
    }
}

/// The voxels for one piece at one grade. `None` if the key has no art or the grade is not 1 to 3.
pub fn model(key: &str, grade: u8) -> Option<Model> {
    if !(1..=3).contains(&grade) {
        return None;
    }
    let g = art(key)?;
    let m = mat(g.family);
    let mut c = Canvas::with_grid(GRID as i32);
    build(g.shape, &mut c, &m);
    grade_pass(&mut c, &m, grade);
    Some(Model {
        key: g.key,
        grade,
        grid: GRID,
        voxels: c.done(),
    })
}

/// The inventory icon for one piece at one grade, at the standard size.
pub fn icon(key: &str, grade: u8) -> Option<Icon> {
    icon_at(key, grade, ICON_SIZE)
}

/// The same picture at any size. The big sizes are for the contact sheet.
pub fn icon_at(key: &str, grade: u8, size: usize) -> Option<Icon> {
    let model = model(key, grade)?;
    Some(Icon {
        size,
        cells: cast(&model.voxels, model.grid, size),
    })
}

/// Every piece at every grade, as the mesher's library. Returns the library and each (key, grade, mesh id).
pub fn build_library() -> (Library, Vec<(&'static str, u8, u32)>) {
    let mut lib = Library::new();
    let mut ids = Vec::new();
    for g in GEAR {
        for grade in 1..=3 {
            let m = model(g.key, grade).expect("every GEAR row builds");
            ids.push((g.key, grade, lib.add(&m.voxels, m.grid)));
        }
    }
    (lib, ids)
}

// ---- the icon's view ----

fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Shade a face's colour by how it faces the light: tops bright, the +z side darkest. The shade pulls toward
/// the blue-purple, never black.
fn shade(col: Rgb, f: f32) -> Rgb {
    let mut out = [0u8; 3];
    for i in 0..3 {
        let lit = col[i] as f32 * f;
        out[i] = (lit + (DUSK[i] as f32 - lit) * (1.0 - f) * 0.35).round() as u8;
    }
    out
}

/// Ray-casts the voxels in a fixed isometric view (from +x, +y, +z) into a `size` by `size` grid. Each pixel
/// steps along its ray in tenths of a cell, so a one-cell voxel cannot be missed. The silhouette gets a
/// one-pixel outline in the shade colour, so a piece reads on any slot colour.
fn cast(voxels: &[Voxel], grid: u8, size: usize) -> Vec<Option<Rgb>> {
    let g = grid as i32;
    let idx = |x: i32, y: i32, z: i32| ((x * g + y) * g + z) as usize;
    let mut dense: Vec<Option<Rgb>> = vec![None; (g * g * g) as usize];
    for v in voxels {
        dense[idx(v.x as i32, v.y as i32, v.z as i32)] = Some(v.rgb);
    }

    // The view: `to_eye` points from the piece to the viewer; `right` and `up` span the picture.
    let to_eye = norm([0.546, 0.473, 0.691]);
    let right = norm(cross([0.0, 1.0, 0.0], to_eye));
    let up = cross(to_eye, right);
    let centre = [g as f32 / 2.0; 3];
    let half = g as f32 * 0.72;
    let start = g as f32 * 1.5;
    let step = 0.1f32;
    let steps = (2.0 * start / step) as i32;

    let mut out = vec![None; size * size];
    for py in 0..size {
        for px in 0..size {
            let su = ((px as f32 + 0.5) / size as f32 * 2.0 - 1.0) * half;
            let sv = (1.0 - (py as f32 + 0.5) / size as f32 * 2.0) * half;
            let origin =
                [0, 1, 2].map(|k| centre[k] + right[k] * su + up[k] * sv + to_eye[k] * start);
            let mut last: Option<[i32; 3]> = None;
            for s in 0..=steps {
                let t = s as f32 * step;
                let p = [0, 1, 2].map(|k| origin[k] - to_eye[k] * t);
                let cell = [0, 1, 2].map(|k| p[k].floor() as i32);
                if cell.iter().any(|&c| c < 0 || c >= g) {
                    last = None;
                    continue;
                }
                if let Some(col) = dense[idx(cell[0], cell[1], cell[2])] {
                    // The face the ray entered through: the axis where the last empty cell differed.
                    // A ray that started in the cell has no entry face, so it counts as a top.
                    let face = match last {
                        Some(prev) if prev != cell => {
                            let axis = (0..3)
                                .filter(|&k| prev[k] != cell[k])
                                .max_by(|&a, &b| to_eye[a].abs().total_cmp(&to_eye[b].abs()))
                                .unwrap_or(1);
                            (axis, prev[axis] - cell[axis])
                        }
                        _ => (1, 1),
                    };
                    let f = match face {
                        (1, 1) => 1.0,
                        (0, 1) => 0.8,
                        (2, 1) => 0.66,
                        (1, -1) => 0.45,
                        (0, -1) => 0.5,
                        _ => 0.55,
                    };
                    out[py * size + px] = Some(shade(col, f));
                    break;
                }
                last = Some(cell);
            }
        }
    }

    // A one-pixel outline: any filled pixel next to an empty one (or the edge) becomes the shade colour.
    let filled = out.clone();
    for y in 0..size {
        for x in 0..size {
            if filled[y * size + x].is_none() {
                continue;
            }
            let edge = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|&(dx, dy)| {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    nx < 0
                        || ny < 0
                        || nx >= size as i32
                        || ny >= size as i32
                        || filled[ny as usize * size + nx as usize].is_none()
                });
            if edge && size >= 16 {
                out[y * size + x] = Some(DUSK);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;
    use std::collections::HashSet;

    #[test]
    fn keys_are_unique_and_every_starter_item_has_art() {
        let mut seen = HashSet::new();
        assert!(
            GEAR.iter().all(|g| seen.insert(g.key)),
            "duplicate gear key"
        );
        for item in data::ITEMS {
            assert!(art(item.key).is_some(), "{} has no gear art", item.key);
        }
    }

    #[test]
    fn every_piece_builds_inside_its_grid_at_every_grade() {
        for g in GEAR {
            for grade in 1..=3 {
                let m = model(g.key, grade).unwrap();
                assert!(!m.voxels.is_empty(), "{} grade {grade} is empty", g.key);
                for v in &m.voxels {
                    assert!(
                        v.x < GRID && v.y < GRID && v.z < GRID,
                        "{} outside grid",
                        g.key
                    );
                }
            }
        }
    }

    #[test]
    fn no_colour_is_near_black() {
        // Blue-purple shade, never black: every voxel keeps a visible sum of channels.
        for g in GEAR {
            for v in model(g.key, 3).unwrap().voxels {
                let sum: u32 = v.rgb.iter().map(|&c| c as u32).sum();
                assert!(sum >= 150, "{} has a near-black voxel {:?}", g.key, v.rgb);
            }
        }
    }

    #[test]
    fn grades_add_trim_and_glints() {
        // Some shapes glow on their own (the moth lantern's flame, the boots' lantern), so count glow
        // voxels: grade 3 must add some on top of what grade 1 has.
        let glows = |m: &Model| m.voxels.iter().filter(|v| v.rgb == GLOW).count();
        for g in GEAR {
            let plain = model(g.key, 1).unwrap();
            let rim = model(g.key, 2).unwrap();
            let top = model(g.key, 3).unwrap();
            assert_ne!(plain, rim, "{} looks the same at grade 2", g.key);
            assert_ne!(rim, top, "{} looks the same at grade 3", g.key);
            assert!(
                glows(&top) > glows(&plain),
                "{} gets no glints at grade 3",
                g.key
            );
        }
    }

    #[test]
    fn models_are_deterministic() {
        for g in GEAR {
            assert_eq!(model(g.key, 2), model(g.key, 2));
        }
    }

    #[test]
    fn unknown_keys_and_grades_are_refused() {
        assert!(model("no_such_item", 1).is_none());
        assert!(model("oak_axe", 0).is_none());
        assert!(model("oak_axe", 4).is_none());
        assert!(icon("no_such_item", 1).is_none());
    }

    #[test]
    fn icons_are_square_and_show_the_piece() {
        for g in GEAR {
            let i = icon(g.key, 1).unwrap();
            assert_eq!(i.size, ICON_SIZE);
            assert_eq!(i.cells.len(), ICON_SIZE * ICON_SIZE);
            let filled = i.cells.iter().filter(|c| c.is_some()).count();
            assert!(
                filled > ICON_SIZE * 2,
                "{} icon is nearly empty ({filled} cells)",
                g.key
            );
        }
    }

    #[test]
    fn the_library_holds_every_piece_at_every_grade() {
        let (_, ids) = build_library();
        assert_eq!(ids.len(), GEAR.len() * 3);
    }
}
