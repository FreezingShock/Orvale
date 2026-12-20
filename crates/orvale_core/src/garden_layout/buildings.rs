//! Hand-placed buildings: windmills, barns, silos and sheds, with their levelled sites.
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
    /// The Fletcher's Lodge and archery yard (`fletcher.rs`).
    Fletcher,
    /// The Growers' house, lean-to and kitchen garden (`grower_homestead`).
    GrowerHome,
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
    site(Kind::Windmill, -98, -30, 7.0),
    site(Kind::Barn, -30, -24, 9.0),
    site(Kind::Windmill, 90, 98, 7.0),
    site(Kind::Barn, -60, 72, 9.0),
    site(Kind::Windmill, -30, 182, 7.0),
    site(Kind::Silo, -34, -46, 6.0),
    site(Kind::Silo, 50, 58, 6.0),
    site(Kind::Shed, 62, -6, 6.0),
    site(Kind::Shed, 20, 96, 6.0),
    site(Kind::GreatBarn, 0, -12, 14.0),
    site(Kind::Well, 12, 8, 4.0),
    site(Kind::Study, study::X, study::Z, 10.0),
    site(Kind::Cookhouse, -66, 188, 11.5),
    site(Kind::Weaver, weaver::X, weaver::Z, 9.0),
    site(Kind::Fletcher, super::fletcher::FX, super::fletcher::FZ, 11.0),
    site(Kind::GrowerHome, grower_homestead::X, grower_homestead::Z, grower_homestead::R),
];

/// The floor block of a building site: stone inside a mill, planks inside a barn, packed path around.
pub(super) fn building_ground(x: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        let (dx, dz) = (x - b.x, z - b.z);
        // The great barn's front yard (kitchen garden, hay yard) reaches past its circle.
        let yard = b.kind == Kind::GreatBarn && (-13..=12).contains(&dx) && (6..=13).contains(&dz);
        if dist(dx, dz) <= b.r || yard {
            if b.kind == Kind::Fletcher {
                return Some(super::fletcher::ground(dx, dz));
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
            if matches!(b.kind, Kind::Windmill | Kind::Shed | Kind::Well) {
                return Some(Cell::Block(farmsteads::ground(b.kind, dx, dz)));
            }
            if b.kind == Kind::Cookhouse {
                return Some(Cell::Block(super::cookhouse::ground(dx, dz)));
            }
            let inside = match b.kind {
                Kind::Windmill => dx.abs() <= 4 && dz.abs() <= 4,
                Kind::Barn => dx.abs() <= 5 && dz.abs() <= 3,
                Kind::Silo | Kind::Weaver => dx.abs() <= 3 && dz.abs() <= 3,
                Kind::Shed => dx.abs() <= 3 && dz.abs() <= 2,
                Kind::GreatBarn => dx.abs() <= 8 && dz.abs() <= 5,
                Kind::Well => dx.abs() <= 1 && dz.abs() <= 1,
                Kind::Study => false,
                Kind::Cookhouse => false,
                Kind::GrowerHome | Kind::Fletcher => false,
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

/// The blocks of the buildings above their floor (`dy` >= 1): a tapered windmill with a thatched cap and four sails,
/// and a barn with a gabled roof, a wide south door and hay inside.
pub(super) fn building_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        let (dx, dz) = (x - b.x, z - b.z);
        if dx.abs() > 17 || dz.abs() > 17 {
            continue;
        }
        let dy = y - ground_natural(b.x, b.z);
        if dy < 1 {
            return None;
        }
        // A neighbouring site's box may overlap this one's (the lodge and the windmill): keep looking on `None`.
        let found = match b.kind {
            Kind::Windmill | Kind::Shed | Kind::Well => farmsteads::cell(b.kind, dx, dy, dz),
            Kind::Barn => barns::barn_cell(dx, dy, dz),
            Kind::Silo => barns::silo_cell(dx, dy, dz),
            Kind::GreatBarn => barns::great_barn_cell(dx, dy, dz),
            Kind::Study => study::cell(dx, dy, dz),
            Kind::Cookhouse => super::cookhouse::cell(dx, dy, dz),
            Kind::Weaver => weaver::cell(dx, dy, dz),
            Kind::GrowerHome => grower_homestead::cell(dx, dy, dz),
            Kind::Fletcher => super::fletcher::cell(dx, dy, dz),
        };
        if found.is_some() {
            return found;
        }
    }
    None
}
