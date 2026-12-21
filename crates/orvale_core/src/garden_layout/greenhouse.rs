//! The Garden's greenhouse (21 Dec 2026): a long glass house with a stone foot, pale frames and a glazed gable roof, where
//! crops stand ripe in every month. Pure functions of (dx, dy, dz) from the site centre; the floor is `dy` 0 and the
//! door faces south (+z), so `rotate` can turn the whole site.
//!
//! Plan (inside 13 wide by 9 deep, walls at |dx| 7 and |dz| 5, door at dx 0 in the south wall):
//! - a flagged aisle runs from the door to the back wall (dx -1..1);
//! - four beds of ripe crops on wet tilled dirt either side of the aisle, a path row between the front and back pairs;
//! - a trellis and cherry bushes against the back (north) wall, a sundial-free open floor at the door;
//! - a bench and a seed bin in the front corners, and a hanging lantern from each tie beam.
//!
//! Outside: a flagged step and path to the door, a flower box either side of it, and two lantern posts.
use super::kit;
use super::*;

fn b(n: &'static str) -> Option<Cell> {
    Some(Cell::Block(n))
}
const AIR: Option<Cell> = Some(Cell::Air);

/// The frame: posts, glazing bars and ridge.
const FRAME: &str = "polished_diorite";
/// Half-width and half-depth of the walls.
const WX: i32 = 7;
const WZ: i32 = 5;

/// The site centre (`sites.rs`: box x 43..65, z 99..121, facing west).
pub const X: i32 = 54;
pub const Z: i32 = 110;
/// Radius of the levelled site: the walls' corner (about 8.6) plus a front yard.
pub const R: f64 = 11.0;

/// The crops of the four beds, back pair first: each bed is one crop so the rows read as rows.
const BEDS: [(i32, Crop); 4] = [
    (-3, Crop::Corn),
    (-2, Crop::Rice),
    (2, Crop::Carrot),
    (3, Crop::Potato),
];

fn is_post_x(dx: i32) -> bool {
    matches!(dx.abs(), 7 | 3)
}
fn is_post_z(dz: i32) -> bool {
    matches!(dz.abs(), 5 | 0)
}

/// The height of the glass roof over row `dz` (the eave row is a stair at 6, the ridge is a beam at 9).
fn roof_top(dz: i32) -> i32 {
    match dz.abs() {
        5 => 6,
        4 | 3 => 7,
        2 | 1 => 8,
        _ => 9,
    }
}

/// The floor of the site: flags in the aisle, planks near the door, wet dirt in the beds, path outside.
pub(super) fn ground(dx: i32, dz: i32) -> Cell {
    let (ax, az) = (dx.abs(), dz.abs());
    if ax <= WX && az <= WZ {
        // Under the walls: the stone foot.
        if ax == WX || az == WZ {
            return Cell::Block(kit::foot(dx, 0, dz));
        }
        if ax <= 1 {
            return Cell::Block(kit::foot(dx, 0, dz));
        }
        // The back row is turf under the cherry bushes.
        if dz == -4 {
            return Cell::Hook(&GARDEN_TURF);
        }
        if BEDS.iter().any(|&(r, _)| r == dz) {
            return Cell::Block("wet_tilled_dirt");
        }
        // The rows between the beds are path; the front row (dz 4) is flowers on dirt.
        return Cell::Block(if dz == 4 && ax >= 2 { "dirt" } else { "path" });
    }
    // The flagged step and walk south from the door.
    if dz > WZ && dz <= 9 && ax <= 1 {
        return Cell::Block(if kit::mix(dx, 0, dz) < 60 {
            "cobble"
        } else {
            "mossy_cobble"
        });
    }
    if ax <= WX + 1 && az <= WZ + 1 {
        return Cell::Block("path");
    }
    Cell::Block(if kit::mix(dx, 9, dz) < 8 {
        "cobble"
    } else {
        "path"
    })
}

/// The blocks of the greenhouse and its yard above the floor.
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > WX + 2 || dz.abs() > WZ + 5 {
        return None;
    }
    if dx.abs() > WX || dz.abs() > WZ {
        return yard(dx, dy, dz);
    }
    let (ax, az) = (dx.abs(), dz.abs());
    let on_wall_x = ax == WX; // an end wall
    let on_wall_z = az == WZ; // a long wall
    if on_wall_x || on_wall_z {
        return wall(dx, dy, dz);
    }
    // The glazed roof above the whole house.
    if let Some(c) = roof(dx, dy, dz) {
        return Some(c);
    }
    interior(dx, dy, dz)
}

fn wall(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (ax, az) = (dx.abs(), dz.abs());
    let post = (az == WZ && is_post_x(dx)) || (ax == WX && is_post_z(dz));
    // The doorway: two blocks high, with a lintel and a lantern over it.
    if dz == WZ && ax <= 0 && dy <= 3 {
        return if dy <= 2 { AIR } else { b(FRAME) };
    }
    match dy {
        1 => b(kit::foot(dx, dy, dz)),
        2..=4 => {
            if post {
                b(FRAME)
            } else {
                b("glass_pane")
            }
        }
        // The top row stays glazed between the posts, so the glass runs from the stone foot to the eave.
        5 => b(if post { FRAME } else { "glass_pane" }),
        6 if az == WZ && ax < WX => b(if dz > 0 {
            "polished_diorite_stair_south"
        } else {
            "polished_diorite_stair_north"
        }),
        6.. => {
            // The gable ends rise to the ridge in glass between posts; the long walls end at the eave.
            if ax == WX && dy < roof_top(dz) + 1 && dy <= 9 {
                if az == 0 {
                    b(FRAME)
                } else {
                    b("glass")
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

fn roof(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let top = roof_top(dz);
    if dz == 0 && dy == 9 {
        return b(FRAME); // the ridge beam
    }
    if dy == top {
        if dz.abs() == WZ {
            return b(if dz > 0 {
                "polished_diorite_stair_south"
            } else {
                "polished_diorite_stair_north"
            });
        }
        // Glazing bars run up the slopes over each post.
        return b(if is_post_x(dx) { FRAME } else { "glass" });
    }
    // A riser block under the roof where the next row outward is lower, so the glazing has no daylight gaps.
    let outer = roof_top(dz + if dz > 0 { 1 } else { -1 });
    if dz != 0 && dy < top && dy > outer && dy >= 6 {
        return b("glass");
    }
    None
}

fn interior(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let ax = dx.abs();
    // Tie beams across the house at the inner posts, each with a hanging lantern at the middle.
    if dy == 5 && ax == 3 {
        return b(FRAME);
    }
    if dy == 4 && ax == 3 && dz == 0 {
        return b("lantern_hanging");
    }
    // The back wall: a trellis run with cherry bushes in front of it.
    if dz == -4 && dy == 1 && ax >= 2 && ax % 2 == 0 {
        return b(crate::cherry_bush::STAGES[3]);
    }
    if dy == 1 || dy == 2 {
        // The beds: a ripe crop above each wet dirt row (corn is two blocks tall).
        if let Some(&(_, crop)) = BEDS.iter().find(|&&(r, _)| r == dz) {
            if ax >= 2 && dy == 1 {
                return Some(Cell::Crop(crop, crops::RIPE));
            }
        }
        // Front corners: a bench along the west side, a seed bin on the east.
        if dz == 4 && dy == 1 {
            if dx == -5 || dx == -6 {
                return b("plank_stair_east");
            }
            if dx == 6 {
                return Some(Cell::Hook(&SEED_BIN));
            }
            if ax >= 2 {
                return b(kit_flower(dx, dz));
            }
        }
    }
    None
}

fn kit_flower(dx: i32, dz: i32) -> &'static str {
    match kit::mix(dx, 3, dz) % 3 {
        0 => "poppy",
        1 => "flower_yellow",
        _ => "poppy",
    }
}

/// The yard outside the walls: flower boxes either side of the step and a lantern post beside each.
fn yard(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() == 3 && dz == WZ + 1 {
        return kit::flower_box(dy, 1, dx);
    }
    if dx.abs() == 2 && dz == WZ + 3 {
        return match dy {
            1 | 2 => b("plank_fence"),
            3 => b("lantern"),
            _ => None,
        };
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every block the greenhouse names exists, the doorway is open, the beds are ripe and the roof stairs face outward.
    #[test]
    fn the_greenhouse_is_whole() {
        let has = |n: &str| crate::blocks::REGISTRY.id_of(n).is_some();
        let (mut crops_n, mut glass, mut bushes) = (0, 0, 0);
        for dx in -12..=12 {
            for dy in 0..=12 {
                for dz in -12..=12 {
                    match cell(dx, dy, dz) {
                        Some(c @ (Cell::Block(_) | Cell::Crop(..) | Cell::Hook(_))) => {
                            let n = c.name(&has).expect("a name");
                            assert!(has(n), "{n} at {dx},{dy},{dz}");
                            crops_n += matches!(c, Cell::Crop(..)) as i32;
                            glass += (n == "glass" || n == "glass_pane") as i32;
                            bushes += n.starts_with("cherry_bush") as i32;
                        }
                        _ => {}
                    }
                }
            }
        }
        assert!(
            crops_n > 30 && glass > 150 && bushes >= 4,
            "{crops_n} {glass} {bushes}"
        );
        // Doorway: two clear blocks above the step, in the south wall.
        assert_eq!(cell(0, 1, WZ), Some(Cell::Air));
        assert_eq!(cell(0, 2, WZ), Some(Cell::Air));
        // The roof's low edge faces outward on both long sides.
        assert_eq!(cell(2, 6, WZ), b("polished_diorite_stair_south"));
        assert_eq!(cell(2, 6, -WZ), b("polished_diorite_stair_north"));
        // The ridge runs the length of the house.
        assert_eq!(cell(2, 9, 0), b(FRAME));
    }

    /// Scan for sites (flat, dry, no field, clear of other sites and walkways): prints the best few. Run with
    /// `cargo test --release -p orvale_core probe_sites -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn probe_sites() {
        let field = [
            Zone::HearthRows,
            Zone::OrchardTerrace,
            Zone::Wildmeadow,
            Zone::RareBeds,
        ];
        let mut best = Vec::new();
        for x in (-120..=120).step_by(2) {
            for z in (-100..=200).step_by(2) {
                let (mut lo, mut hi, mut ok) = (i32::MAX, i32::MIN, true);
                'scan: for dx in -19..=19 {
                    for dz in -19..=19 {
                        if dist(dx, dz) > R + 3.0 {
                            continue;
                        }
                        let Some(c) = column(x + dx, z + dz) else {
                            ok = false;
                            break 'scan;
                        };
                        if c.water.is_some()
                            || field.contains(&c.zone)
                            || matches!(
                                c.zone,
                                Zone::Void | Zone::Plaza | Zone::Pond | Zone::Canal | Zone::Rock
                            )
                            || crate::garden_water::footprint(x + dx, z + dz).is_some()
                            || is_walkway(x + dx, z + dz)
                        {
                            ok = false;
                            break 'scan;
                        }
                        lo = lo.min(c.top);
                        hi = hi.max(c.top);
                    }
                }
                if !ok || hi - lo > 3 {
                    continue;
                }
                if BUILDINGS
                    .iter()
                    .any(|o| dist(x - o.x, z - o.z) < o.r + R + 4.0 && o.kind != Kind::Greenhouse)
                {
                    continue;
                }
                best.push((hi - lo, x, z, format!("{:?}", column(x, z).map(|c| c.zone))));
            }
        }
        best.sort_by_key(|b| (b.0, (b.1 + 40).abs() + (b.2 - 30).abs()));
        for b in best.iter().take(25) {
            println!("{b:?}");
        }
    }
}
