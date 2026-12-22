//! A persistent cache of generated chunks and their column sets. `Generator::generate` and `Generator::columns`
//! are pure functions of the seed, the position and the generator's code, so their output can be written to
//! disk once and read back on the next visit or the next run. Player edits are not stored here: they live in
//! `region.rs` and take priority over this cache, so the cache only ever holds unedited terrain.
//!
//! Layout: `<base>/v<hash>/seed_<seed>/L<lod>_<rx>_<ry>_<rz>.gen`, one file per 8x8x8 chunks at one level.
//! A chunk's record is in the file for its chunk position. A column set (the 32x32 columns under one chunk
//! footprint, shared by every chunk stacked on it) is a record in the file for its (level, x, z) with the top
//! bit of its slot set, so it is stored once rather than once per chunk.
//!
//! `<hash>` covers the generator's source files and the file format (see `SOURCES`). A folder for any other
//! hash can never be read again, so `open` deletes it. Files are capped at `DISK_CAP` in total; the least
//! recently written go first.
//!
//! Writes happen on a background thread. Flushing hands the finished region bytes to that thread and returns;
//! `sync` waits for them, and dropping the cache waits too. One `GenCache` per process per base folder.
use crate::{
    block::Block,
    chunk::Chunk,
    region,
    terrain::{Biome, Column},
    ChunkPos, CS,
};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread::JoinHandle,
    time::SystemTime,
};

/// Bumped by hand when the cache file layout changes. The generator's own code is hashed in `SOURCES`.
const FORMAT: u32 = 3;
const MAGIC: &[u8; 4] = b"GEN1";
/// Chunks per region side. 8 x 8 x 8 = 512 chunk slots per file.
const SIDE: i32 = 8;
/// Set on the slot of a column set. Chunk slots are 0..512, so the top bit is free.
const COLUMN_SLOT: u16 = 0x8000;
/// Bytes of one column before run-length coding: height, water, fall, low, top, biome, tree density, grass, then
/// the terrain blocks cover, rock and deep (u16 each).
const COLUMN_BYTES: usize = 28;
/// The columns under one chunk footprint.
const SET_LEN: usize = CS * CS;
/// The cache folder stays under this many bytes. Oldest-written files are deleted first.
pub const DISK_CAP: u64 = 512 << 20;
/// Encoded records waiting in memory for their file. Past this, `put` hands them to the writer at once.
const PENDING_CAP: usize = 64 << 20;
/// Region files kept in memory. Each holds up to 512 encoded records. A whole view reads 20 (cachebench),
/// so this holds one view with room to spare.
const LOADED_CAP: usize = 48;
/// Where the app keeps the cache, relative to the working folder (next to `saves/`).
pub const DEFAULT_DIR: &str = "cache/gen";

/// Every source file that decides what `Generator::generate` and `Generator::columns` return, plus
/// `region.rs`, whose encoding the records use. `tests/gencache.rs` checks that this list covers every module
/// `gen.rs` depends on, so editing generation code without adding it here fails the test instead of serving
/// stale chunks. Mesh, world, lod and the renderer are not listed: they do not change what a chunk holds.
pub const SOURCES: &[(&str, &str)] = &[
    ("lib.rs", include_str!("lib.rs")),
    ("block.rs", include_str!("block.rs")),
    ("chunk.rs", include_str!("chunk.rs")),
    ("zone.rs", include_str!("zone.rs")),
    ("content.rs", include_str!("content.rs")),
    ("fine.rs", include_str!("fine.rs")),
    ("gen.rs", include_str!("gen.rs")),
    ("bounds.rs", include_str!("bounds.rs")),
    ("noise.rs", include_str!("noise.rs")),
    ("plan.rs", include_str!("plan.rs")),
    ("terrain.rs", include_str!("terrain.rs")),
    ("trail.rs", include_str!("trail.rs")),
    ("cliffs.rs", include_str!("cliffs.rs")),
    ("continent.rs", include_str!("continent.rs")),
    ("landform.rs", include_str!("landform.rs")),
    ("model.rs", include_str!("model.rs")),
    ("rivernet.rs", include_str!("rivernet.rs")),
    ("tree.rs", include_str!("tree.rs")),
    ("cactus.rs", include_str!("cactus.rs")),
    ("reeds.rs", include_str!("reeds.rs")),
    ("shrubs.rs", include_str!("shrubs.rs")),
    ("region.rs", include_str!("region.rs")),
    ("seabed.rs", include_str!("seabed.rs")),
    ("salt.rs", include_str!("salt.rs")),
];

/// Every block in byte order: `BLOCKS[b] as u8 == b`. A test checks it against `COLORS`, so a new block
/// that is not added here fails the test.
const BLOCKS: [Block; 42] = [
    Block::Air,
    Block::Grass,
    Block::Dirt,
    Block::Sand,
    Block::Stone,
    Block::DarkStone,
    Block::Snow,
    Block::Path,
    Block::Cobble,
    Block::Plank,
    Block::Trunk,
    Block::Leaf,
    Block::LightLeaf,
    Block::PineLeaf,
    Block::AutumnLeaf,
    Block::GoldLeaf,
    Block::Lantern,
    Block::Water,
    Block::Marble,
    Block::Birch,
    Block::ForestGrass,
    Block::ForestLight,
    Block::OliveGrass,
    Block::OliveLight,
    Block::PineGrass,
    Block::PineLight,
    Block::Thatch,
    Block::Tile,
    Block::Rose,
    Block::Wheat,
    Block::WornGrass,
    Block::Clay,
    Block::Gravel,
    Block::Glass,
    Block::Palm,
    Block::LeafMeadow,
    Block::LeafForest,
    Block::LeafForestLight,
    Block::LeafOlive,
    Block::LeafOliveLight,
    Block::LeafPine,
    Block::LeafPineLight,
];

/// Biomes in declaration order, so `biome as u8` indexes this table.
const BIOMES: [Biome; 14] = [
    Biome::Ocean,
    Biome::Beach,
    Biome::Meadow,
    Biome::Forest,
    Biome::PineForest,
    Biome::Autumn,
    Biome::Desert,
    Biome::Snow,
    Biome::Highland,
    Biome::Marsh,
    Biome::Steppe,
    Biome::MapleSpruce,
    Biome::Cherry,
    Biome::OldGrowth,
];

/// Toggles that change generated columns (`generator_version`).
const WORLD_TOGGLES: [&str; 9] = [
    "TERRANE_CONTINENTS",
    "TERRANE_CLIFFS",
    "TERRANE_INLAND_FILL",
    "TERRANE_SPRING_TAPER",
    "TERRANE_DELTA_OPEN",
    "TERRANE_MOUNTAIN_KNOLLS",
    "TERRANE_RIVER_CAP",
    "TERRANE_RIVER_SHAPES",
    "TERRANE_VALLEYS",
];

/// 64-bit FNV-1a over the format number and every listed source. Changing any listed file changes it.
pub fn generator_version() -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    feed(&FORMAT.to_le_bytes());
    // The fine-water toggle changes the columns (`Generator::exact_near_sea`), so its state is part of the key.
    feed(&[std::env::var("TERRANE_FINE_WATER").is_ok_and(|v| v == "1") as u8]);
    // Look toggles that change the ground are part of the key too, so an A/B launch never shows the other side's
    // cached columns (13 Dec 2026: TERRANE_MOUNTAIN_KNOLLS=off looked identical because the cache was reused).
    // The whole value, so opt-in toggles (`=on`) key the cache as well as opt-out ones (`=off`).
    for key in WORLD_TOGGLES {
        feed(std::env::var(key).unwrap_or_default().as_bytes());
        feed(&[0]);
    }
    for (name, text) in SOURCES {
        feed(name.as_bytes());
        feed(&[0]);
        feed(text.as_bytes());
        feed(&[0xff]);
    }
    h
}

/// Counts since the cache was opened.
#[derive(Default, Debug, Clone, Copy)]
pub struct CacheStats {
    /// Chunks read from the cache.
    pub hits: u64,
    /// Chunks not in the cache (or unreadable), so they had to be generated.
    pub misses: u64,
    /// Column sets read from the cache.
    pub column_hits: u64,
    /// Region files written.
    pub written: u64,
    /// Region files read from disk (a file is read again after it leaves memory).
    pub region_reads: u64,
    /// Region files deleted to stay under the disk cap.
    pub evicted: u64,
    /// Writes that failed. The region stays in memory and is written again on the next flush.
    pub failed: u64,
}

type RKey = (u8, i32, i32, i32);

struct Region {
    /// Encoded records by slot inside the region. Chunks use 0..512; column sets have `COLUMN_SLOT` set.
    records: HashMap<u16, Vec<u8>>,
    /// Changed since it was last handed to the writer.
    dirty: bool,
    /// Writes handed to the writer and not yet finished. A region with any is kept in memory.
    inflight: u32,
    /// Tick of the last use, for the memory cap.
    used: u64,
}

/// Work for the writer thread.
enum Job {
    Write {
        rk: RKey,
        path: PathBuf,
        bytes: Vec<u8>,
    },
    Cap(u64),
    /// Answered once every job before it has finished.
    Sync(mpsc::Sender<()>),
}

/// What the writer reports back.
enum Done {
    Wrote { rk: RKey, ok: bool },
    Evicted(u64),
}

pub struct GenCache {
    base: PathBuf,
    /// `<root>/seed_<seed>`.
    dir: PathBuf,
    seed: u64,
    version: u64,
    regions: HashMap<RKey, Region>,
    /// Encoded records not yet in a region's memory copy, keyed by region and slot.
    pending: HashMap<(RKey, u16), Vec<u8>>,
    pending_bytes: usize,
    /// Bytes of every `.gen` file under `root`, all seeds. Kept by the writer.
    disk: Arc<AtomicU64>,
    jobs: Option<mpsc::Sender<Job>>,
    done: mpsc::Receiver<Done>,
    writer: Option<JoinHandle<()>>,
    tick: u64,
    pub stats: CacheStats,
}

/// Region and slot of a chunk. A chunk's region is its position divided by `SIDE`, per level.
fn split(p: ChunkPos) -> (RKey, u16) {
    let rk = (
        p.lod,
        p.x.div_euclid(SIDE),
        p.y.div_euclid(SIDE),
        p.z.div_euclid(SIDE),
    );
    let slot = p.x.rem_euclid(SIDE) as u16
        + SIDE as u16 * p.y.rem_euclid(SIDE) as u16
        + (SIDE * SIDE) as u16 * p.z.rem_euclid(SIDE) as u16;
    (rk, slot)
}

/// Region and slot of a column set. Column sets are stored in the y = 0 region of their footprint.
fn split_columns(lod: u8, cx: i32, cz: i32) -> (RKey, u16) {
    let rk = (lod, cx.div_euclid(SIDE), 0, cz.div_euclid(SIDE));
    let slot = cx.rem_euclid(SIDE) as u16 + SIDE as u16 * cz.rem_euclid(SIDE) as u16;
    (rk, slot | COLUMN_SLOT)
}

fn file_name(rk: RKey) -> String {
    format!("L{}_{}_{}_{}.gen", rk.0, rk.1, rk.2, rk.3)
}

/// Every `.gen` file under `root` (all seeds), with its last write time and size.
fn scan(root: &Path) -> Vec<(SystemTime, PathBuf, u64)> {
    let mut out = Vec::new();
    for seed_dir in fs::read_dir(root).into_iter().flatten().flatten() {
        for f in fs::read_dir(seed_dir.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            let p = f.path();
            if p.extension().is_some_and(|e| e == "gen") {
                if let Ok(m) = f.metadata() {
                    let when = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    out.push((when, p, m.len()));
                }
            }
        }
    }
    out
}

/// Reads one region file. Any mismatch (magic, format, generator hash, seed, truncation) gives an
/// empty region, so the chunks are generated again and the file is rewritten.
fn parse(b: &[u8], version: u64, seed: u64) -> Option<HashMap<u16, Vec<u8>>> {
    if b.get(0..4)? != MAGIC {
        return None;
    }
    if u64::from_le_bytes(b.get(4..12)?.try_into().ok()?) != version {
        return None;
    }
    if u64::from_le_bytes(b.get(12..20)?.try_into().ok()?) != seed {
        return None;
    }
    let count = u32::from_le_bytes(b.get(20..24)?.try_into().ok()?) as usize;
    let mut at = 24;
    let mut out = HashMap::with_capacity(count);
    for _ in 0..count {
        let slot = u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?);
        let len = u32::from_le_bytes(b.get(at + 2..at + 6)?.try_into().ok()?) as usize;
        out.insert(slot, b.get(at + 6..at + 6 + len)?.to_vec());
        at += 6 + len;
    }
    Some(out)
}

/// Run-length codes bytes as (run length 1..=255, byte) pairs.
fn rle(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let b = raw[i];
        let mut n = 1;
        while i + n < raw.len() && raw[i + n] == b && n < 255 {
            n += 1;
        }
        out.push(n as u8);
        out.push(b);
        i += n;
    }
    out
}

fn encode_columns(cols: &[Column]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(cols.len() * COLUMN_BYTES);
    for c in cols {
        raw.extend(c.height.to_le_bytes());
        raw.extend(c.water.to_le_bytes());
        raw.push(c.fall);
        raw.extend(c.low.to_le_bytes());
        raw.push(c.top as u8);
        raw.push(c.biome as u8);
        raw.extend(c.tree_density.to_bits().to_le_bytes());
        raw.extend(c.grass);
        raw.extend(c.cover.to_le_bytes());
        raw.extend(c.rock.to_le_bytes());
        raw.extend(c.deep.to_le_bytes());
    }
    rle(&raw)
}

/// Inverse of `encode_columns`. None unless the record holds exactly one column set with known values.
fn decode_columns(b: &[u8]) -> Option<Vec<Column>> {
    let want = SET_LEN * COLUMN_BYTES;
    let mut raw = Vec::with_capacity(want);
    for pair in b.chunks(2) {
        let (&n, &v) = (pair.first()?, pair.get(1)?);
        if n == 0 || raw.len() + n as usize > want {
            return None;
        }
        raw.extend(std::iter::repeat_n(v, n as usize));
    }
    if raw.len() != want {
        return None;
    }
    let mut cols = Vec::with_capacity(SET_LEN);
    for c in raw.chunks_exact(COLUMN_BYTES) {
        cols.push(Column {
            height: i32::from_le_bytes(c[0..4].try_into().ok()?),
            water: i32::from_le_bytes(c[4..8].try_into().ok()?),
            fall: c[8],
            low: i32::from_le_bytes(c[9..13].try_into().ok()?),
            top: *BLOCKS.get(c[13] as usize)?,
            biome: *BIOMES.get(c[14] as usize)?,
            tree_density: f32::from_bits(u32::from_le_bytes(c[15..19].try_into().ok()?)),
            grass: [c[19], c[20], c[21]],
            cover: u16::from_le_bytes([c[22], c[23]]),
            rock: u16::from_le_bytes([c[24], c[25]]),
            deep: u16::from_le_bytes([c[26], c[27]]),
        });
    }
    Some(cols)
}

/// The bytes `put` stores for a chunk. Pure, so a batch can encode its chunks on several threads and hand the
/// bytes to `put_encoded`. The same bytes come out whichever thread runs it.
pub fn encode_chunk(chunk: &Chunk) -> Vec<u8> {
    region::encode(chunk)
}

/// Every `.gen` file under `root` is deleted, oldest first, until the total is three quarters of `cap`.
fn evict(root: &Path, disk: &AtomicU64, cap: u64, done: &mpsc::Sender<Done>) {
    if disk.load(Ordering::Relaxed) <= cap {
        return;
    }
    let mut files = scan(root);
    files.sort_by_key(|f| f.0);
    let target = cap / 4 * 3;
    let mut removed = 0;
    for (_, path, size) in files {
        if disk.load(Ordering::Relaxed) <= target {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            disk.fetch_sub(size.min(disk.load(Ordering::Relaxed)), Ordering::Relaxed);
            removed += 1;
        }
    }
    let _ = done.send(Done::Evicted(removed));
}

/// The writer thread: writes each region file atomically (temp file, then rename), then enforces the cap.
/// Jobs run in the order they were sent, so the last snapshot of a region is the one left on disk.
fn writer(
    jobs: mpsc::Receiver<Job>,
    done: mpsc::Sender<Done>,
    root: PathBuf,
    disk: Arc<AtomicU64>,
    mut cap: u64,
) {
    for job in jobs {
        match job {
            Job::Write { rk, path, bytes } => {
                let old = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let tmp = path.with_extension("tmp");
                let ok = fs::write(&tmp, &bytes)
                    .and_then(|_| fs::rename(&tmp, &path))
                    .is_ok();
                if ok {
                    let now = disk.load(Ordering::Relaxed);
                    disk.store(
                        (now + bytes.len() as u64).saturating_sub(old),
                        Ordering::Relaxed,
                    );
                }
                let _ = done.send(Done::Wrote { rk, ok });
                if ok {
                    evict(&root, &disk, cap, &done);
                }
            }
            Job::Cap(c) => cap = c,
            Job::Sync(ack) => {
                let _ = ack.send(());
            }
        }
    }
}

impl GenCache {
    /// Opens (and creates) the cache for one seed under `base`. Deletes folders left by other generator
    /// versions. Fails only if the folders or the writer thread cannot be created.
    /// `spawn_source` is the spawn content's `SpawnContent::source` (`""` for the engine alone), so a change to the content
    /// starts a new cache folder too.
    pub fn open(base: impl AsRef<Path>, seed: u64, spawn_source: &str) -> io::Result<Self> {
        let base = base.as_ref().to_path_buf();
        let mut version = generator_version();
        for &b in spawn_source.as_bytes() {
            version ^= b as u64;
            version = version.wrapping_mul(0x0100_0000_01b3);
        }
        let root = base.join(format!("v{version:016x}"));
        fs::create_dir_all(&root)?;
        for e in fs::read_dir(&base)?.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let is_version = name.len() == 17
                && name.starts_with('v')
                && name[1..].bytes().all(|c| c.is_ascii_hexdigit());
            if is_version && e.path() != root {
                let _ = fs::remove_dir_all(e.path());
            }
        }
        let dir = root.join(format!("seed_{seed}"));
        fs::create_dir_all(&dir)?;
        let disk_bytes: u64 = scan(&root).iter().map(|f| f.2).sum();
        let disk = Arc::new(AtomicU64::new(disk_bytes));
        let (job_tx, job_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let writer_handle = {
            let (root, disk) = (root.clone(), disk.clone());
            std::thread::Builder::new()
                .name("gencache-writer".into())
                .spawn(move || writer(job_rx, done_tx, root, disk, DISK_CAP))?
        };
        Ok(Self {
            base,
            dir,
            seed,
            version,
            regions: HashMap::new(),
            pending: HashMap::new(),
            pending_bytes: 0,
            disk,
            jobs: Some(job_tx),
            done: done_rx,
            writer: Some(writer_handle),
            tick: 0,
            stats: CacheStats::default(),
        })
    }

    /// The app's cache: `cache/gen` under the working folder. None when `TERRANE_NO_GEN_CACHE` is set
    /// (for comparing cold and warm loads) or the folder cannot be created.
    pub fn open_default(seed: u64, spawn_source: &str) -> Option<Self> {
        if std::env::var_os("TERRANE_NO_GEN_CACHE").is_some() {
            return None;
        }
        Self::open(DEFAULT_DIR, seed, spawn_source).ok()
    }

    /// The folder this cache writes into.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The folder holding every generator version and seed.
    pub fn base(&self) -> &Path {
        &self.base
    }

    /// Bytes of cache files on disk for this generator version, all seeds. Counts only writes the writer
    /// has finished, so call `sync` first for an exact figure.
    pub fn disk_bytes(&self) -> u64 {
        self.disk.load(Ordering::Relaxed)
    }

    /// Changes the disk cap. The default is `DISK_CAP`; tests use a small one.
    pub fn set_disk_cap(&mut self, bytes: u64) {
        self.send(Job::Cap(bytes));
    }

    fn send(&self, job: Job) {
        if let Some(tx) = &self.jobs {
            let _ = tx.send(job);
        }
    }

    fn path(&self, rk: RKey) -> PathBuf {
        self.dir.join(file_name(rk))
    }

    /// Takes in what the writer has finished. A failed write makes its region dirty again, to be retried.
    fn drain(&mut self) {
        while let Ok(d) = self.done.try_recv() {
            match d {
                Done::Wrote { rk, ok } => {
                    self.stats.written += ok as u64;
                    if let Some(r) = self.regions.get_mut(&rk) {
                        r.inflight = r.inflight.saturating_sub(1);
                        if !ok {
                            r.dirty = true;
                            self.stats.failed += 1;
                        }
                    }
                }
                Done::Evicted(n) => self.stats.evicted += n,
            }
        }
    }

    /// Reads a region from disk into memory if it is not there yet.
    fn ensure_region(&mut self, rk: RKey) {
        if self.regions.contains_key(&rk) {
            return;
        }
        self.stats.region_reads += 1;
        let records = fs::read(self.path(rk))
            .ok()
            .and_then(|b| parse(&b, self.version, self.seed))
            .unwrap_or_default();
        self.regions.insert(
            rk,
            Region {
                records,
                dirty: false,
                inflight: 0,
                used: 0,
            },
        );
    }

    /// Decodes the record at `(rk, slot)` with `f`, from pending records first, then the region in memory.
    fn with_record<T>(
        &mut self,
        rk: RKey,
        slot: u16,
        f: impl FnOnce(&[u8]) -> Option<T>,
    ) -> Option<T> {
        if let Some(b) = self.pending.get(&(rk, slot)) {
            return f(b);
        }
        self.ensure_region(rk);
        self.tick += 1;
        let tick = self.tick;
        let found = {
            let r = self.regions.get_mut(&rk)?;
            r.used = tick;
            r.records.get(&slot).and_then(|b| f(b))
        };
        self.trim();
        found
    }

    /// The cached chunk at `pos`, or None if it has not been stored (or the record is unreadable).
    pub fn get(&mut self, pos: ChunkPos) -> Option<Chunk> {
        let (rk, slot) = split(pos);
        let found = self.with_record(rk, slot, region::decode);
        match found {
            Some(c) => {
                self.stats.hits += 1;
                Some(c)
            }
            None => {
                self.stats.misses += 1;
                None
            }
        }
    }

    /// The cached column set under chunk footprint (`lod`, `cx`, `cz`), or None if it has not been stored.
    pub fn get_columns(&mut self, lod: u8, cx: i32, cz: i32) -> Option<Vec<Column>> {
        let (rk, slot) = split_columns(lod, cx, cz);
        let found = self.with_record(rk, slot, decode_columns);
        if found.is_some() {
            self.stats.column_hits += 1;
        }
        found
    }

    /// Stores a freshly generated chunk. It reaches disk on the next `flush`, or at once past `PENDING_CAP`.
    pub fn put(&mut self, pos: ChunkPos, chunk: &Chunk) {
        self.put_encoded(pos, encode_chunk(chunk));
    }

    /// Stores a chunk that `encode_chunk` already encoded, so the encoding can run on another thread. Same as `put`.
    pub fn put_encoded(&mut self, pos: ChunkPos, bytes: Vec<u8>) {
        let (rk, slot) = split(pos);
        self.put_record(rk, slot, bytes);
    }

    /// Stores a column set unless it is already stored. Column sets are the same for every chunk stacked on
    /// the footprint, so the first one wins.
    pub fn put_columns(&mut self, lod: u8, cx: i32, cz: i32, cols: &[Column]) {
        let (rk, slot) = split_columns(lod, cx, cz);
        if self.pending.contains_key(&(rk, slot)) {
            return;
        }
        self.ensure_region(rk);
        if self
            .regions
            .get(&rk)
            .is_some_and(|r| r.records.contains_key(&slot))
        {
            return;
        }
        self.put_record(rk, slot, encode_columns(cols));
    }

    fn put_record(&mut self, rk: RKey, slot: u16, bytes: Vec<u8>) {
        self.pending_bytes += bytes.len();
        if let Some(old) = self.pending.insert((rk, slot), bytes) {
            self.pending_bytes -= old.len();
        }
        if self.pending_bytes > PENDING_CAP {
            let _ = self.flush();
        }
    }

    /// Hands every changed region to the writer and returns at once. Returns bytes handed over. The writer
    /// finishes them in the background; `sync` waits for that.
    pub fn flush(&mut self) -> io::Result<usize> {
        self.drain();
        for ((rk, slot), bytes) in std::mem::take(&mut self.pending) {
            self.ensure_region(rk);
            if let Some(r) = self.regions.get_mut(&rk) {
                r.records.insert(slot, bytes);
                r.dirty = true;
            }
        }
        self.pending_bytes = 0;
        let dirty: Vec<RKey> = self
            .regions
            .iter()
            .filter(|(_, r)| r.dirty)
            .map(|(k, _)| *k)
            .collect();
        let mut handed = 0;
        for rk in dirty {
            handed += self.hand_over(rk)?;
        }
        self.trim();
        Ok(handed)
    }

    /// Flushes, then waits until the writer has finished every region handed to it so far.
    pub fn sync(&mut self) -> io::Result<()> {
        self.flush()?;
        let (ack_tx, ack_rx) = mpsc::channel();
        self.send(Job::Sync(ack_tx));
        ack_rx
            .recv()
            .map_err(|_| io::Error::other("cache writer stopped"))?;
        self.drain();
        Ok(())
    }

    /// Serialises one region and gives it to the writer. Returns its size in bytes.
    fn hand_over(&mut self, rk: RKey) -> io::Result<usize> {
        let (version, seed, path) = (self.version, self.seed, self.path(rk));
        let r = self.regions.get_mut(&rk).expect("dirty region is loaded");
        let mut out = Vec::new();
        out.extend(MAGIC);
        out.extend(version.to_le_bytes());
        out.extend(seed.to_le_bytes());
        out.extend((r.records.len() as u32).to_le_bytes());
        let mut slots: Vec<u16> = r.records.keys().copied().collect();
        slots.sort_unstable();
        for s in slots {
            let v = &r.records[&s];
            out.extend(s.to_le_bytes());
            out.extend((v.len() as u32).to_le_bytes());
            out.extend(v);
        }
        let n = out.len();
        let jobs = self
            .jobs
            .as_ref()
            .ok_or_else(|| io::Error::other("cache closed"))?;
        jobs.send(Job::Write {
            rk,
            path,
            bytes: out,
        })
        .map_err(|_| io::Error::other("cache writer stopped"))?;
        let r = self.regions.get_mut(&rk).expect("dirty region is loaded");
        r.dirty = false;
        r.inflight += 1;
        Ok(n)
    }

    /// Drops the least recently used regions above `LOADED_CAP`. A region still dirty or with a write in
    /// flight stays until the writer has finished it.
    fn trim(&mut self) {
        while self.regions.len() > LOADED_CAP {
            let victim = self
                .regions
                .iter()
                .filter(|(_, r)| !r.dirty && r.inflight == 0)
                .min_by_key(|(_, r)| r.used)
                .map(|(k, _)| *k);
            match victim {
                Some(k) => {
                    self.regions.remove(&k);
                }
                None => break,
            }
        }
    }
}

impl Drop for GenCache {
    /// Hands over what is pending, then waits for the writer so nothing is lost when the app quits.
    fn drop(&mut self) {
        let _ = self.flush();
        self.jobs.take();
        if let Some(h) = self.writer.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_table_matches_the_block_bytes() {
        for (i, b) in BLOCKS.iter().enumerate() {
            assert_eq!(*b as u8 as usize, i, "BLOCKS[{i}] is out of order");
        }
        assert_eq!(BLOCKS.len(), crate::block::COLORS.len());
    }

    #[test]
    fn biome_table_lists_every_biome() {
        // Exhaustive on purpose: a new biome stops this test from compiling until it is added here and
        // to BIOMES, which keeps cached column sets decodable.
        fn index(b: Biome) -> usize {
            match b {
                Biome::Ocean => 0,
                Biome::Beach => 1,
                Biome::Meadow => 2,
                Biome::Forest => 3,
                Biome::PineForest => 4,
                Biome::Autumn => 5,
                Biome::Desert => 6,
                Biome::Snow => 7,
                Biome::Highland => 8,
                Biome::Marsh => 9,
                Biome::Steppe => 10,
                Biome::MapleSpruce => 11,
                Biome::Cherry => 12,
                Biome::OldGrowth => 13,
            }
        }
        for (i, b) in BIOMES.iter().enumerate() {
            assert_eq!(index(*b), i, "BIOMES[{i}] is out of order");
        }
        assert_eq!(BIOMES.len(), 14);
    }

    #[test]
    fn column_coding_round_trips_every_field() {
        let cols: Vec<Column> = (0..SET_LEN)
            .map(|i| Column {
                height: i as i32 - 300,
                water: 47 + (i as i32 % 9),
                fall: (i % 3) as u8,
                low: (i as i32 % 50) - 20,
                top: BLOCKS[i % BLOCKS.len()],
                biome: BIOMES[i % BIOMES.len()],
                tree_density: (i % 7) as f32 / 7.0,
                grass: [i as u8, (i * 3) as u8, 7],
                cover: (i * 7) as u16,
                rock: (i * 11 + 1) as u16 | 0x100,
                deep: u16::MAX - i as u16,
            })
            .collect();
        assert_eq!(decode_columns(&encode_columns(&cols)).unwrap(), cols);
        assert!(decode_columns(&[3, 1]).is_none());
    }
}
