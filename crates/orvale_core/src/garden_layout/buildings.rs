//! Hand-placed buildings: windmills, barns, silos and sheds, with their levelled sites.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Windmill,
    Barn,
    Silo,
    Shed,
    /// The big barn on the central green.
    GreatBarn,
    /// A stone well with a little thatched roof.
    Well,
}

pub(super) struct Building {
    pub(super) kind: Kind,
    pub(super) x: i32,
    pub(super) z: i32,
    /// Radius of the levelled site.
    pub(super) r: f64,
}

/// Hand-placed buildings, all facing south (toward the entry). Sites are on open ground away from ponds and the
/// aqueduct.
pub(super) const fn site(kind: Kind, x: i32, z: i32, r: f64) -> Building {
    Building { kind, x, z, r }
}

#[rustfmt::skip]
pub(super) const BUILDINGS: &[Building] = &[
    site(Kind::Windmill, 34, -34, 7.0),
    site(Kind::Barn, -42, -22, 9.0),
    site(Kind::Windmill, 96, 72, 7.0),
    site(Kind::Barn, -86, 92, 9.0),
    site(Kind::Windmill, -30, 150, 7.0),
    site(Kind::Silo, -58, -40, 6.0),
    site(Kind::Silo, 70, 58, 6.0),
    site(Kind::Shed, 62, -6, 6.0),
    site(Kind::Shed, 20, 96, 6.0),
    site(Kind::Windmill, -128, -6, 7.0),
    site(Kind::GreatBarn, 0, -12, 14.0),
    site(Kind::Well, 12, 8, 4.0),
];

/// The floor block of a building site: stone inside a mill, planks inside a barn, packed path around.
pub(super) fn building_ground(x: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        let (dx, dz) = (x - b.x, z - b.z);
        if dist(dx, dz) <= b.r {
            let inside = match b.kind {
                Kind::Windmill => dx.abs() <= 4 && dz.abs() <= 4,
                Kind::Barn => dx.abs() <= 5 && dz.abs() <= 3,
                Kind::Silo => dx.abs() <= 3 && dz.abs() <= 3,
                Kind::Shed => dx.abs() <= 3 && dz.abs() <= 2,
                Kind::GreatBarn => dx.abs() <= 8 && dz.abs() <= 5,
                Kind::Well => dx.abs() <= 1 && dz.abs() <= 1,
            };
            return Some(match (inside, b.kind) {
                (true, Kind::Windmill) => Cell::Block("stone_brick"),
                (true, Kind::Barn | Kind::Shed) => Cell::Block("plank"),
                (true, Kind::Silo) => Cell::Block("stone_brick"),
                (true, Kind::GreatBarn) => Cell::Block("plank"),
                (true, Kind::Well) => {
                    if dx == 0 && dz == 0 {
                        Cell::Block("water")
                    } else {
                        Cell::Block("cobble")
                    }
                }
                (false, Kind::GreatBarn) if (6..=13).contains(&dz) && dx.abs() <= 4 => {
                    Cell::Block("cobble")
                }
                _ => Cell::Block("path"),
            });
        }
    }
    None
}

/// The blocks of the buildings above their floor (`dy` >= 1): a tapered windmill with a thatched cap and four sails,
/// and a barn with a gabled roof, a wide south door and hay inside.
pub(super) fn building_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        let (dx, dz) = (x - b.x, z - b.z);
        if dx.abs() > 14 || dz.abs() > 14 {
            continue;
        }
        let dy = y - ground_natural(b.x, b.z);
        if dy < 1 {
            return None;
        }
        return match b.kind {
            Kind::Windmill => windmill_cell(dx, dy, dz),
            Kind::Barn => barn_cell(dx, dy, dz),
            Kind::Silo => silo_cell(dx, dy, dz),
            Kind::Shed => shed_cell(dx, dy, dz),
            Kind::GreatBarn => great_barn_cell(dx, dy, dz),
            Kind::Well => well_cell(dx, dy, dz),
        };
    }
    None
}

pub(super) fn windmill_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // The tower narrows from half-width 4 to 2 as it rises. Floors every 5 blocks, a door on the south side.
    let w = if dy <= 5 {
        4
    } else if dy <= 10 {
        3
    } else {
        2
    };
    let tower_top = 14;
    if dy <= tower_top && dx.abs() <= w && dz.abs() <= w {
        let wall = dx.abs() == w || dz.abs() == w;
        let corner = dx.abs() == w && dz.abs() == w;
        if wall {
            if dz == w && dx.abs() <= 1 && dy <= 3 {
                return Some(Cell::Air); // door
            }
            if dz == w && dx == 0 && dy == 9 {
                return Some(Cell::Air); // window
            }
            return Some(if dy <= 3 {
                Cell::Block("stone_brick")
            } else if corner {
                Cell::Block("trunk")
            } else {
                Cell::Block("plank")
            });
        }
        if dy % 5 == 0 {
            return Some(Cell::Block("plank")); // floors
        }
        return Some(Cell::Air);
    }
    // Thatched cap: a stepped cone over the tower.
    if (tower_top + 1..=tower_top + 4).contains(&dy) {
        let rr = 3 - (dy - tower_top - 1).min(3) / 1;
        if dx.abs() <= rr.max(0) && dz.abs() <= rr.max(0) && rr >= 0 {
            return Some(Cell::Block("thatch"));
        }
    }
    // Sails: a hub on the south face and four arms of 8 blocks with white cloth, turning round a beam.
    let hub_y = 12;
    let face = 3; // z of the hub plane relative to the tower centre (the tower is 2 wide at the top, w=2)
    if dz == face + 1 || dz == face {
        let (ax, ay) = (dx, dy - hub_y);
        if dz == face + 1 {
            if ax == 0 && ay == 0 {
                return Some(Cell::Block("trunk"));
            }
            let arm = (ay == 0 && ax.abs() <= 8) || (ax == 0 && ay.abs() <= 8);
            if arm {
                return Some(Cell::Block("plank_fence"));
            }
            let sail = ((ax.abs() >= 3 && ax.abs() <= 8) && ay == 1 && ax > 0)
                || ((ax.abs() >= 3 && ax.abs() <= 8) && ay == -1 && ax < 0)
                || ((ay.abs() >= 3 && ay.abs() <= 8) && ax == 1 && ay < 0)
                || ((ay.abs() >= 3 && ay.abs() <= 8) && ax == -1 && ay > 0);
            if sail {
                return Some(Cell::Block("birch"));
            }
        } else if ax == 0 && ay == 0 {
            return Some(Cell::Block("trunk")); // the axle through the face
        }
    }
    None
}

/// A round grain silo: a stone-footed tower of planks with trunk bands, 16 high, a south door and a thatched dome.
pub(super) fn silo_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let d = dx * dx + dz * dz;
    if dy <= 16 && d <= 10 {
        if d >= 6 {
            if dx == 0 && dz == 3 && dy <= 2 {
                return Some(Cell::Air);
            }
            return Some(Cell::Block(if dy <= 4 {
                "stone_brick"
            } else if dy % 4 == 0 {
                "trunk"
            } else {
                "plank"
            }));
        }
        return Some(Cell::Air);
    }
    let cap = dy - 16;
    if (1..=4).contains(&cap) {
        let r2 = [10, 8, 5, 2][(cap - 1) as usize];
        if d <= r2 {
            return Some(Cell::Block("thatch"));
        }
    }
    None
}

/// A small open-fronted shed 7 by 5 with a thatched roof, hay and a post.
pub(super) fn shed_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 4 || dz.abs() > 3 {
        return None;
    }
    if dy == 4 {
        return Some(Cell::Block("thatch"));
    }
    if dx.abs() > 3 || dz.abs() > 2 || dy > 3 {
        return None;
    }
    if dz == 2 {
        // Open south front: two posts only.
        return Some(if dx.abs() == 3 {
            Cell::Block("trunk")
        } else {
            Cell::Air
        });
    }
    if dx.abs() == 3 || dz == -2 {
        return Some(Cell::Block("plank"));
    }
    if dy == 1 && dz == -1 && dx.abs() <= 1 {
        return Some(Cell::Block("hay_bale"));
    }
    Some(Cell::Air)
}

pub(super) fn barn_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // 11 by 7, walls 4 high, gabled roof along x with a ridge at dy 8.
    if dx.abs() > 6 || dz.abs() > 4 {
        return None;
    }
    let roof_dy = 5 + (4 - dz.abs());
    if dx.abs() <= 6 && dy == roof_dy {
        return Some(Cell::Block("thatch"));
    }
    if dx.abs() > 5 || dz.abs() > 3 {
        return None;
    }
    let wall = dx.abs() == 5 || dz.abs() == 3;
    if dy <= 4 || dy < roof_dy {
        if wall {
            // Wide south door, small hay hatch in the north gable, trunk corners.
            if dz == 3 && dx.abs() <= 2 && dy <= 3 {
                return Some(Cell::Air);
            }
            if dx.abs() == 5 && dz.abs() == 3 {
                return Some(Cell::Block("trunk"));
            }
            if dy == 1 {
                return Some(Cell::Block("stone_brick"));
            }
            return Some(Cell::Block("plank"));
        }
        // Hay along the north wall, empty floor elsewhere.
        if dy == 1 && dz == -2 && dx.abs() <= 3 {
            return Some(Cell::Block("hay_bale"));
        }
        return Some(Cell::Air);
    }
    None
}

/// The great barn: 17 by 11, walls 6 high on a stone foot with trunk posts every 4 blocks, a hay loft at 6, wide double
/// doors on the south, a gabled thatch roof with a plank ridge, hay and lanterns inside.
pub(super) fn great_barn_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 9 || dz.abs() > 6 {
        return None;
    }
    let roof_dy = 7 + (6 - dz.abs());
    if dy == roof_dy {
        return Some(Cell::Block(if dz == 0 { "plank" } else { "thatch" }));
    }
    if dx.abs() > 8 || dz.abs() > 5 || dy > roof_dy {
        return None;
    }
    let wall = dx.abs() == 8 || dz.abs() == 5;
    if wall {
        // Double doors on the south side, a hay door in the north gable, windows in the long walls.
        if dz == 5 && dx.abs() <= 2 && dy <= 5 {
            return Some(if dx.abs() == 2 && dy == 5 {
                Cell::Block("trunk")
            } else {
                Cell::Air
            });
        }
        if dz == -5 && dx.abs() <= 1 && (7..=9).contains(&dy) {
            return Some(Cell::Air);
        }
        if dz.abs() == 5 && dx.abs() < 8 && dy == 3 && dx % 4 == 2 {
            return Some(Cell::Air);
        }
        if dy == 1 {
            return Some(Cell::Block("stone_brick"));
        }
        if dx.abs() == 8 && dz.abs() == 5 || (dz.abs() == 5 && dx % 4 == 0) {
            return Some(Cell::Block("trunk"));
        }
        return Some(Cell::Block("plank"));
    }
    // Inside: a hay loft over the back half, hay and lanterns below.
    if dy == 6 && dz <= 0 {
        return Some(if dx == 0 && dz == -1 {
            Cell::Air // loft hatch
        } else {
            Cell::Block("plank")
        });
    }
    if dy == 1 && dz <= -2 && dx.abs() <= 6 && (dx + dz) % 3 != 0 {
        return Some(Cell::Block("hay_bale"));
    }
    if dy == 5 && dz == 2 && dx.abs() == 6 {
        return Some(Cell::Block("lantern"));
    }
    Some(Cell::Air)
}

/// A well: a cobble curb round the water, four posts and a little thatched roof.
pub(super) fn well_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 2 || dz.abs() > 2 {
        return None;
    }
    let ring = dx.abs() <= 1 && dz.abs() <= 1;
    match dy {
        1 if ring && (dx != 0 || dz != 0) => Some(Cell::Block("cobble")),
        2..=3 if dx.abs() == 1 && dz.abs() == 1 => Some(Cell::Block("plank_fence")),
        4 => Some(Cell::Block("thatch")),
        _ => None,
    }
}
