//! The Garden's barns and silos: the great barn on the central green, the two farm barns and the two grain silos, with
//! their yards. Pure functions of (dx, dy, dz) relative to the site centre, `dy` counted up from the flattened ground
//! (the floor is `dy` 0). Every building faces south (+z). Windmills, sheds and the well stay in `buildings.rs`.
use super::kit;
use super::roof::with_undersides;
use super::*;
use crate::building_kit::{parts, Gable, Ridge};

fn b(n: &'static str) -> Option<Cell> {
    Some(Cell::Block(n))
}
const AIR: Option<Cell> = Some(Cell::Air);

/// The farm barn's thatch roof (BUILDING.md section 11).
const BARN_ROOF: Gable = Gable {
    footprint: [-5, 5, -3, 3],
    ridge: Ridge::AlongX,
    eave_dy: 5,
    eave_over: 1,
    end_over: 1,
    roof: "thatch",
    drip: "spruce_plank",
    ridge_block: "trunk_x",
};

/// The great barn's main roof: a two-block drip overhang all round.
const HALL_ROOF: Gable = Gable {
    footprint: [-8, 8, -5, 5],
    ridge: Ridge::AlongX,
    eave_dy: 6,
    eave_over: 2,
    end_over: 2,
    roof: "plank",
    drip: "plank",
    ridge_block: "trunk_x",
};

/// The cross gable over the great barn's porch. Its level drip row at |dx| 5 is added by hand (the kit's slope has no
/// flat eave).
const PORCH_ROOF: Gable = Gable {
    footprint: [-4, 4, 3, 9],
    ridge: Ridge::AlongZ,
    eave_dy: 7,
    eave_over: 0,
    end_over: 1,
    roof: "plank",
    drip: "plank",
    ridge_block: "trunk_z",
};

/// A thatch stair whose low front faces `dir`: 's' south (+z), 'n' north, 'e' east (+x), 'w' west.
fn thatch_stair(dir: char) -> &'static str {
    match dir {
        's' => "thatch_stair_south",
        'n' => "thatch_stair_north",
        'e' => "thatch_stair_east",
        _ => "thatch_stair_west",
    }
}
fn plank_stair(dir: char) -> &'static str {
    match dir {
        's' => "plank_stair_south",
        'n' => "plank_stair_north",
        'e' => "plank_stair_east",
        _ => "plank_stair_west",
    }
}

/// The ground of a barn or silo site: what is inside the walls and what lies round them. `None` for other kinds.
pub(super) fn ground(kind: Kind, dx: i32, dz: i32) -> Option<Cell> {
    let name = match kind {
        Kind::Barn => {
            if dx.abs() <= 5 && dz.abs() <= 3 {
                "plank"
            } else if (4..=7).contains(&dz) && dx.abs() <= 4 {
                "cobble" // a cobbled apron before the doors
            } else {
                "path"
            }
        }
        Kind::GreatBarn => {
            if dx.abs() <= 8 && dz.abs() <= 5 {
                // Plank floor, with a stone threshing floor down the middle aisle.
                if dz.abs() <= 1 {
                    "stone_brick"
                } else {
                    "plank"
                }
            } else if (8..=11).contains(&dz) && (7..=10).contains(&dx) {
                // Kitchen garden soil; two watered cells in the middle.
                if (dx == 8 && dz == 9) || (dx == 9 && dz == 10) {
                    "water"
                } else {
                    "wet_tilled_dirt"
                }
            } else if (6..=15).contains(&dz) && dx.abs() <= 5 {
                if dx.abs() >= 4 {
                    "stone_brick"
                } else {
                    "cobble"
                }
            } else if dx >= 9 && dx <= 12 && dz.abs() <= 3 {
                "dirt" // under the lean-to
            } else {
                "path"
            }
        }
        Kind::Silo => {
            let d = dx * dx + dz * dz;
            if d <= 10 {
                "stone_brick"
            } else if d <= 20 || (dz >= 4 && dx.abs() <= 1 && dz <= 6) {
                "cobble"
            } else {
                "path"
            }
        }
        _ => return None,
    };
    Some(Cell::Block(name))
}

/// The farm barn: 11 by 7 inside a stone foot, trunk posts and glazed windows, a gabled thatch roof of real stairs with
/// a slab ridge, a hay-loft with a stair up to it, a hoist beam over the east gable, stalls, barrels and hay inside.
/// Doors stand open on the south side; the yard has a hitching rail, hay stacks and a small hay cart.
fn barn_base(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 9 || dz.abs() > 8 {
        return None;
    }
    let (ax, az) = (dx.abs(), dz.abs());
    // ---- Roof: stairs on both slopes, a thatch ridge with a slab cap, an eave overhang of one block all round.
    if let Some(roof_dy) = BARN_ROOF.roof_dy(dx, dz) {
        if dy == roof_dy {
            return BARN_ROOF.at(dx, dy, dz).map(kit::cell);
        }
        if dz == 0 && dy == roof_dy + 1 {
            return b("thatch_slab"); // a cap on the ridge beam
        }
    }
    if let Some(p) = BARN_ROOF.bracket_at(dx, dy, dz) {
        return Some(kit::cell(p));
    }
    // ---- Hoist beam out of the east gable, with a rope and a hay bale on it.
    if dz == -1 && (6..=8).contains(&dx) && dy == 7 {
        return b("trunk_x");
    }
    if dz == -1 && dx == 8 {
        match dy {
            4..=6 => return b("plank_fence"),
            3 => return b("hay_bale"),
            _ => {}
        }
    }
    // ---- Walls and inside.
    if ax <= 5 && az <= 3 {
        let roof_dy = 5 + (4 - az);
        if dy >= roof_dy {
            return None;
        }
        let wall = ax == 5 || az == 3;
        if wall {
            let corner = ax == 5 && az == 3;
            // South doors stand open, framed by posts and a lintel beam.
            if dz == 3 && ax <= 2 && dy <= 3 {
                return AIR;
            }
            if dz == 3 && ax <= 2 && dy == 4 {
                return b("trunk_x");
            }
            if corner || (az == 3 && ax == 3 && dy <= 4) {
                return b("trunk");
            }
            // The hay hatch in the east gable, above the loft floor.
            if dx == 5 && dz == -1 && (5..=6).contains(&dy) {
                return AIR;
            }
            if dx == 5 && dz == -1 && dy == 7 {
                return b("trunk_x");
            }
            // Glazed windows beside the posts.
            if dy == 3 && az == 3 && (ax == 4 || (dz == -3 && ax == 1)) {
                return b("glass");
            }
            if dy == 3 && ax == 5 && dz == 1 {
                return b("glass");
            }
            if dy == 1 {
                return b(kit::foot(dx, dy, dz));
            }
            if dy == 2 && !corner {
                return b(kit::course(dx, dy, dz));
            }
            // A plank band under the eaves and a trunk tie beam across the gable.
            if dy == roof_dy - 1 && ax != 5 {
                return b("trunk_x");
            }
            // Timber studs in the back and side walls.
            if dy <= 4 && ((dz == -3 && dx % 3 == 0) || (ax == 5 && dz == 1)) {
                return b("trunk");
            }
            return b("plank");
        }
        // Loft stair (west end, north bay) and the loft floor over the north bay, east of it.
        if dz == -2 && (-4..=-1).contains(&dx) {
            let step = dx + 5; // 1..4
            if dy == step {
                return b(plank_stair('w'));
            }
            if dy < step {
                return b("plank");
            }
            return AIR;
        }
        if dy == 4 && dz <= -1 && dx >= 0 && dx <= 4 {
            return b("plank");
        }
        // Loft: hay up there and a rail round the open edge.
        if dy == 5 && dz <= -1 && dx >= 0 && dx <= 4 {
            if dx >= 2 && dx <= 3 && dz == -2 {
                return b("hay_bale");
            }
            if dx == 0 && dz == -2 {
                return b("hay_bale");
            }
            return AIR;
        }
        // Ground floor: a horse stall on the south-east side, barrels and hay on the west, lanterns on the loft edge.
        if dy == 1 {
            if dx == 1 && (1..=2).contains(&dz) {
                return b("plank_fence");
            }
            if dz == 2 && (2..=4).contains(&dx) {
                return b("plank_fence"); // the stall's rail
            }
            if dx == 4 && dz == 0 {
                return b("hay_bale");
            }
            if dx == 4 && dz == 1 {
                return b("plank_slab"); // manger
            }
            if dx == -4 && (dz == 1 || dz == 2) {
                return b("barrel");
            }
            if dx == -3 && dz == 2 {
                return b("barrel");
            }
            if dx == -4 && dz == -1 {
                return b("hay_bale");
            }
        }
        if dy == 2 && dx == -4 && dz == 1 {
            return b("barrel");
        }
        if dy == 3 && dz == -1 && dx == 2 {
            return b("lantern_hanging");
        }
        if dy == 3 && dz == 1 && dx == -1 {
            return b("lantern_hanging");
        }
        return AIR;
    }
    // ---- Yard (outside the walls, still on the levelled site).
    barn_yard(dx, dy, dz)
}

fn barn_yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // Open door leaves lying against the front wall.
    if dz == 4 && (3..=4).contains(&dx.abs()) && dx.abs() != 5 && dy <= 3 && dy >= 1 {
        return b("plank");
    }
    // Hitching rails and a water barrel before the doors.
    if dz == 6 && dy == 1 && (2..=4).contains(&dx.abs()) {
        return b("plank_fence");
    }
    if dz == 6 && dy == 2 && dx.abs() == 4 {
        return b("lantern");
    }
    if dz == 5 && dy == 1 && dx == -6 {
        return b("barrel");
    }
    // Pots by the doors.
    if dz == 5 && dy == 1 && dx.abs() == 5 {
        return b(if dx > 0 {
            "potted_sunflower"
        } else {
            "potted_lavender"
        });
    }
    // Hay stacks under the hoist, and a hay cart by the south-west corner.
    if dx >= 7 && dx <= 8 && dz >= -1 && dz <= 1 {
        return if dy == 1 || (dy == 2 && dx == 7 && dz <= 0) {
            b("hay_bale")
        } else {
            None
        };
    }
    if (-8..=-6).contains(&dx) && (5..=6).contains(&dz) {
        return match dy {
            1 if (dx == -8 || dx == -6) && dz == 5 => b("trunk_z"), // wheels
            1 if (dx == -8 || dx == -6) && dz == 6 => b("trunk_z"),
            1 if dx == -7 => b("plank_fence"), // axle post
            2 => b("plank_slab"),
            3 if dx == -7 => b("hay_bale"),
            _ => None,
        };
    }
    if dx == -9 && dz == 5 && dy <= 2 {
        return b("plank_fence"); // the cart's tongue
    }
    None
}

/// True for the roof and wall cells that carry a clump of leaves: clumps of about three blocks, hashed by position.
fn leaf_clump(dx: i32, dz: i32) -> bool {
    let (cx, cz) = (dx.div_euclid(3), dz.div_euclid(3));
    let h = (cx.wrapping_mul(73_856_093) ^ cz.wrapping_mul(83_492_791)).rem_euclid(7);
    h < 2 && (dx * 31 + dz * 17).rem_euclid(5) != 0
}

/// The great barn: 17 by 11 inside a stone foot, 7 high at the eaves, with a gambrel-free gable of real thatch stairs, a
/// cross-gabled porch before the doors, a vented cupola on the ridge, a gallery loft over both side aisles with a stair,
/// a bridge and rails, horse stalls south and hay bins north, tie beams with hanging lanterns, a hay hoist on the west
/// gable and a lean-to hay shelter on the east end.
fn great_barn_base(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 16 || dz.abs() > 15 {
        return None;
    }
    let (ax, az) = (dx.abs(), dz.abs());
    // ---- The hearth's chimney: a stone stack from the hearth through the ridge, a block proud of the roof.
    if dx == -7 && dz == 0 {
        if let Some(p) = parts::chimney(dx, dy, dz, 2, 16, None) {
            return Some(kit::cell(p));
        }
    }
    // ---- Roof surface: the main gable (a two-block drip overhang all round) and the porch gable, whichever is higher.
    let main = HALL_ROOF.roof_dy(dx, dz);
    let porch_drip = ax == 5 && (2..=10).contains(&dz);
    let porch = PORCH_ROOF
        .roof_dy(dx, dz)
        .or(porch_drip.then_some(PORCH_ROOF.eave_dy));
    let surf = match (main, porch) {
        (Some(m), Some(p)) => Some(if p > m { (p, true) } else { (m, false) }),
        (Some(m), None) => Some((m, false)),
        (None, Some(p)) => Some((p, true)),
        (None, None) => None,
    };
    if let Some((h, by_porch)) = surf {
        if dy == h {
            if by_porch && porch_drip {
                return b(plank_stair(if dx > 0 { 'e' } else { 'w' }));
            }
            let roof = if by_porch { PORCH_ROOF } else { HALL_ROOF };
            return roof.at(dx, dy, dz).map(kit::cell);
        }
        if dz == 0 && dy == h + 1 && !by_porch && ax != 0 && ax <= 9 && ax > 1 {
            return b("plank_slab"); // ridge cap
        }
        if dx == 0 && by_porch && dz >= 7 && dy == h + 1 {
            return b("plank_slab");
        }
        // Leaves grown over the roof in clumps, spilling over the drip edge.
        if !by_porch && ax >= 2 && az >= 2 && dy == h + 1 && leaf_clump(dx, dz) {
            return b(if (dx + dz).rem_euclid(3) == 0 {
                "light_leaf"
            } else {
                "leaf"
            });
        }
        if !by_porch && az == 7 && dy == h - 1 && leaf_clump(dx, dz) && ax <= 8 {
            return b("leaf"); // hanging over the eave
        }
        if by_porch && ax == 5 && dy == h - 2 && dz >= 8 && dz % 2 == 0 {
            return b("leaf");
        }
    }
    // Brackets under the ridge beam: both main gables and the porch's front (its back end is inside the main roof).
    let porch_front = PORCH_ROOF.bracket_at(dx, dy, dz).filter(|_| dz > 0);
    if let Some(p) = HALL_ROOF.bracket_at(dx, dy, dz).or(porch_front) {
        return Some(kit::cell(p));
    }
    // ---- Rafter ends under the drip, with a lantern on a chain hung from some.
    if az == 7 && ax % 2 == 0 && ax <= 8 && dy == 5 && !(dz > 0 && ax <= 5) {
        return b("trunk_z");
    }
    if az == 7 && ax % 4 == 2 && ax <= 6 && !(dz > 0 && ax <= 5) {
        match dy {
            4 => return b("chain"),
            3 => return b("lantern_hanging"),
            _ => {}
        }
    }
    if ax == 5 && (7..=10).contains(&dz) && dy == 6 {
        return b("plank_slab_top"); // under the porch's level drip row
    }
    // ---- Cupola on the ridge: a vented 3 by 3 lantern room with a pyramid roof and a weathervane.
    if ax <= 1 && az <= 1 {
        match dy {
            13 if az == 1 => return b("plank"),
            14..=15 => {
                if ax == 1 && az == 1 {
                    return b("trunk");
                }
                if dy == 15 && (ax == 1 || az == 1) {
                    return b("glass");
                }
                if ax == 1 || az == 1 {
                    return b("plank");
                }
                return if dy == 14 { b("lantern") } else { AIR };
            }
            16 => return b("plank"),
            17 => {
                if ax == 0 && az == 0 {
                    return b("plank");
                }
            }
            18 | 19 if ax == 0 && az == 0 => return b("plank_fence"),
            20 if ax == 0 && az == 0 => return b("lantern"),
            _ => {}
        }
    }
    // ---- Porch: posts, tie beam, front gable fill and hay door (front plane dz 9).
    if (6..=9).contains(&dz) && ax <= 4 {
        let post = ax == 3 && (dz == 6 || dz == 9);
        if post && dy <= 7 {
            return b(if dy == 7 { "trunk_z" } else { "trunk" });
        }
        if dz == 9 && dy == 7 && ax < 3 {
            return b("trunk_x"); // tie beam
        }
        if dz == 9 && ax == 1 {
            match dy {
                6 | 5 => return b("chain"),
                4 => return b("lantern_hanging"),
                _ => {}
            }
        }
        if dz == 9 {
            if let Some(p) = porch {
                if dy > 7 && dy < p && ax <= 3 {
                    // The hay door in the front gable, framed in trunk.
                    if ax == 0 && dy == 8 {
                        return b("glass");
                    }
                    if ax == 0 && dy == 9 {
                        return b("glass");
                    }
                    return b(if ax == 3 { "trunk" } else { "plank" });
                }
            }
        }
        if dy >= 1 && dz <= 8 && dz >= 6 && ax <= 2 && dy <= 6 {
            return AIR;
        }
    }
    // ---- East lean-to: a low shed roof of stairs over a hay store, on trunk posts.
    if (9..=13).contains(&dx) && dz.abs() <= 4 {
        let low = [0, 6, 5, 4, 3, 2][(dx - 8) as usize]; // eave heights: dx 9 -> 6, 12 -> 3
        if dx <= 12 && dz.abs() == 4 && dy == low {
            return b(thatch_stair('e')); // the eave runs one block past the posts
        }
        if dx <= 12 && dz.abs() <= 3 {
            if dy == low {
                return b(thatch_stair('e'));
            }
            if dx == 12 && (dz.abs() == 3 || dz == 0) && dy < low {
                return b("trunk");
            }
            if dy < low {
                // Hay in stacks along the wall; the rest open.
                if dx <= 10 && dy <= 3 - (dx - 9) && dz.abs() <= 2 && (dz + dx) % 2 == 0 {
                    return b("hay_bale");
                }
                return AIR;
            }
        }
        return None;
    }
    // ---- Walls and inside.
    if ax <= 8 && az <= 5 {
        let roof_dy = 7 + (6 - az);
        if dy >= roof_dy {
            return None;
        }
        let wall = ax == 8 || az == 5;
        if wall {
            let corner = ax == 8 && az == 5;
            // South double doors, standing open.
            if dz == 5 && ax <= 2 && dy <= 5 {
                return AIR;
            }
            if dz == 5 && ax <= 3 && dy == 6 {
                return b("trunk_x");
            }
            // West-gable hay hatch (and hoist beam), north-gable loft door.
            if dx == -8 && dz == 0 && (7..=8).contains(&dy) {
                return AIR;
            }
            if dx == -8 && dz == 0 && dy == 9 {
                return b("trunk_x");
            }
            // Windows between the posts: glazed in the aisle bays.
            if az == 5 && ax % 4 == 2 && (3..=4).contains(&dy) {
                return b("glass");
            }
            if az == 5 && ax % 4 == 2 && dy == 7 {
                return b("glass"); // clerestory over the loft
            }
            if ax == 8 && dx > 0 && az <= 1 && (7..=10).contains(&dy) {
                return b("glass"); // tall east gable window
            }
            if ax == 8 && (az == 3 || az == 1) && dy == 4 {
                return b("glass");
            }
            if dy <= 2 && !corner {
                return b(if dy == 1 {
                    kit::foot(dx, dy, dz)
                } else {
                    kit::course(dx, dy, dz)
                });
            }
            if corner || (az == 5 && ax % 4 == 0) || (ax == 8 && az == 3) {
                return b("trunk");
            }
            if dy == 6 && az == 5 {
                return b("trunk_x"); // wall plate under the eaves
            }
            return b("plank");
        }
        // Tie beams across the nave under the roof, with lanterns on chains.
        if dy == 10 && az <= 2 && ax % 4 == 0 && ax <= 4 {
            return b("trunk_z");
        }
        if dz == 0 && ax % 4 == 0 && ax <= 4 {
            match dy {
                9 | 8 => return b("chain"),
                7 => return b("lantern_hanging"),
                _ => {}
            }
        }
        // Loft stair in the south bay, west end: six steps rising east.
        if dz == 3 && (-7..=-2).contains(&dx) {
            let step = dx + 8; // 1..6
            if dy == step {
                return b(plank_stair('w'));
            }
            if dy < step {
                return b("plank");
            }
            if dy > 6 || dy < 1 {
                return AIR;
            }
            return AIR;
        }
        // Gallery loft over both side aisles, with rails along the open edge and a bridge across the nave.
        let loft_s = (2..=4).contains(&dz) && dx >= -1 && dx <= 7;
        let loft_n = (-4..=-2).contains(&dz) && dx >= -7 && dx <= 7;
        if dy == 6 && (loft_s || loft_n) {
            return b("plank");
        }
        if dy == 6 && ax == 4 && dz.abs() <= 1 {
            return b("plank"); // bridge
        }
        if dy == 7 {
            if (dz == 2 && dx >= -1 && dx <= 7 && dx != 4)
                || (dz == -2 && dx >= -7 && dx <= 7 && dx != 4)
            {
                return b("plank_fence"); // rail
            }
            if dz.abs() <= 1 && ax == 4 && dz.abs() == 1 {
                return b("plank_fence"); // bridge rails
            }
        }
        // The warm end (west): a hearth in a stone breast, a rug, a chest, a workbench and a table with stools.
        if dx == -7 && dz.abs() <= 1 && dy <= 4 && dz != 0 {
            return b(if dy == 1 { "stone_brick" } else { "cobble" }); // the breast either side of the fire
        }
        if dx == -7 && dz == 0 && dy == 1 {
            return b("furnace_lit_e"); // the fire, mouth toward the room
        }
        if dx == -6 && dz == -1 && dy == 1 {
            return b("chest_e");
        }
        if dx == -6 && dz == 1 && dy == 1 {
            return b("crafting_table");
        }
        if dy == 1 && (-6..=-5).contains(&dx) && dz == 0 {
            return b("brown_carpet"); // the rug before the fire
        }
        if dx == -5 && dz.abs() == 1 && dy == 1 {
            return b("brown_carpet");
        }
        if (-3..=-2).contains(&dx) && dz == 0 {
            match dy {
                1 => return b("plank_fence"), // table legs
                2 => return b("plank_slab"),
                _ => {}
            }
        }
        if dy == 1 && dx == -3 && dz.abs() == 1 {
            return b(plank_stair(if dz < 0 { 's' } else { 'n' })); // chairs, backs away from the table
        }
        if dy == 1 && dx == -2 && dz == 1 {
            return b(plank_stair('n'));
        }
        // Posts of the gallery.
        if dy < 6 && ax % 4 == 0 && (dz == 2 || dz == -2) && ax <= 4 {
            return b("trunk");
        }
        if dy == 3 && dz.abs() == 4 && dx.rem_euclid(8) == 0 {
            return b("lantern_hanging");
        }
        return AIR;
    }
    // ---- Shutters either side of each window and a flower box under it (outside, against the walls).
    if az == 6 && (3..=4).contains(&dy) {
        let beside = |w: i32| (ax - w).abs() == 1;
        let near = if dz > 0 {
            beside(6)
        } else {
            beside(2) || beside(6)
        };
        if near && ax <= 7 {
            // Open boards standing against the wall: south wall hinge side North, north wall side South.
            return b(if dz > 0 {
                "oak_trapdoor_11"
            } else {
                "oak_trapdoor_10"
            });
        }
    }
    if az == 6 && ax % 4 == 2 && ax >= 2 && !(dz > 0 && ax <= 4) {
        match dy {
            1 => return b("plank"), // window sill: a full block so the pot stands on it
            2 => {
                return b(if dx > 0 {
                    "potted_poppy"
                } else {
                    "potted_buttercup"
                })
            }
            _ => {}
        }
    }
    // ---- The hoist out of the west gable, hay stacks round it, and wheel ruts of cobble before the porch (ground).
    if dz == 0 && (-11..=-9).contains(&dx) && dy == 9 {
        return b("trunk_x");
    }
    if dz == 0 && dx == -11 {
        match dy {
            6..=8 => return b("plank_fence"),
            5 => return b("hay_bale"),
            _ => {}
        }
    }
    great_barn_yard(dx, dy, dz)
}

/// The ground round the great barn: a fenced kitchen garden east of the porch, a hay yard west of it, bale rows along
/// the back wall and hitching rails on the apron. `dx`/`dz` are barn-relative; `dy` is above the floor.
fn great_barn_yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dy < 1 {
        return None;
    }
    if dz == 11 && dy == 1 && dx.abs() == 4 {
        return b("plank_fence"); // hitching rails
    }
    // Kitchen garden: dx 6..11, dz 7..12, fence round it with a gate gap on the porch side, crops in rows inside.
    if (6..=11).contains(&dx) && (7..=12).contains(&dz) {
        let rim = dx == 6 || dx == 11 || dz == 7 || dz == 12;
        if rim {
            if dx == 6 && dz == 10 {
                return None; // gate gap
            }
            return match dy {
                1 => b("plank_fence"),
                2 if (dx == 6 || dx == 11) && (dz == 7 || dz == 12) => b("lantern"),
                _ => None,
            };
        }
        if dy == 1 && !((dx == 8 && dz == 9) || (dx == 9 && dz == 10)) {
            let crop = match dz {
                8 => crops::Crop::Carrot,
                9 | 10 => crops::Crop::Potato,
                _ => crops::Crop::Wheat,
            };
            return Some(Cell::Crop(crop, crops::RIPE));
        }
        return None;
    }
    // Hay yard west of the porch: a stepped stack, two loose bales and a bale seat.
    let stack = [
        (-12, 8, 1),
        (-11, 8, 1),
        (-10, 8, 1),
        (-12, 9, 1),
        (-11, 9, 1),
        (-11, 8, 2),
        (-12, 8, 2),
        (-11, 9, 2),
    ];
    if stack.iter().any(|&(x, z, y)| (x, z, y) == (dx, dz, dy)) {
        return b("hay_bale");
    }
    if dy == 1 && ((dx == -8 && dz == 11) || (dx == -10 && dz == 12) || (dx == -9 && dz == 11)) {
        return b("hay_bale");
    }
    // Bale rows along the back wall, one or two high, under the eaves' shadow line.
    if dz == -10 && (-6..=6).contains(&dx) && dx % 4 != 0 {
        return match dy {
            1 => b("hay_bale"),
            2 if dx % 2 == 0 && dx.abs() <= 2 => b("hay_bale"),
            _ => None,
        };
    }
    None
}

pub(super) fn great_barn_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    with_undersides(great_barn_base, dx, dy, dz)
}

pub(super) fn barn_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    with_undersides(barn_base, dx, dy, dz)
}

/// The grain silo: a stone-footed round tower of planks, 18 high, trunk hoops, glazed slits, a south door with a step,
/// a plinth ring, a conical thatch roof and a lantern weathervane. Hay and barrels inside.
pub(super) fn silo_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let d = dx * dx + dz * dz;
    let tower = 18;
    if dy <= tower && d <= 10 {
        if d >= 6 {
            // South door with a trunk frame.
            if dz == 3 && dx.abs() <= 1 {
                if dx == 0 && dy <= 2 {
                    return AIR;
                }
                if dx == 0 && dy == 3 {
                    return b("trunk_x");
                }
                if dy <= 3 {
                    return b("trunk");
                }
            }
            // Glazed slits in a spiral up the tower.
            if (dy == 7 && dx == 3 && dz == 0)
                || (dy == 10 && dx == 0 && dz == -3)
                || (dy == 13 && dx == -3 && dz == 0)
                || (dy == 16 && dx == 3 && dz == 1)
                || (dy == 5 && dx == -3 && dz == 1)
                || (dy == 8 && dx == 2 && dz == -2)
                || (dy == 12 && dx == -2 && dz == 2)
            {
                return b("glass");
            }
            if dy == 1 {
                return b(kit::foot(dx, dy, dz));
            }
            if dy <= 4 {
                return b(kit::course(dx, dy, dz));
            }
            if dy % 5 == 0 {
                return b("trunk"); // hoops
            }
            // Darker staves between the hoops so the tower reads as a barrel of boards.
            if (dx * 2 + dz * 3).rem_euclid(5) == 0 {
                return b("spruce_plank");
            }
            return b("plank");
        }
        // Inside: grain stacks at the bottom, a barrel by the door, a lantern at the top of the stack.
        if dy == 1 && dz <= 0 && d <= 4 {
            return b("hay_bale");
        }
        if dy == 2 && dz <= -1 && d <= 2 {
            return b("hay_bale");
        }
        if dy == 1 && dz == 2 && dx == 1 {
            return b("barrel");
        }
        if dy == 4 && dx == 0 && dz == 0 {
            return b("lantern_hanging");
        }
        return AIR;
    }
    let cap = dy - tower;
    // Conical roof: a wide eave lip, then narrowing rings, a finial and a vane.
    if (1..=6).contains(&cap) {
        let r2 = [13, 10, 8, 5, 2, 1][(cap - 1) as usize];
        if d <= r2 {
            return b(if cap == 1 && d > 10 {
                "thatch_slab"
            } else {
                "thatch"
            });
        }
    }
    if cap == 7 && d == 0 {
        return b("plank_fence");
    }
    if cap == 8 && d == 0 {
        return b("lantern");
    }
    // The yard: a step at the door, a plinth ring of slabs, grain sacks (hay) and barrels, a cart-free apron.
    if dy == 1 {
        if (11..=15).contains(&d) && dz != 4 && !(dz >= 4 && dx.abs() <= 1) {
            return b("stone_brick_slab");
        }
        if dx == 5 && (-1..=1).contains(&dz) {
            return b("hay_bale");
        }
        if dx == -5 && dz == 2 {
            return b("barrel");
        }
        if dx == -5 && dz == 3 {
            return b("barrel");
        }
    }
    if dy == 2 && dx == 5 && dz == 0 {
        return b("hay_bale");
    }
    None
}
