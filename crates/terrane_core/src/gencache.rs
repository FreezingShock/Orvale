//! A persistent cache of generated chunks. `Generator::generate` is a pure function of the seed, the
//! chunk position and the generator's code, so its output can be written to disk once and read back
//! on the next visit or the next run. Player edits are not stored here: they live in `region.rs` and
//! take priority over this cache, so the cache only ever holds unedited terrain.
//!
//! Layout: `<base>/v<hash>/seed_<seed>/L<lod>_<rx>_<ry>_<rz>.gen`, one file per 8x8x8 chunks at one level.
//! `<hash>` covers the generator's source files and the file format (see `SOURCES`). A folder for any
//! other hash can never be read again, so `open` deletes it. Files are capped at `DISK_CAP` in total;
//! the least recently written go first.
//!
//! One `GenCache` per process per base folder. It is not safe for two writers at once.
use crate::{chunk::Chunk, region, ChunkPos};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

/// Bumped by hand when the cache file layout changes. The generator's own code is hashed in `SOURCES`.
const FORMAT: u32 = 1;
const MAGIC: &[u8; 4] = b"GEN1";
/// Chunks per region side. 8 x 8 x 8 = 512 chunks per file.
const SIDE: i32 = 8;
/// The whole cache folder stays under this many bytes. Oldest-written files are deleted first.
pub const DISK_CAP: u64 = 512 << 20;
/// Encoded chunks waiting in memory for their file. Past this, `put` writes them out at once.
const PENDING_CAP: usize = 64 << 20;
/// Region files kept in memory. Each holds up to 512 encoded chunks. A whole view reads 20 (cachebench),
/// so this holds one view with room to spare.
const LOADED_CAP: usize = 48;
/// Where the app keeps the cache, relative to the working folder (next to `saves/`).
pub const DEFAULT_DIR: &str = "cache/gen";

/// Every source file that decides what `Generator::generate` returns, plus `region.rs`, whose encoding
/// the records use. `tests/gencache.rs` checks that this list covers every module `gen.rs` depends on,
/// so editing generation code without adding it here fails the test instead of serving stale chunks.
/// Mesh, world, lod and the renderer are not listed: they do not change the blocks a chunk holds.
pub const SOURCES: &[(&str, &str)] = &[
    ("lib.rs", include_str!("lib.rs")),
    ("block.rs", include_str!("block.rs")),
    ("chunk.rs", include_str!("chunk.rs")),
    ("gen.rs", include_str!("gen.rs")),
    ("noise.rs", include_str!("noise.rs")),
    ("plan.rs", include_str!("plan.rs")),
    ("terrain.rs", include_str!("terrain.rs")),
    ("tree.rs", include_str!("tree.rs")),
    ("village.rs", include_str!("village.rs")),
    ("region.rs", include_str!("region.rs")),
    ("salt.rs", include_str!("salt.rs")),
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
    /// Region files written.
    pub written: u64,
    /// Region files read from disk (a file is read again after it leaves memory).
    pub region_reads: u64,
    /// Region files deleted to stay under the disk cap.
    pub evicted: u64,
    /// Writes that failed. The chunks stay in memory and are tried again on the next flush.
    pub failed: u64,
}

type RKey = (u8, i32, i32, i32);

struct Region {
    /// Encoded chunks by their slot inside the region (0..512).
    records: HashMap<u16, Vec<u8>>,
    /// Changed since it was last written.
    dirty: bool,
    /// Tick of the last use, for the memory cap.
    used: u64,
}

pub struct GenCache {
    base: PathBuf,
    /// `<base>/v<hash>`: the only folder this build reads.
    root: PathBuf,
    /// `<root>/seed_<seed>`.
    dir: PathBuf,
    seed: u64,
    version: u64,
    regions: HashMap<RKey, Region>,
    /// Encoded chunks not yet in a region's memory copy, keyed by position.
    pending: HashMap<ChunkPos, Vec<u8>>,
    pending_bytes: usize,
    /// Bytes of every `.gen` file under `root`, all seeds.
    disk_bytes: u64,
    disk_cap: u64,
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

impl GenCache {
    /// Opens (and creates) the cache for one seed under `base`. Deletes folders left by other generator
    /// versions. Fails only if the folders cannot be created.
    pub fn open(base: impl AsRef<Path>, seed: u64) -> io::Result<Self> {
        let base = base.as_ref().to_path_buf();
        let version = generator_version();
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
        Ok(Self {
            base,
            root,
            dir,
            seed,
            version,
            regions: HashMap::new(),
            pending: HashMap::new(),
            pending_bytes: 0,
            disk_bytes,
            disk_cap: DISK_CAP,
            tick: 0,
            stats: CacheStats::default(),
        })
    }

    /// The app's cache: `cache/gen` under the working folder. None when `TERRANE_NO_GEN_CACHE` is set
    /// (for comparing cold and warm loads) or the folder cannot be created.
    pub fn open_default(seed: u64) -> Option<Self> {
        if std::env::var_os("TERRANE_NO_GEN_CACHE").is_some() {
            return None;
        }
        Self::open(DEFAULT_DIR, seed).ok()
    }

    /// The folder this cache writes into.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The folder holding every generator version and seed.
    pub fn base(&self) -> &Path {
        &self.base
    }

    /// Bytes of cache files on disk for this generator version, all seeds.
    pub fn disk_bytes(&self) -> u64 {
        self.disk_bytes
    }

    /// Changes the disk cap. The default is `DISK_CAP`; tests use a small one.
    pub fn set_disk_cap(&mut self, bytes: u64) {
        self.disk_cap = bytes;
    }

    fn path(&self, rk: RKey) -> PathBuf {
        self.dir.join(file_name(rk))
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
                used: 0,
            },
        );
    }

    /// The cached chunk at `pos`, or None if it has not been stored (or the record is unreadable).
    pub fn get(&mut self, pos: ChunkPos) -> Option<Chunk> {
        let found = if let Some(b) = self.pending.get(&pos) {
            region::decode(b)
        } else {
            let (rk, slot) = split(pos);
            self.ensure_region(rk);
            self.tick += 1;
            let tick = self.tick;
            let r = self.regions.get_mut(&rk)?;
            r.used = tick;
            let found = r.records.get(&slot).and_then(|b| region::decode(b));
            self.trim();
            found
        };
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

    /// Stores a freshly generated chunk. It reaches disk on the next `flush`, or at once past `PENDING_CAP`.
    pub fn put(&mut self, pos: ChunkPos, chunk: &Chunk) {
        let bytes = region::encode(chunk);
        self.pending_bytes += bytes.len();
        if let Some(old) = self.pending.insert(pos, bytes) {
            self.pending_bytes -= old.len();
        }
        if self.pending_bytes > PENDING_CAP {
            let _ = self.flush();
        }
    }

    /// Writes every changed region file, then deletes the oldest files if the folder is over its cap.
    /// Returns bytes written. A failed write keeps its chunks in memory and is counted in `stats.failed`.
    pub fn flush(&mut self) -> io::Result<usize> {
        for (pos, bytes) in std::mem::take(&mut self.pending) {
            let (rk, slot) = split(pos);
            self.ensure_region(rk);
            let r = self.regions.get_mut(&rk).expect("region just loaded");
            r.records.insert(slot, bytes);
            r.dirty = true;
        }
        self.pending_bytes = 0;
        let dirty: Vec<RKey> = self
            .regions
            .iter()
            .filter(|(_, r)| r.dirty)
            .map(|(k, _)| *k)
            .collect();
        let mut written = 0;
        let mut first_err = None;
        for rk in dirty {
            match self.write_region(rk) {
                Ok(n) => written += n,
                Err(e) => {
                    self.stats.failed += 1;
                    first_err.get_or_insert(e);
                }
            }
        }
        self.enforce_cap();
        self.trim();
        match first_err {
            Some(e) => Err(e),
            None => Ok(written),
        }
    }

    fn write_region(&mut self, rk: RKey) -> io::Result<usize> {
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
        let old = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, &out)?;
        fs::rename(&tmp, &path)?;
        self.disk_bytes = (self.disk_bytes + out.len() as u64).saturating_sub(old);
        r.dirty = false;
        self.stats.written += 1;
        Ok(out.len())
    }

    /// Deletes the least recently written files until the folder is at three quarters of the cap.
    fn enforce_cap(&mut self) {
        if self.disk_bytes <= self.disk_cap {
            return;
        }
        let mut files = scan(&self.root);
        files.sort_by_key(|f| f.0);
        let target = self.disk_cap / 4 * 3;
        for (_, path, size) in files {
            if self.disk_bytes <= target {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                self.disk_bytes = self.disk_bytes.saturating_sub(size);
                self.stats.evicted += 1;
                self.regions
                    .retain(|rk, r| r.dirty || self.dir.join(file_name(*rk)) != path);
            }
        }
    }

    /// Drops the least recently used clean regions above `LOADED_CAP`. Dirty ones stay until written.
    fn trim(&mut self) {
        while self.regions.len() > LOADED_CAP {
            let victim = self
                .regions
                .iter()
                .filter(|(_, r)| !r.dirty)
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
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
