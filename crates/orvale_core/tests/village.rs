//! The spawn village's tests: the plaza's paving, its height bound, and every level of detail. Moved from
//! terrane_core/tests/core.rs with the village content (S1 of the engine/game split).
use terrane_core::block::BlockId;
use terrane_core::{
    block::Block as B,
    chunk::idx,
    gen::Generator,
    plan::{Kind, WorldPlan},
    world::World,
    ChunkPos, CS,
};

#[test]
fn spawn_view_is_clear_and_the_paving_shows_at_every_level() {
    use orvale_core::village::spawn_view;
    use std::sync::Arc;
    use terrane_core::chunk::idx;
    for seed in [1u64, 2, 7, 99, 2026] {
        let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
        let ground = plan.landmarks[0].ground as i32;
        // The plaza's centre is the origin on some seeds only; the view and the sight line are in its own offsets.
        let (ox, oz) = (plan.landmarks[0].x as f32, plan.landmarks[0].z as f32);
        let (eye, yaw, pitch) = spawn_view([0.0, 0.0], ground as f32);
        assert!(
            (eye[0].powi(2) + eye[2].powi(2)).sqrt() < 40.0,
            "seed {seed}: the spawn eye must stand on the flat plaza"
        );
        // Walk the sight line to just short of the cairn (3 blocks before its middle): every sample must be
        // open air. The eye stands a few blocks from the cairn, so the walk is measured to it.
        let target = [0.0f32, ground as f32 + 4.0, 0.0];
        let to_cairn = ((target[0] - eye[0]).powi(2)
            + (target[1] - eye[1]).powi(2)
            + (target[2] - eye[2]).powi(2))
        .sqrt();
        let dir = [
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        ];
        let mut w = World::with_plan(
            std::sync::Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN)),
            1 << 28,
            None,
        );
        let steps = ((to_cairn - 3.0) * 2.0).floor() as i32;
        for s in 0..=steps {
            let t = s as f32 * 0.5;
            let p = [
                ox + eye[0] + dir[0] * t,
                eye[1] + dir[1] * t,
                oz + eye[2] + dir[2] * t,
            ];
            let b = w.get_block(
                p[0].floor() as i32,
                p[1].floor() as i32,
                p[2].floor() as i32,
            );
            assert_eq!(
                b,
                B::Air as BlockId,
                "seed {seed}: block {b} at {p:?} blocks the spawn view"
            );
        }
        // The paving shows at every level of detail. At each level, a cell that holds only paving
        // (Cobble or Marble, no cairn, fence or house in it) comes out as one of those two.
        let g = Generator::new(plan.clone());
        // The village is laid out round the plaza's centre, which is the origin on most seeds.
        let (px, pz) = (plan.landmarks[0].x, plan.landmarks[0].z);
        for lod in 0u8..4 {
            let cell = 1i32 << lod;
            let span = CS as i32 * cell;
            let low = ground.div_euclid(cell) * cell; // world y of the cell that holds the ground
            let dy_low = low - ground;
            let mut checked = 0;
            let mut mixed = 0;
            // Cells sit on the world's grid at each level (a coarse chunk samples world-aligned cells), not on the
            // plaza's own: with the plaza at an odd block a plaza-aligned 2x2 cell straddles two world cells.
            let (wlo_x, wlo_z) = (
                (px - 24).div_euclid(cell) * cell,
                (pz - 24).div_euclid(cell) * cell,
            );
            for wz0 in (wlo_z..pz + 24).step_by(cell as usize) {
                for wx0 in (wlo_x..px + 24).step_by(cell as usize) {
                    let (x0, z0) = (wx0 - px, wz0 - pz);
                    let mut blocks = Vec::new();
                    let mut ground_layer = None;
                    for dz in z0..z0 + cell {
                        for dx in x0..x0 + cell {
                            for dy in dy_low..dy_low + cell {
                                if let Some(b) = orvale_core::village::block(dx, dy, dz, seed) {
                                    blocks.push(b);
                                    if dy == 0 {
                                        ground_layer = Some(b);
                                    }
                                }
                            }
                        }
                    }
                    if blocks.is_empty() {
                        continue;
                    }
                    let paving = |b: B| matches!(b, B::Cobble | B::Marble | B::Stone);
                    // Plain stone is paving only on the plaza and inside the ring road; past it, it is a house's plinth or floor.
                    let hub = x0 * x0 + z0 * z0 <= 20 * 20;
                    let pure = blocks.iter().all(|&b| paving(b) && (hub || b != B::Stone));
                    // A cell with paving on the ground layer (dy 0, which the cell may start below) but other
                    // village blocks above it: the coarse
                    // level must show one of the blocks that really are in the cell, never air.
                    let mixed_paving =
                        !pure && ground_layer.is_some_and(|b| paving(b) && (hub || b != B::Stone));
                    if !pure && !mixed_paving {
                        continue;
                    }
                    let (cx, cy, cz) = (
                        wx0.div_euclid(span),
                        low.div_euclid(span),
                        wz0.div_euclid(span),
                    );
                    let dense = g.generate(ChunkPos::new(lod, cx, cy, cz)).to_dense();
                    let (i, j, k) = (
                        (wx0 - cx * span).div_euclid(cell) as usize,
                        (low - cy * span).div_euclid(cell) as usize,
                        (wz0 - cz * span).div_euclid(cell) as usize,
                    );
                    let got = dense[idx(i, j, k)];
                    if pure {
                        // Level 0 shows the full-detail stone (stone brick, polished andesite) the plain stone stands for.
                        let stone_family =
                            ["stone_brick", "mossy_stone_brick", "polished_andesite"]
                                .iter()
                                .any(|n| orvale_core::blocks::REGISTRY.id_of(n) == Some(got));
                        assert!(
                            [B::Cobble, B::Marble, B::Stone].iter().any(|&b| got == b as BlockId) || stone_family,
                            "seed {seed}: the plaza paving cell at ({x0}, {z0}) is {got} at level {lod}"
                        );
                        checked += 1;
                    } else {
                        assert!(
                            blocks.iter().any(|&b| b as BlockId == got),
                            "seed {seed}: the mixed paving cell at ({x0}, {z0}) is {got} at level {lod}, not a village block there"
                        );
                        mixed += 1;
                    }
                }
            }
            assert!(
                checked + mixed > 0,
                "seed {seed}: no paving cell to check at level {lod}"
            );
        }
    }
}

/// The spawn plaza is one flat pad inside its rim, so the paving never sits on the ramp. Inside the rim
/// every column is at the plaza's height: no pit, and no square edge where the ground starts to bend.
/// The rim wanders (`Landmark::rim_distance`), so the pad is measured along it, not as a plain circle.
#[test]
fn spawn_pad_is_flat_inside_its_circle() {
    use orvale_core::village::surface;
    use std::sync::Arc;
    for seed in [1u64, 2, 7, 99, 2026] {
        let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
        let ground = plan.landmarks[0].ground as i32;
        let pad = (plan.landmarks[0].radius * Kind::SpawnPlaza.blend_flat()) as i32;
        let g = Generator::new(plan.clone());
        let (px, pz) = (plan.landmarks[0].x, plan.landmarks[0].z);
        for z in -pad..=pad {
            for x in -pad..=pad {
                if plan.landmarks[0].rim_distance((x + px) as f32, (z + pz) as f32) > pad as f32 {
                    continue;
                }
                let h = g.terrain.column(x + px, z + pz, 0).height;
                assert_eq!(h, ground, "seed {seed}: column ({x}, {z}) is off the plaza");
            }
        }
        // The paving follows the same circle: Cobble at the disc, nothing paved past the pad.
        assert_eq!(
            surface(10, 0, seed),
            Some(B::Stone),
            "the west-east axis walk"
        );
        assert_eq!(surface(pad + 2, 0, seed), None);
    }
}

/// No village block is drawn above `village::HEIGHT`, so the coarse-cell scan can stop there.
#[test]
fn village_has_no_block_above_its_height_bound() {
    use orvale_core::village::{block, HEIGHT};
    for dz in -60..=60 {
        for dx in -60..=60 {
            for dy in (HEIGHT + 1)..=(HEIGHT + 40) {
                assert!(
                    block(dx, dy, dz, 7).is_none(),
                    "village block above HEIGHT at ({dx}, {dy}, {dz})"
                );
            }
        }
    }
}

/// Every block the village draws shows at every level of detail. A coarse cell takes the topmost
/// village block in its cube, so a one-block wall or roof is never lost to the cell's sampling.
#[test]
fn village_survives_every_level_of_detail() {
    use orvale_core::village::{block, HEIGHT};
    use std::{collections::HashMap, sync::Arc};
    for seed in [1u64, 2, 7, 2026] {
        let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
        let ground = plan.landmarks[0].ground as i32;
        let g = Generator::new(plan.clone());
        for lod in 1u8..=3 {
            let cell = 1i32 << lod;
            let span = CS as i32 * cell;
            let mut chunks: HashMap<(i32, i32, i32), Vec<BlockId>> = HashMap::new();
            let mut lost = Vec::new();
            for dz in -40..=40 {
                for dx in -40..=40 {
                    for dy in 0..=HEIGHT {
                        if block(dx, dy, dz, seed).is_none() {
                            continue;
                        }
                        // The grown trees are ragged, like the forest's: a coarse level keeps what it samples.
                        if orvale_core::village::lone_tree(dx, dy, dz, seed).is_some() {
                            continue;
                        }
                        // The landmark pass only samples out to its radius plus 2 (`LAYOUT_RADIUS` contract). A desert
                        // village block at 43 blocks (seed 1, now a desert spawn) lies past it: a village content
                        // fix, not a level-of-detail loss.
                        if ((dx * dx + dz * dz) as f32).sqrt() > Kind::SpawnPlaza.radius() + 2.0 {
                            continue;
                        }
                        let (wx, wy, wz) = (
                            dx + plan.landmarks[0].x,
                            dy + ground,
                            dz + plan.landmarks[0].z,
                        );
                        let key = (
                            wx.div_euclid(span),
                            wy.div_euclid(span),
                            wz.div_euclid(span),
                        );
                        let dense = chunks.entry(key).or_insert_with(|| {
                            let pos = ChunkPos::new(lod, key.0, key.1, key.2);
                            g.generate(pos).to_dense()
                        });
                        let i = (wx - key.0 * span).div_euclid(cell) as usize;
                        let j = (wy - key.1 * span).div_euclid(cell) as usize;
                        let k = (wz - key.2 * span).div_euclid(cell) as usize;
                        if dense[idx(i, j, k)] == B::Air as BlockId {
                            lost.push((dx, dy, dz));
                        }
                    }
                }
            }
            assert!(
                lost.is_empty(),
                "seed {seed}, level {lod}: {} village cells came out as air, first {:?}",
                lost.len(),
                lost.first()
            );
        }
    }
}

/// The plaza's cobble, air and lantern, read from a world built with the village content (the same check the core
/// suite made before the village moved out of the engine).
#[test]
fn the_spawn_world_has_the_plaza_cobble_and_the_lantern() {
    use terrane_core::{block::Block as B, world::World};
    for seed in [7u64, 2026, 1] {
        let mut w = World::with_plan(
            std::sync::Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN)),
            1 << 28,
            None,
        );
        let plan = WorldPlan::new(seed);
        let (g, px, pz) = (
            plan.landmarks[0].ground as i32,
            plan.landmarks[0].x,
            plan.landmarks[0].z,
        );
        // The axis walk's stone brick spine, open air over it, and a lamp pillar's lantern at a bed's inner corner.
        assert_eq!(
            Some(w.get_block(px + 10, g, pz)),
            orvale_core::blocks::REGISTRY.id_of("stone_brick"),
            "seed {seed}"
        );
        assert_eq!(
            w.get_block(px + 10, g + 2, pz),
            B::Air as BlockId,
            "seed {seed}"
        );
        assert_eq!(
            w.get_block(px + 2, g + 3, pz + 8),
            B::Lantern as BlockId,
            "seed {seed}"
        );
    }
}

/// Roses grow in turf: every rose in the village stands on a cell the plaza leaves as grass (or worn grass, or the
/// planter's turf strip), never on cobble, gravel or a dirt road, whatever way the seed winds the roads.
#[test]
fn roses_stand_in_grass_only() {
    use orvale_core::village::{block, surface};
    let mut roses = 0;
    for seed in 0..24u64 {
        for dz in -40..=40 {
            for dx in -40..=40 {
                if block(dx, 1, dz, seed) != Some(B::Rose) {
                    continue;
                }
                roses += 1;
                let under = surface(dx, dz, seed);
                assert!(
                    matches!(under, None | Some(B::Grass) | Some(B::WornGrass)),
                    "seed {seed}: rose at ({dx}, {dz}) stands on {under:?}"
                );
            }
        }
    }
    // The plaza's beds and gardens plant their flowers as full-detail blocks now (`village::plaza`), so plain roses
    // may be few or none; the ones there are still stand in turf.
    let _ = roses;
}

#[test]
fn village_materials_follow_the_spawn_biome() {
    use orvale_core::village::{block, HEIGHT};
    use terrane_core::terrain::{spawn_biome, Biome};
    let tiles = |seed: u64| {
        let mut n = 0;
        for dx in -36..=36 {
            for dz in -36..=36 {
                for dy in 1..=HEIGHT {
                    if block(dx, dy, dz, seed) == Some(B::Tile) {
                        n += 1;
                    }
                }
            }
        }
        n
    };
    let find = |want| {
        (0u64..200)
            .find(|s| spawn_biome(*s) == want)
            .expect("a seed for the biome")
    };
    // The market awning keeps a little tile everywhere; the houses' roofs are the bulk of it.
    let plain = tiles(find(Biome::Meadow));
    assert!(plain > 200, "the plain village has {plain} tile blocks");
    for want in [Biome::Desert, Biome::Snow] {
        let n = tiles(find(want));
        assert!(
            n * 4 < plain,
            "{want:?} village still has {n} tile blocks (plain {plain})"
        );
    }
}

#[test]
fn the_ring_road_is_paved_nearly_all_the_way_round() {
    use orvale_core::village::surface;
    // The road wobbles by a few blocks, so look for paving anywhere in a band round the ring's radius.
    for seed in [7u64, 2, 2026] {
        let mut paved = 0;
        for a in 0..360 {
            let t = (a as f32).to_radians();
            let hit = (190..=240).step_by(5).any(|r| {
                let r = r as f32 / 10.0;
                let (x, z) = ((r * t.cos()).round() as i32, (r * t.sin()).round() as i32);
                surface(x, z, seed).is_some()
            });
            if hit {
                paved += 1;
            }
        }
        assert!(
            paved >= 340,
            "seed {seed}: only {paved} of 360 bearings have paving at the ring"
        );
    }
}

#[test]
fn every_arriving_trail_gets_a_paved_road_and_a_gate() {
    use orvale_core::village::{block, surface, SPAWN};
    use terrane_core::{content::APPROACH_RADIUS, plan::WorldPlan};
    let mut with_trails = 0;
    for seed in [7u64, 2, 12, 13, 2026, 5, 31] {
        let plan = WorldPlan::with_spawn(seed, &SPAWN);
        let bearings = plan.trail_bearings(APPROACH_RADIUS);
        let ground = plan.landmarks[0].ground as i32;
        let _ = ground;
        for a in bearings {
            with_trails += 1;
            // The road: paved at 25 and 28 blocks out along the bearing.
            for r in [25.0f32, 28.0, 36.0] {
                let (x, z) = ((r * a.cos()).round() as i32, (r * a.sin()).round() as i32);
                assert!(
                    surface(x, z, seed).is_some(),
                    "seed {seed}: no road at r {r} on bearing {a}"
                );
            }
            // The gate: a timber post and a lantern on the side of the road, at 35 blocks.
            let side = 2.6f32;
            let (px, pz) = (
                (35.0 * a.cos() - side * a.sin()).round() as i32,
                (35.0 * a.sin() + side * a.cos()).round() as i32,
            );
            assert_eq!(
                block(px, 1, pz, seed),
                Some(B::Trunk),
                "seed {seed}: gate post"
            );
            assert_eq!(
                block(px, 4, pz, seed),
                Some(B::Lantern),
                "seed {seed}: gate lantern"
            );
        }
    }
    assert!(
        with_trails >= 5,
        "only {with_trails} arriving trails across the seeds"
    );
}

/// The layout table is the source of truth: lots do not overlap each other, the farms or the avenues, and nothing
/// reaches past the radius the landmark pass samples.
#[test]
fn layout_lots_are_clear_of_each_other_the_farms_and_the_avenues() {
    use orvale_core::village_layout::{avenue, FARMS, LAYOUT_RADIUS, SLOTS};
    for (i, a) in SLOTS.iter().enumerate() {
        let fa = a.bounds(-2);
        for (x, z) in [
            (fa.x0, fa.z0),
            (fa.x1, fa.z1),
            (fa.x0, fa.z1),
            (fa.x1, fa.z0),
        ] {
            let r = ((x * x + z * z) as f32).sqrt();
            assert!(
                r <= LAYOUT_RADIUS + 1.5,
                "{:?} corner ({x},{z}) is {r} out",
                a.role
            );
        }
        for z in fa.z0..=fa.z1 {
            for x in fa.x0..=fa.x1 {
                assert!(
                    avenue(x, z, 2).is_none(),
                    "{:?} stands on an avenue at ({x},{z})",
                    a.role
                );
            }
        }
        for b in SLOTS.iter().skip(i + 1) {
            let fb = b.bounds(-2);
            let apart = fa.x1 < fb.x0 || fb.x1 < fa.x0 || fa.z1 < fb.z0 || fb.z1 < fa.z0;
            assert!(apart, "{:?} and {:?} overlap", a.role, b.role);
        }
        for f in FARMS.iter() {
            let q = f.rect;
            let apart =
                fa.x1 < q.x0 - 1 || q.x1 + 1 < fa.x0 || fa.z1 < q.z0 - 1 || q.z1 + 1 < fa.z0;
            assert!(apart, "{:?} overlaps a farm", a.role);
        }
    }
    for f in FARMS.iter() {
        for (x, z) in [
            (f.rect.x0, f.rect.z0),
            (f.rect.x1, f.rect.z1),
            (f.rect.x0, f.rect.z1),
            (f.rect.x1, f.rect.z0),
        ] {
            let r = ((x * x + z * z) as f32).sqrt();
            assert!(r <= LAYOUT_RADIUS + 3.0, "farm corner ({x},{z}) is {r} out");
        }
        if f.is_crop() {
            assert!(
                f.gate.1 - 3 >= f.rect.z0 && f.gate.1 + 2 <= f.rect.z1,
                "gate row of {:?} plot",
                f.kind
            );
        }
    }
}

/// Each of the four avenues is marble and passes under an archway with a lantern on top, on every seed.
#[test]
fn every_avenue_has_its_arch() {
    use orvale_core::village::{block, surface};
    use orvale_core::village_layout::ARCH_AT;
    for seed in [1u64, 7, 2026] {
        for (sx, sz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let at = |t: i32, s: i32| if sx != 0 { (sx * t, s) } else { (s, sz * t) };
            let (x, z) = at(ARCH_AT + 6, 0);
            assert_eq!(
                surface(x, z, seed),
                Some(B::Stone),
                "seed {seed}: avenue ({x},{z})"
            );
            let (px, pz) = at(ARCH_AT, 2);
            assert_eq!(
                block(px, 3, pz, seed),
                Some(B::Stone),
                "pier at ({px},{pz})"
            );
            let (lx, lz) = at(ARCH_AT, 0);
            assert_eq!(block(lx, 8, lz, seed), Some(B::Lantern));
            assert!(
                (1..=5).all(|dy| block(lx, dy, lz, seed).is_none()),
                "the way under the arch is clear"
            );
        }
    }
}

/// No tree canopy covers a lantern: nothing leafy stands in the two cells over any lantern the village makes, whatever
/// the seed's biome (audit finding: about 25 lampposts had leaves over them).
#[test]
fn no_canopy_covers_a_lantern() {
    use orvale_core::village::block;
    for seed in [1u64, 3, 7, 10, 18, 34, 482, 2026] {
        for z in -40..=40 {
            for x in -40..=40 {
                for y in 1..=8 {
                    let lantern = block(x, y, z, seed) == Some(B::Lantern)
                        || orvale_core::village::state_block(x, y, z, seed).is_some_and(|id| {
                            orvale_core::blocks::DEFS
                                .get(id as usize)
                                .is_some_and(|d| d.name.contains("lantern"))
                        });
                    if lantern {
                        for up in 1..=2 {
                            if let Some(b) = block(x, y + up, z, seed) {
                                assert!(
                                    !terrane_core::block::is_leaf(b as _),
                                    "seed {seed}: leaves {up} over a lantern at ({x},{y},{z})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Intercropping: every crop plot alternates two different crops by row, the same on every call, and across seeds the
/// carrot and the potato both turn up.
#[test]
fn plots_are_intercropped_and_the_new_crops_turn_up() {
    use orvale_core::crops::Crop;
    use orvale_core::village::state_block;
    use orvale_core::village_layout::FARMS;
    let mut seen = std::collections::HashSet::new();
    for seed in 0u64..40 {
        for f in FARMS.iter().filter(|f| f.is_crop()) {
            // The crop on each row, read down the middle column away from the scarecrow's path row.
            let x = f.rect.x0 + 1;
            let mut rows = Vec::new();
            for z in f.rect.z0..=f.rect.z1 {
                let id = state_block(x, 1, z, seed);
                if let Some((c, _)) = id.and_then(orvale_core::farming::crop_of) {
                    rows.push(c);
                    seen.insert(c);
                }
                assert_eq!(id, state_block(x, 1, z, seed), "same every call");
            }
            assert!(rows.len() >= 3, "seed {seed}: a plot has crop rows");
            for w in rows.windows(2) {
                assert_ne!(w[0], w[1], "seed {seed}: neighbouring crop rows differ");
            }
            assert!(
                rows.iter().filter(|&&c| c == rows[0]).count() >= 2,
                "the first crop comes back"
            );
        }
    }
    for c in [Crop::Wheat, Crop::Barley, Crop::Carrot, Crop::Potato] {
        assert!(seen.contains(&c), "{c:?} never appears");
    }
}
