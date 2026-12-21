//! The Garden's fruit orchard (21 Dec 2026): twelve apple and pear trees in three rows of four on turf, with grass aisles,
//! a centre walk and lantern posts. Pure functions of (dx, dy, dz) from the site centre (`dy` 1 is the first block above
//! the ground); the walk runs north to south at dx 0, the entry is south (+z).
//!
//! Each tree has a three-block trunk and a rounded canopy of leaves two layers deep with a cap. Apples or pears hang
//! under the crown's rim (`orchard::FRUITING`), at head height and a block up, where they can be picked.
//! Cherries are not here: the Orchard Terrace and the greenhouse already grow cherry bushes.
use super::kit;
use super::*;

fn b(n: &'static str) -> Option<Cell> {
    Some(Cell::Block(n))
}

/// Site size: half-width and half-depth of the tree block, and the radius a site box should claim.
pub const HX: i32 = 9;
pub const HZ: i32 = 7;
pub const R: f64 = 12.0;
/// The site centre (`sites.rs`: box x 52..76, z 74..94, facing west).
pub const X: i32 = 64;
pub const Z: i32 = 84;

/// Tree centres along x (columns) and z (rows).
const COLS: [i32; 4] = [-7, -3, 3, 7];
const ROWS: [i32; 3] = [-5, 0, 5];

/// The tree whose trunk is nearest to the cell: its centre offsets and whether it bears apples.
fn tree_at(dx: i32, dz: i32) -> Option<(i32, i32, bool)> {
    let ci = COLS.iter().position(|&c| (dx - c).abs() <= 2)?;
    let ri = ROWS.iter().position(|&r| (dz - r).abs() <= 2)?;
    Some((dx - COLS[ci], dz - ROWS[ri], (ci + ri) % 2 == 0))
}

/// The ground of the site: turf under the trees, a flagged walk down the middle, path aisles between rows.
pub(super) fn ground(dx: i32, dz: i32) -> Cell {
    if dx.abs() == 0 && dz.abs() <= HZ + 5 {
        return Cell::Block(kit::foot(dx, 0, dz));
    }
    if dz.abs() == 3 && dx.abs() <= HX {
        return Cell::Block("path");
    }
    if dx.abs() <= HX + 1 && dz.abs() <= HZ + 1 {
        return Cell::Hook(&GARDEN_TURF);
    }
    Cell::Block("path")
}

/// The blocks of the orchard above the ground.
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > HX + 1 || dz.abs() > HZ + 5 {
        return None;
    }
    // Lantern posts either side of the walk at both ends.
    if dx.abs() == 3 && dz == HZ + 3 {
        return match dy {
            1 | 2 => b("plank_fence"),
            3 => b("lantern"),
            _ => None,
        };
    }
    let (ox, oz, apple) = tree_at(dx, dz)?;
    let (ax, az) = (ox.abs(), oz.abs());
    if ax == 0 && az == 0 && (1..=3).contains(&dy) {
        return b("trunk");
    }
    // The crown's footprint: 5 by 5 with cut corners.
    let crown = ax + az <= 3 && ax <= 2 && az <= 2;
    // Fruit hangs under the crown, clear of the trunk: about two cells in five.
    if dy == 3 && crown && ax + az >= 1 && kit::mix(dx, dy, dz) < 40 {
        return b(if apple { "apple_hang" } else { "pear_hang" });
    }
    // Canopy: two 5 by 5 layers, then a 3 by 3 plus for a cap.
    let reach = match dy {
        4 | 5 => crown,
        6 => ax + az <= 1,
        _ => false,
    };
    if !reach {
        return None;
    }
    b("leaf")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_orchard_has_both_fruits_and_open_aisles() {
        let has = |n: &str| crate::blocks::REGISTRY.id_of(n).is_some();
        let (mut apple, mut pear, mut trunks) = (0, 0, 0);
        for dx in -14..=14 {
            for dz in -16..=16 {
                for dy in 1..=8 {
                    if let Some(c) = cell(dx, dy, dz) {
                        let n = c.name(&has).expect("a name");
                        assert!(has(n), "{n} at {dx},{dy},{dz}");
                        apple += (n == "apple_hang") as i32;
                        pear += (n == "pear_hang") as i32;
                        trunks += (n == "trunk") as i32;
                    }
                }
            }
        }
        assert_eq!(trunks, 12 * 3);
        assert!(apple > 20 && pear > 20, "{apple} {pear}");
        // Every fruit hangs from a leaf.
        for dx in -14..=14 {
            for dz in -16..=16 {
                if let Some(Cell::Block(n)) = cell(dx, 3, dz) {
                    if n.ends_with("_hang") {
                        assert_eq!(cell(dx, 4, dz), b("leaf"), "bare fruit at {dx},{dz}");
                    }
                }
            }
        }
        // The centre walk is clear to head height.
        for dz in -HZ..=HZ {
            assert!((1..=3).all(|dy| cell(0, dy, dz).is_none()), "walk at {dz}");
        }
    }
}
