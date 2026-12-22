//! Hand-placed buildings: windmills, barns, silos and sheds, with their levelled sites.
use super::market;
use super::rotate::{turn_cell, Facing};
use super::weaver;
use super::*;
use super::{farmsteads, grower_homestead};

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
    /// The Lorekeeper's study (`study.rs`).
    Study,
    /// The Cook's house and yard (`cookhouse.rs`).
    Cookhouse,
    /// The Weaver's cottage: loom, wool, bed and a drying line.
    Weaver,
    /// The plaza market stall: counter, awning and the keeper's shelf.
    Market,
    /// The Fletcher's Lodge and archery yard (`fletcher.rs`).
    Fletcher,
    /// The Growers' house, lean-to and kitchen garden (`grower_homestead`).
    GrowerHome,
    /// A fenced animal paddock beside a farm barn (`livestock.rs`).
    Paddock,
    /// The festival square: plaza, stage, lantern strings and harvest tables (`festival.rs`).
    Festival,
    /// The glass greenhouse (`greenhouse.rs`).
    Greenhouse,
    /// The fruit orchard (`orchard.rs`).
    Orchard,
}

pub(super) struct Building {
    pub(super) kind: Kind,
    pub(super) x: i32,
    pub(super) z: i32,
    /// Radius of the levelled site.
    pub(super) r: f64,
    /// Which way its front faces (windmills, barns and sheds are written facing south and turned by `rotate`).
    pub(super) face: Facing,
}

/// Hand-placed buildings, all facing south (toward the entry). Sites are on open ground away from ponds and the
/// aqueduct.
pub(super) const fn site(kind: Kind, x: i32, z: i32, r: f64) -> Building {
    Building {
        kind,
        x,
        z,
        r,
        face: Facing::South,
    }
}

/// A site whose front turns away from south, toward the path it opens onto.
pub(super) const fn site_f(kind: Kind, x: i32, z: i32, r: f64, face: Facing) -> Building {
    Building {
        kind,
        x,
        z,
        r,
        face,
    }
}

#[rustfmt::skip]
pub(super) const BUILDINGS: &[Building] = &[
    site_f(Kind::Windmill, 34, -34, 7.0, Facing::North),
    site_f(Kind::Windmill, -98, -30, 7.0, Facing::West),
    site(Kind::Barn, -30, -24, 9.0),
    site_f(Kind::Windmill, 90, 98, 7.0, Facing::North),
    site_f(Kind::Barn, -60, 72, 9.0, Facing::East),
    site_f(Kind::Windmill, -30, 182, 7.0, Facing::North),
    site(Kind::Silo, -34, -46, 6.0),
    site(Kind::Silo, 50, 58, 6.0),
    site_f(Kind::Shed, 62, -6, 6.0, Facing::East),
    site_f(Kind::Shed, 20, 96, 6.0, Facing::East),
    site(Kind::GreatBarn, 0, -12, 14.0),
    site(Kind::Well, 12, 8, 4.0),
    site(Kind::Study, study::X, study::Z, 10.0),
    site_f(Kind::Cookhouse, -66, 188, 11.5, Facing::North),
    site(Kind::Weaver, weaver::X, weaver::Z, 9.0),
    site_f(Kind::Fletcher, super::fletcher::FX, super::fletcher::FZ, 11.0, Facing::North),
    // The animal paddock, south of the west barn at the same floor level (the barn's audit box reaches it).
    site(Kind::Paddock, -60, 91, super::livestock::R),
    site_f(Kind::Market, market::X, market::Z, market::R, Facing::East),
    site(Kind::Festival, super::festival::X, super::festival::Z, super::festival::R),
    // The greenhouse and the orchard stand in their boxes of the site plan (`sites.rs`), both facing west.
    site_f(Kind::Greenhouse, super::greenhouse::X, super::greenhouse::Z, super::greenhouse::R, Facing::West),
    site_f(Kind::Orchard, super::orchard::X, super::orchard::Z, super::orchard::R, Facing::West),
    site_f(Kind::GrowerHome, grower_homestead::X, grower_homestead::Z, grower_homestead::R, Facing::West),
];

/// The floor block of a building site: stone inside a mill, planks inside a barn, packed path around.
pub(super) fn building_ground(x: i32, z: i32) -> Option<Cell> {
    BUILDINGS
        .iter()
        .find_map(|b| ground_for(b, b.face, x - b.x, z - b.z))
}

/// `building_ground` for one site, turned to `face` (the offset `dx`, `dz` is the world's). Tests turn every site
/// all four ways through this.
pub(super) fn ground_for(b: &Building, face: Facing, dx: i32, dz: i32) -> Option<Cell> {
    {
        // The great barn's front yard (kitchen garden, hay yard) reaches past its circle.
        let yard = b.kind == Kind::GreatBarn && (-13..=12).contains(&dx) && (6..=13).contains(&dz);
        if dist(dx, dz) <= b.r || yard {
            let (dx, dz) = if matches!(
                b.kind,
                Kind::Fletcher
                    | Kind::GrowerHome
                    | Kind::Cookhouse
                    | Kind::Study
                    | Kind::Weaver
                    | Kind::Market
                    | Kind::Greenhouse
                    | Kind::Orchard
            ) {
                face.to_local(dx, dz)
            } else {
                (dx, dz)
            };
            if b.kind == Kind::Fletcher {
                return Some(super::fletcher::ground(dx, dz));
            }
            if b.kind == Kind::Greenhouse {
                return Some(super::greenhouse::ground(dx, dz));
            }
            if b.kind == Kind::Orchard {
                return Some(super::orchard::ground(dx, dz));
            }
            if b.kind == Kind::Market {
                return Some(market::ground(dx, dz));
            }
            if b.kind == Kind::Festival {
                return Some(super::festival::ground(dx, dz));
            }
            if b.kind == Kind::Weaver {
                return Some(Cell::Block(weaver::ground(dx, dz)));
            }
            if b.kind == Kind::Study {
                return Some(study::ground(dx, dz));
            }
            if b.kind == Kind::GrowerHome {
                return Some(Cell::Block(grower_homestead::ground(dx, dz)));
            }
            if b.kind == Kind::Paddock {
                let (lx, lz) = b.face.to_local(dx, dz);
                return Some(super::livestock::ground(lx, lz));
            }
            if matches!(b.kind, Kind::Windmill | Kind::Shed | Kind::Well) {
                let (lx, lz) = face.to_local(dx, dz);
                return Some(Cell::Block(farmsteads::ground(b.kind, lx, lz)));
            }
            if b.kind == Kind::Cookhouse {
                return Some(Cell::Block(super::cookhouse::ground(dx, dz)));
            }
            let (dx, dz) = if b.kind == Kind::Barn {
                face.to_local(dx, dz)
            } else {
                (dx, dz)
            };
            let inside = match b.kind {
                Kind::Windmill => dx.abs() <= 4 && dz.abs() <= 4,
                Kind::Barn => dx.abs() <= 5 && dz.abs() <= 3,
                Kind::Silo | Kind::Weaver => dx.abs() <= 3 && dz.abs() <= 3,
                Kind::Shed => dx.abs() <= 3 && dz.abs() <= 2,
                Kind::GreatBarn => dx.abs() <= 8 && dz.abs() <= 5,
                Kind::Well => dx.abs() <= 1 && dz.abs() <= 1,
                Kind::Study => false,
                Kind::Cookhouse => false,
                Kind::GrowerHome
                | Kind::Fletcher
                | Kind::Market
                | Kind::Festival
                | Kind::Greenhouse
                | Kind::Orchard
                | Kind::Paddock => false,
            };
            if let Some(c) = barns::ground(b.kind, dx, dz) {
                return Some(c);
            }
            return Some(match (inside, b.kind) {
                (true, Kind::Windmill) => Cell::Block("stone_brick"),
                (true, Kind::Barn | Kind::Shed) => Cell::Block("plank"),
                (true, Kind::Silo | Kind::Weaver) => Cell::Block("stone_brick"),
                (true, Kind::GreatBarn) => Cell::Block("plank"),
                (true, Kind::Study) => unreachable!("the study is placed above"),
                (_, Kind::Cookhouse) => unreachable!(),
                (true, Kind::Well) => {
                    if dx == 0 && dz == 0 {
                        Cell::Block("water")
                    } else {
                        Cell::Block("cobble")
                    }
                }
                (false, Kind::GreatBarn) if (6..=15).contains(&dz) && dx.abs() <= 4 => {
                    Cell::Block("cobble")
                }
                _ => Cell::Block("path"),
            });
        }
    }
    None
}

/// Blocks a building may reach from its middle, along x and z.
const BOX: i32 = 17;

/// Whether `building_cell` can put anything in this column: it is in a building's box or on a yard wall's ring.
pub(super) fn reaches(x: i32, z: i32) -> bool {
    BUILDINGS.iter().any(|b| {
        let (dx, dz) = (x - b.x, z - b.z);
        dx.abs() <= BOX && dz.abs() <= BOX || has_yard(b.kind) && dist(dx, dz) <= b.r
    })
}

/// The blocks of the buildings above their floor (`dy` >= 1): a tapered windmill with a thatched cap and four sails,
/// and a barn with a gabled roof, a wide south door and hay inside.
pub(super) fn building_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    building_cell_inner(x, y, z).or_else(|| perimeter(x, y, z))
}

/// Whether a house's yard wall has a ring through this kind of site.
fn has_yard(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Study | Kind::Cookhouse | Kind::Weaver | Kind::Fletcher | Kind::GrowerHome
    )
}

/// Whether (`x`, `z`) is on a yard wall's ring or beside it. No ground plants grow there, so tall grass and flowers
/// never hide the one-block wall.
pub(super) fn by_yard_wall(x: i32, z: i32) -> bool {
    BUILDINGS.iter().filter(|b| has_yard(b.kind)).any(|b| {
        let d = dist(x - b.x, z - b.z);
        (b.r - 2.4..=b.r + 1.0).contains(&d)
    })
}

/// A low cobble wall round each villager's house, at the edge of its levelled yard (21 Dec 2026): one perimeter per
/// house, with a five-wide gate on the side the house faces and a gap wherever a path meets it.
fn perimeter(x: i32, y: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        if !has_yard(b.kind) {
            continue;
        }
        let (dx, dz) = (x - b.x, z - b.z);
        let d = dist(dx, dz);
        if d > b.r - 0.2 || d < b.r - 1.2 {
            continue;
        }
        let (lx, lz) = b.face.to_local(dx, dz);
        if lz > 0 && lx.abs() <= 2 {
            return None; // the gate
        }
        // Another site's yard overlaps this one: leave the wall out where they meet.
        if BUILDINGS
            .iter()
            .any(|o| (o.x, o.z) != (b.x, b.z) && dist(x - o.x, z - o.z) <= o.r + 1.0)
        {
            return None;
        }
        let top = column(x, z)?.top;
        let dy = y - top;
        // One course high, so the house shows over it, with a lantern on a post every fifth cell.
        // The step differs along x, z and both diagonals, so no run of wall gets a lantern on every block.
        let post = (x + z * 2).rem_euclid(5) == 0;
        if dy != 1 && !(post && dy == 2) || top != ground_natural(b.x, b.z) {
            return None;
        }
        // Only the path's own cells are left open, so the ring stays whole with a gap the width of each path.
        if is_walkway(x, z) {
            return None;
        }
        if dy == 2 {
            return Some(Cell::Block("lantern"));
        }
        return Some(Cell::Block(if hash(x, z, 77) % 3 == 0 {
            "mossy_cobble_wall"
        } else {
            "cobble_wall"
        }));
    }
    None
}

fn building_cell_inner(x: i32, y: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        let (dx, dz) = (x - b.x, z - b.z);
        if dx.abs() > BOX || dz.abs() > BOX {
            continue;
        }
        let dy = y - ground_natural(b.x, b.z);
        // Below this site's floor: not its cell, but a neighbour's floor may be lower (the market and the windmill).
        if dy < 1 {
            continue;
        }
        // A neighbouring site's box may overlap this one's (the lodge and the windmill): keep looking on `None`.
        let found = cell_for(b, b.face, dx, dy, dz);
        if found.is_some() {
            // An eave or beam that reaches over a path is cut so the path keeps its headroom.
            if (dy == 1 || dy == 2) && is_walkway(x, z) {
                return None;
            }
            return found;
        }
    }
    None
}

/// One block of a site above its floor, turned to `face` (the offset `dx`, `dz` is the world's).
pub(super) fn cell_for(b: &Building, face: Facing, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (lx, lz) = face.to_local(dx, dz);
    match b.kind {
        Kind::Windmill | Kind::Shed | Kind::Well => {
            farmsteads::cell(b.kind, lx, dy, lz).map(|c| turn_cell(c, face))
        }
        Kind::Barn => barns::barn_cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Silo => barns::silo_cell(dx, dy, dz),
        Kind::GreatBarn => barns::great_barn_cell(dx, dy, dz),
        Kind::Study => study::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Cookhouse => super::cookhouse::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Weaver => weaver::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::GrowerHome => grower_homestead::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Fletcher => super::fletcher::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Market => market::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Festival => super::festival::cell(dx, dy, dz),
        Kind::Paddock => super::livestock::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Greenhouse => super::greenhouse::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
        Kind::Orchard => super::orchard::cell(lx, dy, lz).map(|c| turn_cell(c, face)),
    }
}
