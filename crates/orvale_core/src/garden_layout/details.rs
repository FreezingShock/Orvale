//! Small details that make the land feel lived in: lamp posts along the avenue and round the well, and more to come
//! (stepping stones, flower borders, signposts).
use super::*;

/// Lamp positions round the central well (x, z).
const WELL_LAMPS: [(i32, i32); 4] = [(7, 3), (17, 3), (7, 13), (17, 13)];

/// A lamp post: a fence post three high with a lantern on top, standing on the ground at (`x`, `z`).
fn lamp_post(x: i32, y: i32, z: i32, ground: i32) -> Cell {
    let _ = (x, z);
    match y - ground {
        1..=3 => Cell::Block("plank_fence"),
        _ => Cell::Block("lantern"),
    }
}

/// The lamp posts: one every 14 blocks along the winding avenue, alternating sides, and four round the well.
pub(super) fn detail_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    if z.rem_euclid(14) == 0 && z < ENTRY[1] - 26 && z > -130 {
        let side = if (z / 14) % 2 == 0 { 2.9 } else { -2.9 };
        if x == (avenue_x(z) + side).round() as i32 {
            let ground = ground_h(x, z);
            if (ground + 1..=ground + 4).contains(&y) {
                return Some(lamp_post(x, y, z, ground));
            }
        }
    }
    if WELL_LAMPS.contains(&(x, z)) {
        let ground = ground_h(x, z);
        if (ground + 1..=ground + 4).contains(&y) {
            return Some(lamp_post(x, y, z, ground));
        }
    }
    None
}
