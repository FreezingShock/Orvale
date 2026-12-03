//! Orvale's gear models and inventory icons, made at run time from rules, so nothing is stored as an image.
//!
//! A piece of gear is a shape times a material palette, with a grade on top:
//! - The **shape** is one hand-drawn template per kind of gear (axe, cloak, locket). Shapes are fine voxels on
//!   the sprite system's fine-voxel grid (one cell is a tenth of a block; gear uses 12 cells, the dwarf about 15), so they share its `Canvas`, its colour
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
pub const GRID: u8 = 12;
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

/// The centre of the grid, in cell units. Cell `i` spans `i..i+1`, so cells 5 and 6 mirror about 6.0.
const MID: f32 = GRID as f32 / 2.0;

/// Fills every cell whose centre passes `inside`. Later calls paint over earlier ones.
fn solid(c: &mut Canvas, col: Rgb, inside: impl Fn(f32, f32, f32) -> bool) {
    for z in 0..GRID as i32 {
        for y in 0..GRID as i32 {
            for x in 0..GRID as i32 {
                if inside(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) {
                    c.set(x, y, z, col);
                }
            }
        }
    }
}

/// A round shaft or handle standing on the floor at the centre, from `y0` to `y1`, `r` across.
fn post(c: &mut Canvas, col: Rgb, r: f32, y0: f32, y1: f32) {
    solid(c, col, |x, y, z| {
        (x - MID).hypot(z - MID) <= r && y >= y0 && y < y1
    });
}

/// A straight haft: two cells square, standing on the floor.
fn haft(c: &mut Canvas, y0: f32, y1: f32) {
    solid(c, HANDLE, |x, y, z| {
        (x - MID).abs() <= 1.0 && (z - MID).abs() <= 1.0 && y >= y0 && y < y1
    });
}

// ---- shapes: each is symmetric about the centre line x = MID and about z = MID; the dwarf is 15 cells tall,
// and a tool stands about 11 cells, so it fits the hand.

fn axe(c: &mut Canvas, m: &Mat) {
    haft(c, 0.0, 9.0);
    // A single bit on the +x side: a flat back against the haft, and a curved cutting edge that sweeps out and
    // back in toward the top. The edge is the light colour, so the sharp side reads.
    let edge = |y: f32| MID + 4.5 - 0.12 * (y - 7.5).powi(2);
    let bit = |x: f32, y: f32, z: f32| {
        x >= MID - 1.0 && x <= edge(y) && (7.0..=10.5).contains(&y) && (z - MID).abs() <= 1.5
    };
    solid(c, m.mid, bit);
    solid(c, m.light, |x, y, z| bit(x, y, z) && x > edge(y) - 1.0);
}

fn pickaxe(c: &mut Canvas, m: &Mat) {
    haft(c, 0.0, 8.0);
    // A curved pick: a thick arch over the haft, with the two ends pointed.
    let arch = |x: f32, y: f32, z: f32| {
        let r = (x - MID).hypot(y - 2.0);
        r >= 4.6 && r <= 6.0 && y >= 6.0 && (z - MID).abs() <= 1.0
    };
    solid(c, m.mid, arch);
    solid(c, m.light, |x, y, z| {
        arch(x, y, z) && (x - MID).abs() >= 3.5
    });
}

fn sickle(c: &mut Canvas, m: &Mat) {
    solid(c, HANDLE_L, |x, y, z| {
        (x - MID).abs() <= 1.0 && (z - MID).abs() <= 1.0 && y < 5.0
    });
    // A crescent: the back is the inner ring (dark), the cutting edge the outer ring (light).
    let moon = |x: f32, y: f32, z: f32| {
        (x - MID).hypot(y - 7.0) <= 4.2 && (x - MID).hypot(y - 9.4) > 4.2 && (z - MID).abs() <= 1.0
    };
    solid(c, m.mid, moon);
    solid(c, m.dark, |x, y, z| {
        moon(x, y, z) && (x - MID).hypot(y - 9.4) < 4.8
    });
    solid(c, m.light, |x, y, z| {
        moon(x, y, z) && (x - MID).hypot(y - 7.0) > 3.4
    });
}

fn rod(c: &mut Canvas, m: &Mat) {
    post(c, HANDLE, 1.6, 0.0, 2.5); // grip
    post(c, m.mid, 0.75, 0.0, 11.0); // shaft, pearl
                                     // A reel: a drum across the shaft.
    solid(c, HANDLE_L, |x, y, z| {
        (x - MID).hypot(z - MID) <= 1.5 && (y - 3.5).abs() <= 1.0
    });
    // Two guide rings up the shaft.
    solid(c, m.light, |x, y, z| {
        ((y - 6.5).abs() < 0.5 || (y - 9.5).abs() < 0.5)
            && (1.0..1.8).contains(&(x - MID).hypot(z - MID))
    });
    post(c, m.trim, 0.75, 11.0, 12.0); // tip
}

fn blade(c: &mut Canvas, m: &Mat) {
    solid(c, HANDLE, |x, y, z| {
        (x - MID).abs() <= 1.0 && (z - MID).abs() <= 1.0 && y < 2.5
    });
    // A round pommel.
    solid(c, m.trim, |x, y, z| {
        ((x - MID) / 1.1).powi(2) + ((y - 1.0) / 1.1).powi(2) + ((z - MID) / 1.1).powi(2) <= 1.0
    });
    // A curved guard that sweeps down at its ends.
    solid(c, HANDLE_L, |x, y, z| {
        ((x - MID) / 3.8).powi(2) + ((y - 3.6) / 1.4).powi(2) <= 1.0
            && y >= 2.5
            && (z - MID).abs() <= 1.5
    });
    // A flat blade three cells wide: the middle column is the flat face, the two outer columns the sharp edges.
    let blade = |x: f32, y: f32, z: f32| {
        (x - MID).abs() <= 1.5 && (z - MID).abs() <= 1.0 && (4.0..9.0).contains(&y)
    };
    solid(c, m.mid, blade);
    solid(c, m.light, |x, y, z| {
        blade(x, y, z) && (x - MID).abs() >= 1.0
    });
    // A tapered point.
    solid(c, m.light, |x, y, z| {
        (x - MID).abs() <= 1.5 - 0.6 * (y - 9.0)
            && (z - MID).abs() <= 1.0
            && (9.0..11.0).contains(&y)
    });
}

fn paddle(c: &mut Canvas, m: &Mat) {
    haft(c, 0.0, 6.0);
    // A flat oval paddle: a flat back (the dark colour) and a curved, rounded front (the middle colour).
    let oval = |x: f32, y: f32, z: f32| {
        ((x - MID) / 3.0).powi(2) + ((y - 8.0) / 2.2).powi(2) + ((z - MID) / 1.1).powi(2) <= 1.0
    };
    solid(c, m.mid, oval);
    solid(c, m.dark, |x, y, z| oval(x, y, z) && z < MID);
    solid(c, m.light, |x, y, z| {
        oval(x, y, z) && ((x - MID) / 3.0).powi(2) + ((y - 8.0) / 2.2).powi(2) > 0.5
    });
}

fn cloak(c: &mut Canvas, m: &Mat) {
    // A cloth that is narrow at the shoulders and flares to the hem, with rounded shoulders.
    let w = |y: f32| 3.2 + 0.25 * (9.0 - y);
    let body = |x: f32, y: f32, z: f32| {
        let d = (x - MID).abs();
        let rounded = y > 6.5 && d > w(y) - 1.2 && (y - 6.5) > (d - (w(y) - 1.2)) * 1.5;
        d <= w(y) && y < 9.0 && (z - MID).abs() <= 1.5 && !rounded
    };
    solid(c, m.mid, body);
    // The hood, a dome over the shoulders, with a dark opening.
    solid(c, m.mid, |x, y, z| {
        ((x - MID) / 2.4).powi(2) + ((y - 9.2) / 1.6).powi(2) + ((z - MID) / 2.0).powi(2) <= 1.0
    });
    solid(c, m.dark, |x, y, z| {
        ((x - MID) / 1.5).powi(2) + ((y - 9.0) / 1.0).powi(2) + ((z - (MID + 1.5)) / 1.0).powi(2)
            <= 1.0
    });
    // The front opens down the middle, showing the dark lining.
    solid(c, m.dark, |x, y, z| {
        body(x, y, z) && z > MID + 0.5 && (x - MID).abs() <= 0.5
    });
    // A scalloped hem: only every other cell on the bottom row is cloth.
    solid(c, m.dark, |x, y, z| {
        body(x, y, z) && y < 1.0 && ((x - 0.5).round() as i32) % 2 == 1
    });
    // A clasp at the throat, in mirrored pairs.
    solid(c, m.trim, |x, y, z| {
        (x - MID).abs() == 0.5 && (y - 7.0).abs() < 0.5 && z > MID + 1.5
    });
}

fn vest(c: &mut Canvas, m: &Mat) {
    // A sleeveless vest: it tapers to the waist, bulges over the chest, and has curved armholes.
    let w = |y: f32| 3.0 + 0.3 * (y - 2.0).max(0.0);
    let depth = |y: f32| 1.2 + 0.7 * (std::f32::consts::PI * (y - 2.0) / 6.0).sin();
    let torso = |x: f32, y: f32, z: f32| {
        (2.0..8.0).contains(&y) && (x - MID).abs() <= w(y) && (z - MID).abs() <= depth(y)
    };
    let body = |x: f32, y: f32, z: f32| {
        torso(x, y, z) && !((x - MID).abs().hypot(y - 7.2) < 2.1 && (x - MID).abs() > 2.0)
    };
    solid(c, m.mid, body);
    // A V of shirt at the front, with a belt trim along the bottom.
    solid(c, m.light, |x, y, z| {
        body(x, y, z) && z > MID && y >= 5.0 && (x - MID).abs() < (y - 4.0) * 0.8
    });
    // Buttons down each side of the V, in mirrored pairs.
    solid(c, m.trim, |x, y, z| {
        body(x, y, z)
            && z > MID
            && (x - MID).abs() == 1.5
            && ((y - 3.5).abs() < 0.5 || (y - 5.5).abs() < 0.5)
    });
    solid(c, m.trim, |x, y, z| body(x, y, z) && y < 3.0);
}

fn boots(c: &mut Canvas, m: &Mat) {
    // Two boots, mirrored across the centre line, with a glowing lantern hung between them.
    for zc in [MID - 2.5, MID + 2.5] {
        let near = move |z: f32| (z - zc).abs() <= 1.0;
        // A rounded toe: an oval sole, toe to +x.
        solid(c, m.mid, |x, y, z| {
            near(z) && ((x - (MID + 0.5)) / 3.0).powi(2) + ((y - 1.0) / 1.2).powi(2) <= 1.0
        });
        // A rounded shaft.
        solid(c, m.mid, |x, y, z| {
            near(z)
                && (x - (MID - 1.0)).hypot(0.0) <= 1.6
                && (2.0..5.0).contains(&y)
                && ((x - (MID - 1.0)).abs() <= 1.5)
        });
    }
    // The bar that joins the boot tops.
    solid(c, m.light, |x, y, z| {
        (x - MID).abs() <= 2.5 && (z - MID).abs() <= 3.0 && (5.0..6.0).contains(&y)
    });
    solid(c, GLOW, |x, y, z| {
        (x - MID).abs() <= 0.5 && (z - MID).abs() <= 0.5 && (2.0..5.0).contains(&y)
    });
}

fn charm(c: &mut Canvas, m: &Mat) {
    // A round pendant with a dark rim, a sprout with two leaves on its face, and a loop on top.
    let outer = |x: f32, y: f32, z: f32| {
        ((x - MID) / 3.2).powi(2) + ((y - 6.0) / 3.2).powi(2) + ((z - MID) / 1.0).powi(2) <= 1.0
    };
    let face = |x: f32, y: f32, z: f32| {
        ((x - MID) / 2.6).powi(2) + ((y - 6.0) / 2.6).powi(2) + ((z - MID) / 1.2).powi(2) <= 1.0
    };
    solid(c, m.dark, outer);
    solid(c, m.mid, face);
    // The stem.
    solid(c, HANDLE, |x, y, z| {
        (x - MID).abs() <= 0.5 && (z - MID).abs() <= 1.0 && (3.5..6.5).contains(&y)
    });
    // Two leaves, mirrored, in the gold trim.
    for sx in [MID - 1.3, MID + 1.3] {
        solid(c, m.trim, |x, y, z| {
            ((x - sx) / 1.2).powi(2) + ((y - 7.0) / 0.8).powi(2) + ((z - MID) / 0.9).powi(2) <= 1.0
        });
    }
    // A loop on top.
    solid(c, HANDLE, |x, y, z| {
        (x - MID).hypot(y - 10.3) >= 0.8
            && (x - MID).hypot(y - 10.3) <= 1.6
            && (z - MID).abs() <= 0.5
    });
}

fn ring(c: &mut Canvas, m: &Mat) {
    // A true torus: a tube of radius 1 round a ring of radius 3.4, standing in the x-y plane.
    let cy = 5.5;
    let tube =
        |x: f32, y: f32, z: f32| ((x - MID).hypot(y - cy) - 3.4).powi(2) + (z - MID).powi(2) <= 1.0;
    solid(c, m.mid, tube);
    // A pearl set on top, which is the ring's one light point.
    solid(c, m.light, |x, y, z| {
        ((x - MID) / 1.4).powi(2) + ((y - (cy + 3.4)) / 1.4).powi(2) + ((z - MID) / 1.4).powi(2)
            <= 1.0
    });
}

fn locket(c: &mut Canvas, m: &Mat) {
    let cy = 5.5;
    // A frame, a gem, a highlight on the gem, and a bail on top.
    solid(c, m.dark, |x, y, z| {
        ((x - MID) / 3.6).powi(2) + ((y - cy) / 3.6).powi(2) + ((z - MID) / 1.3).powi(2) <= 1.0
    });
    solid(c, m.mid, |x, y, z| {
        ((x - MID) / 2.3).powi(2) + ((y - cy) / 2.3).powi(2) + ((z - MID) / 1.6).powi(2) <= 1.0
    });
    solid(c, m.light, |x, y, z| {
        ((x - (MID - 1.0)) / 0.6).powi(2)
            + ((y - (cy + 1.1)) / 0.6).powi(2)
            + ((z - (MID + 1.2)) / 0.6).powi(2)
            <= 1.0
    });
    solid(c, m.light, |x, y, z| {
        (((x - MID).hypot(y - 10.0) - 1.2).powi(2)) + (z - MID).powi(2) <= 0.25
    });
}

fn lantern(c: &mut Canvas, m: &Mat) {
    // A round cage: four corner posts, a domed lid and a flat base. The sides are open, so the glow shows.
    for x in [MID - 2.5, MID + 2.5] {
        for z in [MID - 2.5, MID + 2.5] {
            solid(c, m.mid, |px, py, pz| {
                (px - x).hypot(pz - z) <= 0.95 && (0.0..9.0).contains(&py)
            });
        }
    }
    // The base is flat; the lid is a dome.
    solid(c, m.dark, |x, y, z| {
        (x - MID).abs() <= 3.5 && (z - MID).abs() <= 3.5 && (0.0..1.0).contains(&y)
    });
    solid(c, m.dark, |x, y, z| {
        ((x - MID) / 3.6).powi(2) + ((y - 9.0) / 1.8).powi(2) + ((z - MID) / 3.6).powi(2) <= 1.0
            && y >= 8.5
    });
    solid(c, GLOW, |x, y, z| {
        (x - MID).abs() <= 1.8 && (z - MID).abs() <= 1.8 && (2.0..8.0).contains(&y)
    });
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
