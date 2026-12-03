use terrane_core::{
    block::Block as B,
    chunk::{idx, Chunk},
    gen::Generator,
    lod,
    mesh::{mesh_padded, pidx, P},
    plan::{Kind, WorldPlan},
    region::{decode, encode, RegionStore},
    tree::{grow, Tree, MAX_HEIGHT, MAX_REACH, SPECIES},
    world::World,
    ChunkPos, CS, CS3,
};

#[test]
fn palette_chunk_round_trips() {
    let dense: Vec<u8> = (0..CS3).map(|i| ((i * 7 + i / 1000) % 11) as u8).collect();
    let c = Chunk::from_dense(&dense);
    assert_eq!(c.to_dense(), dense);
    assert_eq!(c.bits, 4);
    let mut u = Chunk::uniform(0);
    assert!(u.bytes() < 8);
    u.set(5, 3);
    assert_eq!(u.get(5), 3);
    assert_eq!(u.get(6), 0);
    assert_eq!(u.bits, 1);
    for b in 0..40u8 {
        u.set(b as usize * 3, b);
    }
    for b in 0..40u8 {
        assert_eq!(u.get(b as usize * 3), b);
    }
    assert_eq!(decode(&encode(&c)).unwrap(), c);
}
#[test]
fn mesher_merges_faces() {
    let mut p = vec![0u8; P * P * P];
    p[pidx(5, 5, 5)] = 1;
    let m = mesh_padded(&p);
    assert_eq!((m.quads.len(), m.faces), (6, 6));
    for y in 1..=CS {
        for z in 1..=CS {
            for x in 1..=CS {
                p[pidx(x, y, z)] = 2;
            }
        }
    }
    let m = mesh_padded(&p);
    assert_eq!(m.quads.len(), 6);
    assert_eq!(m.faces, 6 * 32 * 32);
}
#[test]
fn generation_is_deterministic_and_order_free() {
    let (mut a, mut b) = (World::new(42, 1 << 28, None), World::new(42, 1 << 28, None));
    let ps: Vec<ChunkPos> = (0..4)
        .flat_map(|x| (0..4).map(move |y| ChunkPos::new(0, x, y, 1)))
        .collect();
    for p in &ps {
        a.chunk(*p);
    }
    for p in ps.iter().rev() {
        b.chunk(*p);
    }
    for p in &ps {
        assert_eq!(a.chunk(*p).clone(), b.chunk(*p).clone());
    }
    assert_ne!(
        World::new(43, 1 << 28, None)
            .chunk(ChunkPos::new(0, 0, 1, 0))
            .clone(),
        a.chunk(ChunkPos::new(0, 0, 1, 0)).clone()
    );
}
#[test]
fn spawn_is_a_plaza_and_every_landmark_is_unique() {
    for seed in [1u64, 7, 99, 2026] {
        let plan = WorldPlan::new(seed);
        assert_eq!(plan.landmarks[0].kind, Kind::SpawnPlaza);
        assert_eq!(plan.landmarks.len(), 8);
        for (i, a) in plan.landmarks.iter().enumerate() {
            for b in &plan.landmarks[i + 1..] {
                assert_ne!(a.kind, b.kind);
                assert!(
                    (((a.x - b.x) as f32).powi(2) + ((a.z - b.z) as f32).powi(2)).sqrt() > 200.0,
                    "seed {seed}: landmarks too close"
                );
            }
        }
        let mut w = World::new(seed, 1 << 28, None);
        let g = plan.landmarks[0].ground as i32;
        assert_eq!(w.get_block(10, g, 3), B::Cobble as u8, "seed {seed}");
        assert_eq!(w.get_block(10, g + 2, 3), B::Air as u8);
        assert_eq!(w.get_block(0, g + 10, 0), B::Lantern as u8);
    }
}
#[test]
fn lod_rings_nest_without_overlap_or_gaps() {
    let cam = (1234, 70, -987);
    let mut hold = lod::Hold::default();
    let sel = hold.select(cam, 6, 4);
    let bounds = hold.bounds(6);
    // Sample points: each must be covered by at least one selected chunk, and the crossfade must draw
    // exactly one of the chunks that cover it, for every threshold. Only the band where two rings meet
    // is covered twice; `lod::keep` decides which copy shows.
    for &(x, z) in &[
        (1234, -987),
        (1300, -900),
        (1700, -987),
        (2400, -300),
        (-200, -2500),
        (2700, 400),
    ] {
        for t in [0.05f32, 0.5, 0.95] {
            let p = [x as f32, 70.0, z as f32];
            let (mut covering, mut drawn) = (0, 0);
            for c in sel.iter().filter(|c| {
                let (ox, oy, oz) = c.origin();
                let s = CS as i32 * c.cell();
                x >= ox && x < ox + s && z >= oz && z < oz + s && 70 >= oy && 70 < oy + s
            }) {
                covering += 1;
                if lod::keep(&bounds, c.lod as usize, p, t) {
                    drawn += 1;
                }
            }
            assert!(covering >= 1, "point {x},{z} is not covered");
            assert_eq!(drawn, 1, "point {x},{z} t {t} drawn {drawn} times");
        }
    }
    assert!(sel.iter().filter(|p| p.lod == 0).count() > 300);
}
#[test]
fn edits_survive_eviction_and_restart() {
    let dir = std::env::temp_dir().join(format!("terrane_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut w = World::new(5, 60_000, Some(RegionStore::open(&dir).unwrap()));
    let g = w.plan.landmarks[0].ground as i32;
    w.set_block(3, g + 20, 4, B::Marble as u8);
    for x in 0..12 {
        for y in 0..8 {
            w.chunk(ChunkPos::new(0, x, y, 9));
        }
    } // push the edited chunk out of memory
    assert!(
        w.stats.evicted > 0 && w.memory() <= w.budget,
        "evicted {} memory {} budget {}",
        w.stats.evicted,
        w.memory(),
        w.budget
    );
    assert_eq!(w.get_block(3, g + 20, 4), B::Marble as u8);
    w.set_block(-70, g + 30, 80, B::Lantern as u8);
    assert!(w.flush().unwrap() > 0);
    drop(w);
    let mut w2 = World::new(5, 1 << 26, Some(RegionStore::open(&dir).unwrap()));
    assert_eq!(w2.get_block(3, g + 20, 4), B::Marble as u8);
    assert_eq!(w2.get_block(-70, g + 30, 80), B::Lantern as u8);
    assert_eq!(w2.stats.loaded, 2);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = idx(0, 0, 0);
}
#[test]
fn cheap_exits_never_change_a_chunk() {
    use std::sync::Arc;
    use terrane_core::{gen::Generator, plan::WorldPlan};
    for seed in [1u64, 7, 99] {
        let g = Generator::new(Arc::new(WorldPlan::new(seed)));
        for lod in 0..2u8 {
            for x in -8..8 {
                for z in -8..8 {
                    for y in 0..6 {
                        let p = ChunkPos::new(lod, x, y, z);
                        assert_eq!(
                            g.generate(p),
                            g.generate_exact(p),
                            "seed {seed} chunk {p:?}"
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn seam_walls_appear_only_where_levels_meet() {
    use std::collections::HashSet;
    let sel = lod::select((1234, 70, -987), 6, 4);
    let set: HashSet<ChunkPos> = sel.iter().copied().collect();
    for p in &sel {
        let open = lod::open_faces(&set, *p);
        let o = [p.origin().0, p.origin().1, p.origin().2];
        let s = CS as i32 * p.cell();
        for (f, &is_open) in open.iter().enumerate() {
            let (axis, step) = (f / 2, if f % 2 == 0 { -1 } else { 1 });
            // Probe the first block just across this face, at the middle of the face.
            let mut q = [o[0] + s / 2, o[1] + s / 2, o[2] + s / 2];
            q[axis] = if step > 0 { o[axis] + s } else { o[axis] - 1 };
            if axis == 1 && step < 0 && o[1] == 0 {
                assert!(!is_open, "world floor must stay closed");
                continue;
            }
            // Rings overlap in a band, so look for a same-level chunk across the face specifically.
            let across: Vec<&ChunkPos> = sel
                .iter()
                .filter(|c| {
                    let (x, y, z) = c.origin();
                    let t = CS as i32 * c.cell();
                    q[0] >= x
                        && q[0] < x + t
                        && q[1] >= y
                        && q[1] < y + t
                        && q[2] >= z
                        && q[2] < z + t
                })
                .collect();
            let same_level = across.iter().any(|c| c.lod == p.lod);
            assert_eq!(
                is_open, !same_level,
                "chunk {p:?} face {f}: neighbour {across:?}"
            );
        }
    }
}
#[test]
fn open_walls_only_add_faces() {
    let mut w = World::new(7, 1 << 28, None);
    let p = ChunkPos::new(1, 0, 0, 0);
    let closed = w.mesh_seams(p, [false; 6]).faces;
    let open = w.mesh_seams(p, [true; 6]).faces;
    assert!(open >= closed, "walls removed faces: {open} < {closed}");
    assert_eq!(w.mesh(p).faces, closed);
}
#[test]
fn every_species_grows_within_its_reach_and_is_stable() {
    let wood = [B::Trunk as u8, B::Birch as u8];
    for (n, &species) in SPECIES.iter().enumerate() {
        let t = Tree {
            species,
            x: 100 + n as i32,
            base: 50,
            z: -40,
            biome: terrane_core::terrain::Biome::Forest,
            snowy: false,
            seed: 9,
        };
        let (mut a, mut b) = (Vec::new(), Vec::new());
        grow(&t, &mut |x, y, z, blk| a.push((x, y, z, blk as u8)));
        grow(&t, &mut |x, y, z, blk| b.push((x, y, z, blk as u8)));
        assert_eq!(a, b, "{species:?} is not stable");
        let wood_count = a.iter().filter(|v| wood.contains(&v.3)).count();
        assert!(wood_count >= 4, "{species:?} has no trunk");
        assert!(a.len() - wood_count > 15, "{species:?} has too few leaves");
        for &(x, y, z, _) in &a {
            assert!(
                (x - t.x).abs() <= MAX_REACH && (z - t.z).abs() <= MAX_REACH,
                "{species:?} reaches too far"
            );
            assert!(
                y > t.base && y <= t.base + MAX_HEIGHT,
                "{species:?} height {}",
                y - t.base
            );
        }
    }
}
#[test]
fn far_levels_draw_the_near_canopy() {
    use std::{collections::HashMap, sync::Arc};
    let g = Generator::new(Arc::new(WorldPlan::new(7)));
    let leaves = [
        B::Leaf,
        B::LightLeaf,
        B::PineLeaf,
        B::ForestLight,
        B::OliveLight,
        B::PineLight,
        B::LeafMeadow,
        B::LeafForest,
        B::LeafForestLight,
        B::LeafOlive,
        B::LeafOliveLight,
        B::LeafPine,
        B::LeafPineLight,
    ];
    let mut far: HashMap<ChunkPos, Vec<u8>> = HashMap::new();
    let mut tested = 0;
    for cx in -6..6 {
        for cz in -6..6 {
            for cy in 0..6 {
                let p0 = ChunkPos::new(0, cx, cy, cz);
                let near = g.generate(p0).to_dense();
                let (ox, oy, oz) = p0.origin();
                for k in 0..CS {
                    for j in 0..CS {
                        for i in 0..CS {
                            let b = near[idx(i, j, k)];
                            if !leaves.iter().any(|l| *l as u8 == b) {
                                continue;
                            }
                            let (wx, wy, wz) = (ox + i as i32, oy + j as i32, oz + k as i32);
                            let p1 = ChunkPos::new(
                                1,
                                wx.div_euclid(64),
                                wy.div_euclid(64),
                                wz.div_euclid(64),
                            );
                            let dense = far.entry(p1).or_insert_with(|| g.generate(p1).to_dense());
                            let (ox1, oy1, oz1) = p1.origin();
                            let c = dense[idx(
                                ((wx - ox1) / 2) as usize,
                                ((wy - oy1) / 2) as usize,
                                ((wz - oz1) / 2) as usize,
                            )];
                            assert_ne!(
                                c,
                                B::Air as u8,
                                "near leaf at {wx},{wy},{wz} is missing from the far level"
                            );
                            tested += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(tested > 500, "only {tested} leaves tested");
}

#[test]
fn spawn_view_is_clear_and_the_paving_shows_at_every_level() {
    use std::sync::Arc;
    use terrane_core::{chunk::idx, village::spawn_view};
    for seed in [1u64, 2, 7, 99, 2026] {
        let plan = Arc::new(WorldPlan::new(seed));
        let ground = plan.landmarks[0].ground as i32;
        let (eye, yaw, pitch) = spawn_view(ground as f32);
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
        let mut w = World::new(seed, 1 << 28, None);
        let steps = ((to_cairn - 3.0) * 2.0).floor() as i32;
        for s in 0..=steps {
            let t = s as f32 * 0.5;
            let p = [
                eye[0] + dir[0] * t,
                eye[1] + dir[1] * t,
                eye[2] + dir[2] * t,
            ];
            let b = w.get_block(
                p[0].floor() as i32,
                p[1].floor() as i32,
                p[2].floor() as i32,
            );
            assert_eq!(
                b,
                B::Air as u8,
                "seed {seed}: block {b} at {p:?} blocks the spawn view"
            );
        }
        // The paving shows at every level of detail. At each level, a cell that holds only paving
        // (Cobble or Marble, no cairn, fence or house in it) comes out as one of those two.
        let g = Generator::new(plan.clone());
        for lod in 0u8..4 {
            let cell = 1i32 << lod;
            let span = CS as i32 * cell;
            let low = ground.div_euclid(cell) * cell; // world y of the cell that holds the ground
            let dy_low = low - ground;
            let mut checked = 0;
            for z0 in (-24..24).step_by(cell as usize) {
                for x0 in (-24..24).step_by(cell as usize) {
                    let mut blocks = Vec::new();
                    for dz in z0..z0 + cell {
                        for dx in x0..x0 + cell {
                            for dy in dy_low..dy_low + cell {
                                if let Some(b) = terrane_core::village::block(dx, dy, dz, seed) {
                                    blocks.push(b);
                                }
                            }
                        }
                    }
                    if blocks.is_empty() || blocks.iter().any(|&b| b != B::Cobble && b != B::Marble)
                    {
                        continue;
                    }
                    let (cx, cy, cz) = (
                        x0.div_euclid(span),
                        low.div_euclid(span),
                        z0.div_euclid(span),
                    );
                    let dense = g.generate(ChunkPos::new(lod, cx, cy, cz)).to_dense();
                    let (i, j, k) = (
                        (x0 - cx * span).div_euclid(cell) as usize,
                        (low - cy * span).div_euclid(cell) as usize,
                        (z0 - cz * span).div_euclid(cell) as usize,
                    );
                    let got = dense[idx(i, j, k)];
                    assert!(
                        got == B::Cobble as u8 || got == B::Marble as u8,
                        "seed {seed}: the plaza paving cell at ({x0}, {z0}) is {got} at level {lod}"
                    );
                    checked += 1;
                }
            }
            assert!(
                checked > 0,
                "seed {seed}: no paving-only cell to check at level {lod}"
            );
        }
    }
}

/// The spawn plaza is one flat pad, a circle, so the paving never sits on the ramp. Inside it every
/// column is at the plaza's height: no pit, and no square edge where the ground starts to bend.
#[test]
fn spawn_pad_is_flat_inside_its_circle() {
    use std::sync::Arc;
    use terrane_core::village::surface;
    for seed in [1u64, 2, 7, 99, 2026] {
        let plan = Arc::new(WorldPlan::new(seed));
        let ground = plan.landmarks[0].ground as i32;
        let pad = (plan.landmarks[0].radius * Kind::SpawnPlaza.blend_flat()) as i32;
        let g = Generator::new(plan.clone());
        for z in -pad..=pad {
            for x in -pad..=pad {
                if x * x + z * z > pad * pad {
                    continue;
                }
                let h = g.terrain.column(x, z, 0).height;
                assert_eq!(h, ground, "seed {seed}: column ({x}, {z}) is off the plaza");
            }
        }
        // The paving follows the same circle: Cobble at the disc, nothing paved past the pad.
        assert_eq!(surface(0, 0, seed), Some(B::Cobble));
        assert_eq!(surface(pad + 2, 0, seed), None);
    }
}

/// No village block is drawn above `village::HEIGHT`, so the coarse-cell scan can stop there.
#[test]
fn village_has_no_block_above_its_height_bound() {
    use terrane_core::village::{block, HEIGHT};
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
    use std::{collections::HashMap, sync::Arc};
    use terrane_core::village::{block, HEIGHT};
    for seed in [1u64, 2, 7, 2026] {
        let plan = Arc::new(WorldPlan::new(seed));
        let ground = plan.landmarks[0].ground as i32;
        let g = Generator::new(plan.clone());
        for lod in 1u8..=3 {
            let cell = 1i32 << lod;
            let span = CS as i32 * cell;
            let mut chunks: HashMap<(i32, i32, i32), Vec<u8>> = HashMap::new();
            let mut lost = Vec::new();
            for dz in -40..=40 {
                for dx in -40..=40 {
                    for dy in 0..=HEIGHT {
                        if block(dx, dy, dz, seed).is_none() {
                            continue;
                        }
                        let (wx, wy, wz) = (dx, dy + ground, dz);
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
                        if dense[idx(i, j, k)] == B::Air as u8 {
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
#[test]
fn grass_color_changes_gently_across_biome_borders() {
    use std::{collections::HashSet, sync::Arc};
    let g = Generator::new(Arc::new(WorldPlan::new(7)));
    let mut colors = HashSet::new();
    let mut worst = 0i32;
    for cz in -6..6 {
        for cx in -6..6 {
            let cols = g.columns(0, cx, cz);
            for k in 0..CS {
                for i in 0..CS {
                    let c = cols[i + k * CS].grass;
                    colors.insert(c);
                    if i + 1 < CS {
                        let d = cols[i + 1 + k * CS].grass;
                        for ch in 0..3 {
                            worst = worst.max((c[ch] as i32 - d[ch] as i32).abs());
                        }
                    }
                }
            }
        }
    }
    assert!(
        worst <= 12,
        "grass color jumps by {worst} between neighbouring blocks"
    );
    assert!(
        colors.len() > 200,
        "only {} grass colors: the biomes do not blend",
        colors.len()
    );
}
