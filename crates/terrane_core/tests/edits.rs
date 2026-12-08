//! Player edits as a delta over the seed: what is saved, what is loaded back, and what the mesher must redo.
use terrane_core::block::BlockId;
use std::{fs, path::PathBuf};
use terrane_core::{
    block::{Block as B, AIR},
    chunk::idx,
    edit::{touched, Overrides},
    region::RegionStore,
    world::World,
    ChunkPos, CS, CS3,
};

fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("terrane_edits_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// Height of the spawn plaza's ground for seed 5: a known place for solid blocks and for open air above.
fn ground() -> i32 {
    World::new(5, 1 << 26, None).plan.landmarks[0].ground as i32
}

fn local(x: i32, y: i32, z: i32) -> usize {
    idx(
        x.rem_euclid(CS as i32) as usize,
        y.rem_euclid(CS as i32) as usize,
        z.rem_euclid(CS as i32) as usize,
    )
}

fn chunk_of(x: i32, y: i32, z: i32) -> ChunkPos {
    let c = CS as i32;
    ChunkPos::new(0, x.div_euclid(c), y.div_euclid(c), z.div_euclid(c))
}

#[test]
fn a_break_and_a_placement_survive_a_restart() {
    let dir = test_dir("restart");
    let g = ground();
    let (x, z) = (3, 4);
    let (under, above) = (g - 2, g + 20); // solid stone below the plaza, open air above it
    {
        let mut w = World::new(5, 1 << 26, Some(RegionStore::open(&dir).unwrap()));
        assert_ne!(
            w.get_block(x, under, z),
            AIR,
            "the break must hit something solid"
        );
        w.set_block(x, under, z, AIR);
        w.set_block(x, above, z, B::Marble as BlockId);
        assert!(w.flush().unwrap() > 0);
    }
    let mut w = World::new(5, 1 << 26, Some(RegionStore::open(&dir).unwrap()));
    // Touch the neighbouring chunks first, so the edited chunk is reached in another order.
    for dx in [-(CS as i32), CS as i32] {
        w.get_block(x + dx, under, z);
    }
    assert_eq!(w.get_block(x, under, z), AIR);
    assert_eq!(w.get_block(x, above, z), B::Marble as BlockId);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_delta_holds_only_the_changed_voxels() {
    let g = ground();
    let (x, y, z) = (3, g + 20, 4);
    let pos = chunk_of(x, y, z);
    let mut w = World::new(5, 1 << 28, None);
    let base = w.chunk(pos).to_dense();
    w.set_block(x, y, z, B::Marble as BlockId);
    w.set_block(x + 1, y, z, B::Lantern as BlockId);
    let now = w.chunk(pos).to_dense();
    let ours = [local(x, y, z), local(x + 1, y, z)];
    assert_eq!(now[ours[0]], B::Marble as BlockId);
    assert_eq!(now[ours[1]], B::Lantern as BlockId);
    let changed: Vec<usize> = (0..CS3).filter(|&i| base[i] != now[i]).collect();
    assert!(!changed.is_empty());
    assert!(
        changed.iter().all(|i| ours.contains(i)),
        "a voxel outside the two edits changed: {changed:?}"
    );
}

#[test]
fn the_same_edits_give_the_same_chunk_in_any_load_order() {
    let g = ground();
    let (x, y, z) = (3, g + 20, 4);
    let pos = chunk_of(x, y, z);

    let mut a = World::new(5, 1 << 28, None);
    a.set_block(x, y, z, B::Marble as BlockId);
    let da = a.chunk(pos).to_dense();

    let mut b = World::new(5, 1 << 28, None);
    for dz in -2..=2 {
        b.get_block(x, y, z + dz * CS as i32);
    }
    b.set_block(x, y, z, B::Marble as BlockId);
    assert_eq!(b.chunk(pos).to_dense(), da);

    // Evicted and loaded again: the edit comes back over the regenerated chunk.
    // A small budget, and neighbouring chunks at the same height, so the edited chunk leaves memory.
    let mut c = World::new(5, 6_000, None);
    c.set_block(x, y, z, B::Marble as BlockId);
    for k in 1..=40 {
        c.get_block((pos.x + k) * CS as i32, y, pos.z * CS as i32);
    }
    assert!(
        c.stats.evicted > 0,
        "the test must push the edited chunk out"
    );
    assert_eq!(c.chunk(pos).to_dense(), da);
}

#[test]
fn an_unchanged_world_writes_nothing() {
    let dir = test_dir("clean");
    let mut w = World::new(5, 1 << 26, Some(RegionStore::open(&dir).unwrap()));
    w.get_block(0, 100, 0);
    w.chunk(ChunkPos::new(0, 1, 2, 3));
    assert_eq!(w.flush().unwrap(), 0);
    assert!(
        fs::read_dir(&dir).unwrap().next().is_none(),
        "no region file for an unedited world"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_break_on_a_chunk_face_meshes_the_neighbour_again() {
    let mut w = World::new(5, 1 << 28, None);
    // Known air around the boundary between chunk x=-1 and chunk x=0, at y 240..262, so the scene is ours alone.
    for x in -2..=2 {
        for z in -1..=1 {
            for y in 240..=262 {
                w.set_block(x, y, z, AIR);
            }
        }
    }
    w.set_block(-1, 250, 0, B::Marble as BlockId);
    w.set_block(0, 250, 0, B::Marble as BlockId);
    let neighbour = ChunkPos::new(0, -1, 7, 0);
    assert!(
        touched(0, 250, 0).contains(&neighbour),
        "the face neighbour must be listed"
    );
    let before = w.mesh(neighbour).faces;
    w.set_block(0, 250, 0, AIR);
    let after = w.mesh(neighbour).faces;
    assert!(
        after > before,
        "breaking the block on the shared face exposes a face: {before} -> {after}"
    );
}

#[test]
fn touched_lists_the_chunk_and_the_neighbours_across_its_faces() {
    let c = CS as i32;
    let p = |x, y, z| ChunkPos::new(0, x, y, z);
    assert_eq!(touched(16, 16, 16), vec![p(0, 0, 0)]);
    let edge = touched(0, 16, 16);
    assert_eq!(edge.len(), 2);
    assert!(edge.contains(&p(-1, 0, 0)));
    let corner = touched(0, 0, 0);
    // The three face neighbours and the chunk across the x-z corner (a game's diagonal connections read it).
    assert_eq!(corner.len(), 5);
    assert!(corner.contains(&p(-1, 0, -1)));
    assert!(
        !corner.contains(&p(-1, -1, -1)),
        "a full corner does not count: only the x-z column corner is read"
    );
    assert!(
        corner.contains(&p(-1, 0, 0))
            && corner.contains(&p(0, -1, 0))
            && corner.contains(&p(0, 0, -1))
    );
    assert_eq!(touched(c - 1, c - 1, c - 1).len(), 5);
}

#[test]
fn an_edit_delta_round_trips_and_rejects_damage() {
    let mut ov = Overrides::default();
    ov.set(5, 3);
    ov.set(32000, 9);
    let bytes = ov.encode();
    assert_eq!(bytes.len(), 8);
    assert_eq!(Overrides::decode(&bytes), Some(ov.clone()));
    assert_eq!(Overrides::decode(&bytes[..7]), None, "a cut-short delta");
    assert_eq!(
        Overrides::decode(&[0xff, 0xff, 1, 0]),
        None,
        "an index past the chunk"
    );

    let mut dense = vec![0 as BlockId; CS3];
    let mut chunk = terrane_core::chunk::Chunk::from_dense(&dense);
    ov.apply(&mut chunk);
    dense[5] = 3;
    dense[32000] = 9;
    assert_eq!(chunk.to_dense(), dense);
}

#[test]
fn a_damaged_save_file_loads_the_seed_without_panicking() {
    let dir = test_dir("damaged");
    fs::create_dir_all(&dir).unwrap();
    let g = ground();
    fs::write(dir.join("d.0.0.0.trn"), b"TRN2\xff\xff\xff\xffjunk").unwrap();
    let mut damaged = World::new(5, 1 << 26, Some(RegionStore::open(&dir).unwrap()));
    let mut clean = World::new(5, 1 << 26, None);
    for y in [g - 2, g, g + 20] {
        assert_eq!(damaged.get_block(3, y, 4), clean.get_block(3, y, 4));
    }
    let _ = fs::remove_dir_all(&dir);
}
