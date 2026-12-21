//! The Lorekeeper's study (20 Dec 2026): Old Fennick's house in the Garden, on the far east side of the Garden's wild strip, a long cobble
//! walk from the arrival green, built of the blocks a lorekeeper really uses. Pure functions of the offset from the site centre
//! (`dx` east, `dz` south, `dy` above the floor), the way the barns are, so the audit tests treat it like any building.
//!
//! The room (inside 9 wide by 7 deep, door in the south wall at `dx` 0, walls at `|dx|` 5 and `|dz|` 4):
//! - back wall: a run of bookshelves three high, the lectern (his work block) just in front of it;
//! - west wall: a hearth under a stone chimney, shelves either side, an armchair by the fire;
//! - east wall: the enchanting table among shelves, a purple bed along the wall (head south), a chest;
//! - south-west: a reading desk with three seats; a red rug down the middle; hanging lanterns on tie beams.
//!
//! Outside: a cobbled path to the door, a porch with lantern posts, two benches facing the path, a sundial, flower beds
//! and low hedges. Nothing here is directional by accident: every stair, chest, furnace, lectern and bed is named for
//! the way it faces, and `tests` below read those names back.
use super::kit;
use super::*;

fn b(n: &'static str) -> Option<Cell> {
    Some(Cell::Block(n))
}
const AIR: Option<Cell> = Some(Cell::Air);

/// The site centre, and where the villager's own blocks stand (columns, for `villagers::garden::HOMES`): the lectern
/// two rows north of the centre, the bed's head one cell from the east wall's inside, two rows south.
pub const X: i32 = 49;
pub const Z: i32 = 178;
pub const LECTERN_DZ: i32 = -2;
pub const BED_DX: i32 = 4;
pub const BED_HEAD_DZ: i32 = 2;

/// Half-width and half-depth of the walls.
const WX: i32 = 5;
const WZ: i32 = 4;

/// A plank stair whose low front faces `dir` (the way a sitter faces): 's' south (+z), 'n', 'e' (+x), 'w'.
fn stair(dir: char) -> &'static str {
    match dir {
        's' => "plank_stair_south",
        'n' => "plank_stair_north",
        'e' => "plank_stair_east",
        _ => "plank_stair_west",
    }
}

/// The underside of a roof stair facing `dir`: the upside-down stair facing the OPPOSITE way (BUILDING.md section 3;
/// the same facing makes a sawtooth ceiling).
fn stair_under(dir: char) -> &'static str {
    match dir {
        's' => "plank_stair_north_top",
        'n' => "plank_stair_south_top",
        'e' => "plank_stair_west_top",
        _ => "plank_stair_east_top",
    }
}

fn hash(a: i32, c: i32) -> i32 {
    let h = (a.wrapping_mul(73_856_093) ^ c.wrapping_mul(19_349_663)) as u32;
    ((h >> 7) & 63) as i32
}

/// The floor and yard blocks of the site (the ground layer, `dy` 0).
pub(super) fn ground(dx: i32, dz: i32) -> Cell {
    let (ax, az) = (dx.abs(), dz.abs());
    // Inside the walls: plank floor, a red rug with a purple stripe down the middle.
    if ax <= WX && az <= WZ {
        if ax <= 1 && (-1..=3).contains(&dz) {
            return Cell::Block(if dx == 0 { "purple_wool" } else { "red_wool" });
        }
        return Cell::Block("spruce_plank");
    }
    // The cobbled path from the door, a few flagstones mossy; at the foot of the yard it turns west to the green
    // (`walk` carries it on past the site).
    if (dz > WZ && dz <= 8 && ax <= 1) || (dz == 9 && dx <= 1) {
        return Cell::Block(if hash(dx, dz) < 44 {
            "cobble"
        } else {
            "mossy_cobble"
        });
    }
    // Packed earth right round the walls (not along the flower bed at the front); grass beyond.
    if ax <= WX + 1 && az <= WZ + 1 && !(dz == WZ + 1 && ax >= 3) {
        return Cell::Block("path");
    }
    Cell::Block("grass")
}

/// The cobbled walk from the yard's foot to the arrival green, outside the site (columns `x`, `z` in world coordinates):
/// the yard's path turns west along `Z + 9` and meets the plaza at x 8 (past the Grower's homestead).
pub(super) fn walk(x: i32, z: i32) -> bool {
    z == Z + 9 && (8..=X - 11).contains(&x)
}

/// The blocks of the study above its floor (`dy` >= 1). `None` is open air outside the building.
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 9 || dz.abs() > 9 || dy > 14 {
        return None;
    }
    house(dx, dy, dz).or_else(|| yard(dx, dy, dz))
}

/// The house: the chimney, walls, furniture, tie beams, the roof and its underside.
fn house(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (ax, az) = (dx.abs(), dz.abs());
    // The chimney stack climbs from the hearth through the ridge and stands a block proud of it.
    if dx == -4 && dz == 0 && (2..=11).contains(&dy) {
        return b("stone_brick");
    }
    if dx == -4 && dz == 0 && dy == 12 {
        return b("stone_brick_slab");
    }
    // Roof surface: a stair for every column, rising one a block toward the ridge at `dz` 0; two blocks of eave all round.
    let roof = 9 - az;
    let on_roof = ax <= WX + 1 && az <= WZ + 1;
    if on_roof && dy == roof {
        return if dz == 0 {
            b("trunk_x")
        } else {
            b(stair(if dz > 0 { 's' } else { 'n' }))
        };
    }
    // The building proper.
    if ax <= WX && az <= WZ {
        if let Some(c) = walls_and_room(dx, dy, dz) {
            if dy < roof {
                return Some(c);
            }
        }
    }
    // The porch: two posts with lanterns carry the south eave.
    if az == WZ + 1 && ax == 2 && dy <= 3 {
        return b(if dy == 3 { "lantern" } else { "plank_fence" });
    }
    // Upside-down stairs under every roof stair, so the roof reads full from inside and out (Nate's rule).
    if on_roof && dz != 0 && dy == roof - 1 && under_is_free(dx, dy, dz) {
        return b(stair_under(if dz > 0 { 's' } else { 'n' }));
    }
    None
}

/// Whether the cell under a roof stair is open (nothing of the room or the beams stands there).
fn under_is_free(dx: i32, dy: i32, dz: i32) -> bool {
    let (ax, az) = (dx.abs(), dz.abs());
    if ax <= WX && az <= WZ {
        return walls_and_room(dx, dy, dz).is_none();
    }
    // Beyond the walls: the porch posts' lanterns sit under the eave, leave their cell clear.
    !(az == WZ + 1 && ax == 2 && dy <= 3)
}

/// Walls, windows, door, furniture and tie beams inside the walls' box (`|dx|` <= 5, `|dz|` <= 4). `None` where only
/// the roof can be (above the room).
fn walls_and_room(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (ax, az) = (dx.abs(), dz.abs());
    let gable = ax == WX;
    let long = az == WZ && !gable;
    if gable && az == WZ {
        return b("spruce_log"); // the four corner posts
    }
    if gable {
        // Gable walls rise to the roof's underside; a window low and a round light high.
        if dy > 8 - az {
            return None;
        }
        if dz == 0 && matches!(dy, 3 | 4 | 6 | 7) {
            return b("glass");
        }
        if dy == 1 {
            return b(kit::foot(dx, dy, dz));
        }
        // Timber studs at the gable's quarter points, birch plaster between them, dark planks up in the gable.
        if az == 2 && dy <= 4 {
            return b("spruce_log");
        }
        return b(if dy <= 4 {
            "birch_plank"
        } else {
            "spruce_plank"
        });
    }
    if long {
        if dy > 4 {
            return None;
        }
        if dz == WZ && dx == 0 {
            // The doorway: open two high under a log lintel.
            return match dy {
                1 | 2 => AIR,
                3 => b("trunk_x"),
                _ => b("spruce_plank"),
            };
        }
        if dz == WZ && (2..=3).contains(&ax) && (2..=3).contains(&dy) {
            return b("glass");
        }
        return match dy {
            1 => b(kit::foot(dx, dy, dz)),
            4 => b("trunk_x"),                                // the top plate
            2 | 3 if ax == 1 || ax == 4 => b("spruce_plank"), // a dark band beside the windows
            _ => b("birch_plank"),
        };
    }
    // Tie beams across the room at dx -2 and 2, with a hanging lantern at the middle of each.
    if dy == 5 && ax == 2 {
        return b("trunk_z");
    }
    if dy == 4 && ax == 2 && dz == 0 {
        return b("lantern_hanging");
    }
    furniture(dx, dy, dz).or(if dy <= 4 { AIR } else { None })
}

/// What stands on the floor inside (`|dx|` <= 4, `|dz|` <= 3), by cell.
fn furniture(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // Back wall: bookshelves three high along the whole run, a candle on two of them.
    if dz == -3 {
        if (1..=3).contains(&dy) {
            return b("bookshelf");
        }
        if dy == 4 && (dx == -3 || dx == 3) {
            return b("candle_3_lit");
        }
        return None;
    }
    match (dx, dz, dy) {
        // The work block: a lectern in front of the shelves, its desk facing the room (south).
        (0, -2, 1) => b("lectern"),
        // West wall: shelves, then the hearth under the chimney, facing east into the room.
        (-4, -2 | -1 | 1 | 2 | 3, 1..=3) => b("bookshelf"),
        (-4, 0, 1) => b("furnace_lit_e"),
        // An armchair by the fire, facing it (west), and a stool with a candle beside it.
        (-3, 0, 1) => b(stair('w')),
        (-3, -1, 1) => b("spruce_plank"),
        (-3, -1, 2) => b("candle_2_lit"),
        // East wall: shelves and the enchanting table, then the bed along the wall and a chest facing the room.
        (4, -2 | -1, 1..=2) => b("bookshelf"),
        (3, -2, 1) => b("enchanting_table"),
        (4, 1, 1) => b("purple_bed_4"),
        (4, 2, 1) => b("purple_bed_5"),
        (4, 3, 1) => b("chest_w"),
        // The reading desk: a plank top with a candle, a seat on each free side (each faces the desk).
        (-2, 2, 1) => b("spruce_plank"),
        (-2, 2, 2) => b("candle_3_lit"),
        (-1, 2, 1) => b(stair('w')),
        (-3, 2, 1) => b(stair('e')),
        (-2, 3, 1) => b(stair('n')),
        _ => None,
    }
}

/// The yard in front: benches, lantern posts, flowers, a sundial and hedges. Everything stands on the ground layer.
fn yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let ax = dx.abs();
    if dy == 1 {
        let on_ground = match (dx, dz) {
            // Benches either side of the path, their seats facing it.
            (-3, 6 | 7) => b(stair('e')),
            (3, 6 | 7) => b(stair('w')),
            // The sundial by the east bench.
            (5, 7) => b("sundial"),
            // Potted plants on the corners of the front bed.
            (-5 | 5, 5) => b(if dx < 0 {
                "potted_lavender"
            } else {
                "potted_marigold"
            }),
            // Flower beds along the front of the house, and a patch at each side.
            (-5..=-3 | 3..=5, 5) => {
                b(["lavender", "marigold", "bluebell"][hash(dx, dz) as usize % 3])
            }
            (-6 | 6, 6 | 7) => b(["foxglove", "poppy", "daisy_white"][hash(dz, dx) as usize % 3]),
            // A low hedge closes each side of the yard.
            (-8 | 8, 4..=6) | (-7 | 7, 7) => b("hedge"),
            _ => None,
        };
        if on_ground.is_some() {
            return on_ground;
        }
    }
    // Lantern posts where the path leaves the yard.
    if ax == 2 && dz == 8 && dy <= 3 {
        return b(if dy == 3 { "lantern" } else { "plank_fence" });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(c: Option<Cell>) -> Option<&'static str> {
        match c {
            Some(Cell::Block(n)) => Some(n),
            _ => None,
        }
    }

    /// Every named cell of the box, with its offset.
    fn all() -> Vec<((i32, i32, i32), &'static str)> {
        let mut out = Vec::new();
        for dx in -9..=9 {
            for dz in -9..=9 {
                for dy in 1..=14 {
                    if let Some(n) = name(cell(dx, dy, dz)) {
                        out.push(((dx, dy, dz), n));
                    }
                }
            }
        }
        out
    }

    #[test]
    fn the_door_is_open_and_the_lectern_can_be_reached() {
        assert_eq!(cell(0, 1, WZ), Some(Cell::Air));
        assert_eq!(cell(0, 2, WZ), Some(Cell::Air));
        // The doorway, the way in and the cell south of the lectern are open floor.
        for z in 0..=WZ {
            assert_eq!(cell(0, 1, z), Some(Cell::Air), "z {z}");
            assert_eq!(cell(0, 2, z), Some(Cell::Air), "z {z}");
        }
        assert_eq!(cell(0, 1, -1), Some(Cell::Air));
        assert_eq!(name(cell(0, 1, -2)), Some("lectern"));
    }

    #[test]
    fn the_bed_lies_along_the_east_wall_head_south_with_room_beside_it() {
        // Foot (shape 4: facing south, foot half) at (4, 1), head (shape 5) at (4, 2): the head is one step south of the
        // foot, the step the sleeper's route reads (`Bed::facing.step()`).
        use terrane_core::bed::Bed;
        use terrane_core::model::Dir;
        let foot = Bed {
            facing: Dir::South,
            head: false,
        };
        let head = Bed {
            facing: Dir::South,
            head: true,
        };
        assert_eq!((foot.index(), head.index()), (4, 5));
        assert_eq!(Dir::South.step(), [0, 1]);
        assert_eq!(name(cell(4, 1, 1)), Some("purple_bed_4"));
        assert_eq!(name(cell(4, 1, 2)), Some("purple_bed_5"));
        // A free cell beside both halves (to the west) for the sleeper to step in and out.
        assert_eq!(cell(3, 1, 1), Some(Cell::Air));
        assert_eq!(cell(3, 1, 2), Some(Cell::Air));
    }

    #[test]
    fn every_directional_block_faces_into_the_room() {
        // Furnace on the west wall faces east; chest on the east wall faces west; the lectern's desk faces south, the
        // way the reader stands; armchair faces the fire; desk seats face the desk.
        assert_eq!(name(cell(-4, 1, 0)), Some("furnace_lit_e"));
        assert_eq!(name(cell(4, 1, 3)), Some("chest_w"));
        assert_eq!(name(cell(0, 1, -2)), Some("lectern"));
        assert_eq!(name(cell(-3, 1, 0)), Some("plank_stair_west"));
        assert_eq!(name(cell(-1, 1, 2)), Some("plank_stair_west")); // east of the desk, faces west to it
        assert_eq!(name(cell(-3, 1, 2)), Some("plank_stair_east")); // west of the desk, faces east to it
        assert_eq!(name(cell(-2, 1, 3)), Some("plank_stair_north")); // south of the desk, faces north to it
                                                                     // Benches face the path.
        assert_eq!(name(cell(-3, 1, 7)), Some("plank_stair_east"));
        assert_eq!(name(cell(3, 1, 7)), Some("plank_stair_west"));
    }

    #[test]
    fn roof_stairs_face_down_the_slope_and_each_has_an_underside() {
        for ((dx, dy, dz), n) in all() {
            if n.starts_with("plank_stair_")
                && !n.ends_with("_top")
                && dy == 9 - dz.abs()
                && dz != 0
            {
                let want = if dz > 0 {
                    "plank_stair_south"
                } else {
                    "plank_stair_north"
                };
                assert_eq!(n, want, "roof stair at {dx},{dy},{dz}");
                // Its underside, unless a wall, beam or furniture stands there.
                let under = name(cell(dx, dy - 1, dz));
                assert!(
                    under.is_some(),
                    "no support under the roof stair at {dx},{dy},{dz}"
                );
                if under.is_some_and(|u| u.ends_with("_top")) {
                    assert_eq!(
                        under,
                        Some(if dz > 0 {
                            "plank_stair_north_top"
                        } else {
                            "plank_stair_south_top"
                        })
                    );
                }
            }
        }
    }

    #[test]
    fn nothing_hangs_in_the_air() {
        // Every block above the floor has a block, or the floor, directly under it or beside it: the study is one body.
        let blocks = all();
        let set: std::collections::HashSet<_> = blocks.iter().map(|(p, _)| *p).collect();
        for &((dx, dy, dz), n) in &blocks {
            if dy == 1 {
                continue;
            }
            // A hanging lantern hangs from the block above; everything else rests on one below or leans on a neighbour.
            let held = if n == "lantern_hanging" {
                set.contains(&(dx, dy + 1, dz))
            } else {
                set.contains(&(dx, dy - 1, dz))
                    || [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(x, z)| set.contains(&(dx + x, dy, dz + z)))
            };
            assert!(held, "{dx},{dy},{dz} floats");
        }
    }
}
