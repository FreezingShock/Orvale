//! A world's home point: the place `/home` goes to, set with `/sethome`. One small text file in the world's
//! folder, beside the player save. It is kept apart from the player save so the save format does not change.
use super::store::{read_backed, world_dir, write_atomic};
use std::{io, path::Path};

/// The file in each world's folder that holds the home point.
pub const HOME_FILE: &str = "home.txt";

/// The saved home point for `seed`: the feet's position as three numbers. None when none is set, or the file
/// does not read back as three numbers.
pub fn read(root: &Path, seed: u64) -> Option<[f32; 3]> {
    let path = world_dir(root, seed).join(HOME_FILE);
    read_backed(&path, "Your home point", |t| {
        parse(t).ok_or_else(|| "not three numbers".to_owned())
    })
    .value
}

/// Writes the home point for `seed`, replacing any earlier one.
pub fn write(root: &Path, seed: u64, at: [f32; 3]) -> io::Result<()> {
    let text = format!("{} {} {}\n", at[0], at[1], at[2]);
    write_atomic(&world_dir(root, seed).join(HOME_FILE), text.as_bytes())
}

fn parse(text: &str) -> Option<[f32; 3]> {
    let mut words = text
        .split_whitespace()
        .map(|w| w.parse::<f32>().ok().filter(|v| v.is_finite()));
    let x = words.next()??;
    let y = words.next()??;
    let z = words.next()??;
    if words.next().is_some() {
        return None;
    }
    Some([x, y, z])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("orvale_home_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn home_round_trips_and_is_per_world() {
        let root = dir("roundtrip");
        assert_eq!(read(&root, 7), None);
        write(&root, 7, [10.5, 47.0, -3.25]).unwrap();
        assert_eq!(read(&root, 7), Some([10.5, 47.0, -3.25]));
        // Another world keeps its own home.
        assert_eq!(read(&root, 8), None);
        write(&root, 7, [1.0, 2.0, 3.0]).unwrap();
        assert_eq!(read(&root, 7), Some([1.0, 2.0, 3.0]));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn damaged_home_files_read_as_none() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("1 2"), None);
        assert_eq!(parse("1 2 3 4"), None);
        assert_eq!(parse("1 two 3"), None);
        assert_eq!(parse("1 NaN 3"), None);
        assert_eq!(parse("1 2 3\n"), Some([1.0, 2.0, 3.0]));
    }
}
