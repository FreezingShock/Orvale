//! The Cook's cookhouse (20 Dec 2026): Isabel's home and kitchen, with a yard round it.
//!
//! A pure function of the offset from the site's centre (`dx` east, `dz` south, `dy` above the levelled floor), facing
//! south (+z) like the rest of the Garden. The house is 9 by 7 outside (walls at |dx| 4 and |dz| 3), a stone footing,
//! plank walls on trunk posts, a thatch gable along x with real stair undersides, and a chimney over the hearth.
//! Inside, along the back wall: hearth (furnace), smoker, cutting board (her trade's block), barrels and a chest. A
//! table with two seats sits in the middle under a hanging lantern; the bed is on the east side. The yard east of the
//! house has a long table with benches and a barrel stack; the kitchen garden of ripe carrots and potatoes lies west.
//!
//! Directions: stairs name the way their low side faces. `furnace_lit`, `smoker`, `cutting_board` and `chest` face south
//! when unsuffixed; `_w`, `_n`, `_e` turn them. A bed's facing is the step from its foot to its head.
use super::kit;
use super::Cell;
use crate::crops::{self, Crop};

const AIR: Option<Cell> = Some(Cell::Air);

fn b(name: &'static str) -> Option<Cell> {
    Some(Cell::Block(name))
}

/// A small stable hash in 0..100 for weathering and variation.
fn mix(a: i32, c: i32) -> i32 {
    (a.wrapping_mul(73_856_093) ^ c.wrapping_mul(19_349_663)).rem_euclid(100)
}

/// A thatch stair (or its upside-down twin) whose low side faces `dir`.
fn thatch(dir: char, top: bool) -> &'static str {
    match (dir, top) {
        ('s', false) => "thatch_stair_south",
        ('n', false) => "thatch_stair_north",
        ('e', false) => "thatch_stair_east",
        ('w', false) => "thatch_stair_west",
        ('s', true) => "thatch_stair_south_top",
        ('n', true) => "thatch_stair_north_top",
        ('e', true) => "thatch_stair_east_top",
        _ => "thatch_stair_west_top",
    }
}

/// The yard and kitchen garden extents, as inclusive rectangles (dx0, dx1, dz0, dz1).
const YARD: (i32, i32, i32, i32) = (6, 10, -3, 4);
const GARDEN: (i32, i32, i32, i32) = (-10, -6, -2, 3);

fn inside_rect(r: (i32, i32, i32, i32), dx: i32, dz: i32) -> bool {
    dx >= r.0 && dx <= r.1 && dz >= r.2 && dz <= r.3
}

/// The floor block of the site (the caller has checked the point is inside the levelled radius).
pub(super) fn ground(dx: i32, dz: i32) -> &'static str {
    let (ax, az) = (dx.abs(), dz.abs());
    if ax <= 4 && az <= 3 {
        "spruce_plank"
    } else if dz > 3 && dz <= 7 && ax <= 1 {
        "cobble" // the doorstep path to the avenue
    } else if inside_rect(YARD, dx, dz) {
        if (dx + dz).rem_euclid(2) == 0 {
            "stone_brick"
        } else {
            "cobble"
        }
    } else if inside_rect(GARDEN, dx, dz) {
        if dx == -10 || dx == -6 || dz == -2 || dz == 3 {
            "path" // the bed's edge, where the fence stands
        } else {
            "dirt"
        }
    } else if dx == 5 && dz == 1 {
        "cobble" // the back door's step
    } else {
        "path"
    }
}

/// The blocks above the floor (`dy` >= 1). `None` outside the structure so the terrain decides.
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 11 || dz.abs() > 8 || dy > 12 {
        return None;
    }
    if let Some(c) = house(dx, dy, dz) {
        return Some(c);
    }
    yard(dx, dy, dz)
}

/// The roof's height at distance `az` from the ridge line (z = 0): 7 at the ridge, 3 at the drip two blocks past the wall.
fn roof_h(az: i32) -> i32 {
    7 - az
}

fn house(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (ax, az) = (dx.abs(), dz.abs());
    if ax > 5 || az > 4 {
        return None;
    }
    // ---- Chimney: a stone stack from the hearth, through the roof, two blocks proud.
    if dx == -3 && dz == -2 && (2..=8).contains(&dy) {
        return b(if dy >= 8 {
            "stone_brick_slab"
        } else {
            "stone_brick"
        });
    }
    // ---- Roof. A stair row on each side of the ridge, a beam on the ridge, overhang at the eaves.
    if ax <= 4 && az <= 4 {
        let h = roof_h(az);
        if dy == h {
            return if az == 0 {
                b("trunk_x")
            } else {
                if az == 4 {
                    // The drip edge is a dark spruce course under the thatch.
                    b(if dz > 0 {
                        "spruce_plank_stair_south"
                    } else {
                        "spruce_plank_stair_north"
                    })
                } else {
                    b(thatch(if dz > 0 { 's' } else { 'n' }, false))
                }
            };
        }
        // The underside of each stair, so the roof reads as a solid slope from inside (stair rows 1 and 2 only; the
        // row at the wall has the wall under it and the drip row sits beside the wall).
        if (1..=2).contains(&az) && dy == h - 1 {
            // The opposite-facing twin (BUILDING.md section 3).
            return b(thatch(if dz > 0 { 'n' } else { 's' }, true));
        }
        if az == 0 && dy == h - 1 {
            return b("plank"); // ceiling under the ridge
        }
        // Gable end: the plank wall runs up to the roof at the east and west faces.
        if ax == 4 && az <= 2 && dy > 3 && dy < h {
            return if az == 0 && dy == 4 {
                b("glass")
            } else {
                b("plank")
            };
        }
    }
    // ---- Ridge beam ends and a rafter tail at each gable.
    if ax == 5 && az == 0 && dy == roof_h(0) {
        return b("trunk_x");
    }
    if ax > 4 || az > 3 {
        return outside_of_walls(dx, dy, dz);
    }
    // ---- Walls: footing, posts, planks, windows, doors.
    let corner = ax == 4 && az == 3;
    let wall = ax == 4 || az == 3;
    if wall {
        if dy > 3 {
            return None; // above the wall: roof or gable only
        }
        // South door, a pair of leaves for height: the closed door of the village's spruce.
        if dz == 3 && dx == 0 && dy <= 2 {
            return b("spruce_door_4");
        }
        // East back door to the yard.
        if dx == 4 && dz == 1 && dy <= 2 {
            return b("spruce_door");
        }
        // Windows: glass either side of the south door, one in each side wall, one on the back wall each side.
        if dy == 2
            && ((dz == 3 && ax == 2) || (ax == 4 && dz == -1) || (az == 3 && dz < 0 && ax == 2))
        {
            return b("glass");
        }
        if corner || (az == 3 && ax == 4) {
            return b("trunk");
        }
        if dy == 1 {
            return b(kit::foot(dx, dy, dz)); // the weathered footing, sill included
        }
        if dy == 3 {
            // A dark band under the eaves, now and then a beam end.
            return b(if mix(dx, dz) < 12 {
                "trunk_x"
            } else {
                "spruce_plank"
            });
        }
        return b("birch_plank"); // plaster between the posts
    }
    // ---- Inside (|dx| <= 3, |dz| <= 2).
    inside(dx, dy, dz)
}

/// Things outside the wall but under the roof's drip, or on the wall: lanterns, the porch step, the flower box.
fn outside_of_walls(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (ax, az) = (dx.abs(), dz.abs());
    // Lamp posts either side of the south door.
    if dz == 4 && ax == 1 {
        match dy {
            1 => return b("plank_fence"),
            2 => return b("lantern"),
            _ => {}
        }
    }
    // A lamp post by the back door.
    if dx == 5 && dz == 0 {
        match dy {
            1 => return b("plank_fence"),
            2 => return b("lantern"),
            _ => {}
        }
    }
    let _ = az;
    // A flower box under each south window (the windows are at |dx| 2).
    if dz == 4 && ax == 2 && dy <= 2 {
        return kit::flower_box(dy, 1, dx);
    }
    None
}

fn inside(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // The way in from the south door and from the back door stay clear (nothing below stands on them).
    // ---- Back wall row (dz -2): hearth, smoker, cutting board, barrels, chest.
    if dz == -2 && dy == 1 {
        return match dx {
            -3 => b("furnace_lit"),
            -2 => b("smoker"),
            -1 => b("cutting_board"),
            0 | 1 => b("barrel"),
            3 => b("chest"),
            _ => AIR,
        };
    }
    // A counter beside the cutting board: a slab shelf over the barrels and a hanging garlic string of hay (a bale).
    if dz == -2 && dy == 2 && (dx == 0 || dx == 1) {
        return b("spruce_plank_slab");
    }
    // ---- The long table in the middle: two slabs with a candle, seats of stairs facing it.
    if dz == 0 && dy == 1 {
        return match dx {
            0 | 1 => b("spruce_plank_slab"),
            -1 => b("plank_stair_east"),
            2 => b("plank_stair_west"),
            3 => b("orange_bed_6"), // the bed's foot
            _ => AIR,
        };
    }
    if dz == 0 && dx == 0 && dy == 2 {
        return b("candle_2");
    }
    // ---- A lantern on a chain from the ridge over the table.
    if dz == 0 && dx == 0 {
        match dy {
            5 => return b("chain"),
            4 => return b("lantern_hanging"),
            _ => {}
        }
    }
    // ---- The bed along the east wall: foot at (3, 0), head at (3, -1), pointing north. Facing north is index 3 of the
    // four facings (E, W, S, N), foot first: 6 and 7.
    if dx == 3 && dy == 1 {
        match dz {
            0 => return b("orange_bed_6"),
            -1 => return b("orange_bed_7"),
            _ => {}
        }
    }
    // ---- A rug between the table and the door.
    // (Left out: carpets would make the path look blocked.)
    // ---- West wall: a trestle shelf of plank slabs and a stool.
    if dx == -3 && dz == 1 && dy == 1 {
        return b("spruce_plank_slab");
    }
    if dx == -3 && dz == 2 && dy == 1 {
        return b("barrel_e");
    }
    // Everything else inside, up to the ceiling, is air.
    AIR
}

fn yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // ---- Yard east of the house: a long table with benches, a barrel stack, hay sacks, a lamp post.
    if inside_rect(YARD, dx, dz) {
        let h = 1;
        if dy == h && dz == 1 && (7..=9).contains(&dx) {
            return b("spruce_plank_slab"); // the long table
        }
        if dy == h && (dz == 0 || dz == 2) && (7..=9).contains(&dx) {
            return b("spruce_plank_slab"); // benches (a slab sits low, like a bench)
        }
        if dy == 2 && dz == 1 && dx == 8 {
            return b("candle_3");
        }
        if dy == h && dx == 10 && dz == -3 {
            return b("barrel");
        }
        if dy == h && dx == 9 && dz == -3 {
            return b("barrel");
        }
        if dy == 2 && dx == 10 && dz == -3 {
            return b("barrel");
        }
        if dy == h && dx == 10 && dz == -2 {
            return b("hay_bale");
        }
        if dx == 10 && dz == 4 && dy <= 3 {
            return b(if dy == 3 { "lantern" } else { "plank_fence" });
        }
        return None;
    }
    // ---- Kitchen garden west: a fenced bed of ripe carrots and potatoes.
    if inside_rect(GARDEN, dx, dz) {
        let edge = dx == -10 || dx == -6 || dz == -2 || dz == 3;
        if edge {
            // A gap in the fence on the house side lets Isabel in.
            if dy == 1 && !(dx == -6 && dz == 0) {
                return b("plank_fence");
            }
            return None;
        }
        if dy == 1 {
            let crop = if (dx + dz).rem_euclid(2) == 0 {
                Crop::Carrot
            } else {
                Crop::Potato
            };
            return Some(Cell::Crop(crop, crops::RIPE));
        }
        return None;
    }
    None
}
