use terrane_core::{
    block::Block as B,
    chunk::{idx, Chunk},
    lod,
    mesh::{mesh_padded, pidx, P},
    plan::{Kind, WorldPlan},
    region::{decode, encode, RegionStore},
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
    let sel = lod::select(cam, 6, 4);
    // Sample points: each must be covered by exactly one selected chunk.
    for &(x, z) in &[
        (1234, -987),
        (1300, -900),
        (1700, -987),
        (2400, -300),
        (-200, -2500),
        (2700, 400),
    ] {
        let n = sel
            .iter()
            .filter(|p| {
                let (ox, oy, oz) = p.origin();
                let s = CS as i32 * p.cell();
                x >= ox && x < ox + s && z >= oz && z < oz + s && 70 >= oy && 70 < oy + s
            })
            .count();
        assert_eq!(n, 1, "point {x},{z} covered {n} times");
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
            let across = sel.iter().find(|c| {
                let (x, y, z) = c.origin();
                let t = CS as i32 * c.cell();
                q[0] >= x && q[0] < x + t && q[1] >= y && q[1] < y + t && q[2] >= z && q[2] < z + t
            });
            let same_level = matches!(across, Some(c) if c.lod == p.lod);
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
