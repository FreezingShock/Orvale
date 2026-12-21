//! Player saves: the bag, hotbar, equipment, progress, game mode, where the player stands and the crafting grid.
//! Each world keeps its own player file in its own folder, `saves/seed_<n>/player.sav`, next to the world's block
//! edits and the clock, so the launcher's "Your worlds" panel lists exactly the worlds that have one.
//!
//! - `codec`: the text format, its checksum and its version rules.
//! - `store`: the files. Atomic writes, one backup of the last good save, and damaged saves kept, never deleted.
//!
//! Pure data and file logic: no graphics and no clock except the one that stamps a save. The window builds a
//! `Snapshot` from its state and applies a loaded one back to it (`terrane_app/src/app/persist.rs`).
//! The format is described in `docs/game/SAVES.md`.
pub mod bed_spawn;
pub mod characters;
pub mod codec;
pub mod home;
pub mod store;
pub mod waypoints;
pub mod worlds;

use crate::gameplay::inventory::Stack;
use crate::gameplay::profile::Profile;
use crate::mode::GameMode;
use std::{
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// The folder that holds every world, relative to the game's working folder. The launcher reads the same folder.
pub const SAVES: &str = "saves";
/// How often a changed player is written, in real time. The world's block edits are written on a similar beat.
pub const AUTOSAVE_EVERY: Duration = Duration::from_secs(30);

/// Where the player stands and looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The eye, in blocks.
    pub eye: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// Whether the player was in free flight.
    pub flying: bool,
}

/// An item lying on the ground when the player left: what it is and the ground under it, in blocks. Saved as `drop`
/// lines, most recent last, at most `codec::MAX_DROPS`.
#[derive(Clone, Debug, PartialEq)]
pub struct GroundDrop {
    pub stack: Stack,
    pub at: [f32; 3],
}

/// One player's whole saved state, for one world.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// The world's seed. A save is only read back into the world with the same seed.
    pub seed: u64,
    pub mode: GameMode,
    /// None when the save names no place (a spawn view is used then).
    pub pose: Option<Pose>,
    pub profile: Profile,
    /// The 2 by 2 crafting grid: the material key and how many of it in each cell, if any.
    pub grid: [Option<(&'static str, u32)>; 4],
    /// Items on the ground in this world. Empty for a save with no `drop` lines (every save before 3.5).
    pub drops: Vec<GroundDrop>,
}

/// What reading a world's player save found.
#[derive(Debug)]
pub enum Start {
    /// Nothing saved for this world: a new player.
    New,
    /// The saved player. `notes` says what was recovered or removed, for the chat. `imported` is true when the
    /// button ledger came from the old `buttons/<seed>.txt` file (a save from before #285).
    Restored {
        snapshot: Box<Snapshot>,
        notes: Vec<String>,
        imported: bool,
    },
    /// Saved by a newer Orvale. Nothing is loaded and nothing is written for this world, so no progress is lost.
    Newer { version: u32 },
    /// The save is there but could not be opened. As with `Newer`, nothing is written for this world.
    Locked { why: String },
    /// The save could not be read and no backup could be used. A new player starts. The damaged file is kept at
    /// `kept` when it could be moved aside.
    Damaged {
        kept: Option<PathBuf>,
        notes: Vec<String>,
    },
}

/// Reads the player save for `seed` under `root`. A damaged main save falls back to the backup, and the damaged
/// file is set aside so nothing is lost.
pub fn start(root: &Path, seed: u64) -> Start {
    let dir = store::world_dir(root, seed);
    let main = dir.join(store::PLAYER_FILE);
    let backup = dir.join(store::BACKUP_FILE);
    let mut notes = Vec::new();
    let mut kept = None;
    match store::read_one(&main, seed) {
        store::Read::Good(d) => return restored(*d, seed, notes),
        store::Read::Newer(version) => return Start::Newer { version },
        store::Read::Missing => {}
        store::Read::Locked(why) => return Start::Locked { why },
        store::Read::Bad(why) => {
            notes.push(format!("Your saved player could not be read ({why})."));
            kept = store::set_aside(&main);
        }
    }
    match store::read_one(&backup, seed) {
        store::Read::Good(d) => {
            notes.push("The last backup of your player was loaded instead.".to_owned());
            restored(*d, seed, notes)
        }
        store::Read::Newer(version) => Start::Newer { version },
        store::Read::Missing if notes.is_empty() => Start::New,
        store::Read::Missing => Start::Damaged { kept, notes },
        store::Read::Locked(why) => Start::Locked { why },
        store::Read::Bad(why) => {
            notes.push(format!("The backup could not be read either ({why})."));
            let backup_kept = store::set_aside(&backup);
            Start::Damaged {
                kept: kept.or(backup_kept),
                notes,
            }
        }
    }
}

/// A save read back. A save with no ledger of its own takes the old buttons file once, if there is one. The
/// caller retires that file after the first write (see `Saver::retire_legacy_on_write`).
fn restored(d: codec::Decoded, seed: u64, mut notes: Vec<String>) -> Start {
    let mut snapshot = d.snapshot;
    let mut imported = false;
    if !d.ledger_saved {
        if let Some(ledger) = crate::buttons::save::load_legacy(seed) {
            snapshot.profile.buttons = ledger;
            imported = true;
            notes.push("Your button stats were moved in from the old buttons file.".to_owned());
        }
    }
    notes.extend(d.notes);
    Start::Restored {
        snapshot: Box::new(snapshot),
        notes,
        imported,
    }
}

/// Writes the player for the world that is open. It keeps the last body written, so a player who has not changed
/// is not written again, and it remembers whether the last write failed.
pub struct Saver {
    root: PathBuf,
    /// Set by `open`. Off for capture runs and for a world saved by a newer Orvale.
    writable: bool,
    /// The seed and body of the last write.
    last: Option<(u64, String)>,
    since: Instant,
    failing: bool,
    /// A world whose old buttons file was imported: the file is retired after the next good write.
    retire_legacy: Option<u64>,
}

impl Saver {
    /// A saver under `root` that writes nothing until `open` is called.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Saver {
            root: root.into(),
            writable: false,
            last: None,
            since: Instant::now(),
            failing: false,
            retire_legacy: None,
        }
    }

    /// Asks for world `seed`'s old buttons file to be retired after the next good write. Only call it after the
    /// ledger from that file has been put in the player.
    pub fn retire_legacy_on_write(&mut self, seed: u64) {
        self.retire_legacy = Some(seed);
    }

    /// Starts a world. `writable` is false when its save must be left alone.
    pub fn open(&mut self, writable: bool) {
        self.retire_legacy = None;
        self.writable = writable;
        self.last = None;
        self.since = Instant::now();
        self.failing = false;
    }

    pub fn writable(&self) -> bool {
        self.writable
    }

    /// Whether the last write failed (and has not been followed by a good one).
    pub fn failing(&self) -> bool {
        self.failing
    }

    /// True once `AUTOSAVE_EVERY` has passed since the last save attempt.
    pub fn autosave_due(&self) -> bool {
        self.writable && self.since.elapsed() >= AUTOSAVE_EVERY
    }

    /// Writes `snapshot` if it changed since the last write. Returns whether a file was written. Errors are returned
    /// for the caller to show, and the next call tries again.
    pub fn save(&mut self, snapshot: &Snapshot) -> io::Result<bool> {
        self.since = Instant::now();
        if !self.writable {
            return Ok(false);
        }
        let body = codec::encode_body(snapshot);
        if self
            .last
            .as_ref()
            .is_some_and(|(seed, last)| *seed == snapshot.seed && *last == body)
        {
            return Ok(false);
        }
        let bytes = codec::encode(snapshot, now_unix());
        match store::write_player(&self.root, snapshot.seed, &bytes) {
            Ok(()) => {
                if self.retire_legacy.take() == Some(snapshot.seed) {
                    crate::buttons::save::retire(snapshot.seed);
                }
                self.last = Some((snapshot.seed, body));
                self.failing = false;
                Ok(true)
            }
            Err(e) => {
                self.failing = true;
                Err(e)
            }
        }
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::codec::tests::sample;
    use super::*;

    /// A fresh saves folder under the system temp directory, unique to this test run.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "orvale_saves_{}_{name}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn restored_snapshot(start: Start) -> Snapshot {
        match start {
            Start::Restored { snapshot, .. } => *snapshot,
            other => panic!("expected a restored player, got {other:?}"),
        }
    }

    #[test]
    fn a_world_with_no_save_starts_a_new_player() {
        let root = scratch("new");
        assert!(matches!(start(&root, 7), Start::New));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_saved_player_comes_back_unchanged() {
        let root = scratch("roundtrip");
        let mut saver = Saver::new(&root);
        saver.open(true);
        let s = sample();
        assert!(saver.save(&s).unwrap());
        assert_eq!(restored_snapshot(start(&root, 2026)), s);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_unchanged_player_is_not_written_again() {
        let root = scratch("unchanged");
        let mut saver = Saver::new(&root);
        saver.open(true);
        let s = sample();
        assert!(saver.save(&s).unwrap());
        assert!(!saver.save(&s).unwrap());
        let mut moved = s.clone();
        moved.pose = None;
        assert!(saver.save(&moved).unwrap());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_previous_good_save_becomes_the_backup() {
        let root = scratch("backup");
        let mut saver = Saver::new(&root);
        saver.open(true);
        let first = sample();
        saver.save(&first).unwrap();
        let mut second = first.clone();
        second.profile.restore_progress(&[], [9, 9, 9, 9, 9, 9], 0);
        saver.save(&second).unwrap();
        let dir = store::world_dir(&root, 2026);
        let backup = store::read_one(&dir.join(store::BACKUP_FILE), 2026);
        match backup {
            store::Read::Good(d) => assert_eq!(d.snapshot, first),
            other => panic!("backup should hold the first save, got {other:?}"),
        }
        assert_eq!(restored_snapshot(start(&root, 2026)), second);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_damaged_save_falls_back_to_the_backup_and_is_kept() {
        let root = scratch("damaged");
        let mut saver = Saver::new(&root);
        saver.open(true);
        let first = sample();
        saver.save(&first).unwrap();
        let mut second = first.clone();
        second.pose = None;
        saver.save(&second).unwrap();
        // Break the current save, as a bad disk would.
        let dir = store::world_dir(&root, 2026);
        std::fs::write(
            dir.join(store::PLAYER_FILE),
            b"ORVALE-SAVE 1\ncrc 00000000\nbroken",
        )
        .unwrap();
        match start(&root, 2026) {
            Start::Restored {
                snapshot, notes, ..
            } => {
                assert_eq!(*snapshot, first);
                assert!(notes.iter().any(|n| n.contains("backup")));
            }
            other => panic!("expected the backup, got {other:?}"),
        }
        // The damaged file is still there under a new name, not deleted.
        let kept = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains(".damaged-"));
        assert!(kept);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_damaged_save_with_no_backup_starts_a_new_player_and_keeps_the_file() {
        let root = scratch("nobackup");
        let dir = store::world_dir(&root, 5);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(store::PLAYER_FILE), b"not a save at all").unwrap();
        match start(&root, 5) {
            Start::Damaged { kept, notes } => {
                assert!(kept.is_some_and(|p| p.exists()));
                assert!(!notes.is_empty());
            }
            other => panic!("expected Damaged, got {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_save_from_a_newer_orvale_is_never_overwritten() {
        let root = scratch("newer");
        let dir = store::world_dir(&root, 9);
        std::fs::create_dir_all(&dir).unwrap();
        let future = b"ORVALE-SAVE 99\ncrc 00000000\nthe future".to_vec();
        std::fs::write(dir.join(store::PLAYER_FILE), &future).unwrap();
        match start(&root, 9) {
            Start::Newer { version } => assert_eq!(version, 99),
            other => panic!("expected Newer, got {other:?}"),
        }
        // A saver opened for this world with writable off writes nothing.
        let mut saver = Saver::new(&root);
        saver.open(false);
        assert!(!saver.save(&sample()).unwrap());
        assert_eq!(std::fs::read(dir.join(store::PLAYER_FILE)).unwrap(), future);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_save_for_another_world_is_not_loaded_into_this_one() {
        let root = scratch("wrongworld");
        let dir = store::world_dir(&root, 3);
        std::fs::create_dir_all(&dir).unwrap();
        let other = codec::encode(&sample(), 1); // seed 2026
        std::fs::write(dir.join(store::PLAYER_FILE), other).unwrap();
        assert!(matches!(start(&root, 3), Start::Damaged { .. }));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_failed_write_is_reported_and_the_next_one_clears_it() {
        let root = scratch("failing");
        // A file where the world folder should be makes the write fail.
        std::fs::write(root.join("seed_11"), b"in the way").unwrap();
        let mut saver = Saver::new(&root);
        saver.open(true);
        let mut s = sample();
        s.seed = 11;
        assert!(saver.save(&s).is_err());
        assert!(saver.failing());
        std::fs::remove_file(root.join("seed_11")).unwrap();
        assert!(saver.save(&s).unwrap());
        assert!(!saver.failing());
        let _ = std::fs::remove_dir_all(&root);
    }
}
