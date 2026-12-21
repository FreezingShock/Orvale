//! The files: every write goes to a temporary file first and is renamed into place, so a crash leaves the old file
//! or the new one, never half of each. The last good player save is kept as `player.sav.bak`. A save that cannot
//! be read is moved aside as `player.sav.damaged-<unix time>`, never deleted.
use super::codec::{self, DecodeError, Decoded};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// The player save inside a world's folder.
pub const PLAYER_FILE: &str = "player.sav";
/// The previous good player save.
pub const BACKUP_FILE: &str = "player.sav.bak";
/// Windows can refuse a rename while another program has the file open (a virus scanner, the search indexer).
/// A rename is tried this many more times, with a short pause, before the error is returned.
const RENAME_RETRIES: u32 = 5;

/// The folder of one world: `<root>/seed_<seed>`, the same folder the launcher's "Your worlds" panel lists.
pub fn world_dir(root: &Path, seed: u64) -> PathBuf {
    // A world from the list (`worlds.rs`) has its own folder, so two worlds can share a seed.
    if let Some(folder) = super::worlds::active_folder(seed) {
        return root.join(folder);
    }
    root.join(format!("seed_{seed}"))
}

/// What one save file holds, read and checked.
#[derive(Debug)]
pub enum Read {
    Missing,
    Good(Box<Decoded>),
    /// Written by a newer Orvale. Not read, and must not be overwritten.
    Newer(u32),
    /// There, but it could not be opened. It may be fine, so it is neither moved nor written over.
    Locked(String),
    /// Damaged, cut short, or for another world. The message says which.
    Bad(String),
}

/// Reads and checks one save file for `seed`.
pub fn read_one(path: &Path, seed: u64) -> Read {
    let bytes = match read_retrying(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Read::Missing,
        Err(e) => return Read::Locked(e.to_string()),
    };
    match codec::decode(&bytes) {
        Ok(decoded) if decoded.snapshot.seed == seed => Read::Good(Box::new(decoded)),
        Ok(_) => Read::Bad("belongs to another world".to_owned()),
        Err(DecodeError::Newer(version)) => Read::Newer(version),
        Err(DecodeError::Corrupt(why)) => Read::Bad(why),
    }
}

/// Writes `bytes` to `path` in one step: the new bytes go to a temporary file, which is then renamed over `path`.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = with_suffix(path, "tmp");
    write_tmp(&tmp, bytes)?;
    // The file being replaced stays as `<name>.bak`. A reader that finds no file (killed between the two renames)
    // takes that one.
    if fs::metadata(path).is_ok_and(|m| m.len() > 0) {
        replace(path, &with_suffix(path, "bak"))?;
    }
    replace(&tmp, path)
}

/// `write_synced`, leaving no half-written temporary file behind when the disk is full.
fn write_tmp(tmp: &Path, bytes: &[u8]) -> io::Result<()> {
    write_synced(tmp, bytes).inspect_err(|_| {
        let _ = fs::remove_file(tmp);
    })
}

/// Deletes a file written by `write_atomic`, and its backup, so that the backup does not bring it back.
pub fn remove_backed(path: &Path) -> io::Result<()> {
    for p in [with_suffix(path, "bak"), path.to_path_buf()] {
        match fs::remove_file(p) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// What the player should be told about files that were recovered or could not be read. The window takes them.
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Queues a line for the player.
pub fn note(text: String) {
    eprintln!("{text}");
    let mut notes = NOTES.lock().unwrap_or_else(|e| e.into_inner());
    if !notes.contains(&text) {
        notes.push(text);
    }
}

/// Takes the queued lines.
pub fn take_notes() -> Vec<String> {
    std::mem::take(&mut *NOTES.lock().unwrap_or_else(|e| e.into_inner()))
}

/// What `read_backed` found.
#[derive(Debug)]
pub struct Loaded<T> {
    /// None when there is no file, or nothing readable.
    pub value: Option<T>,
    /// False when the file on disk must not be written over (a newer version's, or one that could not be opened).
    pub writable: bool,
}

/// Reads a file, trying a few times: on Windows a scanner can hold it for a moment.
fn read_retrying(path: &Path) -> io::Result<Vec<u8>> {
    let mut attempt = 0;
    loop {
        match fs::read(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound && attempt < RENAME_RETRIES => {
                attempt += 1;
                thread::sleep(Duration::from_millis(20 * u64::from(attempt)));
            }
            done => return done,
        }
    }
}

/// Reads a text file written by `write_atomic`. A damaged one is set aside (kept), its backup takes its place, and
/// the player is told. `what` names the file for them ("Your chests"). A parse error that says "newer" leaves the
/// file alone.
pub fn read_backed<T>(
    path: &Path,
    what: &str,
    parse: impl Fn(&str) -> Result<T, String>,
) -> Loaded<T> {
    let text_of = |bytes: Vec<u8>| String::from_utf8(bytes).map_err(|_| "not text".to_owned());
    let loaded = |value, writable| Loaded { value, writable };
    let damaged = match read_retrying(path) {
        Ok(bytes) => match text_of(bytes).and_then(|t| parse(&t)) {
            Ok(v) => return loaded(Some(v), true),
            Err(why) if why.contains("newer") => {
                note(format!(
                    "{what} were saved by a newer Orvale, so they were left alone."
                ));
                return loaded(None, false);
            }
            Err(why) => Some(why),
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => {
            note(format!(
                "{what} could not be opened ({e}), so they were left alone."
            ));
            return loaded(None, false);
        }
    };
    let backup = with_suffix(path, "bak");
    let old = read_retrying(&backup).ok().and_then(|bytes| {
        let value = text_of(bytes.clone()).and_then(|t| parse(&t)).ok()?;
        Some((bytes, value))
    });
    if damaged.is_none() && old.is_none() {
        return loaded(None, true);
    }
    // The damaged file is moved away first, so it is kept and is never rotated into the backup.
    if damaged.is_some() && set_aside(path).is_none() {
        note(format!(
            "{what} are damaged and could not be moved aside, so they were left alone."
        ));
        return loaded(old.map(|(_, v)| v), false);
    }
    match old {
        Some((bytes, value)) => {
            let tmp = with_suffix(path, "tmp");
            let back = write_tmp(&tmp, &bytes).and_then(|()| replace(&tmp, path));
            note(format!("{what} were recovered from the last backup."));
            loaded(Some(value), back.is_ok())
        }
        None => {
            note(format!(
                "{what} were damaged and there is no backup. The damaged file was kept beside your save."
            ));
            loaded(None, true)
        }
    }
}

/// Writes a player save for `seed`. The save already on disk becomes the backup, but only when it reads back
/// good: a damaged file is never copied over the last good backup.
pub fn write_player(root: &Path, seed: u64, bytes: &[u8]) -> io::Result<()> {
    let dir = world_dir(root, seed);
    fs::create_dir_all(&dir)?;
    let main = dir.join(PLAYER_FILE);
    let tmp = with_suffix(&main, "tmp");
    write_tmp(&tmp, bytes)?;
    if matches!(read_one(&main, seed), Read::Good(_)) {
        replace(&main, &dir.join(BACKUP_FILE))?;
    }
    replace(&tmp, &main)
}

/// Moves a damaged file out of the way, keeping it for a person to look at. Returns where it went.
pub fn set_aside(path: &Path) -> Option<PathBuf> {
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = path.file_name()?.to_string_lossy().into_owned();
    let to = path.with_file_name(format!("{name}.damaged-{unix}"));
    fs::rename(path, &to).ok().map(|()| to)
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn replace(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 0;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) if attempt >= RENAME_RETRIES => return Err(e),
            Err(_) => {
                attempt += 1;
                thread::sleep(Duration::from_millis(20 * u64::from(attempt)));
            }
        }
    }
}

/// `player.sav` becomes `player.sav.tmp` and the like.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(format!("{name}.{suffix}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder under the system temp directory, unique to this test run.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "orvale_save_{}_{name}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn crc_matches_the_standard_check_value() {
        assert_eq!(codec::crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn write_atomic_replaces_and_leaves_no_temp_file() {
        let dir = scratch("atomic");
        let path = dir.join("time.txt");
        write_atomic(&path, b"first").unwrap();
        write_atomic(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert!(!with_suffix(&path, "tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_reads_as_missing() {
        let dir = scratch("missing");
        assert!(matches!(read_one(&dir.join("nope.sav"), 7), Read::Missing));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_file_is_set_aside_and_kept() {
        let dir = scratch("aside");
        let path = dir.join("player.sav");
        fs::write(&path, b"garbage").unwrap();
        let kept = set_aside(&path).expect("renamed");
        assert!(!path.exists());
        assert_eq!(fs::read(&kept).unwrap(), b"garbage");
        let _ = fs::remove_dir_all(&dir);
    }
}
