//! Logs that lie along an axis: the game's part of the axis variants. `blocks::AXIS_LOGS` names each log and its `x`
//! and `z` variants; this file tells the engine which ids they are (`terrane_core::block::mark_axis_block`).
//!
//! What a log does with its way of lying: a placed log takes the axis of the face clicked (`block::oriented`), a
//! natural branch takes the axis it runs along (`tree::grow_axes`), and the block shader draws the cut ends in rings
//! on the axis faces and the bark on the others (`art_for`, and the grain bits in `block_art::table`). Breaking any
//! variant drops the upright log.
use crate::blocks::{self, AXIS_LOGS};
use terrane_core::block::BlockId;
use terrane_core::block::{mark_axis_block, Axis};

/// Tells the engine which ids are the `x` and `z` variants of each log. Called with `ground::mark_prop_blocks`, before
/// any chunk exists or any block is placed.
pub fn register() {
    let id = |name: &str| blocks::REGISTRY.id_of(name).expect("axis log block");
    // The bales lie along an axis the same way, ends on the axis faces.
    for &(base, x, z) in AXIS_LOGS.iter().chain(blocks::BALES.iter()) {
        let b = id(base);
        mark_axis_block(id(x), b, Axis::X);
        mark_axis_block(id(z), b, Axis::Z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use terrane_core::{
        block::axis_info, block::axis_variant, block::unvariant, chunk::idx, gen::Generator,
        plan::WorldPlan, ChunkPos, CS,
    };

    #[test]
    fn every_log_has_both_variants_and_they_drop_the_upright_log() {
        register();
        for &(base, x, z) in AXIS_LOGS.iter() {
            let b = blocks::REGISTRY.id_of(base).expect(base);
            let vx = blocks::REGISTRY.id_of(x).expect(x);
            let vz = blocks::REGISTRY.id_of(z).expect(z);
            assert_eq!(axis_variant(b, Axis::X), Some(vx), "{x}");
            assert_eq!(axis_variant(b, Axis::Z), Some(vz), "{z}");
            assert_eq!(axis_info(vx), Some((b, Axis::X)), "{x}");
            assert_eq!(unvariant(vz), b, "{z} drops {base}");
            assert_eq!(
                blocks::def(vx).map(|d| d.hardness),
                blocks::def(b).map(|d| d.hardness),
                "{x} breaks like {base}"
            );
        }
    }

    #[test]
    fn the_lab_places_each_log_the_way_placement_does() {
        register();
        let cells = lab_cells();
        for (row, &(base, x, z)) in AXIS_LOGS.iter().enumerate() {
            let b = blocks::REGISTRY.id_of(base).unwrap();
            let zz = -7 + 2 * row as i32;
            let at = |dx: i32| {
                let p = [LAB_BASE[0] + dx, LAB_BASE[1] + 1, LAB_BASE[2] + zz];
                cells.iter().find(|(q, _)| *q == p).map(|c| c.1).unwrap()
            };
            assert_eq!(at(-3), b, "{base} stands upright");
            assert_eq!(
                at(0),
                blocks::REGISTRY.id_of(x).unwrap(),
                "{base} lies along x"
            );
            assert_eq!(
                at(3),
                blocks::REGISTRY.id_of(z).unwrap(),
                "{base} lies along z"
            );
        }
    }

    #[test]
    fn the_axis_strip_holds_one_log_per_axis() {
        register();
        let cells = lab_cells();
        let at = |dx: i32| {
            let p = [
                LAB_BASE[0] + dx,
                LAB_BASE[1] + 1,
                LAB_BASE[2] + AXIS_STRIP_Z,
            ];
            cells.iter().find(|(q, _)| *q == p).map(|c| c.1).unwrap()
        };
        let trunk = blocks::REGISTRY.id_of("trunk").unwrap();
        assert_eq!(at(-4), blocks::REGISTRY.id_of("trunk_x").unwrap());
        assert_eq!(at(0), trunk);
        assert_eq!(at(4), blocks::REGISTRY.id_of("trunk_z").unwrap());
    }

    #[test]
    fn the_natural_logs_still_lie_sideways() {
        register();
        let gen = Generator::new(Arc::new(WorldPlan::with_spawn_at_origin(
            7,
            &crate::village::SPAWN,
        )));
        for (p, _) in NATURAL_LOGS {
            let c = ChunkPos::new(
                0,
                p[0].div_euclid(CS as i32),
                p[1].div_euclid(CS as i32),
                p[2].div_euclid(CS as i32),
            );
            let chunk = gen.generate_exact(c);
            let local = |v: i32| v.rem_euclid(CS as i32) as usize;
            let b = chunk.get(idx(local(p[0]), local(p[1]), local(p[2])));
            assert!(
                terrane_core::block::axis_info(b).is_some(),
                "{p:?} no longer holds a sideways log"
            );
        }
    }

    #[test]
    fn variants_are_not_bag_items() {
        register();
        let vx = blocks::REGISTRY.id_of("trunk_x").unwrap();
        assert!(!crate::gameplay::creative::is_item_state(vx));
    }
}

#[cfg(test)]
mod world_tests {
    use super::*;
    use std::sync::Arc;
    use terrane_core::{chunk::idx, gen::Generator, plan::WorldPlan, ChunkPos, CS};

    #[test]
    fn the_world_grows_logs_that_lie_sideways() {
        register();
        let gen = Generator::new(Arc::new(WorldPlan::with_spawn_at_origin(
            7,
            &crate::village::SPAWN,
        )));
        let mut found = Vec::new();
        for x in -10..=10 {
            for z in -10..=10 {
                for y in 0..4 {
                    let chunk = gen.generate_exact(ChunkPos::new(0, x, y, z));
                    for lx in 0..CS {
                        for ly in 0..CS {
                            for lz in 0..CS {
                                let b = chunk.get(idx(lx, ly, lz));
                                if let Some((_, axis)) = terrane_core::block::axis_info(b) {
                                    let w = [
                                        x * CS as i32 + lx as i32,
                                        y * CS as i32 + ly as i32,
                                        z * CS as i32 + lz as i32,
                                    ];
                                    found.push((w, axis));
                                }
                            }
                        }
                    }
                }
            }
        }
        found.sort_by_key(|(w, _)| (w[0].abs() + w[2].abs(), w[1]));
        println!(
            "sideways logs: {} nearest {:?}",
            found.len(),
            &found[..found.len().min(8)]
        );
        assert!(!found.is_empty());
    }
}

/// The z of the axis strip in the log lab (see `lab_cells`).
pub const AXIS_STRIP_Z: i32 = 11;

/// Where the log lab sits (`TERRANE_LOG_LAB`), away from the carpentry and lantern labs.
pub const LAB_BASE: [i32; 3] = [1024, 180, 1152];

/// The log lab: a cobble platform with every log in three placements, each as `worker` would set it down for a face
/// with that normal: a top face (upright), an x face (lying along x) and a z face (lying along z). The blocks come from
/// `block::oriented`, the function placement uses.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -8..=8 {
        for z in -8..=12 {
            out.push((at(x, 0, z), id("cobble")));
        }
    }
    // The axis strip (z 11): a trunk lying along x on the left, one lying along z on the right, and an upright one
    // between, each far enough from the others that a close pose shows one axis at a time.
    let trunk = id("trunk");
    out.push((
        at(-4, 1, AXIS_STRIP_Z),
        terrane_core::block::oriented(trunk, [1, 0, 0]),
    ));
    out.push((
        at(0, 1, AXIS_STRIP_Z),
        terrane_core::block::oriented(trunk, [0, 1, 0]),
    ));
    out.push((
        at(4, 1, AXIS_STRIP_Z),
        terrane_core::block::oriented(trunk, [0, 0, 1]),
    ));
    for (row, &(base, _, _)) in AXIS_LOGS.iter().enumerate() {
        let b = id(base);
        let z = -7 + 2 * row as i32;
        // Three logs in a row on the platform: the normal of each is the face the placement is made on.
        out.push((at(-3, 1, z), terrane_core::block::oriented(b, [0, 1, 0])));
        out.push((at(0, 1, z), terrane_core::block::oriented(b, [1, 0, 0])));
        out.push((at(3, 1, z), terrane_core::block::oriented(b, [0, 0, 1])));
    }
    out
}

/// The log lab's pictures: from the front-left, and close up on the placed-along-x and placed-along-z logs. `look`
/// gives the yaw and pitch from the eye to the target, as the carpentry lab does.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("log_lab_overview", [-9.0, 6.5, -12.0], [0.0, 1.5, 0.0]),
        look("log_lab_close", [-6.0, 3.0, -3.0], [0.0, 1.8, -1.0]),
    ]
}

/// Close poses of the axis strip, one per axis: `log_axis_x` looks at the trunk lying along x from its -x end, so its
/// end (rings) faces the camera; `log_axis_z` looks at the trunk lying along z from its -z end. Same convention as
/// `lab_views`.
pub fn axis_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let z = AXIS_STRIP_Z as f32 + 0.5;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    // Each camera stands clear of the lab's rows (they end at z 7), and looks at the centre of its block.
    vec![
        look("log_axis_x", [-8.0, 2.4, z], [-3.5, 1.5, z]),
        look("log_axis_z", [4.5, 2.4, z - 2.5], [4.5, 1.5, z]),
    ]
}

/// Natural logs lying sideways in the seed 7 world, each with a view that puts it in frame: two of the nearest found by
/// the search in this file's tests (`the_world_grows_logs_that_lie_sideways`), picked again on 12 Dec 2026 after the
/// graded valleys moved the land, on 18 Dec 2026 after the shore relief, and on 21 Dec 2026 after the climate bands. The coordinates are the world's own, and the test checks that each one still holds a
/// sideways log, so a change to generation says so.
pub const NATURAL_LOGS: [([i32; 3], [f32; 3]); 2] = [
    ([10, 56, 50], [4.0, 58.0, 56.0]),
    ([-61, 56, 0], [-67.0, 58.0, 6.0]),
];
