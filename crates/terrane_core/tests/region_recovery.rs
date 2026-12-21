//! A damaged or newer region file: the backup fills in, nothing newer is overwritten, and the store says so.
use std::{fs, path::PathBuf};
use terrane_core::{edit::Overrides, region::RegionStore, ChunkPos};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("terrane_recover_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn edit(b: u16) -> Overrides {
    let mut o = Overrides::default();
    o.set(0, b);
    o
}

fn chunk(x: i32) -> ChunkPos {
    ChunkPos::new(0, x, 0, 0)
}

/// Two sessions, so the second leaves a backup holding the first.
fn two_sessions(d: &PathBuf) {
    for x in 0..2 {
        let mut s = RegionStore::open(d).unwrap();
        s.save_edits(chunk(x), &edit(3));
        s.flush().unwrap();
    }
}

#[test]
fn an_emptied_or_missing_region_comes_back_from_its_backup_once() {
    for broken in [Some(&b""[..]), Some(b"junk"), None] {
        let d = dir("backup");
        two_sessions(&d);
        let file = d.join("d.0.0.0.trn");
        match broken {
            Some(b) => fs::write(&file, b).unwrap(),
            None => fs::remove_file(&file).unwrap(),
        }
        let mut s = RegionStore::open(&d).unwrap();
        assert_eq!(s.load_edits(chunk(0)), Some(edit(3)));
        assert_eq!(s.take_notes().len(), 1);
        s.flush().unwrap();
        let mut again = RegionStore::open(&d).unwrap();
        assert_eq!(again.load_edits(chunk(0)), Some(edit(3)));
        assert!(again.take_notes().is_empty(), "repaired, so said once");
        let _ = fs::remove_dir_all(&d);
    }
}

#[test]
fn a_region_from_a_newer_version_is_never_written() {
    let d = dir("newer");
    let file = d.join("d.0.0.0.trn");
    fs::write(&file, b"TRN9 from the future").unwrap();
    let mut s = RegionStore::open(&d).unwrap();
    s.save_edits(chunk(0), &edit(3));
    assert!(s.flush().is_err());
    assert_eq!(s.take_notes().len(), 1);
    assert_eq!(fs::read(&file).unwrap(), b"TRN9 from the future");
    let _ = fs::remove_dir_all(&d);
}
