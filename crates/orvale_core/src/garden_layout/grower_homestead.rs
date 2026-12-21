//! The Growers' homestead (20 Dec 2026, Nate): the house and yard of Hallie, Bertram and Wenna, built by the wheat
//! fields east of the entry avenue. A bunkhouse with three beds, and a thatched lean-to on its east side holding each
//! Grower's own compost bin (their job block, one each) with the barrels they deposit into. In front, a fenced kitchen
//! garden of two crop plots with a pool each. Everything is a pure function of the offset from the site's centre
//! (`dx`, `dz` in blocks, `dy` above the levelled floor), facing south (+z) like the rest of the Garden.
//!
//! The villagers' homes (`villagers::garden::HOMES`) name cells of this building by the constants below, and the test
//! `homes_match_the_building` checks they agree.
use super::kit;
use super::{Cell, Crop};
use crate::building_kit::{parts, Gable, Piece, Ridge};
use terrane_core::model::Dir;
use crate::crops;

/// The site's centre column.
pub const X: i32 = 24;
pub const Z: i32 = 172;
/// Radius of the levelled site.
pub const R: f64 = 10.0;

/// The compost bins, as offsets (dx, dz) from the centre: one per Grower, in a row against the house's east wall.
pub const BINS: [[i32; 2]; 3] = [[5, -3], [5, -1], [5, 1]];
/// The barrels the Growers deposit into.
pub const BARRELS: [[i32; 2]; 3] = [[5, -2], [5, 0], [6, 2]];
/// The beds: the head half's offset, and the step from foot to head (north, toward the back wall).
pub const BED_HEADS: [[i32; 2]; 3] = [[-3, -2], [-1, -2], [1, -2]];
pub const BED_STEP: [i32; 2] = [0, -1];
/// The bunkhouse's thatched gable: walls x -4..4, z -3..3, the roof one block past the end walls, ridge along x.
const ROOF: Gable = Gable {
    footprint: [-4, 4, -3, 3],
    ridge: Ridge::AlongX,
    eave_dy: 4,
    eave_over: 0,
    end_over: 1,
    roof: "thatch",
    drip: "spruce_plank",
    ridge_block: "thatch",
};
/// The wool the quilts are.
const QUILT: &str = "green_wool";

fn b(name: &'static str) -> Option<Cell> {
    Some(Cell::Block(name))
}

/// The two plots of the kitchen garden: the plot's side (-1 west, +1 east) for a column, or 0.
fn plot(dx: i32, dz: i32) -> i32 {
    if !(5..=8).contains(&dz) {
        return 0;
    }
    match dx {
        -5..=-2 => -1,
        2..=5 => 1,
        _ => 0,
    }
}

/// The pools, one in the middle of each plot, so the rows around them are wet.
fn is_pool(dx: i32, dz: i32) -> bool {
    dz == 6 && dx.abs() == 4
}

/// The floor of the site: planks inside the house, cobble under the lean-to and the doorstep path, wet soil in the
/// plots, packed path elsewhere.
pub(super) fn ground(dx: i32, dz: i32) -> &'static str {
    if dx.abs() <= 4 && dz.abs() <= 3 {
        return "plank";
    }
    if (5..=9).contains(&dx) && (-4..=2).contains(&dz) {
        return "cobble"; // under the lean-to
    }
    let side = plot(dx, dz);
    if side != 0 {
        return if is_pool(dx, dz) {
            "water"
        } else {
            "wet_tilled_dirt"
        };
    }
    if dx.abs() <= 1 && (4..=9).contains(&dz) {
        return "cobble"; // the path from the door to the yard gap
    }
    "path"
}

/// The crop a plot row grows: the west plot grain, the east plot roots and corn.
fn row_crop(side: i32, dz: i32) -> Crop {
    match (side, dz) {
        (-1, 7) => Crop::Barley,
        (-1, _) => Crop::Wheat,
        (_, 7) => Crop::Potato,
        // Every other root row is corn, so Wenna's corn errand has a crop at her own door (20 Dec).
        (_, dz) if dz % 2 == 0 => Crop::Corn,
        _ => Crop::Carrot,
    }
}

/// The bed block for a cell: the quilt's bed, facing north, foot or head half.
fn bed(head: bool) -> Option<Cell> {
    let c = crate::blocks::BEDS.iter().position(|(n, _)| *n == QUILT)?;
    // Shapes run facing x half, in `Dir::ALL` order (east, west, south, north); north is 3.
    b(crate::blocks::BEDS[c].1[3 * 2 + head as usize])
}

/// The blocks above the floor. A roof stair gets an upside-down stair under it wherever the cell below is empty, so
/// the roof reads full from beneath (Nate, 20 Dec; `roof::with_undersides`).
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    super::roof::with_undersides(raw, dx, dy, dz)
}

fn raw(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 10 || dz.abs() > 10 {
        return None;
    }
    if let Some(c) = house(dx, dy, dz) {
        return Some(c);
    }
    if let Some(c) = lean_to(dx, dy, dz) {
        return Some(c);
    }
    yard(dx, dy, dz)
}

/// The bunkhouse: a gabled thatch roof with a one-block overhang, birch walls on a stone foot, spruce corner posts.
fn house(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 5 || dz.abs() > 4 {
        return None;
    }
    // The bunkhouse hearth on the west wall and its stack through the thatch.
    if dx == -3 && dz == 0 {
        if let Some(p) = parts::chimney(dx, dy, dz, 1, 10, Some(Dir::East)) {
            return Some(kit::cell(p));
        }
    }
    // The kit's roof: its surface wins over the wall plate; its undersides give way to a wall block.
    let roof = ROOF.at(dx, dy, dz);
    if let Some(p @ (Piece::Block(_) | Piece::Stair { top: false, .. })) = roof {
        return Some(kit::cell(p));
    }
    // (the lean-to's deck runs into the gable overhang's underside: the deck stays)
    if let Some(p) = roof.filter(|_| lean_to(dx, dy, dz).is_none()) {
        if dx.abs() > 4 || dz.abs() > 3 || dy > 3 && !matches!(house_wall(dx, dy, dz), Some(c) if c != Cell::Air) {
            return Some(kit::cell(p));
        }
    }
    house_wall(dx, dy, dz)
}

/// The bunkhouse's walls and furniture (the roof is the kit's `ROOF`).
fn house_wall(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let roof_dy = 4 + (3 - dz.abs());
    if dx.abs() > 4 || dz.abs() > 3 || dy > roof_dy.max(4) {
        return None;
    }
    let gable = dx.abs() == 4;
    let front = dz == 3;
    let back = dz == -3;
    if gable || front || back {
        // The door in the front wall: a closed oak door, two high, under a lintel beam.
        if front && dx == 0 {
            return match parts::door_frame(0, dy - 1, Dir::South, "oak", "trunk_x", "trunk_x") {
                Some(p) => Some(kit::cell(p)),
                None => b("birch_plank"),
            };
        }
        if dy >= roof_dy {
            return None;
        }
        if dx.abs() == 4 && dz.abs() == 3 {
            return b("spruce_log");
        }
        if dy == 1 {
            return b(kit::foot(dx, dy, dz));
        }
        let window = dy == 2
            && ((gable && dz == 0)
                || (back && dx.abs() == 2)
                || (front && dx.abs() == 2)
                || (back && dx == 0));
        if window {
            return b("glass");
        }
        if dy == 4 && !gable {
            return b("trunk_x"); // top plate
        }
        // A dark band under the top plate, plaster between the posts.
        if dy == 3 && !gable {
            return b("spruce_plank");
        }
        return b("birch_plank");
    }
    // Inside: three beds along the back wall, a chest, a lantern on a post, nothing else.
    for h in BED_HEADS {
        if dy == 1 && dx == h[0] && dz == h[1] {
            return bed(true);
        }
        if dy == 1 && dx == h[0] && dz == h[1] - BED_STEP[1] {
            return bed(false);
        }
    }
    match (dx, dz, dy) {
        (3, -2, 1) => b("chest"),
        (3, 2, 1) => b("plank_fence"),
        (3, 2, 2) => b("lantern"),
        (-3, 2, 1) => b("plank_fence"),
        (-3, 2, 2) => b("lantern"),
        (-2, _, 4) | (2, _, 4) => b("trunk_z"), // tie beams under the roof
        _ => Some(Cell::Air),
    }
}

/// The lean-to on the east side: a flat thatch roof on posts over the Growers' work blocks.
fn lean_to(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if !(5..=10).contains(&dx) || !(-4..=3).contains(&dz) {
        return None;
    }
    // The roof: a flat thatch deck, the east edge a row of stairs and the ends overhanging by one.
    if dy == 4 && (5..=9).contains(&dx) && (-4..=3).contains(&dz) {
        return if dx == 9 {
            b("thatch_stair_east")
        } else {
            b("thatch")
        };
    }
    // Posts at the east corners and middle, with a lantern at the south one.
    if dx == 8 && matches!(dz, -3 | 0 | 2) && dy <= 3 {
        return match (dz, dy) {
            (2, 3) => b("lantern"),
            _ => b("plank_fence"),
        };
    }
    if dx.abs() > 9 || dy > 3 {
        return None;
    }
    match (dx, dz, dy) {
        (5, _, 1) if BINS.iter().any(|c| c[1] == dz) => b("compost_bin_e"),
        (5, _, 1) if BARRELS.iter().any(|c| c[0] == 5 && c[1] == dz) => b("barrel"),
        (6, 2, 1) => b("barrel"),
        (7, -3, 1) | (8, -4, 1) => b("hay_bale"),
        (7, -3, 2) => b("hay_bale"),
        _ => None,
    }
}

/// The kitchen garden and the yard's furniture: a fence round the plots with a gap in the middle, crops ripe in the
/// rows, a lamp post each side of the door path.
fn yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dy == 1 {
        let side = plot(dx, dz);
        if side != 0 && !is_pool(dx, dz) {
            return Some(Cell::Crop(row_crop(side, dz), crops::RIPE));
        }
        // The fence: the south side and both ends, open at the middle where the path leaves.
        let south = dz == 9 && dx.abs() <= 6 && dx.abs() > 1;
        let ends = dx.abs() == 6 && (4..=9).contains(&dz);
        let corner_post = dz == 4 && dx.abs() == 6;
        if south || ends || corner_post {
            return b("plank_fence");
        }
        // Lamp posts beside the door path.
        if dz == 4 && dx.abs() == 2 {
            return b("plank_fence");
        }
        // A few flowers along the north edge of the yard, under the eaves' line.
        if dz == 4 && dx.abs() == 4 {
            return b("potted_sunflower");
        }
    }
    if dy == 2 && dz == 4 && dx.abs() == 2 {
        return b("plank_fence");
    }
    if dy == 3 && dz == 4 && dx.abs() == 2 {
        return b("lantern");
    }
    None
}
