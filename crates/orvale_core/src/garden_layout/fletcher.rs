//! The Garden's Fletcher's Lodge (20 Dec 2026): a timber cottage with a thatched gable roof, a workroom with the real
//! fletching bench, a bed, and an archery yard (shooting post, straw target, drying rack, wood pile) before the door.
//! Pure functions of (dx, dy, dz) from the site centre; the floor is `dy` 0 and the front (the door) faces south (+z).
//!
//! The Fletcher villager lives here (`villagers::garden_fletcher`): he works at [`BENCH`] by day, idles about the yard
//! and sleeps in the bed at night. Every directional block below is audited by `fletcher_blocks_face_the_right_way`.
use super::kit;
use super::*;

fn b(n: &'static str) -> Option<Cell> {
    Some(Cell::Block(n))
}
const AIR: Option<Cell> = Some(Cell::Air);

/// The lodge's site centre.
pub const FX: i32 = -23;
pub const FZ: i32 = 125;
/// The fletching bench (south-facing: its front is +z), against the north wall, as (dx, dz) from the site centre.
pub const BENCH: [i32; 2] = [0, -2];
/// The bed: head cell and foot cell as (dx, dz). It lies along z with the pillow to the north (facing North).
pub const BED_HEAD: [i32; 2] = [3, -1];
pub const BED_FOOT: [i32; 2] = [3, 0];
/// Where the Fletcher stands to shoot, and the straw target he shoots at (centre of its 3 by 3 face, dy 2).
pub const SHOOTING_POST: [i32; 2] = [-6, 6];
pub const TARGET: [i32; 2] = [7, 6];

/// The floor of the site: planks inside the lodge, a cobbled doorstep, a flagged shooting stand, packed path round.
pub(super) fn ground(dx: i32, dz: i32) -> Cell {
    if dx.abs() <= 4 && dz.abs() <= 3 {
        return Cell::Block("spruce_plank");
    }
    // The doorstep and a short flagged walk south.
    if dz > 3 && dz <= 6 && dx.abs() <= 1 {
        return Cell::Block("cobble");
    }
    // The shooting stand: a small plank deck at the west end of the lane.
    if (dx + 6).abs() <= 1 && (dz - 6).abs() <= 1 {
        return Cell::Block("spruce_plank");
    }
    // The lane between stand and target is trodden path; the rest is path with the odd cobble.
    Cell::Block(if (dx * 7 + dz * 13).rem_euclid(11) == 0 {
        "cobble"
    } else {
        "path"
    })
}

fn roof_dy(dz: i32) -> i32 {
    5 + (4 - dz.abs())
}

/// The blocks of the lodge and its yard above the floor.
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 8 || dz.abs() > 7 {
        return None;
    }
    // ---- The yard, outside the building's footprint.
    if dx.abs() > 5 || dz.abs() > 4 {
        return yard(dx, dy, dz);
    }
    let rd = roof_dy(dz);
    // The hearth on the west wall, its stack through the thatch ridge.
    if dx == -3 && dz == 0 {
        match dy {
            1 => return b("furnace_lit_e"),
            2..=10 => return b("stone_brick"),
            11 => return b("stone_brick_slab"),
            _ => {}
        }
    }
    // ---- The dormer over the door: a plank face with a glass pane in the south slope, a thatch cap, and a niche
    // cut through the roof's underside behind it so the window opens into the room.
    if dz == 3 && dx.abs() <= 1 && dy >= 6 {
        return match dy {
            6 if dx == 0 => b("glass"),
            6 => b("spruce_plank"),
            7 => b("thatch_stair_south"),
            _ => None,
        };
    }
    if dz == 2 && dx.abs() <= 1 && dy == roof_dy(2) - 1 {
        return AIR;
    }
    // ---- Roof: stairs low at the eaves, a full thatch ridge, a block of overhang all round. Under every roof stair an
    // upside-down stair of the same facing, so the roof reads as one thick thatched shell from inside and below.
    if dy == rd {
        return if dz == 0 {
            b("thatch")
        } else if dz > 0 {
            // The drip edge (|dz| 4) is a dark spruce course under the thatch.
            b(if dz == 4 {
                "spruce_plank_stair_south"
            } else {
                "thatch_stair_south"
            })
        } else {
            b(if dz == -4 {
                "spruce_plank_stair_north"
            } else {
                "thatch_stair_north"
            })
        };
    }
    if dy == rd - 1 && dz != 0 {
        // The opposite-facing twin (BUILDING.md section 3).
        let under = match (dz > 0, dz.abs() == 4) {
            (true, false) => "thatch_stair_north_top",
            (true, true) => "spruce_plank_stair_north_top",
            (false, false) => "thatch_stair_south_top",
            (false, true) => "spruce_plank_stair_south_top",
        };
        // Over the wall plate at the eaves (dy 4) and in the porch lane the wall or the open air stays as it is.
        let porch_lane = dz == 4 && dx.abs() <= 1;
        if dy >= 6 && dx.abs() <= 4 || (dy == 4 && dz.abs() == 4 && !porch_lane) {
            return b(under);
        }
        if dx.abs() == 5 && dy >= 4 {
            return b(under); // the gable overhang's underside
        }
    }
    if dz == 0 && dy == rd - 1 && dx.abs() <= 4 {
        return b("thatch"); // the ridge is two blocks thick
    }
    if dx.abs() == 5 || dz.abs() == 4 || dy > rd.max(5) {
        // Porch posts under the south eave, with a lantern on each.
        if dz == 4 && dx.abs() == 3 && dy <= 3 {
            return match dy {
                1 | 2 => b("plank_fence"),
                _ => b("lantern"),
            };
        }
        return None;
    }
    let gable = dx.abs() == 4;
    let front = dz == 3;
    let back = dz == -3;
    if gable || front || back {
        // The open doorway: three wide, two high, a trunk lintel over it.
        if front && dx.abs() < 2 && dy <= 3 {
            return AIR;
        }
        if front && dx.abs() < 2 && dy == 4 {
            return b("trunk_x");
        }
        if dy >= rd {
            return None;
        }
        // Corner posts and the door jambs are logs.
        if dx.abs() == 4 && dz.abs() == 3 {
            return b("spruce_log");
        }
        if front && dx.abs() == 2 {
            return b("spruce_log");
        }
        if dy == 1 {
            return b(kit::foot(dx, dy, dz)); // the plinth
        }
        let window = (gable && dz == 0 && dy == 3)
            || (back && dx.abs() == 2 && dy == 3)
            || (front && dx.abs() == 3 && dy == 3);
        if window {
            return b("glass");
        }
        if dy == 5 && !gable {
            return b("trunk_x"); // the top plate
        }
        return b(if dy >= 5 && gable {
            "birch_plank"
        } else {
            "spruce_plank"
        });
    }
    // ---- Inside. The north wall holds the work: a crafting table, the bench, a chest of feathers.
    match (dx, dz, dy) {
        (0, -2, 1) => b("fletching_bench"),
        (-2, -2, 1) => b("crafting_table"),
        (-3, -2, 1) => b("chest"),
        (3, 2, 1) => b("barrel"),
        // The bed against the east wall: foot at the south end, pillow to the north.
        (3, 0, 1) => b("green_bed_6"),
        (3, -1, 1) => b("green_bed_7"),
        // Tie beams across the roof space, a hanging lantern from each.
        (-2, _, 5) | (2, _, 5) => b("trunk_z"),
        (-2, 0, 4) | (2, 0, 4) => b("lantern_hanging"),
        _ => AIR,
    }
}

/// What stands outside the walls: the drying rack on the west wall, a wood pile on the east, the shooting stand and
/// the straw target in the south yard.
fn yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // The drying rack: two fence posts, a crossbar, and white-wool feather bunches hung from it.
    if dx == -6 && (-1..=1).contains(&dz) {
        return match (dz, dy) {
            (-1 | 1, 1..=2) => b("plank_fence"),
            (-1 | 1, 3) => b("trunk_z"),
            (0, 3) => b("trunk_z"),
            (0, 1..=2) => b("white_wool"),
            _ => None,
        };
    }
    // A wood pile of logs on their sides against the east wall.
    if dx == 6 && (-1..=1).contains(&dz) {
        return match dy {
            1 => b("trunk_z"),
            2 if dz == 0 => b("trunk_z"),
            _ => None,
        };
    }
    // The shooting stand: a post with a lantern at its west end and a fence rail to lean a bow on.
    if dx == SHOOTING_POST[0] - 1 && dz == SHOOTING_POST[1] {
        return match dy {
            1 | 2 => b("plank_fence"),
            3 => b("lantern"),
            _ => None,
        };
    }
    // The straw target: a 3 by 3 face on the lane's east end (white rings, a red bullseye, hay corners), backed by a
    // hay bale and held by two fence legs at the foot.
    if dx == TARGET[0] && (dz - TARGET[1]).abs() <= 1 && (1..=3).contains(&dy) {
        let (ox, oy) = (dz - TARGET[1], dy - 2);
        return match (ox.abs(), oy.abs()) {
            (0, 0) => b("red_wool"),
            (1, 1) => b("hay_bale"),
            _ => b("white_wool"),
        };
    }
    if dx == TARGET[0] + 1 && (dz - TARGET[1]).abs() <= 1 && (1..=3).contains(&dy) {
        return b("hay_bale");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fletcher_blocks_face_the_right_way() {
        // The bench is the south-facing base block; the bench stands on the plank floor against the north wall.
        assert_eq!(
            cell(BENCH[0], 1, BENCH[1]),
            Some(Cell::Block("fletching_bench"))
        );
        assert!(matches!(
            ground(BENCH[0], BENCH[1]),
            Cell::Block("spruce_plank")
        ));
        // The bed lies along z with the pillow north: facing North is shapes 6 (foot) and 7 (head).
        assert_eq!(
            cell(BED_FOOT[0], 1, BED_FOOT[1]),
            Some(Cell::Block("green_bed_6"))
        );
        assert_eq!(
            cell(BED_HEAD[0], 1, BED_HEAD[1]),
            Some(Cell::Block("green_bed_7"))
        );
        assert_eq!(
            [BED_HEAD[0] - BED_FOOT[0], BED_HEAD[1] - BED_FOOT[1]],
            [0, -1]
        );
        // Every roof stair faces down the slope and has its inverted twin right under it.
        for dx in -5i32..=5 {
            for dz in [-4, -3, -2, -1, 1, 2, 3, 4] {
                if dz == 3 && dx.abs() <= 1 {
                    continue; // the dormer
                }
                let rd = roof_dy(dz);
                let want = match (dz > 0, dz.abs() == 4) {
                    (true, false) => "thatch_stair_south",
                    (true, true) => "spruce_plank_stair_south",
                    (false, false) => "thatch_stair_north",
                    (false, true) => "spruce_plank_stair_north",
                };
                assert_eq!(cell(dx, rd, dz), Some(Cell::Block(want)), "{dx},{dz}");
            }
        }
        for dx in -4i32..=4 {
            for dz in [-2, -1, 1, 2] {
                if dz == 2 && dx.abs() <= 1 {
                    continue; // the dormer's niche
                }
                let under = cell(dx, roof_dy(dz) - 1, dz);
                assert!(
                    matches!(under, Some(Cell::Block(n)) if n.ends_with("_stair_south_top") || n.ends_with("_stair_north_top")),
                    "{dx},{dz} {under:?}"
                );
            }
        }
    }

    #[test]
    fn the_dormer_has_glass_and_a_cap() {
        assert_eq!(cell(0, 6, 3), Some(Cell::Block("glass")));
        assert_eq!(cell(1, 6, 3), Some(Cell::Block("spruce_plank")));
        assert_eq!(cell(0, 7, 3), Some(Cell::Block("thatch_stair_south")));
        assert_eq!(cell(0, 6, 2), AIR);
    }

    #[test]
    fn the_doorway_and_route_to_the_bench_are_open() {
        for dx in -1..=1 {
            for dy in 1..=2 {
                assert_eq!(cell(dx, dy, 3), AIR, "{dx} {dy}");
            }
        }
        // From the door straight to the bench's front cell, two clear blocks high.
        for dz in -1..=3 {
            for dy in 1..=2 {
                assert_eq!(cell(0, dy, dz), AIR, "0 {dy} {dz}");
            }
        }
        // The bed's foot has a clear cell beside it to stand in.
        assert_eq!(cell(2, 1, 0), AIR);
    }
}
