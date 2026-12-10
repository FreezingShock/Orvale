//! `RegionStore::load_edits_in`: the saved edits of the finest chunks inside a box. A coarse chunk reads this box
//! (`World::apply_coarse_edits`), so negative positions, region edges and the exclusive upper bound must all hold.
use std::fs;
use terrane_core::block::BlockId;
use terrane_core::{edit::Overrides, region::RegionStore, ChunkPos};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("terrane_edits_in_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn pos(x: i32, y: i32, z: i32) -> ChunkPos {
    ChunkPos::new(0, x, y, z)
}

fn edit(block: BlockId) -> Overrides {
    let mut o = Overrides::default();
    o.set(0, block);
    o
}

/// The positions a result holds, sorted, so tests compare plain arrays.
fn found(list: &[(ChunkPos, Overrides)]) -> Vec<[i32; 3]> {
    let mut out: Vec<[i32; 3]> = list.iter().map(|(p, _)| [p.x, p.y, p.z]).collect();
    out.sort();
    out
}

#[test]
fn box_takes_chunks_on_both_sides_of_zero_and_stops_before_hi() {
    let dir = scratch("neg");
    let mut store = RegionStore::open(&dir).unwrap();
    // Region edges sit between -17 and -16, between -1 and 0, and between 15 and 16.
    for x in [-17, -16, -1, 0, 15, 16] {
        store.save_edits(pos(x, 0, 0), &edit(7));
    }
    // `lo` is inclusive and `hi` exclusive, so 0 and above are outside this box.
    let got = store.load_edits_in([-17, 0, 0], [0, 1, 1]);
    assert_eq!(found(&got), vec![[-17, 0, 0], [-16, 0, 0], [-1, 0, 0]]);
    assert!(got.iter().all(|(_, ov)| *ov == edit(7)));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn box_checks_every_axis_across_regions() {
    let dir = scratch("axes");
    let mut store = RegionStore::open(&dir).unwrap();
    let inside = [[1, 1, 1], [1, 1, 16], [1, 16, 1], [16, 1, 1], [2, 2, 2]];
    for p in inside {
        store.save_edits(pos(p[0], p[1], p[2]), &edit(3));
    }
    // Outside on one axis each: below zero on x, y and z.
    for p in [[-1, 1, 1], [1, -1, 1], [1, 1, -1]] {
        store.save_edits(pos(p[0], p[1], p[2]), &edit(3));
    }
    let got = store.load_edits_in([0, 0, 0], [17, 17, 17]);
    assert_eq!(found(&got), {
        let mut want = inside.to_vec();
        want.sort();
        want
    });
    // A box one chunk thick on x leaves out the x = 1 and x = 16 chunks.
    let thin = store.load_edits_in([0, 0, 0], [1, 17, 17]);
    assert!(
        thin.is_empty(),
        "no saved edit at x = 0: {:?}",
        found(&thin)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empty_or_backwards_box_gives_nothing() {
    let dir = scratch("empty");
    let mut store = RegionStore::open(&dir).unwrap();
    store.save_edits(pos(5, 0, 0), &edit(2));
    assert!(store.load_edits_in([5, 0, 0], [5, 10, 10]).is_empty());
    assert!(store.load_edits_in([5, 0, 0], [4, 10, 10]).is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_chunk_whose_edits_were_cleared_is_not_returned() {
    let dir = scratch("cleared");
    let mut store = RegionStore::open(&dir).unwrap();
    store.save_edits(pos(-3, 2, 2), &edit(9));
    assert_eq!(
        found(&store.load_edits_in([-4, 0, 0], [0, 4, 4])),
        vec![[-3, 2, 2]]
    );
    // An empty delta removes the chunk from the save.
    store.save_edits(pos(-3, 2, 2), &Overrides::default());
    assert!(store.load_edits_in([-4, 0, 0], [0, 4, 4]).is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_box_reads_the_same_after_a_flush_and_reopen() {
    let dir = scratch("reopen");
    {
        let mut store = RegionStore::open(&dir).unwrap();
        store.save_edits(pos(-20, -1, 40), &edit(4));
        store.save_edits(pos(-19, -1, 40), &edit(5));
        store.flush().expect("flush");
    }
    let mut reopened = RegionStore::open(&dir).unwrap();
    let got = reopened.load_edits_in([-21, -2, 39], [-18, 0, 41]);
    assert_eq!(found(&got), vec![[-20, -1, 40], [-19, -1, 40]]);
    let _ = fs::remove_dir_all(&dir);
}
