//! The Garden's windmills, sheds and wells (19 Dec 2026): round stone-footed mills with three floors, a ladder, a
//! millstone and cloth sails on a stand-off hub; open-fronted timber sheds with a real stair-stepped gable roof and
//! a workbench inside; a well with a windlass beam, a chain and a gabled thatch roof. Barns and silos stay in
//! `buildings.rs`. Everything is a pure function of the offset from the building's centre (`dx`, `dz` in blocks, `dy`
//! above the levelled floor), all facing south (+z), like the rest of the Garden.
use super::buildings::Kind;
use super::roof::with_undersides;
use super::Cell;

fn b(name: &'static str) -> Option<Cell> {
    Some(Cell::Block(name))
}

/// A small stable hash in 0..100 for weathering and variation.
fn mix(a: i32, c: i32, d: i32) -> i32 {
    (a.wrapping_mul(73_856_093) ^ c.wrapping_mul(19_349_663) ^ d.wrapping_mul(83_492_791))
        .rem_euclid(100)
}

/// A round disc of "radius" `w`, a little fuller than a circle so rings are never one block thin.
fn disc(dx: i32, dz: i32, w: i32) -> bool {
    dx * dx + dz * dz <= w * w + w
}

fn ring(dx: i32, dz: i32, w: i32) -> bool {
    disc(dx, dz, w) && !disc(dx, dz, w - 1)
}

/// A thatch stair whose low front faces away from the centre.
fn out_stair(dx: i32, dz: i32) -> &'static str {
    if dx.abs() >= dz.abs() {
        if dx > 0 {
            "thatch_stair_east"
        } else {
            "thatch_stair_west"
        }
    } else if dz > 0 {
        "thatch_stair_south"
    } else {
        "thatch_stair_north"
    }
}

/// The floor block of a site (the caller has checked the point is inside the levelled radius).
pub(super) fn ground(kind: Kind, dx: i32, dz: i32) -> &'static str {
    match kind {
        Kind::Windmill => {
            if disc(dx, dz, 4) {
                "stone_brick"
            } else if disc(dx, dz, 5) {
                "cobble"
            } else if dz > 4 && dz <= 7 && dx.abs() <= 1 {
                "cobble" // the doorstep path
            } else {
                "path"
            }
        }
        Kind::Shed => {
            if dx.abs() <= 4 && dz.abs() <= 3 {
                "spruce_plank"
            } else if dz > 3 && dz <= 6 && dx.abs() <= 2 {
                "cobble"
            } else {
                "path"
            }
        }
        _ => {
            // The well: water in the middle, a curb, a flagged apron.
            if dx == 0 && dz == 0 {
                "water"
            } else if dx.abs() <= 1 && dz.abs() <= 1 {
                "stone_brick"
            } else if dx * dx + dz * dz <= 10 {
                if mix(dx, dz, 3) < 25 {
                    "mossy_cobble"
                } else {
                    "cobble"
                }
            } else {
                "path"
            }
        }
    }
}

/// The cell of a building above its floor, or `None` for open air (the caller treats `None` as nothing here).
pub(super) fn cell(kind: Kind, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    match kind {
        Kind::Windmill => windmill(dx, dy, dz),
        Kind::Shed => with_undersides(shed, dx, dy, dz),
        _ => with_undersides(well, dx, dy, dz),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Windmill
// ---------------------------------------------------------------------------------------------------------------

/// Three storeys. Base: a stone drum (w 4, dy 1 to 4). Body: a plastered timber tower (w 3, dy 5 to 16) with floors at
/// dy 9 and 14. Cap: a stair-ringed thatch dome. Sails: four cloth blades on a hub 2 blocks off the south wall.
fn windmill(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    const HUB_Y: i32 = 14;
    const HUB_Z: i32 = 5;
    // Sails first: they stand outside the tower.
    if dz == HUB_Z || dz == HUB_Z - 1 {
        let (ax, ay) = (dx, dy - HUB_Y);
        if dz == HUB_Z - 1 {
            return if ax == 0 && ay == 0 {
                b("trunk_z")
            } else {
                None
            };
        }
        if ax == 0 && ay == 0 {
            return b("spruce_log");
        }
        // The blades turn like a pinwheel: each has its cloth on the trailing side.
        let on_x = ay == 0 && ax.abs() <= 8;
        let on_y = ax == 0 && ay.abs() <= 8;
        if on_x || on_y {
            return b(if on_x { "trunk_x" } else { "trunk" });
        }
        let cloth =
            |d: i32, side: i32, ok: bool| ok && (2..=8).contains(&d) && (1..=2).contains(&side);
        let sail = cloth(ax, ay, ax > 0)
            || cloth(-ax, -ay, ax < 0)
            || cloth(ay, -ax, ay > 0)
            || cloth(-ay, ax, ay < 0);
        if sail {
            let tip = (ax.abs() == 8 && ay.abs() <= 2) || (ay.abs() == 8 && ax.abs() <= 2);
            return b(if tip { "plank_fence" } else { "white_wool" });
        }
        return None;
    }
    // The tower.
    if (1..=4).contains(&dy) {
        if ring(dx, dz, 4) {
            if dz >= 4 && dx.abs() <= 1 && dy <= 3 {
                return if dy == 3 && dx.abs() == 1 {
                    b("stone_brick")
                } else {
                    Some(Cell::Air)
                };
            }
            return b(if mix(dx, dz, dy) < 12 {
                "mossy_stone_brick"
            } else {
                "stone_brick"
            });
        }
        if disc(dx, dz, 3) {
            return base_inside(dx, dy, dz);
        }
        return None;
    }
    if dy == 5 && ring(dx, dz, 4) {
        return b("stone_brick_slab"); // a weathered ledge round the foot of the timber tower
    }
    if (5..=16).contains(&dy) {
        if ring(dx, dz, 3) {
            return Some(mid_wall(dx, dy, dz));
        }
        if disc(dx, dz, 2) {
            return mid_inside(dx, dy, dz);
        }
        return None;
    }
    // The cap: stairs round the rim, solid under them, a slab and a finial on top.
    if (17..=20).contains(&dy) {
        let w = 4 - (dy - 17);
        if ring(dx, dz, w) && w >= 1 {
            return b(out_stair(dx, dz));
        }
        if disc(dx, dz, w - 1) {
            return b(if dy == 20 { "thatch_slab" } else { "thatch" });
        }
        return None;
    }
    if dy == 21 && dx == 0 && dz == 0 {
        return b("plank_fence");
    }
    // The yard.
    yard(dx, dy, dz)
}

fn base_inside(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dy == 4 {
        return if dx == 0 && dz == -3 {
            Some(Cell::Block("ladder"))
        } else {
            b("spruce_plank")
        };
    }
    if dx == 0 && dz == -3 {
        return b("ladder");
    }
    // The millstone: a runner stone in the middle on a post, a flagged ring, and sacks and barrels.
    match (dx, dz, dy) {
        (0, 0, 1) => b("stone_brick"),
        (0, 0, 2) | (0, 0, 3) => b("stone_brick_wall"),
        (1, 0, 1) | (-1, 0, 1) | (0, 1, 1) | (0, -1, 1) => b("cobble_slab"),
        (-3, 0, 1) | (-3, 1, 1) | (-3, -1, 1) => b("barrel"),
        (-2, -2, 1) | (2, -2, 1) => b("chest"),
        (2, -2, 2) => b("chest"),
        (3, -1, 1) | (3, 0, 1) | (2, 2, 1) => b("hay_bale"),
        (2, 2, 2) => b("lantern"),
        _ => Some(Cell::Air),
    }
}

fn mid_wall(dx: i32, dy: i32, dz: i32) -> Cell {
    // The sail axle goes through the south wall.
    if dx == 0 && dz == 3 && dy == 14 {
        return Cell::Block("spruce_log");
    }
    // A door onto the first-floor balcony is not needed: windows on the axes, two high up and one at each floor.
    let axis =
        (dx == 0 && dz == 3) || (dz == 0 && dx.abs() == 3) || (dx == 0 && dz == -3 && dy == 12);
    if axis && (dy == 7 || dy == 12) {
        return Cell::Block("glass");
    }
    if dy == 9 || dy == 14 || dy == 16 {
        return Cell::Block("spruce_log"); // a timber band at each floor and under the cap
    }
    if dx.abs() == 2 && dz.abs() == 2 {
        return Cell::Block("spruce_log"); // corner posts of the octagon
    }
    Cell::Block("birch_plank")
}

fn mid_inside(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let ladder = dx == 0 && dz == -2;
    if dy == 9 || dy == 14 {
        return if ladder && dy <= 14 {
            Some(Cell::Block("ladder"))
        } else {
            b("spruce_plank")
        };
    }
    if ladder && dy <= 14 {
        return b("ladder");
    }
    match (dx, dz, dy) {
        (2, 1, 10) | (-2, 1, 15) => b("lantern"),
        (-2, -1, 10) | (-2, 0, 10) => b("hay_bale"),
        (1, -2, 10) => b("barrel"),
        (1, 1, 15) => b("chest"),
        _ => Some(Cell::Air),
    }
}

/// Lantern posts, sacks, barrels and a stone kerb round the doorstep.
fn yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dy > 3 {
        return None;
    }
    match (dx, dz) {
        (-3, 6) | (3, 6) => match dy {
            1 | 2 => b("plank_fence"),
            3 => b("lantern"),
            _ => None,
        },
        (-5, 4) | (-6, 4) | (-5, 5) => {
            if dy == 1 || (dy == 2 && dx == -5 && dz == 4) {
                b("hay_bale")
            } else {
                None
            }
        }
        (5, 4) | (6, 5) | (5, 5) if dy == 1 => b(if dx == 5 && dz == 4 {
            "barrel"
        } else {
            "hay_bale"
        }),
        (-2, 6) | (2, 6) if dy == 1 => b("stone_brick_wall"),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Shed
// ---------------------------------------------------------------------------------------------------------------

/// The upside-down stair under a thatch ridge's end, its back toward the middle of the roof.
fn ridge_bracket(dx: i32) -> &'static str {
    if dx > 0 {
        "thatch_stair_east_top"
    } else {
        "thatch_stair_west_top"
    }
}

/// A timber shed, 9 by 7 on a plank floor: stone plinth, spruce walls with trunk posts, glass windows, an open front
/// bay, and a stair-stepped thatch gable roof with an overhanging porch.
fn shed(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 5 || dz.abs() > 4 {
        return None;
    }
    let roof_dy = 4 + (4 - dz.abs());
    // The roof: stairs low at the eaves, a full thatch ridge, overhanging the gable ends by one block.
    if dy == roof_dy {
        if dz == 0 {
            return b("thatch");
        }
        return b(if dz > 0 {
            "thatch_stair_south"
        } else {
            "thatch_stair_north"
        });
    }
    // A bracket under each overhanging end of the ridge, so it does not read as floating.
    if dz == 0 && dx.abs() == 5 && dy == roof_dy - 1 {
        return b(ridge_bracket(dx));
    }
    if dx.abs() > 4 || dz.abs() > 3 || dy > roof_dy.max(4) {
        // The porch posts hold the south eave.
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
        // Open south bay.
        if front && dx.abs() < 2 && dy <= 3 {
            return Some(Cell::Air);
        }
        if front && dx.abs() < 2 && dy == 4 {
            return b("trunk_x"); // lintel
        }
        if dy >= roof_dy {
            return None;
        }
        if dx.abs() == 4 && dz.abs() == 3 {
            return b("spruce_log");
        }
        if front && dx.abs() == 2 {
            return b("spruce_log");
        }
        if dy == 1 {
            return b("stone_brick");
        }
        let window = (gable && dz == 0 && dy == 3)
            || (back && dx.abs() <= 1 && dy == 3)
            || (front && dx.abs() == 3 && dy == 3);
        if window {
            return b("glass");
        }
        if dy == 4 && !gable {
            return b("trunk_x"); // top plate
        }
        return b(if dy >= 4 && gable {
            "birch_plank"
        } else {
            "spruce_plank"
        });
    }
    // Inside: a workbench corner, stores and hay.
    match (dx, dz, dy) {
        (-3, -2, 1) => b("crafting_table"),
        (-3, -2, 2) => b("lantern"),
        (3, -2, 1) | (3, -2, 2) | (3, -1, 1) => b("chest"),
        (-3, -1, 1) | (-3, 0, 1) => b("barrel"),
        (3, 1, 1) => b("chest"),
        (-1, -2, 1) | (0, -2, 1) | (1, -2, 1) => b("hay_bale"),
        (0, -2, 2) => b("hay_bale"),
        (-2, _, 4) | (2, _, 4) => b("trunk_z"), // tie beams under the roof
        _ => Some(Cell::Air),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Well
// ---------------------------------------------------------------------------------------------------------------

/// A well: stone curb with wall caps, four timber posts, a windlass beam with a chain, and a gabled thatch roof.
fn well(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 3 || dz.abs() > 3 {
        return None;
    }
    let roof_dy = 4 + (3 - dz.abs());
    if dy == roof_dy && dx.abs() <= 3 {
        if dz == 0 {
            return b("thatch");
        }
        return b(if dz > 0 {
            "thatch_stair_south"
        } else {
            "thatch_stair_north"
        });
    }
    if dz == 0 && dx.abs() == 3 && dy == roof_dy - 1 {
        return b(ridge_bracket(dx)); // under each end of the ridge
    }
    if dx.abs() <= 1 && dz.abs() <= 1 {
        return match dy {
            1 if dx != 0 || dz != 0 => b("stone_brick"),
            2 if dx.abs() == 1 && dz.abs() == 1 => b("stone_brick_wall"),
            3 if dx == 0 && dz == 0 => b("chain"),
            4 if dz == 0 => b("trunk_x"), // the windlass beam
            _ => None,
        };
    }
    // Posts at the four corners of the roof, and two at the ends of the beam.
    let post = (dx.abs() == 2 && dz.abs() == 2 && dy <= 4) || (dx.abs() == 2 && dz == 0 && dy <= 3);
    if post {
        return b("spruce_log");
    }
    if dy == 4 && dz == 0 && dx.abs() == 2 {
        return b("trunk_x");
    }
    None
}
