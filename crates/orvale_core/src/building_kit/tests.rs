use super::parts::*;
use super::*;

fn gables() -> Vec<Gable> {
    let mut v = Vec::new();
    for ridge in [Ridge::AlongX, Ridge::AlongZ] {
        for (eave_over, end_over) in [(0, 0), (1, 1), (1, 2), (2, 1)] {
            for (w, l) in [(7, 9), (6, 8), (5, 5)] {
                let fp = match ridge {
                    Ridge::AlongX => [-l / 2, l / 2, -w / 2, w - 1 - w / 2],
                    Ridge::AlongZ => [-w / 2, w - 1 - w / 2, -l / 2, l / 2],
                };
                v.push(Gable {
                    footprint: fp,
                    ridge,
                    eave_dy: 4,
                    eave_over,
                    end_over,
                    roof: "thatch",
                    drip: "spruce_plank",
                    ridge_block: "thatch",
                });
            }
        }
    }
    v
}

fn every_cell(g: &Gable, f: &mut dyn FnMut(i32, i32, i32)) {
    let [x0, x1, z0, z1] = g.reach();
    for dx in x0 - 1..=x1 + 1 {
        for dz in z0 - 1..=z1 + 1 {
            for dy in 0..=g.peak_dy() + 2 {
                f(dx, dy, dz);
            }
        }
    }
}

#[test]
fn every_roof_stair_above_the_drip_edge_has_the_opposite_top_twin_below() {
    for g in gables() {
        every_cell(&g, &mut |dx, dy, dz| {
            if let Some(Piece::Stair {
                base,
                facing,
                top: false,
            }) = g.at(dx, dy, dz)
            {
                let drip = dy == g.eave_dy;
                match g.at(dx, dy - 1, dz) {
                    Some(Piece::Stair {
                        facing: f,
                        top: true,
                        base: b,
                    }) => {
                        assert_eq!(f, facing.opposite(), "{} at {dx},{dy},{dz}", g.describe());
                        assert_eq!(b, base);
                    }
                    other => assert!(
                        drip,
                        "{}: no twin under {dx},{dy},{dz}: {other:?}",
                        g.describe()
                    ),
                }
            }
        });
    }
}

#[test]
fn a_bracket_stands_under_each_overhanging_ridge_end_and_nothing_hangs_under_the_drip() {
    for g in gables() {
        let [x0, x1, z0, z1] = g.footprint;
        let mut brackets = 0;
        every_cell(&g, &mut |dx, dy, dz| {
            if g.bracket_at(dx, dy, dz).is_some() {
                brackets += 1;
                assert_eq!(dy + 1, g.peak_dy());
                assert_eq!(g.at(dx, dy, dz), g.bracket_at(dx, dy, dz));
                assert!(!((x0..=x1).contains(&dx) && (z0..=z1).contains(&dz)));
            }
            assert!(
                dy >= g.eave_dy || g.at(dx, dy, dz).is_none(),
                "{} under the drip",
                g.describe()
            );
        });
        let across = match g.ridge {
            Ridge::AlongX => z1 - z0 + 1,
            Ridge::AlongZ => x1 - x0 + 1,
        };
        let beam = (across + 2 * g.eave_over) % 2 == 1 && g.end_over > 0;
        assert_eq!(brackets, if beam { 2 } else { 0 }, "{}", g.describe());
    }
}

#[test]
fn the_roof_climbs_one_block_per_row_to_one_ridge() {
    for g in gables() {
        let [x0, x1, z0, z1] = g.reach();
        for dx in x0..=x1 {
            for dz in z0..=z1 {
                let here = g.roof_dy(dx, dz).expect("inside reach");
                for (nx, nz) in [(dx + 1, dz), (dx, dz + 1)] {
                    if let Some(there) = g.roof_dy(nx, nz) {
                        assert!(
                            (here - there).abs() <= 1,
                            "{}: jump at {dx},{dz}",
                            g.describe()
                        );
                    }
                }
                assert!(here <= g.peak_dy());
                // Exactly one roof surface piece per column.
                let tops = (0..=g.peak_dy() + 1)
                    .filter(|&y| match g.at(dx, y, dz) {
                        Some(Piece::Stair { top: false, .. }) => true,
                        Some(Piece::Block(_)) => true,
                        _ => false,
                    })
                    .count();
                assert_eq!(tops, 1, "{} column {dx},{dz}", g.describe());
            }
        }
    }
}

#[test]
fn stairs_face_away_from_the_ridge() {
    for g in gables() {
        every_cell(&g, &mut |dx, dy, dz| {
            if let Some(Piece::Stair {
                facing, top: false, ..
            }) = g.at(dx, dy, dz)
            {
                let [sx, sz] = facing.step();
                // One step the way the low side faces drops the roof (or leaves it).
                let here = g.roof_dy(dx, dz).unwrap();
                let next = g.roof_dy(dx + sx, dz + sz);
                assert!(
                    next.map_or(true, |n| n < here),
                    "{} {dx},{dy},{dz}",
                    g.describe()
                );
                // And the other way up the slope never drops (an even width meets in a two-stair peak), so the low side is the outer side.
                let back = g.roof_dy(dx - sx, dz - sz);
                assert!(
                    back.map_or(true, |n| n >= here),
                    "{} {dx},{dy},{dz}",
                    g.describe()
                );
            }
        });
    }
}

#[test]
fn a_ridge_runs_the_whole_length_and_the_gable_end_stays_under_it() {
    for g in gables() {
        every_cell(&g, &mut |dx, dy, dz| {
            if g.gable_end(dx, dy, dz) {
                // Fill never overlaps the roof or its twins, and always sits under the roof surface.
                assert_eq!(g.at(dx, dy, dz), None, "{} {dx},{dy},{dz}", g.describe());
                assert!(dy < g.roof_dy(dx, dz).unwrap());
            }
        });
        // No gap at the ridge: the end-wall column under the ridge is filled up to the ridge block.
        let [x0, x1, z0, z1] = g.footprint;
        let (cx, cz) = ((x0 + x1) / 2, (z0 + z1) / 2);
        let width = match g.ridge {
            Ridge::AlongX => z1 - z0 + 1,
            Ridge::AlongZ => x1 - x0 + 1,
        } + 2 * g.eave_over;
        if width % 2 == 1 {
            let (ex, ez) = match g.ridge {
                Ridge::AlongX => (x0, cz),
                Ridge::AlongZ => (cx, z0),
            };
            assert!(g.gable_end(ex, g.peak_dy() - 1, ez), "{}", g.describe());
            assert_eq!(g.at(ex, g.peak_dy(), ez), Some(Piece::Block("thatch")));
        }
    }
}

#[test]
fn every_piece_the_kit_can_place_is_a_registry_block() {
    let has = |n: &str| crate::ids::BLOCK_NAMES.contains(&n);
    let mut seen = Vec::new();
    for g in gables() {
        every_cell(&g, &mut |dx, dy, dz| seen.extend(g.at(dx, dy, dz)));
    }
    for out in Dir::ALL {
        for lx in -2..4 {
            for ly in -2..5 {
                seen.extend(window(lx, ly, 2, 2, out, "plank", "trunk"));
                seen.extend(door_frame(lx, ly, out, "oak", "trunk", "trunk"));
                for depth in -2..2 {
                    seen.extend(dormer(lx, ly, depth, out, "plank", "thatch"));
                }
            }
        }
        for hy in 0..14 {
            seen.extend(chimney(3, hy, 4, 1, 11, Some(out)));
        }
    }
    for wood in ["oak", "spruce", "dark_oak", "birch"] {
        for shape in 0..8 {
            seen.push(Piece::Block(door_name(wood, shape).unwrap()));
        }
    }
    for p in seen {
        if let Piece::Air = p {
            continue;
        }
        let n = p.name().unwrap_or_else(|| panic!("{p:?} has no block"));
        assert!(has(n), "{p:?} -> {n} is not a block");
    }
}

#[test]
fn a_door_frame_turns_with_the_wall() {
    // The shape is the edge the slab lies against: a south wall is shape 4 (grower_homestead's oak_door_4).
    assert_eq!(door_shape(Dir::South), 4);
    for out in Dir::ALL {
        let d = door_frame(0, 0, out, "oak", "trunk", "trunk");
        assert_eq!(
            d,
            door_frame(0, 1, out, "oak", "trunk", "trunk"),
            "both halves match"
        );
        assert_eq!(
            door_frame(0, 2, out, "oak", "trunk", "lintel"),
            Some(Piece::Block("lintel"))
        );
        assert_eq!(
            door_frame(1, 1, out, "oak", "post", "x"),
            Some(Piece::Block("post"))
        );
        assert_eq!(door_frame(2, 0, out, "oak", "post", "x"), None);
    }
}

#[test]
fn a_hearth_faces_into_the_room_and_a_chimney_is_capped() {
    assert_eq!(
        chimney(0, 1, 0, 1, 9, Some(Dir::East)),
        Some(Piece::Block("furnace_lit_e"))
    );
    assert_eq!(
        chimney(0, 9, 0, 1, 9, None),
        Some(Piece::Block("stone_brick_slab"))
    );
    assert_eq!(chimney(0, 10, 0, 1, 9, None), None);
    assert!(matches!(
        chimney(0, 4, 0, 1, 9, None),
        Some(Piece::Block("stone_brick" | "mossy_stone_brick"))
    ));
}

#[test]
fn a_window_has_glass_a_sill_and_a_lintel_in_every_facing() {
    for out in Dir::ALL {
        assert_eq!(
            window(1, 1, 2, 2, out, "plank", "trunk"),
            Some(Piece::Block("glass_pane"))
        );
        assert_eq!(
            window(0, -1, 2, 2, out, "plank", "trunk"),
            Some(Piece::Stair {
                base: "plank",
                facing: out,
                top: false
            })
        );
        assert_eq!(
            window(0, 2, 2, 2, out, "plank", "trunk"),
            Some(Piece::Block("trunk"))
        );
        assert_eq!(window(2, 0, 2, 2, out, "plank", "trunk"), None);
    }
}

#[test]
fn a_dormer_has_glass_in_the_middle_and_opens_into_the_room() {
    assert_eq!(
        dormer(0, 0, 0, Dir::South, "plank", "thatch"),
        Some(Piece::Block("glass"))
    );
    assert_eq!(
        dormer(1, 0, 0, Dir::South, "plank", "thatch"),
        Some(Piece::Block("plank"))
    );
    assert_eq!(
        dormer(0, 0, -1, Dir::South, "plank", "thatch"),
        Some(Piece::Air)
    );
    assert_eq!(dormer(2, 0, 0, Dir::South, "plank", "thatch"), None);
}

#[test]
fn a_window_set_is_the_same_in_all_four_facings() {
    let st = WindowStyle {
        sill_base: "plank",
        lintel: "plank",
        frame: Some("spruce_log"),
        shutters: Some("plank"),
        pot: Some("potted_poppy"),
    };
    for out in Dir::ALL {
        let (w, h) = (2, 2);
        let (mut glass, mut shutters, mut frames, mut pots) = (0, 0, 0, 0);
        for lx in -2..w + 2 {
            for ly in -2..h + 2 {
                for ld in 0..3 {
                    let Some(p) = window_set(lx, ly, ld, w, h, out, &st) else {
                        continue;
                    };
                    let n = p.name().expect("a block");
                    assert!(
                        crate::blocks::REGISTRY.id_of(n).is_some(),
                        "{n} is not a block"
                    );
                    match (ld, n) {
                        (0, "glass_pane") => glass += 1,
                        (0, "spruce_log") => frames += 1,
                        (1, "potted_poppy") => pots += 1,
                        (1, n) if n.contains("trapdoor") => {
                            shutters += 1;
                            // Open, bottom half, hinged on the wall side: the state number says so.
                            let i: usize = n.rsplit('_').next().unwrap().parse().unwrap();
                            let t = crate::trapdoors::Trap::from_index(i);
                            assert!(
                                t.open && !t.top && t.side == out.opposite(),
                                "{n} facing {out:?}"
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
        assert_eq!(
            (glass, shutters, frames, pots),
            (4, 4, 2 * 2 + 4, 2),
            "facing {out:?}"
        );
        // The sill slopes toward the outside.
        match window_set(0, -1, 0, w, h, out, &st) {
            Some(Piece::Stair {
                facing, top: false, ..
            }) => assert_eq!(facing, out),
            other => panic!("sill {other:?}"),
        }
    }
}
