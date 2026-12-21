//! The Garden's festival square (21 Dec 2026): a round flagged plaza with a maypole and lantern strings, a thatched
//! stage with a back drop on its north side, and two long harvest tables with hay-bale benches. It is the party place
//! of the Harvest Festival (`calendar.rs`: the last day of autumn), and an ordinary quiet square on every other day.
//! Pure functions of (dx, dy, dz) from the site centre, `dy` 1 on the first block above the floor, front (the open
//! side, toward the entry) facing south (+z), the stage at the north end facing the crowd.
//!
//! Palette: wall/stage spruce plank, thatch roof, cobble and stone-brick flags, hay and a few lanterns as the accent.
use super::kit;
use super::roof::with_undersides;
use super::Cell;

/// The site's centre and radius, kept apart from `BUILDINGS` so the site plan can move the square in one place.
pub const X: i32 = 6;
pub const Z: i32 = 139;
pub const R: f64 = 14.0;

/// The maypole's foot and the stage steps' bottom cell, as (dx, dz) from the centre (for villagers and tests).
pub const MAYPOLE: [i32; 2] = [0, 0];
pub const STAGE_STEPS: [i32; 2] = [0, -6];

fn b(n: &'static str) -> Option<Cell> {
    Some(Cell::Block(n))
}
const AIR: Option<Cell> = Some(Cell::Air);

/// The corner poles of the lantern strings: (dx, dz). Strings run between them along the axes at `STRING_DY`.
const POLES: [[i32; 2]; 4] = [[-11, -4], [11, -4], [-11, 8], [11, 8]];
const STRING_DY: i32 = 6;

/// The floor of the site: a flagged plaza ringed with cobble, a plank stage floor, a path round the rim.
pub(super) fn ground(dx: i32, dz: i32) -> Cell {
    let d = ((dx * dx + dz * dz) as f64).sqrt();
    if dx.abs() <= 6 && (-11..=-7).contains(&dz) {
        return Cell::Block("spruce_plank");
    }
    if d <= 2.5 {
        return Cell::Block("stone_brick");
    }
    if d <= 3.5 {
        return Cell::Block("cobble");
    }
    if d <= 12.0 {
        // The flags: stone brick and cobble in broad patches, a mossy one now and then.
        return Cell::Block(match kit::mix(dx.div_euclid(2), 0, dz.div_euclid(2)) {
            0..=44 => "stone_brick",
            45..=84 => "cobble",
            _ => "mossy_cobble",
        });
    }
    Cell::Block(if kit::mix(dx, 1, dz) < 14 {
        "cobble"
    } else {
        "path"
    })
}

/// The stage roof's surface height above the floor at `dz` (a gable running along x over the deck, ridge at dz -9).
fn roof_dy(dz: i32) -> i32 {
    9 - (dz + 9).abs()
}

fn base(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 14 || dz.abs() > 14 {
        return None;
    }
    if let Some(c) = stage(dx, dy, dz) {
        return Some(c);
    }
    if let Some(c) = strings(dx, dy, dz) {
        return Some(c);
    }
    if let Some(c) = tables(dx, dy, dz) {
        return Some(c);
    }
    // The maypole: a bare spruce trunk with a lantern on top, four hay sheaves round its foot.
    if dx == 0 && dz == 0 {
        return match dy {
            1..=8 => b("spruce_log"),
            9 => b("lantern"),
            _ => None,
        };
    }
    if dx.abs() == 1 && dz.abs() == 1 && dy == 1 {
        return b("hay_bale");
    }
    None
}

/// The stage: a plank deck one block up, steps and a skirt on the south, four posts, a dark back drop and a thatched
/// gable with a ridge beam and two hanging lanterns.
fn stage(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if !(-12..=-6).contains(&dz) || dx.abs() > 7 {
        return None;
    }
    // The deck, its front skirt and the centre steps (the low step faces south, toward the crowd).
    if dx.abs() <= 6 && (-11..=-7).contains(&dz) && dy == 1 {
        return b("spruce_plank");
    }
    if dz == -6 && dx.abs() <= 6 && dy == 1 {
        return if dx.abs() <= 1 {
            b("spruce_plank_stair_south")
        } else {
            b("spruce_plank_slab")
        };
    }
    // Four corner posts, spruce trunks from the deck to the eaves.
    if dx.abs() == 6 && (dz == -11 || dz == -7) && (2..=6).contains(&dy) {
        return b("spruce_log");
    }
    // The back drop on the north side: dark wainscot, spruce above, between the posts.
    if dz == -11 && dx.abs() <= 5 && (2..=5).contains(&dy) {
        return b(if dy <= 3 {
            "dark_plank"
        } else {
            "spruce_plank"
        });
    }
    // The ridge beam with two hanging lanterns, and a hay sheaf at each end of the deck.
    if dz == -9 && dx.abs() <= 7 && dy == 8 {
        return b("spruce_log_x");
    }
    if dz == -9 && dx.abs() == 3 {
        match dy {
            7 => return b("chain"),
            6 => return b("lantern_hanging"),
            _ => {}
        }
    }
    if dx.abs() == 5 && dz == -8 && dy == 2 {
        return b("hay_bale");
    }
    // The roof: thatch stairs low at the eaves, a thatch ridge, a block of overhang all round.
    if dx.abs() <= 7 && dy == roof_dy(dz) && (-12..=-6).contains(&dz) {
        return if dz == -9 {
            b("thatch")
        } else if dz > -9 {
            b("thatch_stair_south")
        } else {
            b("thatch_stair_north")
        };
    }
    None
}

/// The lantern strings: spruce poles at the four corners with a lantern on top, fences strung along the axes
/// between them at head-plus-three, a hanging lantern on a chain at every third cell. Every pole's top ties in.
fn strings(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    for p in POLES {
        if dx == p[0] && dz == p[1] {
            return match dy {
                1..=STRING_DY => b("spruce_log"),
                7 => b("lantern"),
                _ => None,
            };
        }
    }
    // Strings: along z at x = ±11 from z -4 to 8, along x at z = 8 from x -11 to 11.
    let along_z = dx.abs() == 11 && (-4..=8).contains(&dz);
    let along_x = dz == 8 && dx.abs() <= 11;
    if !(along_z || along_x) {
        return None;
    }
    let step = if along_z { dz + 4 } else { dx + 11 };
    let hang = step % 3 == 0 && step % 12 != 0;
    match dy {
        STRING_DY => b("spruce_plank_fence"),
        5 if hang => b("chain"),
        4 if hang => b("lantern_hanging"),
        _ => None,
    }
}

/// Two long harvest tables (a plank top on a fence skirt) with a hay-bale bench along each side and a
/// lantern in the middle. West and east of the maypole, running along x.
fn tables(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let ax = dx.abs();
    if !(6..=10).contains(&ax) {
        return None;
    }
    match (dz, dy) {
        (2, 1) => b("spruce_plank_fence"),
        (2, 2) => b("spruce_plank_slab"),
        (2, 3) if ax == 8 => b("lantern"),
        (0, 1) | (4, 1) => b("hay_bale_x"),
        _ => None,
    }
}

/// The festival square's blocks above the floor.
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    with_undersides(base, dx, dy, dz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stage_has_steps_a_deck_and_a_full_roof() {
        assert_eq!(cell(0, 1, -6), b("spruce_plank_stair_south"));
        assert_eq!(cell(0, 1, -9), b("spruce_plank"));
        // Over the deck there is walking room under the roof.
        for dz in -10..=-7 {
            for dy in 2..=4 {
                if dz == -9 && dy == 8 {
                    continue;
                }
                assert!(
                    !matches!(cell(0, dy, dz), Some(Cell::Block(_))) || dz == -11,
                    "{dz} {dy}"
                );
            }
        }
        // Every roof stair above the drip edge (the two outer rows) has an inverted twin beneath it.
        for dx in -7i32..=7 {
            for dz in [-11, -10, -8, -7] {
                let want = if dz > -9 {
                    "thatch_stair_south"
                } else {
                    "thatch_stair_north"
                };
                assert_eq!(cell(dx, roof_dy(dz), dz), b(want), "{dx},{dz}");
                assert!(
                    matches!(cell(dx, roof_dy(dz) - 1, dz), Some(Cell::Block(n)) if n.ends_with("_top") || n.starts_with("spruce_log") || n.contains("chain") || n.contains("plank")),
                    "{dx},{dz}"
                );
            }
        }
    }

    #[test]
    fn the_plaza_stays_open_to_walk_through() {
        // The way in from the south and round the maypole: two clear blocks above the floor.
        for dz in 1..=14 {
            for dy in 1..=2 {
                assert!(
                    !matches!(cell(0, dy, dz), Some(Cell::Block(_))),
                    "{dz} {dy}"
                );
            }
        }
        for dx in -4..=4 {
            assert!(!matches!(cell(dx, 2, 6), Some(Cell::Block(_))), "{dx}");
        }
    }

    #[test]
    fn the_strings_tie_to_the_poles() {
        for p in POLES {
            assert_eq!(cell(p[0], STRING_DY, p[1]), b("spruce_log"));
            assert_eq!(cell(p[0], 7, p[1]), b("lantern"));
        }
        assert_eq!(cell(-5, STRING_DY, 8), b("spruce_plank_fence"));
        assert_eq!(cell(11, STRING_DY, 2), b("spruce_plank_fence"));
        // A hanging lantern hangs from the string by a chain.
        assert_eq!(cell(-8, 5, 8), b("chain"));
        assert_eq!(cell(-8, 4, 8), b("lantern_hanging"));
    }
}
