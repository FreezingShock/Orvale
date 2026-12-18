//! The Garden island's underside: what hangs below the fields (Nate, 18 Dec).
//!
//! A pure generator like `garden_layout`: it answers "what is at (x, y, z) below the topsoil" from constants and a fixed
//! hash, using only `+ - * /`, `floor` and `sqrt`, so it is the same on Windows and Mac and independent of load order.
//! The layout passes in the column's `top` and `inside` (blocks from the rim; 0 at the coast).
//!
//! The shape is an inverted cone: shallow at the coast, deepening toward the middle, with
//!   * lumpy low-frequency swelling, so no two sides match;
//!   * stalactite spires hanging from the underside, longer toward the middle;
//!   * strata: bands of stone, dark stone and cobble warped by noise, with clay seams, gravel and ore pockets;
//!   * a dirt skin with mossy cobble just under the soil, and moss clinging to the rim faces;
//!   * hanging roots (log columns) from the soil down past the rock, a few blocks long;
//!   * waterfall exits: `FALL_DIRS` are rays from the centre; `garden_water` runs a stream out along each to the island's
//!     edge, where it falls off and drops to the world floor (the water is generated there, not here).
//! The lowest hanging point stays above `FLOOR_Y`, which is above the void-rescue line.
use super::{Cell, GROUND_Y, TOP_Y};

/// No hanging rock or root goes below this.
pub const FLOOR_Y: i32 = 30;
/// How far the topsoil reaches below the surface (matches `garden_layout`).
pub const SOIL_DEPTH: i32 = 3;
/// Waterfall rays: (dx, dz) from the centre. A column is a fall exit when it is near the rim along one of them.
pub const FALL_DIRS: &[[i32; 2]] = &[[7, -2], [-7, -3], [2, -7], [-4, 6], [8, 5]];

fn hash(x: i32, z: i32, salt: u64) -> u64 {
    let mut h = (x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 32)
}

fn lattice(ix: i32, iz: i32, salt: u64) -> f64 {
    (hash(ix, iz, salt) % 10_000) as f64 / 10_000.0
}

fn vnoise(x: f64, z: f64, salt: u64) -> f64 {
    let (fx, fz) = (x.floor(), z.floor());
    let (tx, tz) = (x - fx, z - fz);
    let (sx, sz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let (ix, iz) = (fx as i32, fz as i32);
    let a = lattice(ix, iz, salt);
    let b = lattice(ix + 1, iz, salt);
    let c = lattice(ix, iz + 1, salt);
    let d = lattice(ix + 1, iz + 1, salt);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sz
}

/// Is this column a waterfall exit? Near the coast and within 2 blocks of a fall ray.
pub fn is_fall(x: i32, z: i32, inside: f64) -> bool {
    if !(0.0..=5.0).contains(&inside) {
        return false;
    }
    FALL_DIRS.iter().any(|&[fx, fz]| {
        let along = x * fx + z * fz;
        let across = (x * fz - z * fx).abs() as f64;
        along > 0 && across <= 2.2 * ((fx * fx + fz * fz) as f64).sqrt()
    })
}

/// The depth of the rock body below the reference surface.
fn depth(x: i32, z: i32, inside: f64) -> i32 {
    let t = (inside / 190.0).clamp(0.0, 1.0);
    // Cone: pointed, so the belly keeps tapering all the way to the middle.
    let cone = 8.0 + 62.0 * t.sqrt() * (0.55 + 0.45 * t);
    let lump = 22.0 * (vnoise(x as f64 / 38.0, z as f64 / 38.0, 21) - 0.5)
        + 4.0 * (vnoise(x as f64 / 13.0, z as f64 / 13.0, 22) - 0.5);
    // Stalactite spires: sparse peaks of a finer noise, stronger inland.
    let sp = vnoise(x as f64 / 6.0, z as f64 / 6.0, 23);
    let spire = if sp > 0.66 {
        (sp - 0.66) / 0.34 * (8.0 + 24.0 * t)
    } else {
        0.0
    };
    (cone + lump + spire).max(4.0) as i32
}

/// A hanging root, if one grows at this column: how many blocks it reaches below the rock. Roots start from the soil
/// and run down along or below the rock; here we only need the tail that hangs past the bottom.
fn root_tail(x: i32, z: i32, inside: f64) -> i32 {
    let moss = inside < 45.0 && hash(x, z, 31) % 9 == 0;
    let root = inside >= 10.0 && hash(x, z, 24) % 41 == 0;
    if !moss && !root {
        return 0;
    }
    if moss {
        2 + (hash(x, z, 25) % 7) as i32
    } else {
        4 + (hash(x, z, 25) % 14) as i32
    }
}

/// Moss drips hang near the coast; roots hang inland. Both start at the rock's lowest point.
fn tail_block(x: i32, z: i32, inside: f64) -> &'static str {
    if inside < 45.0 && hash(x, z, 31) % 9 == 0 {
        "moss_block"
    } else {
        "willow_log"
    }
}

/// The lowest solid y in the column, hanging roots included. `top` is the surface y; `inside` is blocks from the rim.
pub fn bottom(x: i32, z: i32, top: i32, inside: f64) -> i32 {
    let reference = top.min(GROUND_Y + 8);
    let core = (reference - depth(x, z, inside)).max(FLOOR_Y + 12);
    let core = core.min(top - 6);
    (core - root_tail(x, z, inside)).max(FLOOR_Y)
}

/// What is at `y` in the column below the topsoil (`y < top - SOIL_DEPTH`), or `None` if the layout should decide.
/// `bottom` is the value `bottom()` returned for this column.
pub fn cell(x: i32, y: i32, z: i32, top: i32, inside: f64, bottom: i32) -> Option<Cell> {
    if y < bottom || y > top - SOIL_DEPTH - 1 {
        return None;
    }
    let tail = root_tail(x, z, inside);
    let core = if tail > 0 {
        (bottom + tail).min(top - 6)
    } else {
        bottom
    };
    // Hanging root: a log column from the core down to `bottom`.
    if tail > 0 && y < core {
        return Some(Cell::Block(tail_block(x, z, inside)));
    }
    // The rim falls are water now (garden_water): a stream runs off the island's edge and falls to the world floor.
    let from_top = top - y;
    // Just under the soil: dirt, and mossy cobble near the coast.
    if from_top <= SOIL_DEPTH + 3 {
        return Some(Cell::Block(
            if inside < 18.0 && hash(x, z + y, 26) % 3 == 0 {
                "mossy_cobble"
            } else {
                "dirt"
            },
        ));
    }
    // Strata, warped by noise so the bands wander. Deeper rock is darker.
    let warp = 6.0 * vnoise(x as f64 / 22.0, z as f64 / 22.0, 27);
    let band = ((y as f64 + warp) / 4.0).floor() as i32;
    let h = hash(x, z, 28 + y as u64 * 7) % 100;
    let deep = y < GROUND_Y - 40;
    let face = inside < 8.0 || y - bottom <= 1;
    let vein = vnoise(
        x as f64 / 7.0 + y as f64 / 5.0,
        z as f64 / 7.0 - y as f64 / 6.0,
        29,
    );
    if vein > 0.86 && h < 60 {
        return Some(Cell::Block("coal_ore"));
    }
    if vein < 0.07 && h < 50 {
        return Some(Cell::Block("iron_ore"));
    }
    // Glow crystals in clusters on the underside faces, and moss clinging to them.
    if y - bottom <= 2 || face {
        let g = vnoise(x as f64 / 9.0, z as f64 / 9.0 + y as f64 / 7.0, 32);
        if g > 0.82 && h < 55 {
            return Some(Cell::Block("glow_stone"));
        }
        if h > 82 {
            return Some(Cell::Block("moss_block"));
        }
    }
    Some(Cell::Block(match band.rem_euclid(8) {
        0 => "stone",
        1 => {
            if deep {
                "dark_stone"
            } else {
                "andesite"
            }
        }
        2 => {
            if h > 70 {
                "gravel"
            } else {
                "stone"
            }
        }
        3 => "cobble",
        4 => {
            if h > 50 {
                "clay"
            } else {
                "dark_stone"
            }
        }
        5 => {
            if h > 60 {
                "calcite"
            } else {
                "andesite"
            }
        }
        6 => {
            if inside < 30.0 && h > 40 {
                "mossy_cobble"
            } else {
                "stone"
            }
        }
        _ => "dark_stone",
    }))
}

/// Highest ground the island can have, re-exported for the side-view tool.
pub const MAX_TOP: i32 = TOP_Y;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_is_above_floor_and_deterministic() {
        for i in 0..4000 {
            let (x, z) = ((i * 37) % 400 - 200, (i * 91) % 400 - 200);
            for inside in [0.0, 5.0, 40.0, 120.0, 200.0] {
                let b = bottom(x, z, 134, inside);
                assert!(b >= FLOOR_Y && b <= 128, "bottom {b}");
                assert_eq!(b, bottom(x, z, 134, inside));
            }
        }
    }

    #[test]
    fn inland_is_deeper_than_coast() {
        let (mut coast, mut inland) = (0, 0);
        for i in 0..2000 {
            let (x, z) = ((i * 13) % 300, (i * 29) % 300);
            coast += 134 - bottom(x, z, 134, 2.0);
            inland += 134 - bottom(x, z, 134, 150.0);
        }
        assert!(inland > coast + 2000 * 10);
    }

    #[test]
    fn the_rim_has_no_water_in_the_rock() {
        // The fall exits are marked, but the underside no longer cuts a water shaft: the stream in garden_water owns them.
        assert!(is_fall(140, -40, 2.0));
        let b = bottom(140, -40, 134, 2.0);
        assert_ne!(cell(140, b, -40, 134, 2.0, b), Some(Cell::Block("water")));
    }

    #[test]
    fn column_below_soil_is_solid() {
        let b = bottom(30, 30, 134, 100.0);
        for y in b..(134 - SOIL_DEPTH) {
            assert!(cell(30, y, 30, 134, 100.0, b).is_some(), "hole at {y}");
        }
    }
}

/// The lowest solid y of a column (the island's belly), for `column`.
pub(super) fn bottom_for(x: i32, z: i32, top: i32, inside: f64) -> i32 {
    bottom(x, z, top, inside)
}
