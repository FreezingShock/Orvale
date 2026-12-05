//! Saves. Only chunks a player has changed are ever written, and each is stored as a delta over the seed: the
//! blocks the player put in it (`edit::Overrides`). Everything else regrows from the seed.
//! One file holds a 16x16x16 block of chunks, named `d.<x>.<y>.<z>.trn`. Files from the older whole-chunk saves
//! (`r.*.trn`) are left on disk and are not read.
//!
//! Format `TRN3` (written now): a palette of block names at the start of the file, then the chunks. Each voxel of a
//! chunk's delta is a `u16` index and a `u8` palette slot (255 marks a removed plant), so a saved edit names its
//! block and means the same block whatever order the table has later. In memory a delta is `Overrides::encode`,
//! with the table's ids. Format `TRN2` (the earlier one) numbered blocks by their index in the old list. Those files
//! are read through `BlockIds::legacy` and rewritten as `TRN3` on the next flush.
//!
//! Also holds the whole-chunk codec (`encode` / `decode`) that the generated-chunk cache uses for its records.
use crate::{chunk::Chunk, edit::Overrides, ids::Names, ChunkPos, CS3};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{self, Write},
    path::PathBuf,
};

type RKey = (i32, i32, i32);
/// The chunks of one region, keyed by their position inside it, each as its encoded delta.
type RegionChunks = HashMap<(u8, u8, u8), Vec<u8>>;

/// The format this build writes: a palette of canonical block names (`namespace:name`), then the chunk records.
const MAGIC: &[u8; 4] = b"TRN4";
/// The palette format with bare block names. Read, and rewritten as `MAGIC` when the region is next saved.
const BARE_NAMES_MAGIC: &[u8; 4] = b"TRN3";
/// The format before names: each voxel's block is its number in the table.
const LEGACY_MAGIC: &[u8; 4] = b"TRN2";

/// How a save names its blocks: the table the edits are written with, and the names that old files number. An
/// unnamed store (`BlockIds::UNNAMED`, what engine tests use) writes each block as `#<number>` and reads it back
/// as that number.
#[derive(Clone, Copy, Debug)]
pub struct BlockIds {
    pub table: Names,
    /// Names of the blocks in an old `TRN2` file, by the number it wrote. Empty means the numbers are the ids.
    pub legacy: &'static [&'static str],
}

impl BlockIds {
    pub const UNNAMED: BlockIds = BlockIds {
        table: Names::new("unnamed", &[]),
        legacy: &[],
    };

    /// The name a block is written under: its canonical table name (`namespace:name`), or `#<number>` when the table
    /// has no such entry. Reading takes either form.
    pub fn name_for(&self, id: u8) -> String {
        match self.table.canonical_of(id as usize) {
            Some(name) => name,
            None if self.table.names.is_empty() => format!("#{id}"),
            None => String::new(),
        }
    }

    /// The block id a written name stands for, or None when this table has no such block.
    pub fn id_for(&self, name: &str) -> Option<u8> {
        if self.table.names.is_empty() {
            return name.strip_prefix('#')?.parse().ok();
        }
        self.table.id_of(name).and_then(|i| u8::try_from(i).ok())
    }

    /// The name an old `TRN2` file gave block number `b`.
    fn legacy_name(&self, b: u8) -> Option<String> {
        if self.legacy.is_empty() {
            return Some(format!("#{b}"));
        }
        self.legacy.get(b as usize).map(|n| (*n).to_owned())
    }
}

/// Re-numbers one chunk delta from the old `TRN2` format into the table's ids, in the in-memory form. None when it is
/// damaged or names a block the table does not have.
fn translate_legacy(raw: &[u8], ids: &BlockIds) -> Option<Vec<u8>> {
    let old = Overrides::decode(raw)?;
    let mut now = Overrides::default();
    for (i, b) in old.cells() {
        let name = ids.legacy_name(b)?;
        now.set(i, ids.id_for(&name)?);
    }
    for i in old.removed_plants() {
        now.remove_plant(i);
    }
    Some(now.encode())
}

pub struct RegionStore {
    ids: BlockIds,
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

/// A removed plant in a `TRN3` chunk record. Block slots are 0 to 254.
const PLANT_SLOT: u8 = 255;

/// The palette slot of each block id in the file being written (None: not in the palette yet).
type Slots = [Option<u8>; 256];

/// The file form of one chunk's delta: each block becomes a palette slot, named by the table. The palette grows as
/// new blocks appear. None when a block has no name in the table, or the palette would be full.
fn to_file_body(
    raw: &[u8],
    palette: &mut Vec<String>,
    slot_of: &mut Slots,
    ids: &BlockIds,
) -> Option<Vec<u8>> {
    let ov = Overrides::decode(raw)?;
    let mut o = Vec::with_capacity(ov.len() * 3);
    for (i, b) in ov.cells() {
        let slot = match slot_of[b as usize] {
            Some(s) => s,
            None => {
                let name = ids.name_for(b);
                if name.is_empty() {
                    return None;
                }
                let s = u8::try_from(palette.len())
                    .ok()
                    .filter(|&s| s != PLANT_SLOT)?;
                palette.push(name);
                slot_of[b as usize] = Some(s);
                s
            }
        };
        o.extend((i as u16).to_le_bytes());
        o.push(slot);
    }
    for i in ov.removed_plants() {
        o.extend((i as u16).to_le_bytes());
        o.push(PLANT_SLOT);
    }
    Some(o)
}

/// The in-memory form of one chunk's file record. None when it is cut short, has an index outside the chunk, or
/// uses a slot the palette does not have. A block the table no longer has is left out.
fn from_file_body(body: &[u8], slots: &[Option<u8>]) -> Option<Vec<u8>> {
    if !body.len().is_multiple_of(3) {
        return None;
    }
    let mut ov = Overrides::default();
    for e in body.chunks_exact(3) {
        let i = u16::from_le_bytes([e[0], e[1]]) as usize;
        if i >= CS3 {
            return None;
        }
        if e[2] == PLANT_SLOT {
            ov.remove_plant(i);
        } else if let Some(id) = slots.get(e[2] as usize)? {
            ov.set(i, *id);
        }
    }
    Some(ov.encode())
}

/// The chunk records that start at `at`: a `u32` count, then each as its position, a `u32` length and its bytes.
/// Returns the records as the file holds them and whether all of them were read.
fn records(bytes: &[u8], mut at: usize) -> (RegionChunks, bool) {
    let mut map = HashMap::new();
    let Some(count) = bytes.get(at..at + 4) else {
        return (map, false);
    };
    let count = u32::from_le_bytes([count[0], count[1], count[2], count[3]]);
    at += 4;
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

/// The layout of a `TRN4` (or `TRN3`) file: the magic, a `u16` count of palette names (each a length byte then its
/// bytes), then the chunk records. Returns the names, the records as the file holds them, and whether all of it was
/// read.
fn parse(bytes: &[u8]) -> (Vec<String>, RegionChunks, bool) {
    let damaged = || (Vec::new(), HashMap::new(), false);
    if !matches!(bytes.get(0..4), Some(m) if m == MAGIC || m == BARE_NAMES_MAGIC) {
        return damaged();
    }
    let Some(count) = bytes.get(4..6) else {
        return damaged();
    };
    let count = u16::from_le_bytes([count[0], count[1]]) as usize;
    let mut at = 6;
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        let Some(&len) = bytes.get(at) else {
            return damaged();
        };
        let len = len as usize;
        let Some(text) = bytes
            .get(at + 1..at + 1 + len)
            .and_then(|t| std::str::from_utf8(t).ok())
        else {
            return damaged();
        };
        names.push(text.to_owned());
        at += 1 + len;
    }
    let (map, intact) = records(bytes, at);
    (names, map, intact)
}

/// Applies `f` to each record, in the in-memory form. An empty record stays empty. A record `f` refuses is left out
/// and clears `intact`.
fn convert(
    raw: RegionChunks,
    mut intact: bool,
    f: impl Fn(&[u8]) -> Option<Vec<u8>>,
) -> (RegionChunks, bool) {
    let mut map = HashMap::new();
    for (key, body) in raw {
        if body.is_empty() {
            map.insert(key, body);
            continue;
        }
        match f(&body) {
            Some(v) => {
                map.insert(key, v);
            }
            None => intact = false,
        }
    }
    (map, intact)
}

/// Reads a region file in any known format into the in-memory form. The map holds every chunk that could be read, so
/// a damaged file still loads from the seed plus its readable edits. The flag is false when the file is damaged: then
/// the map is partial, and the caller must keep the file's bytes before it rewrites the file.
fn read_file(bytes: &[u8], ids: &BlockIds) -> (RegionChunks, bool) {
    if bytes.get(0..4) == Some(LEGACY_MAGIC) {
        let (raw, intact) = records(bytes, 4);
        return convert(raw, intact, |body| translate_legacy(body, ids));
    }
    let (names, raw, intact) = parse(bytes);
    let slots: Vec<Option<u8>> = names.iter().map(|n| ids.id_for(n)).collect();
    convert(raw, intact, |body| from_file_body(body, &slots))
}

impl RegionStore {
    /// A store whose blocks are unnamed (`BlockIds::UNNAMED`): the engine's own tests and tools.
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        Self::open_with(dir, BlockIds::UNNAMED)
    }

    /// A store that names its blocks with `ids`, so the game's saves read back with the same blocks.
    pub fn open_with(dir: impl Into<PathBuf>, ids: BlockIds) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self {
            ids,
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
                    let (map, intact) = read_file(&b, &self.ids);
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
            let ids = self.ids;
            let map = &self.regions[&r];
            let mut keys: Vec<_> = map
                .iter()
                .filter(|(_, v)| !v.is_empty())
                .map(|(k, _)| *k)
                .collect();
            keys.sort_unstable();
            let mut palette: Vec<String> = Vec::new();
            let mut slot_of: Slots = [None; 256];
            let mut records: Vec<((u8, u8, u8), Vec<u8>)> = Vec::with_capacity(keys.len());
            let mut namable = true;
            for k in keys {
                match to_file_body(&map[&k], &mut palette, &mut slot_of, &ids) {
                    Some(body) => records.push((k, body)),
                    None => {
                        namable = false;
                        break;
                    }
                }
            }
            if !namable {
                failed = Some(io::Error::other(format!(
                    "save file {:?}: a block in its edits has no name in the table, or there are too many block kinds",
                    self.path(r)
                )));
                continue;
            }
            let mut o = MAGIC.to_vec();
            o.extend((palette.len() as u16).to_le_bytes());
            for name in &palette {
                o.push(name.len() as u8);
                o.extend(name.as_bytes());
            }
            o.extend((records.len() as u32).to_le_bytes());
            for (k, body) in &records {
                o.extend([k.0, k.1, k.2]);
                o.extend((body.len() as u32).to_le_bytes());
                o.extend(body);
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
                let (map, intact) = read_file(&bytes, &self.ids);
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
        o.extend(0u16.to_le_bytes()); // no palette names
        o.extend(1u32.to_le_bytes());
        o.extend([1, 2, 3]);
        o.extend(2u32.to_le_bytes());
        o.extend([9, 9]);
        let (names, parsed, intact) = parse(&o);
        assert!(names.is_empty());
        assert!(intact);
        assert_eq!(parsed, map);
    }

    #[test]
    fn a_file_cut_short_keeps_its_readable_chunks_and_is_flagged() {
        let mut o = MAGIC.to_vec();
        o.extend(0u16.to_le_bytes());
        o.extend(2u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend(1u32.to_le_bytes());
        o.push(7);
        o.extend([2, 0, 0]);
        o.extend(5u32.to_le_bytes()); // promises 5 bytes, only 1 is here
        o.push(7);
        let (_, parsed, intact) = parse(&o);
        assert!(!intact);
        assert_eq!(parsed.get(&(1, 0, 0)), Some(&vec![7]));
        assert_eq!(parsed.len(), 1);
    }

    #[test]
    fn a_damaged_region_keeps_its_bytes_before_a_rewrite() {
        let dir = scratch("keep");
        let file = dir.join("d.0.0.0.trn");
        // Two chunks, the second cut short: the chunk at (1,0,0) is readable, the file is damaged. Its one voxel
        // (index 0) is block slot 0, which the palette names "#3" (an unnamed block 3).
        let mut o = MAGIC.to_vec();
        o.extend(1u16.to_le_bytes());
        o.extend([2, b'#', b'3']);
        o.extend(2u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend(3u32.to_le_bytes());
        o.extend([0, 0, 0]);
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
        let (_, parsed, intact) = parse(&fs::read(&file).unwrap());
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

    const NAMES: [&str; 4] = ["air", "stone", "dirt", "oak"];
    const REORDERED: [&str; 4] = ["oak", "dirt", "stone", "air"];
    const OLD: [&str; 3] = ["air", "stone", "grass"];

    #[test]
    fn a_saved_edit_keeps_its_block_after_the_table_is_reordered() {
        let dir = scratch("reorder");
        let before = BlockIds {
            table: Names::new("demo", &NAMES),
            legacy: &[],
        };
        let after = BlockIds {
            table: Names::new("demo", &REORDERED),
            legacy: &[],
        };
        let pos = ChunkPos::new(0, 1, 0, 0);
        let mut ov = Overrides::default();
        ov.set(0, 3); // oak
        ov.set(5, 1); // stone
        ov.remove_plant(9);
        let mut store = RegionStore::open_with(&dir, before).unwrap();
        store.save_edits(pos, &ov);
        store.flush().unwrap();
        let mut again = RegionStore::open_with(&dir, after).unwrap();
        let back = again.load_edits(pos).expect("the edit reads");
        assert_eq!(back.get(0), Some(0), "oak is id 0 in the reordered table");
        assert_eq!(back.get(5), Some(2), "stone is id 2 in the reordered table");
        assert!(back.plant_removed(9));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_name_the_table_no_longer_has_is_left_out_and_the_rest_reads() {
        let dir = scratch("gone");
        let before = BlockIds {
            table: Names::new("demo", &NAMES),
            legacy: &[],
        };
        let after = BlockIds {
            table: Names::new("demo", &["air", "stone", "dirt"]),
            legacy: &[],
        };
        let pos = ChunkPos::new(0, 1, 0, 0);
        let mut ov = Overrides::default();
        ov.set(0, 3); // oak, gone from the table
        ov.set(1, 1); // stone
        let mut store = RegionStore::open_with(&dir, before).unwrap();
        store.save_edits(pos, &ov);
        store.flush().unwrap();
        let mut again = RegionStore::open_with(&dir, after).unwrap();
        let back = again.load_edits(pos).expect("the chunk reads");
        assert_eq!(back.get(0), None);
        assert_eq!(back.get(1), Some(1));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_trn2_file_reads_through_the_legacy_names_and_is_rewritten_as_trn4() {
        let dir = scratch("legacy");
        let file = dir.join("d.0.0.0.trn");
        // One chunk at (1, 0, 0). Voxel 4 holds block number 2, which the old list calls "grass".
        let mut raw = Overrides::default();
        raw.set(4, 2);
        let body = raw.encode();
        let mut o = LEGACY_MAGIC.to_vec();
        o.extend(1u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend((body.len() as u32).to_le_bytes());
        o.extend(&body);
        fs::write(&file, &o).unwrap();

        let ids = BlockIds {
            table: Names::new("demo", &["air", "stone", "dirt", "grass"]),
            legacy: &OLD,
        };
        let pos = ChunkPos::new(0, 1, 0, 0);
        let mut store = RegionStore::open_with(&dir, ids).unwrap();
        let loaded = store.load_edits(pos).expect("the chunk's edit is read");
        assert_eq!(loaded.get(4), Some(3), "grass is id 3 in this table");
        store.save_edits(pos, &loaded);
        store.flush().unwrap();

        let bytes = fs::read(&file).unwrap();
        assert_eq!(&bytes[0..4], MAGIC, "rewritten in the named format");
        let mut again = RegionStore::open_with(&dir, ids).unwrap();
        assert_eq!(again.load_edits(pos).and_then(|e| e.get(4)), Some(3));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_trn3_file_with_bare_names_reads_and_is_rewritten_with_canonical_names() {
        let dir = scratch("trn3");
        let file = dir.join("d.0.0.0.trn");
        // One chunk at (1, 0, 0). Voxel 4 is palette slot 0, which the file names with the bare name `grass`.
        let body: [u8; 3] = [4, 0, 0];
        let mut o = BARE_NAMES_MAGIC.to_vec();
        o.extend(1u16.to_le_bytes());
        o.push(5);
        o.extend(b"grass");
        o.extend(1u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend((body.len() as u32).to_le_bytes());
        o.extend(body);
        fs::write(&file, &o).unwrap();

        let ids = BlockIds {
            table: Names::new("demo", &["air", "stone", "dirt", "grass"]),
            legacy: &OLD,
        };
        let pos = ChunkPos::new(0, 1, 0, 0);
        let mut store = RegionStore::open_with(&dir, ids).unwrap();
        let loaded = store.load_edits(pos).expect("the bare-named edit is read");
        assert_eq!(loaded.get(4), Some(3), "grass is id 3 in this table");
        store.save_edits(pos, &loaded);
        store.flush().unwrap();

        let bytes = fs::read(&file).unwrap();
        assert_eq!(&bytes[0..4], MAGIC, "rewritten as the current format");
        let named = b"demo:grass";
        assert!(
            bytes.windows(named.len()).any(|w| w == named),
            "the palette names the block with its namespace"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
