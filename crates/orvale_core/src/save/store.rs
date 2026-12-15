//! The files: every write goes to a temporary file first and is renamed into place, so a crash leaves the old file
//! or the new one, never half of each. The last good player save is kept as `player.sav.bak`. A save that cannot
//! be read is moved aside as `player.sav.damaged-<unix time>`, never deleted.
use super::codec::{self, DecodeError, Decoded};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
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
    /// Damaged, cut short, or for another world. The message says which.
    Bad(String),
}

/// Reads and checks one save file for `seed`.
pub fn read_one(path: &Path, seed: u64) -> Read {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Read::Missing,
        Err(e) => return Read::Bad(format!("could not be read ({e})")),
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
    write_synced(&tmp, bytes)?;
    replace(&tmp, path)
}

/// Writes a player save for `seed`. The save already on disk becomes the backup, but only when it reads back
/// good: a damaged file is never copied over the last good backup.
pub fn write_player(root: &Path, seed: u64, bytes: &[u8]) -> io::Result<()> {
    let dir = world_dir(root, seed);
    fs::create_dir_all(&dir)?;
    let main = dir.join(PLAYER_FILE);
    let tmp = with_suffix(&main, "tmp");
    write_synced(&tmp, bytes)?;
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
