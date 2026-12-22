//! Saves. Only chunks a player has changed are ever written, and each is stored as a delta over the seed: the
//! blocks the player put in it (`edit::Overrides`). Everything else regrows from the seed.
//! One file holds a 16x16x16 block of chunks, named `d.<x>.<y>.<z>.trn`. Files from the older whole-chunk saves
//! (`r.*.trn`) are left on disk and are not read.
//!
//! Format `TRN5` (written now): the magic, then batches. A batch is a palette of block names, then chunk records. Each
//! voxel of a chunk's delta is a `u16` index and a `u8` palette slot (255 marks a removed plant), so a saved edit names
//! its block and means the same block whatever order the table has later. A record with no bytes removes that chunk's
//! edits. A flush appends one batch with only the chunks that changed, so its cost follows the edits, not the size of
//! the region. When the file holds many more records than there are chunks, the next flush writes it again as one
//! batch. Format `TRN4` is one batch of canonical names, and `TRN3` one batch of bare names. Those files are rewritten as
//! `TRN5` on the next flush. The earliest format, `TRN2` (numbered blocks), is no longer read. An older build reads a `TRN5` file as damaged and keeps a copy of it before it rewrites.
//!
//! Also holds the whole-chunk codec (`encode` / `decode`) that the generated-chunk cache uses for its records.
use crate::block::{BlockId, ID_SPACE};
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

/// The format this build writes: the magic, then batches of block names and chunk records (see the module docs).
const MAGIC: &[u8; 4] = b"TRN6";
/// One batch of canonical block names (`namespace:name`), then the chunk records. Read, and rewritten as `MAGIC` on the
/// next flush.
const NAMES_MAGIC: &[u8; 4] = b"TRN4";
/// One batch of bare block names. Read, and rewritten as `MAGIC` on the next flush.
const BARE_NAMES_MAGIC: &[u8; 4] = b"TRN3";
/// Records a batch may add beyond twice the chunks a region holds before the next flush rewrites the file.
const COMPACT_SLACK: usize = 64;

/// How a save names its blocks: the table the edits are written with, and the names that old files number. An
/// unnamed store (`BlockIds::UNNAMED`, what engine tests use) writes each block as `#<number>` and reads it back
/// as that number.
#[derive(Clone, Copy, Debug)]
pub struct BlockIds {
    pub table: Names,
    /// Retired names and the name each reads as now: a save that names the first reads the second, so a block that
    /// no longer generates still loads. Empty when nothing is retired.
    pub retired: &'static [(&'static str, &'static str)],
}

impl BlockIds {
    pub const UNNAMED: BlockIds = BlockIds {
        table: Names::new("unnamed", &[]),
        retired: &[],
    };

    /// The name a block is written under: its canonical table name (`namespace:name`), or `#<number>` when the table
    /// has no such entry. Reading takes either form.
    pub fn name_for(&self, id: BlockId) -> String {
        match self.table.canonical_of(id as usize) {
            Some(name) => name,
            None if self.table.names.is_empty() => format!("#{id}"),
            None => String::new(),
        }
    }

    /// The block id a written name stands for, or None when this table has no such block.
    pub fn id_for(&self, name: &str) -> Option<BlockId> {
        if self.table.names.is_empty() {
            return name.strip_prefix('#')?.parse().ok();
        }
        // A retired name reads as the name it became. Keys may carry a namespace (`ns:name`).
        let bare = name.rsplit(':').next().unwrap_or(name);
        let name = self
            .retired
            .iter()
            .find(|(old, _)| *old == bare)
            .map_or(name, |(_, new)| *new);
        self.table
            .id_of(name)
            .and_then(|i| BlockId::try_from(i).ok())
    }
}

pub struct RegionStore {
    ids: BlockIds,
    dir: PathBuf,
    regions: HashMap<RKey, RegionChunks>,
    /// The chunks changed since the last flush, by region. Only these are written.
    pending: HashMap<RKey, HashSet<(u8, u8, u8)>>,
    /// What each region's file holds, as it was read or last written (see `Log`).
    logs: HashMap<RKey, Log>,
    /// Regions whose file exists but could not be read. They are not written until a later read succeeds.
    unreadable: HashSet<RKey>,
    /// Regions whose file was read but is damaged (wrong header, cut short, or empty), with the file's own bytes.
    /// The readable chunks are used as usual. Before such a region is first written, its bytes are copied aside
    /// (see `keep_damaged_copy`), so the rewrite cannot destroy the edits that the damage hid.
    damaged: HashMap<RKey, Vec<u8>>,
    /// Regions written by a newer build. They are neither loaded nor written.
    newer: HashSet<RKey>,
    /// Regions whose file as it stood before this session's first write is already kept as `.bak`.
    backed_up: HashSet<RKey>,
    /// Lines for the player about files that were damaged or left alone. Taken by `take_notes`.
    notes: Vec<String>,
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
    o.extend(c.palette.iter().flat_map(|b| b.to_le_bytes()));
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
    let palette: Vec<BlockId> = b
        .get(3..3 + 2 * np)?
        .chunks_exact(2)
        .map(|e| BlockId::from_le_bytes([e[0], e[1]]))
        .collect();
    let mut at = 3 + 2 * np;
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
type Slots = Vec<Option<u8>>;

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
fn from_file_body(body: &[u8], slots: &[Option<BlockId>]) -> Option<Vec<u8>> {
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

/// One chunk record as the file holds it: its position in the region, and its bytes (empty when it removes the
/// chunk's edits).
type Record = ((u8, u8, u8), Vec<u8>);

/// A batch's palette: a `u16` count of block names, each a length byte then its bytes. Returns the names read, the
/// offset after them, and whether all of them were there.
fn palette(bytes: &[u8], mut at: usize) -> (Vec<String>, usize, bool) {
    let Some(count) = bytes.get(at..at + 2) else {
        return (Vec::new(), at, false);
    };
    let count = u16::from_le_bytes([count[0], count[1]]) as usize;
    at += 2;
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        let Some(&len) = bytes.get(at) else {
            return (names, at, false);
        };
        let len = len as usize;
        let Some(text) = bytes
            .get(at + 1..at + 1 + len)
            .and_then(|t| std::str::from_utf8(t).ok())
        else {
            return (names, at, false);
        };
        names.push(text.to_owned());
        at += 1 + len;
    }
    (names, at, true)
}

/// The chunk records that start at `at`: a `u32` count, then each as its position, a `u32` length and its bytes.
/// Returns the records read, the offset after them, and whether all of them were there.
fn records(bytes: &[u8], mut at: usize) -> (Vec<Record>, usize, bool) {
    let mut out = Vec::new();
    let Some(count) = bytes.get(at..at + 4) else {
        return (out, at, false);
    };
    let count = u32::from_le_bytes([count[0], count[1], count[2], count[3]]);
    at += 4;
    for _ in 0..count {
        let Some(head) = bytes.get(at..at + 7) else {
            return (out, at, false);
        };
        let key = (head[0], head[1], head[2]);
        let len = u32::from_le_bytes([head[3], head[4], head[5], head[6]]) as usize;
        at += 7;
        let Some(body) = bytes.get(at..at + len) else {
            return (out, at, false);
        };
        out.push((key, body.to_vec()));
        at += len;
    }
    (out, at, true)
}

/// One batch at `at`: its palette, then its records. Returns the names, the records, the offset after the batch, and
/// whether the whole batch was there. Records read before a cut are kept.
fn batch(bytes: &[u8], at: usize) -> (Vec<String>, Vec<Record>, usize, bool) {
    let (names, at, whole) = palette(bytes, at);
    if !whole {
        return (names, Vec::new(), at, false);
    }
    let (recs, end, whole) = records(bytes, at);
    (names, recs, end, whole)
}

/// Applies `f` to each record, in the in-memory form. An empty record stays empty, and it removes the chunk's edits. A
/// record `f` refuses is left out and clears `intact`.
fn convert(
    raw: Vec<Record>,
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

/// Puts one batch's records into the in-memory form, using the batch's own palette.
fn resolve(
    names: Vec<String>,
    raw: Vec<Record>,
    whole: bool,
    ids: &BlockIds,
) -> (RegionChunks, bool) {
    let slots: Vec<Option<BlockId>> = names.iter().map(|n| ids.id_for(n)).collect();
    convert(raw, whole, |body| from_file_body(body, &slots))
}

/// What a region file holds: how many records it has, and whether a new batch can be added to its end. Only an intact
/// `TRN5` file takes a batch; every other file is rewritten whole on its next flush.
#[derive(Clone, Copy, Debug, Default)]
struct Log {
    records: usize,
    appendable: bool,
}

/// Whether the file is in a format later than the one this build writes (`TRN7` and up).
fn is_newer(bytes: &[u8]) -> bool {
    matches!(bytes, [b'T', b'R', b'N', v, ..] if v.is_ascii_digit() && *v > MAGIC[3])
}

/// `d.0.0.0.trn` is backed up as `d.0.0.0.trn.bak`.
fn backup_path(path: &std::path::Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    name.into()
}

/// Reads a region file in any known format into the in-memory form. The map holds every chunk that could be read, so
/// a damaged file still loads from the seed plus its readable edits. The flag is false when the file is damaged: then
/// the map is partial, and the caller must keep the file's bytes before it rewrites the file.
fn read_file(bytes: &[u8], ids: &BlockIds) -> (RegionChunks, bool, Log) {
    let head = bytes.get(0..4);
    let mut log = Log::default();
    if head == Some(NAMES_MAGIC) || head == Some(BARE_NAMES_MAGIC) {
        let (names, raw, _, whole) = batch(bytes, 4);
        log.records = raw.len();
        let (map, intact) = resolve(names, raw, whole, ids);
        return (map, intact, log);
    }
    if head != Some(MAGIC) {
        return (HashMap::new(), false, log);
    }
    let mut map = RegionChunks::new();
    let mut intact = true;
    let mut at = 4;
    while at < bytes.len() {
        let (names, raw, end, whole) = batch(bytes, at);
        log.records += raw.len();
        let (part, ok) = resolve(names, raw, whole, ids);
        // A later batch overrides an earlier one, so a removed chunk's empty record hides its older edits.
        map.extend(part);
        intact &= ok;
        if !whole {
            break;
        }
        at = end;
    }
    log.appendable = intact;
    (map, intact, log)
}

/// One batch for `keys`: the palette of the blocks they use, then each key's record. A key with no edits in `map` gets
/// an empty record, which removes its chunk's edits. None when a block has no name in the table, or the palette would
/// be full.
fn encode_batch(map: &RegionChunks, keys: &[(u8, u8, u8)], ids: &BlockIds) -> Option<Vec<u8>> {
    let mut palette: Vec<String> = Vec::new();
    let mut slot_of: Slots = vec![None; ID_SPACE];
    let mut records: Vec<Record> = Vec::with_capacity(keys.len());
    for &k in keys {
        let body = match map.get(&k) {
            Some(raw) if !raw.is_empty() => to_file_body(raw, &mut palette, &mut slot_of, ids)?,
            _ => Vec::new(),
        };
        records.push((k, body));
    }
    let mut o = Vec::new();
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
    Some(o)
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
            pending: HashMap::new(),
            logs: HashMap::new(),
            unreadable: HashSet::new(),
            damaged: HashMap::new(),
            newer: HashSet::new(),
            backed_up: HashSet::new(),
            notes: Vec::new(),
        })
    }

    fn path(&self, r: RKey) -> PathBuf {
        self.dir.join(format!("d.{}.{}.{}.trn", r.0, r.1, r.2))
    }

    /// Lines for the player since the last call.
    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    fn note(&mut self, text: &str) {
        if !self.notes.iter().any(|n| n == text) {
            self.notes.push(text.to_owned());
        }
    }

    /// One region's chunks as they are on disk. A damaged or missing file is filled in from its backup, under
    /// whatever of the file still reads, and is written whole again by the next flush.
    fn read_region(&mut self, r: RKey) -> io::Result<(RegionChunks, Log)> {
        let path = self.path(r);
        let bytes = match fs::read(&path) {
            Ok(b) => Some(b),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        if bytes.as_deref().is_some_and(is_newer) {
            eprintln!("save file {path:?} is from a newer version");
            self.newer.insert(r);
            self.note("Part of this world was saved by a newer version. It is not shown, and changes there are not kept.");
            return Ok((HashMap::new(), Log::default()));
        }
        let (mut map, intact, log) = match &bytes {
            Some(b) => read_file(b, &self.ids),
            None => (HashMap::new(), true, Log::default()),
        };
        if intact && bytes.is_some() {
            return Ok((map, log));
        }
        let backup = fs::read(backup_path(&path)).ok();
        if bytes.is_none() && backup.is_none() {
            return Ok((map, log));
        }
        eprintln!("save file {path:?} is damaged or missing; reading what is left");
        let restored = backup.is_some();
        if let Some(b) = backup {
            for (k, v) in read_file(&b, &self.ids).0 {
                map.entry(k).or_insert(v);
            }
        }
        self.note(if restored {
            "A damaged part of this world was recovered from its backup. Your latest changes there may be missing."
        } else {
            "A part of this world was damaged and had no backup. What could still be read was kept."
        });
        if let Some(b) = bytes {
            self.damaged.insert(r, b);
        }
        // Written again by the next flush, so the player is told once.
        self.pending.entry(r).or_default();
        Ok((map, Log::default()))
    }

    /// Keeps the file as it was before this session's first write to it, as `.bak`. A failure (a full disk, say)
    /// does not stop the save.
    fn back_up(&mut self, r: RKey) {
        if self.backed_up.contains(&r) || self.damaged.contains_key(&r) {
            return;
        }
        let path = self.path(r);
        let tmp = path.with_extension("bak-tmp");
        match fs::copy(&path, &tmp).and_then(|_| fs::rename(&tmp, backup_path(&path))) {
            Ok(()) => {
                self.backed_up.insert(r);
            }
            Err(_) => {
                let _ = fs::remove_file(&tmp);
            }
        }
    }

    fn region(&mut self, r: RKey) -> &mut RegionChunks {
        if !self.regions.contains_key(&r) {
            let (map, log) = match self.read_region(r) {
                Ok(found) => found,
                Err(e) => {
                    // The file exists but cannot be read (a scanner holds it, say). Its saved edits are not
                    // known, so it is kept out of every write until `flush` can read it again.
                    eprintln!("save file {:?} could not be read: {e}", self.path(r));
                    self.unreadable.insert(r);
                    (HashMap::new(), Log::default())
                }
            };
            self.logs.insert(r, log);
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
            self.pending.entry(r).or_default().insert(l);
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
        let changed: Vec<RKey> = self.pending.keys().copied().collect();
        for r in changed {
            if self.unreadable.contains(&r) && !self.reread(r) {
                failed = Some(io::Error::other(format!(
                    "save file {:?} could not be read, so its edits were not written",
                    self.path(r)
                )));
                continue;
            }
            if self.newer.contains(&r) {
                failed = Some(io::Error::other(
                    "part of this world was saved by a newer version, so changes there are not kept",
                ));
                continue;
            }
            self.back_up(r);
            if self.damaged.contains_key(&r) {
                if let Err(e) = self.keep_damaged_copy(r) {
                    failed = Some(e);
                    continue;
                }
            }
            let mut chunks: Vec<(u8, u8, u8)> = self.pending[&r].iter().copied().collect();
            chunks.sort_unstable();
            match self.write_region(r, &chunks) {
                Ok(n) => {
                    total += n;
                    self.pending.remove(&r);
                }
                // The changes stay pending, so the next flush tries again.
                Err(e) => failed = Some(e),
            }
        }
        match failed {
            Some(e) => Err(e),
            None => Ok(total),
        }
    }

    /// Writes one region's changes. An intact `TRN5` file takes a batch of just the changed chunks, appended at its
    /// end. Any other file, or one whose records have grown past `2 * chunks + COMPACT_SLACK`, is written whole as one
    /// batch, through a temporary file, so a crash never leaves half a file. Returns the bytes written.
    fn write_region(&mut self, r: RKey, changed: &[(u8, u8, u8)]) -> io::Result<usize> {
        let path = self.path(r);
        let map = &self.regions[&r];
        let log = self.logs.get(&r).copied().unwrap_or_default();
        let live = map.values().filter(|v| !v.is_empty()).count();
        let append = log.appendable && log.records + changed.len() <= 2 * live + COMPACT_SLACK;
        let keys: Vec<(u8, u8, u8)> = if append {
            changed.to_vec()
        } else {
            let mut all: Vec<(u8, u8, u8)> = map
                .iter()
                .filter(|(_, v)| !v.is_empty())
                .map(|(k, _)| *k)
                .collect();
            all.sort_unstable();
            all
        };
        let Some(body) = encode_batch(map, &keys, &self.ids) else {
            return Err(io::Error::other(format!(
                "save file {path:?}: a block in its edits has no name in the table, or there are too many block kinds"
            )));
        };
        if append {
            let written = fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&path)
                .and_then(|mut f| f.write_all(&body));
            match written {
                Ok(()) => {
                    self.logs.insert(
                        r,
                        Log {
                            records: log.records + keys.len(),
                            appendable: true,
                        },
                    );
                    Ok(body.len())
                }
                Err(e) => {
                    // A failed append can leave a part batch at the end. The next write rewrites the file whole.
                    self.logs.insert(
                        r,
                        Log {
                            appendable: false,
                            ..log
                        },
                    );
                    Err(e)
                }
            }
        } else {
            let mut o = MAGIC.to_vec();
            o.extend(&body);
            let tmp = path.with_extension("tmp");
            // On disk before the rename, so a power cut cannot leave an empty file under the real name.
            let done = fs::File::create(&tmp)
                .and_then(|mut f| f.write_all(&o).and_then(|()| f.sync_all()))
                .and_then(|()| fs::rename(&tmp, &path));
            if let Err(e) = done {
                let _ = fs::remove_file(&tmp);
                return Err(e);
            }
            self.logs.insert(
                r,
                Log {
                    records: keys.len(),
                    appendable: true,
                },
            );
            Ok(o.len())
        }
    }

    /// Reads a region that could not be read before, and merges its saved edits under this session's: a chunk
    /// edited or removed this session keeps that result. True when the region can be written now.
    fn reread(&mut self, r: RKey) -> bool {
        let Ok((saved, log)) = self.read_region(r) else {
            return false;
        };
        let map = self.regions.entry(r).or_default();
        for (k, v) in saved {
            map.entry(k).or_insert(v);
        }
        self.logs.insert(r, log);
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

    /// A voxel edit that sets index 0 to `block`, as `Overrides::encode` writes it.
    fn one_voxel(block: BlockId) -> Vec<u8> {
        let mut e = Overrides::default();
        e.set(0, block);
        e.encode()
    }

    #[test]
    fn a_complete_file_reads_as_intact_and_can_take_a_batch() {
        // One batch, one chunk at (1, 2, 3). Its voxel 0 is palette slot 0, named "#3".
        let mut o = MAGIC.to_vec();
        o.extend(1u16.to_le_bytes());
        o.extend([2, b'#', b'3']);
        o.extend(1u32.to_le_bytes());
        o.extend([1, 2, 3]);
        o.extend(3u32.to_le_bytes());
        o.extend([0, 0, 0]);
        let (parsed, intact, log) = read_file(&o, &BlockIds::UNNAMED);
        assert!(intact);
        assert!(log.appendable);
        assert_eq!(log.records, 1);
        assert_eq!(parsed.get(&(1, 2, 3)), Some(&one_voxel(3)));
    }

    #[test]
    fn a_file_cut_short_keeps_its_readable_chunks_and_is_flagged() {
        let mut o = MAGIC.to_vec();
        o.extend(1u16.to_le_bytes());
        o.extend([2, b'#', b'3']);
        o.extend(2u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend(3u32.to_le_bytes());
        o.extend([0, 0, 0]);
        o.extend([2, 0, 0]);
        o.extend(5u32.to_le_bytes()); // promises 5 bytes, only 1 is here
        o.push(7);
        let (parsed, intact, log) = read_file(&o, &BlockIds::UNNAMED);
        assert!(!intact);
        assert!(
            !log.appendable,
            "a damaged file is rewritten whole, never appended to"
        );
        assert_eq!(parsed.get(&(1, 0, 0)), Some(&one_voxel(3)));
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
        let (parsed, intact, _) = read_file(&fs::read(&file).unwrap(), &BlockIds::UNNAMED);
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

    #[test]
    fn a_saved_edit_keeps_its_block_after_the_table_is_reordered() {
        let dir = scratch("reorder");
        let before = BlockIds {
            table: Names::new("demo", &NAMES),
            retired: &[],
        };
        let after = BlockIds {
            table: Names::new("demo", &REORDERED),
            retired: &[],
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
            retired: &[],
        };
        let after = BlockIds {
            table: Names::new("demo", &["air", "stone", "dirt"]),
            retired: &[],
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
    fn a_retired_name_reads_as_the_name_it_became() {
        let dir = scratch("retired");
        let before = BlockIds {
            table: Names::new("demo", &["air", "stone", "moss"]),
            retired: &[],
        };
        // `moss` is retired into `grass`, which the new table holds at id 2.
        let after = BlockIds {
            table: Names::new("demo", &["air", "stone", "grass", "moss"]),
            retired: &[("moss", "grass")],
        };
        let pos = ChunkPos::new(0, 1, 0, 0);
        let mut ov = Overrides::default();
        ov.set(0, 2); // moss
        let mut store = RegionStore::open_with(&dir, before).unwrap();
        store.save_edits(pos, &ov);
        store.flush().unwrap();
        let mut again = RegionStore::open_with(&dir, after).unwrap();
        let back = again.load_edits(pos).expect("the chunk reads");
        assert_eq!(back.get(0), Some(2), "moss loads as grass");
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
            retired: &[],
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

    /// Edits that set voxel `i` to `block`, and nothing else.
    fn voxel(i: usize, block: BlockId) -> Overrides {
        let mut o = Overrides::default();
        o.set(i, block);
        o
    }

    #[test]
    fn a_flush_after_one_change_appends_only_that_chunk() {
        let dir = scratch("append");
        let file = dir.join("d.0.0.0.trn");
        let mut store = RegionStore::open(&dir).unwrap();
        for x in 0..10 {
            store.save_edits(ChunkPos::new(0, x, 0, 0), &voxel(0, 1 + x as BlockId));
        }
        store.flush().unwrap();
        let before = fs::read(&file).unwrap();

        store.save_edits(ChunkPos::new(0, 4, 0, 0), &voxel(9, 7));
        let written = store.flush().unwrap();
        let after = fs::read(&file).unwrap();
        assert!(
            written < before.len() / 4,
            "one batch, not the whole region: {written} of {} bytes",
            before.len()
        );
        assert_eq!(
            &after[..before.len()],
            &before[..],
            "the earlier batch is unchanged"
        );

        let mut again = RegionStore::open(&dir).unwrap();
        for x in 0..10 {
            let pos = ChunkPos::new(0, x, 0, 0);
            let loaded = again.load_edits(pos).expect("every chunk is saved");
            if x == 4 {
                assert_eq!(loaded.get(9), Some(7));
                assert_eq!(
                    loaded.get(0),
                    None,
                    "the new edit replaces the chunk's edits"
                );
            } else {
                assert_eq!(loaded.get(0), Some(1 + x as BlockId));
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_removed_chunk_stays_removed_after_a_reopen() {
        let dir = scratch("removed");
        let gone = ChunkPos::new(0, 1, 0, 0);
        let kept = ChunkPos::new(0, 2, 0, 0);
        let mut store = RegionStore::open(&dir).unwrap();
        store.save_edits(gone, &voxel(0, 5));
        store.save_edits(kept, &voxel(0, 6));
        store.flush().unwrap();
        store.save_edits(gone, &Overrides::default());
        store.flush().unwrap();

        let mut again = RegionStore::open(&dir).unwrap();
        assert!(again.load_edits(gone).is_none(), "the removal is saved");
        assert_eq!(again.load_edits(kept).and_then(|o| o.get(0)), Some(6));

        again.save_edits(gone, &voxel(3, 4));
        again.flush().unwrap();
        let mut last = RegionStore::open(&dir).unwrap();
        let back = last.load_edits(gone).expect("the chunk was edited again");
        assert_eq!(back.get(3), Some(4));
        assert_eq!(back.get(0), None, "the old edit does not come back");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_log_that_grows_past_its_chunks_is_written_whole_again() {
        let dir = scratch("compact");
        let file = dir.join("d.0.0.0.trn");
        let pos = ChunkPos::new(0, 1, 0, 0);
        let mut store = RegionStore::open(&dir).unwrap();
        for round in 0..300u32 {
            store.save_edits(pos, &voxel(0, 1 + (round % 40) as BlockId));
            store.flush().unwrap();
        }
        // Each batch of this chunk is about 25 bytes. Without compaction 300 of them would be about 7,500 bytes.
        let len = fs::metadata(&file).unwrap().len();
        assert!(len < 4_000, "300 changes to one chunk take {len} bytes");
        let mut again = RegionStore::open(&dir).unwrap();
        assert_eq!(
            again.load_edits(pos).and_then(|o| o.get(0)),
            Some(1 + (299 % 40) as BlockId)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_trn4_file_reads_through_its_names_and_is_rewritten_as_trn5() {
        let dir = scratch("trn4");
        let file = dir.join("d.0.0.0.trn");
        // One chunk at (1, 0, 0). Voxel 4 is palette slot 0, named with its namespace.
        let body: [u8; 3] = [4, 0, 0];
        let mut o = NAMES_MAGIC.to_vec();
        o.extend(1u16.to_le_bytes());
        o.push(10);
        o.extend(b"demo:grass");
        o.extend(1u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend((body.len() as u32).to_le_bytes());
        o.extend(body);
        fs::write(&file, &o).unwrap();

        let ids = BlockIds {
            table: Names::new("demo", &["air", "stone", "dirt", "grass"]),
            retired: &[],
        };
        let pos = ChunkPos::new(0, 1, 0, 0);
        let mut store = RegionStore::open_with(&dir, ids).unwrap();
        assert_eq!(store.load_edits(pos).and_then(|e| e.get(4)), Some(3));
        store.save_edits(ChunkPos::new(0, 2, 0, 0), &voxel(0, 1));
        store.flush().unwrap();

        assert_eq!(
            &fs::read(&file).unwrap()[0..4],
            MAGIC,
            "rewritten as the current format"
        );
        let mut again = RegionStore::open_with(&dir, ids).unwrap();
        assert_eq!(again.load_edits(pos).and_then(|e| e.get(4)), Some(3));
        assert!(again.load_edits(ChunkPos::new(0, 2, 0, 0)).is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_cut_batch_keeps_the_batches_before_it() {
        let dir = scratch("cut_batch");
        let file = dir.join("d.0.0.0.trn");
        // Batch one: chunk (1, 0, 0), voxel 0 is "#3". Batch two: chunk (2, 0, 0), cut short.
        let mut o = MAGIC.to_vec();
        o.extend(1u16.to_le_bytes());
        o.extend([2, b'#', b'3']);
        o.extend(1u32.to_le_bytes());
        o.extend([1, 0, 0]);
        o.extend(3u32.to_le_bytes());
        o.extend([0, 0, 0]);
        o.extend(1u16.to_le_bytes());
        o.extend([2, b'#', b'4']);
        o.extend(1u32.to_le_bytes());
        o.extend([2, 0, 0]);
        o.extend(3u32.to_le_bytes());
        o.push(0); // promises 3 bytes, one is here
        fs::write(&file, &o).unwrap();

        let (map, intact, log) = read_file(&o, &BlockIds::UNNAMED);
        assert!(!intact);
        assert!(!log.appendable);
        assert_eq!(map.get(&(1, 0, 0)), Some(&voxel(0, 3).encode()));
        assert!(!map.contains_key(&(2, 0, 0)));

        let mut store = RegionStore::open(&dir).unwrap();
        store.save_edits(ChunkPos::new(0, 3, 0, 0), &voxel(0, 5));
        store.flush().unwrap();
        assert_eq!(
            fs::read(dir.join("d.0.0.0.trn.damaged")).unwrap(),
            o,
            "the file as it was is kept"
        );
        let (map, intact, log) = read_file(&fs::read(&file).unwrap(), &BlockIds::UNNAMED);
        assert!(intact);
        assert!(log.appendable);
        assert!(map.contains_key(&(1, 0, 0)) && map.contains_key(&(3, 0, 0)));
        let _ = fs::remove_dir_all(&dir);
    }
}
