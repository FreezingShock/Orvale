//! One bad file must not lose a world: each case damages a save the way a crash or a bad disk would.
use orvale_core::containers::{store as chests, Container, Containers, Kind};
use orvale_core::save::{characters, store, worlds};
use std::{fs, path::PathBuf};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("orvale_recover_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn chest_at(x: i32) -> Containers {
    let mut c = Containers::new();
    c.insert([x, 64, 0], Container::new(Kind::Chest));
    c
}

#[test]
fn a_damaged_chest_file_comes_back_from_its_backup_and_is_kept() {
    let d = dir("chests");
    chests::write(&d, &chest_at(1)).unwrap();
    chests::write(&d, &chest_at(2)).unwrap();
    for broken in [&b""[..], b"ORVALE-CONTAINERS 1\nblock ches"] {
        fs::write(d.join(chests::FILE), broken).unwrap();
        let (got, writable) = chests::load(&d);
        assert_eq!(got, chest_at(1));
        assert!(writable);
        assert_eq!(
            chests::load(&d).0,
            chest_at(1),
            "the main file is good again"
        );
    }
    let kept = fs::read_dir(&d).unwrap().flatten();
    assert!(kept
        .into_iter()
        .any(|e| e.file_name().to_string_lossy().contains(".damaged-")));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_chest_file_from_a_newer_version_is_left_alone() {
    let d = dir("newer");
    let future = "ORVALE-CONTAINERS 9\nend\n";
    fs::write(d.join(chests::FILE), future).unwrap();
    let (got, writable) = chests::load(&d);
    assert!(got.is_empty() && !writable);
    assert_eq!(fs::read_to_string(d.join(chests::FILE)).unwrap(), future);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_missing_file_with_a_backup_uses_the_backup() {
    let d = dir("between");
    chests::write(&d, &chest_at(1)).unwrap();
    chests::write(&d, &chest_at(2)).unwrap();
    fs::remove_file(d.join(chests::FILE)).unwrap();
    assert_eq!(chests::load(&d).0, chest_at(1));
    store::remove_backed(&d.join(chests::FILE)).unwrap();
    assert!(
        chests::load(&d).0.is_empty(),
        "a deleted file stays deleted"
    );
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_damaged_world_list_keeps_every_world() {
    let d = dir("list");
    let a = worlds::create(&d, "Home", 5, worlds::Size::Small).unwrap();
    let b = worlds::create(&d, "Away", 6, worlds::Size::Large).unwrap();
    for backup_too in [false, true] {
        fs::write(d.join(worlds::LIST_FILE), b"").unwrap();
        if backup_too {
            fs::write(d.join("worlds.txt.bak"), b"junk").unwrap();
        }
        let mut names: Vec<_> = worlds::load(&d)
            .into_iter()
            .map(|w| (w.name, w.seed))
            .collect();
        names.sort();
        assert_eq!(names, [("Away".to_owned(), 6), ("Home".to_owned(), 5)]);
    }
    let c = worlds::create(&d, "Third", 7, worlds::Size::Small).unwrap();
    assert!(c.folder != a.folder && c.folder != b.folder);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_new_character_never_takes_a_damaged_characters_folder() {
    let d = dir("chars");
    fs::create_dir_all(d.join(characters::FOLDER).join("char_1")).unwrap();
    let mut p = orvale_core::gameplay::profile::Profile::default();
    p.name = "Tess".into();
    p.race = Some(orvale_core::character::Kind::Elder);
    assert_eq!(characters::create(&d, &p).unwrap(), 2);
    let _ = fs::remove_dir_all(&d);
}
