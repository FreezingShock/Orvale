//! A save file that exists but cannot be read must not be rewritten over its saved edits. Before, a failed read
//! counted as an empty file, so the next save replaced every edit in that region with this session's few.
use terrane_core::block::BlockId;
use std::fs;
use terrane_core::{edit::Overrides, region::RegionStore, ChunkPos};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("terrane_region_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn chunk(x: i32) -> ChunkPos {
    ChunkPos {
        lod: 0,
        x,
        y: 0,
        z: 0,
    }
}

fn one_edit(block: BlockId) -> Overrides {
    let mut o = Overrides::default();
    o.set(0, block);
    o
}

#[test]
fn an_unreadable_region_is_not_overwritten_and_its_edits_are_kept_for_later() {
    let dir = scratch("unreadable");
    // A folder where the region file should be: reading it fails, and it is not a missing file.
    let file = dir.join("d.0.0.0.trn");
    fs::create_dir_all(&file).unwrap();

    let mut store = RegionStore::open(&dir).unwrap();
    store.save_edits(chunk(0), &one_edit(3));
    assert!(
        store.flush().is_err(),
        "a flush must report the unreadable region"
    );
    assert!(file.is_dir(), "the unreadable file must be left alone");

    // The file reads again (the scanner let go). The next flush writes this session's edit.
    fs::remove_dir(&file).unwrap();
    store.flush().expect("flush after the read recovers");
    let mut reopened = RegionStore::open(&dir).unwrap();
    assert_eq!(reopened.load_edits(chunk(0)), Some(one_edit(3)));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_recovered_region_keeps_the_saved_edits_of_other_chunks() {
    let dir = scratch("merge");
    // Save chunk 1 normally first.
    let mut first = RegionStore::open(&dir).unwrap();
    first.save_edits(chunk(1), &one_edit(5));
    first.flush().unwrap();
    drop(first);

    // Make the file unreadable for one session, then edit chunk 0 in it.
    let file = dir.join("d.0.0.0.trn");
    let saved = fs::read(&file).unwrap();
    fs::remove_file(&file).unwrap();
    fs::create_dir_all(&file).unwrap();
    let mut store = RegionStore::open(&dir).unwrap();
    store.save_edits(chunk(0), &one_edit(9));
    assert!(store.flush().is_err());

    // Recovered: chunk 1's saved edit must survive the merge.
    fs::remove_dir(&file).unwrap();
    fs::write(&file, &saved).unwrap();
    store.flush().unwrap();
    let mut reopened = RegionStore::open(&dir).unwrap();
    assert_eq!(reopened.load_edits(chunk(1)), Some(one_edit(5)));
    assert_eq!(reopened.load_edits(chunk(0)), Some(one_edit(9)));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_chunk_restored_to_the_seed_while_unreadable_stays_restored() {
    let dir = scratch("removed");
    let mut first = RegionStore::open(&dir).unwrap();
    first.save_edits(chunk(2), &one_edit(7));
    first.flush().unwrap();
    drop(first);

    let file = dir.join("d.0.0.0.trn");
    let saved = fs::read(&file).unwrap();
    fs::remove_file(&file).unwrap();
    fs::create_dir_all(&file).unwrap();
    let mut store = RegionStore::open(&dir).unwrap();
    // The player breaks their edit back to the seed (no edits left for chunk 2).
    store.save_edits(chunk(2), &Overrides::default());
    assert!(store.flush().is_err());

    fs::remove_dir(&file).unwrap();
    fs::write(&file, &saved).unwrap();
    store.flush().unwrap();
    let mut reopened = RegionStore::open(&dir).unwrap();
    assert_eq!(reopened.load_edits(chunk(2)), None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn one_region_that_cannot_be_written_does_not_stop_the_others() {
    // Chunks 0 and 16 sit in two different regions (x 0..15 and x 16..31). Region 0's file is a folder, so it cannot be
    // read or replaced. Region 1 is fine, and its edit must still reach the disk in the same flush.
    let dir = scratch("one_fails");
    let blocked = dir.join("d.0.0.0.trn");
    fs::create_dir_all(&blocked).unwrap();

    let mut store = RegionStore::open(&dir).unwrap();
    store.save_edits(chunk(0), &one_edit(3));
    store.save_edits(chunk(16), &one_edit(4));
    assert!(store.flush().is_err(), "the blocked region is reported");

    let mut reopened = RegionStore::open(&dir).unwrap();
    assert_eq!(
        reopened.load_edits(chunk(16)),
        Some(one_edit(4)),
        "the other region's edit was written"
    );
    assert!(blocked.is_dir(), "the blocked file is left alone");

    // Once the folder is gone, the next flush writes the blocked region's edit too.
    fs::remove_dir(&blocked).unwrap();
    store
        .flush()
        .expect("flush after the blocked region clears");
    let mut again = RegionStore::open(&dir).unwrap();
    assert_eq!(again.load_edits(chunk(0)), Some(one_edit(3)));
    assert_eq!(again.load_edits(chunk(16)), Some(one_edit(4)));
    let _ = fs::remove_dir_all(&dir);
}
