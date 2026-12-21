//! The Garden's site plan (21 Dec 2026, `docs/game/GARDEN_SITE_PLAN.md`): the reserved boxes where new features are
//! built. A box is open, levelled-by-its-owner turf: no field, crop, verge wall or tree is generated inside it, so the
//! feature's thread fills it without fighting the layout. Each feature's own module draws inside its box.
use super::*;

/// A reserved site: centre, half sizes in x and z, and the way its front faces.
pub struct Site {
    pub name: &'static str,
    pub x: i32,
    pub z: i32,
    pub hx: i32,
    pub hz: i32,
    pub face: &'static str,
}

/// The four feature sites. The town centre runs north from the spawn plaza (z 192) up the avenue; the farms lie round
/// the sides. Change a box here and in the plan doc together.
pub const SITES: &[Site] = &[
    // Market stall (r 6 site): west of the avenue a short walk north of the plaza, facing the avenue.
    Site {
        name: "market",
        x: -14,
        z: 170,
        hx: 6,
        hz: 6,
        face: "east",
    },
    // Festival square: the open square east of the avenue (`festival.rs`, site (6, 139) r 14).
    Site {
        name: "festival",
        x: 6,
        z: 139,
        hx: 14,
        hz: 14,
        face: "south",
    },
    // Greenhouse (15 by 11) and its front yard.
    Site {
        name: "greenhouse",
        x: 54,
        z: 110,
        hx: 11,
        hz: 11,
        face: "west",
    },
    // Orchard (24 by 20) on the Orchard Terrace edge, south of the orchard lake.
    Site {
        name: "orchard",
        x: 64,
        z: 84,
        hx: 12,
        hz: 10,
        face: "west",
    },
    // Animal pens round the west barn (the barn stays at its site in the middle of the box).
    Site {
        name: "animals",
        x: -58,
        z: 88,
        hx: 11,
        hz: 10,
        face: "south",
    },
];

/// The site whose box holds (`x`, `z`), with a margin of `m` blocks.
pub fn site_at(x: i32, z: i32, m: i32) -> Option<&'static Site> {
    SITES
        .iter()
        .find(|s| (x - s.x).abs() <= s.hx + m && (z - s.z).abs() <= s.hz + m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_are_clear_of_buildings_water_rock_and_each_other() {
        for (i, s) in SITES.iter().enumerate() {
            for o in &SITES[i + 1..] {
                let apart =
                    (s.x - o.x).abs() > s.hx + o.hx + 2 || (s.z - o.z).abs() > s.hz + o.hz + 2;
                assert!(apart, "{} overlaps {}", s.name, o.name);
            }
            for x in s.x - s.hx..=s.x + s.hx {
                for z in s.z - s.hz..=s.z + s.hz {
                    let c = column(x, z)
                        .unwrap_or_else(|| panic!("{} off the island at {x},{z}", s.name));
                    assert!(c.zone != Zone::Rock, "{} on rock at {x},{z}", s.name);
                    assert!(
                        crate::garden_water::footprint(x, z).is_none(),
                        "{} in water at {x},{z}",
                        s.name
                    );
                    for b in BUILDINGS {
                        // The animals' box holds the west barn on purpose.
                        if s.name == "animals" && b.kind == Kind::Barn && b.x == -60 {
                            continue;
                        }
                        // A feature that has landed as a building holds its own box.
                        if (b.x, b.z) == (s.x, s.z) {
                            continue;
                        }
                        assert!(
                            dist(x - b.x, z - b.z) > b.r + 1.0,
                            "{} meets a building at {x},{z}",
                            s.name
                        );
                    }
                }
            }
        }
    }
}
