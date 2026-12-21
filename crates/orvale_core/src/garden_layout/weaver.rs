//! The Weaver's cottage (20 Dec 2026): a timber-and-stone cottage with a thatched gable roof, a loom against the
//! back wall (the Weaver's own job block), bolts of wool, a rug, a bed and a lantern; out front a drying line hung
//! with dyed cloth, a dye barrel and a lamp by the door. Everything is a pure function of the offset from the site's
//! centre (`dx` east, `dz` south in blocks, `dy` above the levelled floor), all facing south (+z) like the rest of
//! the Garden. Every stair, bed and loom below names its facing on purpose (see `docs/world/PLACEMENT.md`, rule 32).
use super::kit;
use super::Cell;

/// The site's centre.
pub const X: i32 = -24;
pub const Z: i32 = 150;
/// Where the Weaver stands at the loom, relative to the site centre: the cell in front of the loom.
pub const POST: (i32, i32) = (-2, -1);
/// The loom's cell offset (`dy` 1): against the north wall, its front turned south into the room.
pub const LOOM: (i32, i32) = (-2, -2);
/// The bed's head and foot offsets: it lies along the east wall, head to the north.
pub const BED_HEAD: (i32, i32) = (3, -2);
pub const BED_FOOT: (i32, i32) = (3, -1);

/// The world column the Weaver's post stands at.
pub const fn post_column() -> [i32; 2] {
    super::world_col(X, Z, POST.0, POST.1)
}

fn b(name: &'static str) -> Option<Cell> {
    Some(Cell::Block(name))
}

/// The roof's surface height above the floor at `dz` (the gable runs along x).
fn roof(dz: i32) -> i32 {
    8 - dz.abs()
}

/// The floor block of the site (inside the levelled radius): planks within the walls, a cobbled doorstep and a
/// packed-earth yard round them.
pub(super) fn ground(dx: i32, dz: i32) -> &'static str {
    if dx.abs() <= 4 && dz.abs() <= 3 {
        "plank"
    } else if dx.abs() <= 1 && (4..=9).contains(&dz) {
        "cobble"
    } else {
        "path"
    }
}

const CLOTH: [&str; 7] = [
    "purple_wool",
    "red_wool",
    "orange_wool",
    "yellow_wool",
    "light_blue_wool",
    "white_wool",
    "pink_wool",
];

pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (ax, az) = (dx.abs(), dz.abs());
    if ax > 7 || az > 7 {
        return None;
    }
    // ---- The hearth on the east wall and its stone stack through the ridge, a block proud of the thatch.
    if dx == 3 && dz == 0 {
        match dy {
            1 => return b("furnace_lit_w"),
            2..=10 => return b("stone_brick"),
            11 => return b("stone_brick_slab"),
            _ => {}
        }
    }
    // ---- The roof: thatch stairs, low edge outward, a ridge of thatch; an inverted stair under every one so the
    // roof is closed from below (Nate, 20 Dec).
    // The dormer over the door: a glazed birch face in the south slope under a little thatch cap, with a niche cut
    // through the roof's underside behind it so the window opens into the room.
    if dz == 3 && ax <= 1 {
        match dy {
            5 => return b(if dx == 0 { "glass" } else { "birch_plank" }),
            6 => return b("thatch_stair_south"),
            _ => {}
        }
    }
    if dz == 2 && ax <= 1 && dy == 5 {
        return Some(Cell::Air);
    }
    if ax <= 5 && az <= 4 {
        let h = roof(dz);
        if dy == h {
            // The drip edge is a dark spruce course, the thatch above it; the ridge is plain thatch.
            return if dz == 0 {
                b("thatch")
            } else if dz > 0 {
                b(if dz == 4 {
                    "birch_plank_stair_south"
                } else {
                    "thatch_stair_south"
                })
            } else {
                b(if dz == -4 {
                    "birch_plank_stair_north"
                } else {
                    "thatch_stair_north"
                })
            };
        }
        let in_wall = ax <= 4 && az <= 3 && (dy <= 4 || ax == 4);
        if dy == h - 1 && dz != 0 && !in_wall {
            return if dz > 0 {
                b(if dz == 4 {
                    "birch_plank_stair_north_top"
                } else {
                    "thatch_stair_north_top"
                })
            } else {
                b(if dz == -4 {
                    "birch_plank_stair_south_top"
                } else {
                    "thatch_stair_south_top"
                })
            };
        }
    }
    // ---- Walls.
    let wall = (ax == 4 && az <= 3) || (az == 3 && ax <= 4);
    if wall {
        let post = ax == 4 && az == 3;
        // The door: two blocks high, in the middle of the south wall, with a lintel above.
        if dz == 3 && dx == 0 && dy <= 2 {
            return None;
        }
        if dy == 1 {
            return b(if post { "trunk" } else { kit::foot(dx, dy, dz) });
        }
        if dy <= 4 {
            if post {
                return b("trunk");
            }
            if dy == 4 {
                return b(if az == 3 { "trunk_x" } else { "trunk_z" });
            }
            // Windows: glass at eye height.
            let window = (ax == 4 && dz == 0 && dy <= 3)
                || (az == 3 && ax == 2 && dy == 2)
                || (dz == -3 && ax == 2 && dy == 3);
            // Birch plaster between dark posts, with a spruce band under the top plate.
            return b(if window {
                "glass"
            } else if dy == 3 && !(az == 3 && ax <= 1) {
                "spruce_plank"
            } else {
                "birch_plank"
            });
        }
        // The gable fill above the eaves on the end walls, with a round window in the peak.
        if ax == 4 && az <= 2 && dy < roof(dz) {
            return b(if dz == 0 && dy == 5 { "glass" } else { "plank" });
        }
        return None;
    }
    // ---- Inside the walls.
    if ax <= 3 && az <= 2 {
        if dy == 1 {
            if (dx, dz) == LOOM {
                return b("loom");
            }
            if (dx, dz) == BED_HEAD {
                return b("purple_bed_7");
            }
            if (dx, dz) == BED_FOOT {
                return b("purple_bed_6");
            }
            return match (dx, dz) {
                (-3, -2) => b("crafting_table"),
                (-3, -1) => b("chest_e"),
                (-3, 0) | (-3, 2) => b("white_wool"),
                (-3, 1) => b("brown_wool"),
                (2, 2) | (3, 2) => b("hay_bale"),
                (-1..=1, 0..=1) => b(if (dx + dz) % 2 == 0 {
                    "purple_carpet"
                } else {
                    "white_carpet"
                }),
                _ => None,
            };
        }
        if dy == 2 {
            return match (dx, dz) {
                (-3, 0) => b("light_gray_wool"),
                (-3, 2) => b("pink_wool"),
                (3, 2) => b("white_wool"),
                _ => None,
            };
        }
        // Tie beams across the roof space.
        if ax == 2 && dy == 5 {
            return b("trunk_z");
        }
        // A lantern on a chain from the ridge.
        if dx == 0 && dz == 0 {
            match dy {
                7 => return b("chain"),
                6 => return b("lantern_hanging"),
                _ => {}
            }
        }
        return None;
    }
    // ---- A flower box in front of each south window.
    if dz == 4 && ax == 2 {
        if let Some(c) = kit::flower_box(dy, 1, dx) {
            return Some(c);
        }
    }
    // ---- Outside: the drying line before the door, a dye barrel and a lamp.
    if dz == 5 && (ax == 4) && dy <= 3 {
        return b("plank_fence"); // the line's posts
    }
    if dz == 5 && ax <= 3 {
        // The line runs across, but the doorway stays clear: cloth hangs only to either side of it.
        return match dy {
            3 => b("plank_fence"), // the line
            _ if ax <= 1 => None,
            2 => b(CLOTH[((dx + 3) as usize) % CLOTH.len()]),
            1 => b(CLOTH[((dx + 5) as usize) % CLOTH.len()]),
            _ => None,
        };
    }
    if (dx, dz) == (4, 4) {
        return match dy {
            1 | 2 => b("plank_fence"),
            3 => b("lantern"),
            _ => None,
        };
    }
    if (dx, dz) == (5, 1) && dy == 1 {
        return b("barrel"); // the dye barrel
    }
    if (dx, dz) == (5, 2) && dy == 1 {
        return b("barrel");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::*;

    /// Scan for good sites (flat, dry, open): prints the best few. Run with `--ignored --nocapture`.
    #[test]
    #[ignore]
    fn probe_sites() {
        let mut best = Vec::new();
        for x in (-50..=-6).step_by(2) {
            for z in (130..=185).step_by(2) {
                let Some(c0) = column(x, z) else { continue };
                let (mut lo, mut hi, mut ok) = (i32::MAX, i32::MIN, true);
                for dx in -9..=9 {
                    for dz in -9..=9 {
                        let Some(c) = column(x + dx, z + dz) else {
                            ok = false;
                            continue;
                        };
                        if c.water.is_some() || c.zone == Zone::Rock {
                            ok = false;
                        }
                        lo = lo.min(c.top);
                        hi = hi.max(c.top);
                    }
                }
                if ok {
                    best.push((hi - lo, x, z, c0.top, format!("{:?}", c0.zone)));
                }
            }
        }
        best.sort_by_key(|b| (b.0, (b.1 + 28).abs() + (b.2 - 160).abs()));
        for b in best.iter().take(25) {
            println!("{b:?}");
        }
    }

    fn name(dx: i32, dy: i32, dz: i32) -> Option<&'static str> {
        match super::cell(dx, dy, dz) {
            Some(Cell::Block(n)) => Some(n),
            _ => None,
        }
    }

    /// Directional blocks audit (Nate's rule): every roof stair's low edge faces away from the ridge and has an
    /// inverted stair under it, the loom faces south into the room, and the bed's head lies north of its foot.
    #[test]
    fn directional_blocks_face_the_right_way() {
        for dz in -4..=4i32 {
            for dx in -5..=5i32 {
                let h = 8 - dz.abs();
                let eave = dz.abs() == 4;
                let want = match dz.signum() {
                    1 => Some(if eave {
                        "birch_plank_stair_south"
                    } else {
                        "thatch_stair_south"
                    }),
                    -1 => Some(if eave {
                        "birch_plank_stair_north"
                    } else {
                        "thatch_stair_north"
                    }),
                    _ => None,
                };
                let dormer = dz >= 2 && dx.abs() <= 1;
                if let (Some(w), false) = (want, dormer) {
                    assert_eq!(name(dx, h, dz), Some(w), "roof at {dx},{dz}");
                    let under = name(dx, h - 1, dz);
                    // The opposite-facing twin (BUILDING.md section 3).
                    let top = match (dz > 0, eave) {
                        (true, false) => "thatch_stair_north_top",
                        (true, true) => "birch_plank_stair_north_top",
                        (false, false) => "thatch_stair_south_top",
                        (false, true) => "birch_plank_stair_south_top",
                    };
                    let walled = dx.abs() <= 4 && dz.abs() <= 3 && (h - 1 <= 4 || dx.abs() == 4);
                    assert!(
                        walled || under == Some(top),
                        "underside at {dx},{h},{dz}: {under:?}"
                    );
                }
            }
        }
        assert_eq!(
            name(-2, 1, -2),
            Some("loom"),
            "south-facing item, front into the room"
        );
        assert_eq!(name(3, 1, -2), Some("purple_bed_7")); // North head half
        assert_eq!(name(3, 1, -1), Some("purple_bed_6")); // North foot half, one cell south of the head
        assert_eq!(super::BED_HEAD.1 + 1, super::BED_FOOT.1);
        // The Weaver stands at the loom's front and the post is on the cottage floor.
        assert_eq!(
            (super::POST.0, super::POST.1),
            (super::LOOM.0, super::LOOM.1 + 1)
        );
    }

    #[test]
    fn the_cottage_has_a_loom_a_bed_and_a_door() {
        let at = |dx: i32, dy: i32, dz: i32| super::cell(dx, dy, dz);
        assert!(matches!(at(-2, 1, -2), Some(Cell::Block("loom"))));
        assert!(matches!(at(3, 1, -2), Some(Cell::Block("purple_bed_7"))));
        assert!(at(0, 1, 3).is_none() && at(0, 2, 3).is_none(), "a doorway");
    }
}
