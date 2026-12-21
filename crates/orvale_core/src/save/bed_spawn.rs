//! A world's respawn bed: the bed last slept in (or used by day), set by using a bed. One small text file in the
//! world's folder beside the player save, so the save format does not change. It holds the bed's two cells, so a break
//! of either half can clear it, and the feet's place beside the bed, so a respawn needs no world access.
use super::store::{read_backed, remove_backed, world_dir, write_atomic};
use std::{io, path::Path};

/// The file in each world's folder that holds the respawn bed.
pub const BED_FILE: &str = "bed.txt";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedSpawn {
    pub foot: [i32; 3],
    pub head: [i32; 3],
    /// Where the feet stand on a respawn.
    pub feet: [f32; 3],
}

impl BedSpawn {
    /// Whether `cell` is either half of this bed.
    pub fn holds(&self, cell: [i32; 3]) -> bool {
        cell == self.foot || cell == self.head
    }
}

/// The saved respawn bed for `seed`, or `None` when none is set or the file does not read back.
pub fn read(root: &Path, seed: u64) -> Option<BedSpawn> {
    let path = world_dir(root, seed).join(BED_FILE);
    read_backed(&path, "Your bed", |t| {
        parse(t).ok_or_else(|| "not a bed".to_owned())
    })
    .value
}

/// Writes the respawn bed for `seed`, replacing any earlier one.
pub fn write(root: &Path, seed: u64, bed: &BedSpawn) -> io::Result<()> {
    let (f, h) = (bed.foot, bed.head);
    let text = format!(
        "{} {} {} {} {} {} {} {} {}\n",
        f[0], f[1], f[2], h[0], h[1], h[2], bed.feet[0], bed.feet[1], bed.feet[2]
    );
    write_atomic(&world_dir(root, seed).join(BED_FILE), text.as_bytes())
}

/// Forgets the respawn bed for `seed` (its bed was broken). A missing file is not an error.
pub fn clear(root: &Path, seed: u64) -> io::Result<()> {
    remove_backed(&world_dir(root, seed).join(BED_FILE))
}

fn parse(text: &str) -> Option<BedSpawn> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() != 9 {
        return None;
    }
    let i = |k: usize| words[k].parse::<i32>().ok();
    let f = |k: usize| words[k].parse::<f32>().ok().filter(|v| v.is_finite());
    Some(BedSpawn {
        foot: [i(0)?, i(1)?, i(2)?],
        head: [i(3)?, i(4)?, i(5)?],
        feet: [f(6)?, f(7)?, f(8)?],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("orvale_bed_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_bed_round_trips_per_world_and_clears() {
        let root = dir("roundtrip");
        let bed = BedSpawn {
            foot: [10, 47, -3],
            head: [11, 47, -3],
            feet: [10.5, 47.0, -2.5],
        };
        assert_eq!(read(&root, 7), None);
        write(&root, 7, &bed).unwrap();
        assert_eq!(read(&root, 7), Some(bed));
        assert_eq!(read(&root, 8), None);
        assert!(bed.holds([11, 47, -3]) && !bed.holds([12, 47, -3]));
        clear(&root, 7).unwrap();
        assert_eq!(read(&root, 7), None);
        clear(&root, 7).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn damaged_bed_files_read_as_none() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("1 2 3 4 5 6 7 8"), None);
        assert_eq!(parse("1 2 3 4 5 6 7 NaN 9"), None);
        assert_eq!(parse("1.5 2 3 4 5 6 7 8 9"), None);
        assert!(parse("1 2 3 4 5 6 7.5 8 9.25\n").is_some());
    }
}
