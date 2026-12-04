//! Saves. Only chunks a player has changed are ever written, and each is stored as a delta over the seed: the
//! blocks the player put in it (`edit::Overrides`). Everything else regrows from the seed.
//! One file holds a 16x16x16 block of chunks, named `d.<x>.<y>.<z>.trn`. Files from the older whole-chunk saves
//! (`r.*.trn`) are left on disk and are not read.
//!
//! Also holds the whole-chunk codec (`encode` / `decode`) that the generated-chunk cache uses for its records.
use crate::{chunk::Chunk, edit::Overrides, ChunkPos};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{self, Write},
    path::PathBuf,
};

type RKey = (i32, i32, i32);
/// The chunks of one region, keyed by their position inside it, each as its encoded delta.
type RegionChunks = HashMap<(u8, u8, u8), Vec<u8>>;

const MAGIC: &[u8; 4] = b"TRN2";

pub struct RegionStore {
    dir: PathBuf,
    regions: HashMap<RKey, RegionChunks>,
    dirty: HashSet<RKey>,
    /// Regions whose file exists but could not be read. They are not written until a later read succeeds.
    unreadable: HashSet<RKey>,
    /// Regions whose file was read but is damaged (wrong header, cut short, or empty), with the file's own bytes.
    /// The readable chunks are used as usual. Before such a region is first written, its bytes are copied aside
    /// (see `keep_damaged_copy`), so the rewrite cannot destroy the edits that the damage hid.
    damaged: HashMap<RKey, Vec<u8>>,
}

fn split(p: ChunkPos) -> (RKey, (u8, u8, u8)) {
    (
        (p.x.div_euclid(16), p.y.div_euclid(16), p.z.div_euclid(16)),
        (
            p.x.rem_euclid(16) as u8,
            p.y.rem_euclid(16) as u8,
            p.z.rem_euclid(16) as u8,
        ),
    )
}

/// Encodes one whole chunk: its bits, palette, and run-length-packed indices.
pub fn encode(c: &Chunk) -> Vec<u8> {
    let mut o = vec![c.bits];
    o.extend((c.palette.len() as u16).to_le_bytes());
    o.extend(&c.palette);
    o.extend((c.data.len() as u32).to_le_bytes());
    let mut i = 0;
    while i < c.data.len() {
        let w = c.data[i];
        let mut n = 1usize;
        while i + n < c.data.len() && c.data[i + n] == w && n < 65535 {
            n += 1;
        }
        o.extend((n as u16).to_le_bytes());
        o.extend(w.to_le_bytes());
        i += n;
    }
    o
}

/// Reads what `encode` wrote. None when the bytes are cut short or damaged.
pub fn decode(b: &[u8]) -> Option<Chunk> {
    let bits = *b.first()?;
    let np = u16::from_le_bytes(b.get(1..3)?.try_into().ok()?) as usize;
    let palette = b.get(3..3 + np)?.to_vec();
    let mut at = 3 + np;
    let words = u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize;
    at += 4;
    // Each run is 10 bytes and holds at most 65535 words, so a header that promises more words than the
    // bytes left can hold is corrupt. Refuse it before allocating, or a bad length would abort the process.
    let runs_left = b.len().saturating_sub(at) / 10;
    if words > runs_left.saturating_mul(65535) {
        return None;
    }
    let mut data = Vec::with_capacity(words);
    while data.len() < words {
        let n = u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize;
        let w = u64::from_le_bytes(b.get(at + 2..at + 10)?.try_into().ok()?);
        at += 10;
        data.extend(std::iter::repeat_n(w, n));
    }
    Some(Chunk {
        palette,
        bits,
        data,
    })
}

/// Reads a region file. The map holds every chunk that could be read, so a damaged file still loads from the
/// seed plus its readable edits. The flag is false when the file is damaged: a wrong or missing header, a count
/// that runs past the end, or a record cut short. Then the map is partial, and the caller must keep the file's bytes.
fn parse(bytes: &[u8]) -> (RegionChunks, bool) {
    let mut map = HashMap::new();
    if bytes.get(0..4) != Some(MAGIC) {
        return (map, false);
    }
    let Some(count) = bytes.get(4..8) else {
        return (map, false);
    };
    let count = u32::from_le_bytes([count[0], count[1], count[2], count[3]]);
    let mut at = 8;
    for _ in 0..count {
        let Some(head) = bytes.get(at..at + 7) else {
            return (map, false);
        };
        let key = (head[0], head[1], head[2]);
        let len = u32::from_le_bytes([head[3], head[4], head[5], head[6]]) as usize;
        at += 7;
        let Some(body) = bytes.get(at..at + len) else {
            return (map, false);
        };
        map.insert(key, body.to_vec());
        at += len;
    }
    (map, true)
}

impl RegionStore {
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            regions: HashMap::new(),
            dirty: HashSet::new(),
            unreadable: HashSet::new(),
            damaged: HashMap::new(),
        })
    }

    fn path(&self, r: RKey) -> PathBuf {
        self.dir.join(format!("d.{}.{}.{}.trn", r.0, r.1, r.2))
    }

    fn region(&mut self, r: RKey) -> &mut RegionChunks {
        if !self.regions.contains_key(&r) {
            let map = match fs::read(self.path(r)) {
                Ok(b) => {
                    let (map, intact) = parse(&b);
                    if !intact {
                        eprintln!(
                            "save file {:?} is damaged; its readable edits load",
                            self.path(r)
                        );
                        self.damaged.insert(r, b);
                    }
                    map
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => HashMap::new(),
                Err(e) => {
                    // The file exists but cannot be read (a scanner holds it, say). Its saved edits are not
                    // known, so it is kept out of every write until `flush` can read it again.
                    eprintln!("save file {:?} could not be read: {e}", self.path(r));
                    self.unreadable.insert(r);
                    HashMap::new()
                }
            };
            self.regions.insert(r, map);
        }
        self.regions.get_mut(&r).unwrap()
    }

    /// Store the edits of one chunk. An empty delta removes the chunk from the save.
    pub fn save_edits(&mut self, pos: ChunkPos, edits: &Overrides) {
        let (r, l) = split(pos);
        self.region(r);
        let blocked = self.unreadable.contains(&r);
        let map = self.regions.get_mut(&r).unwrap();
        let changed = if edits.is_empty() {
            if blocked {
                // Keep a marker, so the saved edits of this chunk are not merged back in by `flush`.
                map.insert(l, Vec::new());
                true
            } else {
                map.remove(&l).is_some()
            }
        } else {
            map.insert(l, edits.encode());
            true
        };
        if changed {
            self.dirty.insert(r);
        }
    }

    /// The saved edits of one chunk, or None when the player never changed it.
    pub fn load_edits(&mut self, pos: ChunkPos) -> Option<Overrides> {
        let (r, l) = split(pos);
        self.region(r)
            .get(&l)
            .filter(|b| !b.is_empty())
            .and_then(|b| Overrides::decode(b))
    }

    /// The saved edits of every chunk whose position lies in the box `lo..hi` (per axis, `hi` exclusive). Each region
    /// the box touches is read once. Chunks the player never changed are not returned.
    pub fn load_edits_in(&mut self, lo: [i32; 3], hi: [i32; 3]) -> Vec<(ChunkPos, Overrides)> {
        let mut out = Vec::new();
        if (0..3).any(|a| lo[a] >= hi[a]) {
            return out;
        }
        let first = lo.map(|v| v.div_euclid(16));
        let last = hi.map(|v| (v - 1).div_euclid(16));
        for rx in first[0]..=last[0] {
            for ry in first[1]..=last[1] {
                for rz in first[2]..=last[2] {
                    for (&(lx, ly, lz), bytes) in self.region((rx, ry, rz)).iter() {
                        if bytes.is_empty() {
                            continue;
                        }
                        let p = [
                            rx * 16 + lx as i32,
                            ry * 16 + ly as i32,
                            rz * 16 + lz as i32,
                        ];
                        if (0..3).all(|a| p[a] >= lo[a] && p[a] < hi[a]) {
                            if let Some(ov) = Overrides::decode(bytes) {
                                out.push((ChunkPos::new(0, p[0], p[1], p[2]), ov));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Write every changed region file. Returns bytes written. A region that fails to write stays dirty, so the
    /// next flush tries again.
    pub fn flush(&mut self) -> io::Result<usize> {
        let mut total = 0;
        let mut failed = None;
        let changed: Vec<RKey> = self.dirty.iter().copied().collect();
        for r in changed {
            if self.unreadable.contains(&r) && !self.reread(r) {
                failed = Some(io::Error::other(format!(
                    "save file {:?} could not be read, so its edits were not written",
                    self.path(r)
                )));
                continue;
            }
            if self.damaged.contains_key(&r) {
                if let Err(e) = self.keep_damaged_copy(r) {
                    failed = Some(e);
                    continue;
                }
            }
            let map = &self.regions[&r];
            let mut keys: Vec<_> = map
                .iter()
                .filter(|(_, v)| !v.is_empty())
                .map(|(k, _)| *k)
                .collect();
            keys.sort_unstable();
            let mut o = MAGIC.to_vec();
            o.extend((keys.len() as u32).to_le_bytes());
            for k in keys {
                let v = &map[&k];
                o.extend([k.0, k.1, k.2]);
                o.extend((v.len() as u32).to_le_bytes());
                o.extend(v);
            }
            total += o.len();
            let tmp = self.path(r).with_extension("tmp");
            fs::write(&tmp, &o)?;
            fs::rename(tmp, self.path(r))?;
            self.dirty.remove(&r);
        } // write then rename, so a crash never leaves half a file
        match failed {
            Some(e) => Err(e),
            None => Ok(total),
        }
    }

    /// Reads a region that could not be read before, and merges its saved edits under this session's: a chunk
    /// edited or removed this session keeps that result. True when the region can be written now.
    fn reread(&mut self, r: RKey) -> bool {
        let saved = match fs::read(self.path(r)) {
            Ok(bytes) => {
                let (map, intact) = parse(&bytes);
                if !intact {
                    self.damaged.insert(r, bytes);
                }
                map
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => HashMap::new(),
            Err(_) => return false,
        };
        let map = self.regions.entry(r).or_default();
        for (k, v) in saved {
            map.entry(k).or_insert(v);
        }
        self.unreadable.remove(&r);
        true
    }

    /// Copies a damaged region's bytes to `d.x.y.z.trn.damaged`, or `.damaged.1`, `.damaged.2`, ... when a copy
    /// already exists, so no earlier copy is overwritten. The copy must be on disk before the region is rewritten.
    fn keep_damaged_copy(&mut self, r: RKey) -> io::Result<()> {
        let Some(bytes) = self.damaged.get(&r) else {
            return Ok(());
        };
        let base = self.path(r).display().to_string();
        let mut n = 0u32;
        loop {
            let name = if n == 0 {
                format!("{base}.damaged")
            } else {
                format!("{base}.damaged.{n}")
            };
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&name)
            {
                Ok(mut f) => {
                    f.write_all(bytes)?;
                    f.sync_all()?;
                    break;
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(e),
            }
        }
        self.damaged.remove(&r);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("terrane_damaged_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_complete_file_parses_as_intact() {
        let mut map = RegionChunks::new();
        map.insert((1, 2, 3), vec![9, 9]);
        let mut o = MAGIC.to_vec();
        o.extend(1u32.to_le_bytes());
        o.extend([1, 2, 3]);
        o.extend(2u32.to_le_bytes());
        o.extend([9, 9]);
        let (parsed, intact) = parse(&o);
        assert!(intact);
        assert_eq!(parsed, map);
    }

    #[test]
    fn a_file_cut_short_keeps_its_readable_chunks_and_is_flagged() {
        let mut o = MAGIC.to_vec();
        o.extend(2u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend(1u32.to_le_bytes());
        o.push(7);
        o.extend([2, 0, 0]);
        o.extend(5u32.to_le_bytes()); // promises 5 bytes, only 1 is here
        o.push(7);
        let (parsed, intact) = parse(&o);
        assert!(!intact);
        assert_eq!(parsed.get(&(1, 0, 0)), Some(&vec![7]));
        assert_eq!(parsed.len(), 1);
    }

    #[test]
    fn a_damaged_region_keeps_its_bytes_before_a_rewrite() {
        let dir = scratch("keep");
        let file = dir.join("d.0.0.0.trn");
        // Two chunks, the second cut short: the chunk at (1,0,0) is readable, the file is damaged.
        let mut o = MAGIC.to_vec();
        o.extend(2u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend(1u32.to_le_bytes());
        o.push(7);
        o.extend([2, 0, 0]);
        o.extend(3u32.to_le_bytes());
        o.extend([4, 4]); // 2 of the 3 promised bytes
        fs::write(&file, &o).unwrap();

        let mut store = RegionStore::open(&dir).unwrap();
        store.save_edits(
            ChunkPos {
                lod: 0,
                x: 5,
                y: 0,
                z: 0,
            },
            &{
                let mut e = Overrides::default();
                e.set(0, 3);
                e
            },
        );
        store.flush().unwrap();

        let copy = dir.join("d.0.0.0.trn.damaged");
        assert_eq!(
            fs::read(&copy).unwrap(),
            o,
            "the damaged bytes must be kept as they were"
        );
        // The rewrite is a valid file again, and it keeps the readable chunk.
        let (parsed, intact) = parse(&fs::read(&file).unwrap());
        assert!(intact);
        assert!(parsed.contains_key(&(1, 0, 0)));
        assert!(parsed.contains_key(&(5, 0, 0)));

        // A second damage gets its own copy and does not overwrite the first.
        fs::write(&file, b"junk").unwrap();
        let mut again = RegionStore::open(&dir).unwrap();
        again.save_edits(
            ChunkPos {
                lod: 0,
                x: 6,
                y: 0,
                z: 0,
            },
            &{
                let mut e = Overrides::default();
                e.set(0, 2);
                e
            },
        );
        again.flush().unwrap();
        assert_eq!(fs::read(&copy).unwrap(), o);
        assert_eq!(
            fs::read(dir.join("d.0.0.0.trn.damaged.1")).unwrap(),
            b"junk"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
