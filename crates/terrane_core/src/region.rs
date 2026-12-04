//! Saves. Only chunks a player has changed are ever written, and each is stored as a delta over the seed: the
//! blocks the player put in it (`edit::Overrides`). Everything else regrows from the seed.
//! One file holds a 16x16x16 block of chunks, named `d.<x>.<y>.<z>.trn`. Files from the older whole-chunk saves
//! (`r.*.trn`) are left on disk and are not read.
//!
//! Also holds the whole-chunk codec (`encode` / `decode`) that the generated-chunk cache uses for its records.
use crate::{chunk::Chunk, edit::Overrides, ChunkPos};
use std::{
    collections::{HashMap, HashSet},
    fs, io,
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

/// Reads a region file. A damaged or unknown file gives an empty region rather than an error, so the world
/// still loads from the seed.
fn parse(bytes: &[u8]) -> RegionChunks {
    let mut map = HashMap::new();
    if bytes.get(0..4) != Some(MAGIC) {
        return map;
    }
    let Some(count) = bytes.get(4..8) else {
        return map;
    };
    let count = u32::from_le_bytes([count[0], count[1], count[2], count[3]]);
    let mut at = 8;
    for _ in 0..count {
        let Some(head) = bytes.get(at..at + 7) else {
            break;
        };
        let key = (head[0], head[1], head[2]);
        let len = u32::from_le_bytes([head[3], head[4], head[5], head[6]]) as usize;
        at += 7;
        let Some(body) = bytes.get(at..at + len) else {
            break;
        };
        map.insert(key, body.to_vec());
        at += len;
    }
    map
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
        })
    }

    fn path(&self, r: RKey) -> PathBuf {
        self.dir.join(format!("d.{}.{}.{}.trn", r.0, r.1, r.2))
    }

    fn region(&mut self, r: RKey) -> &mut RegionChunks {
        if !self.regions.contains_key(&r) {
            let map = match fs::read(self.path(r)) {
                Ok(b) => parse(&b),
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
            Ok(bytes) => parse(&bytes),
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
}
