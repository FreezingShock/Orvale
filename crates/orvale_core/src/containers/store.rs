//! The per-world file of block contents: `saves/seed_<n>/containers.dat`, next to `player.sav`.
//!
//! It is its own file, so the player save format (v5, owned by the storage work) does not change. Text, one block per
//! group of lines, in block-position order, so the same contents always give the same bytes:
//!
//! ```text
//! ORVALE-CONTAINERS 1
//! block chest 12 64 -3
//! slot 0 cobble 99
//! slot 5 orvale:oak_log 3
//! block furnace 4 64 7 120 300 35
//! slot 0 orvale:iron_bars 8
//! end
//! ```
//!
//! A `block` line names the kind and position; a furnace's line carries burn left, burn total and progress. Only
//! non-empty slots are written. Reading is strict: a line that does not parse is an error, and the caller keeps the
//! damaged file rather than dropping its contents.

use super::{Container, Containers, Kind, Pos};
use crate::gameplay::inventory::Stack;
use crate::save::store::{read_backed, write_atomic};
use std::{io, path::Path};

/// The file name inside a world's folder.
pub const FILE: &str = "containers.dat";
const MAGIC: &str = "ORVALE-CONTAINERS";
const VERSION: u32 = 1;

/// Writes the containers as text.
pub fn encode(containers: &Containers) -> String {
    let mut out = format!("{MAGIC} {VERSION}\n");
    for (pos, c) in containers {
        match c.smelting {
            Some(s) => out.push_str(&format!(
                "block {} {} {} {} {} {} {} {}\n",
                c.kind.name(),
                pos[0],
                pos[1],
                pos[2],
                s.burn_left,
                s.burn_total,
                s.progress,
                s.xp
            )),
            None => out.push_str(&format!(
                "block {} {} {} {}\n",
                c.kind.name(),
                pos[0],
                pos[1],
                pos[2]
            )),
        }
        for (index, slot) in c.slots.iter().enumerate() {
            if let Some(Stack::Material { key, count }) = slot {
                out.push_str(&format!("slot {index} {key} {count}\n"));
            }
        }
    }
    out.push_str("end\n");
    out
}

/// Reads the text written by `encode`. A wrong header, a bad line, or a missing `end` is an error.
pub fn decode(text: &str) -> Result<Containers, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("empty file")?;
    let mut head = header.split(' ');
    if head.next() != Some(MAGIC) {
        return Err("not a containers file".into());
    }
    match head.next().and_then(|v| v.parse::<u32>().ok()) {
        Some(VERSION) => {}
        Some(v) if v > VERSION => return Err(format!("written by a newer Orvale (version {v})")),
        _ => return Err("unknown containers version".into()),
    }

    let mut out = Containers::new();
    let mut current: Option<(Pos, Container)> = None;
    let mut ended = false;
    for line in lines {
        let mut f = line.split(' ');
        match f.next() {
            Some("block") => {
                if let Some((pos, c)) = current.take() {
                    out.insert(pos, c);
                }
                let kind = f
                    .next()
                    .and_then(Kind::from_name)
                    .ok_or_else(|| format!("unknown block kind in `{line}`"))?;
                let pos = [
                    num(f.next(), line)?,
                    num(f.next(), line)?,
                    num(f.next(), line)?,
                ];
                let mut c = Container::new(kind);
                if c.smelting.is_some() {
                    let s = c.smelting.as_mut().expect("checked above");
                    s.burn_left = num(f.next(), line)?;
                    s.burn_total = num(f.next(), line)?;
                    s.progress = num(f.next(), line)?;
                    // The XP the furnace holds; older files leave it out.
                    s.xp = f.next().and_then(|w| w.parse().ok()).unwrap_or(0);
                }
                current = Some((pos, c));
            }
            Some("slot") => {
                let (_, c) = current
                    .as_mut()
                    .ok_or_else(|| format!("slot before a block: `{line}`"))?;
                let index: usize = num(f.next(), line)?;
                let key = f.next().ok_or_else(|| format!("no key in `{line}`"))?;
                let count: u32 = num(f.next(), line)?;
                let key = crate::save::codec::stack_key(key)
                    .ok_or_else(|| format!("unknown item `{key}` in `{line}`"))?;
                let slot = c
                    .slots
                    .get_mut(index)
                    .ok_or_else(|| format!("slot {index} is outside this block: `{line}`"))?;
                *slot = Some(Stack::Material { key, count });
            }
            Some("end") => {
                ended = true;
                break;
            }
            _ => return Err(format!("unreadable line `{line}`")),
        }
        if f.next().is_some() {
            return Err(format!("extra fields in `{line}`"));
        }
    }
    if let Some((pos, c)) = current.take() {
        out.insert(pos, c);
    }
    if !ended {
        return Err("cut short (no end line)".into());
    }
    Ok(out)
}

fn num<T: std::str::FromStr>(field: Option<&str>, line: &str) -> Result<T, String> {
    field
        .and_then(|f| f.parse().ok())
        .ok_or_else(|| format!("bad number in `{line}`"))
}

/// Reads the file in `world_folder`, falling back to its backup. A missing file is no containers. The flag is false
/// when the file must not be written over.
pub fn load(world_folder: &Path) -> (Containers, bool) {
    let l = read_backed(&world_folder.join(FILE), "Your chests and furnaces", decode);
    (l.value.unwrap_or_default(), l.writable)
}

/// Writes the containers into `world_folder`, atomically.
pub fn write(world_folder: &Path, containers: &Containers) -> io::Result<()> {
    write_atomic(&world_folder.join(FILE), encode(containers).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Containers {
        let mut c = Containers::new();
        let mut chest = Container::new(Kind::Chest);
        chest.slots[0] = Some(Stack::Material {
            key: "cobble",
            count: 99,
        });
        chest.slots[5] = Some(Stack::Material {
            key: "orvale:oak_log",
            count: 3,
        });
        c.insert([12, 64, -3], chest);
        let mut f = Container::new(Kind::Furnace);
        f.slots[0] = Some(Stack::Material {
            key: "cobble",
            count: 8,
        });
        f.smelting = Some(crate::containers::furnace::Smelting {
            burn_left: 120,
            burn_total: 300,
            progress: 35,
            xp: 4,
        });
        c.insert([4, 64, 7], f);
        c
    }

    #[test]
    fn a_round_trip_keeps_every_slot_and_the_furnace_state() {
        let original = sample();
        let text = encode(&original);
        assert_eq!(decode(&text).unwrap(), original);
    }

    #[test]
    fn the_same_contents_always_give_the_same_bytes() {
        assert_eq!(encode(&sample()), encode(&sample()));
    }

    #[test]
    fn a_cut_short_file_is_refused() {
        let text = encode(&sample());
        let cut = text.trim_end_matches("end\n");
        assert!(decode(cut).is_err());
    }

    #[test]
    fn a_newer_version_is_refused_not_guessed_at() {
        let text = encode(&sample()).replacen("ORVALE-CONTAINERS 1", "ORVALE-CONTAINERS 2", 1);
        assert!(decode(&text).unwrap_err().contains("newer"));
    }

    #[test]
    fn an_unknown_item_is_refused() {
        let text = "ORVALE-CONTAINERS 1\nblock chest 0 0 0\nslot 0 not_a_thing 1\nend\n";
        assert!(decode(text).is_err());
    }

    #[test]
    fn a_slot_outside_the_block_is_refused() {
        let text = "ORVALE-CONTAINERS 1\nblock furnace 0 0 0 0 0 0\nslot 9 cobble 1\nend\n";
        assert!(decode(text).is_err());
    }

    #[test]
    fn an_empty_world_writes_only_the_header_and_end() {
        let text = encode(&Containers::new());
        assert_eq!(text, "ORVALE-CONTAINERS 1\nend\n");
        assert!(decode(&text).unwrap().is_empty());
    }
}

/// Writes a world's containers only when they changed since the last write, the same way the player's `Saver` does.
/// Pure: the caller passes the folder and the contents. A world that must not be written (a capture run, or a save
/// from a newer Orvale) is opened with `writable` false, and nothing is written for it.
#[derive(Default)]
pub struct ContainerSaver {
    writable: bool,
    last: Option<(std::path::PathBuf, String)>,
}

impl ContainerSaver {
    /// Starts a world. Forgets the last write, so the first `save` writes whatever is there.
    pub fn open(&mut self, writable: bool) {
        self.writable = writable;
        self.last = None;
    }

    /// Writes `containers` into `world_folder` if they differ from the last write. Returns whether a file was written.
    pub fn save(&mut self, world_folder: &Path, containers: &Containers) -> io::Result<bool> {
        if !self.writable {
            return Ok(false);
        }
        let body = encode(containers);
        if self
            .last
            .as_ref()
            .is_some_and(|(dir, last)| dir == world_folder && *last == body)
        {
            return Ok(false);
        }
        write_atomic(&world_folder.join(FILE), body.as_bytes())?;
        self.last = Some((world_folder.to_path_buf(), body));
        Ok(true)
    }
}

#[cfg(test)]
mod saver_tests {
    use super::*;
    use std::fs;

    fn dir(name: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("orvale-containers-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn writes_once_then_only_when_contents_change() {
        let folder = dir("once");
        let mut saver = ContainerSaver::default();
        saver.open(true);
        let mut c = Containers::new();
        assert!(saver.save(&folder, &c).unwrap(), "first write");
        assert!(!saver.save(&folder, &c).unwrap(), "unchanged, no write");
        c.insert([1, 2, 3], Container::new(Kind::Chest));
        assert!(saver.save(&folder, &c).unwrap(), "changed, write");
        assert_eq!(load(&folder).0, c);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_read_only_world_is_never_written() {
        let folder = dir("readonly");
        let mut saver = ContainerSaver::default();
        saver.open(false);
        assert!(!saver.save(&folder, &Containers::new()).unwrap());
        assert!(!folder.join(FILE).exists());
        let _ = fs::remove_dir_all(&folder);
    }
}
