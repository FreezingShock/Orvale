//! The world map, app side: the map thread, the tile textures, and the views that draw them (`draw`).
//!
//! The world thread sends the map thread each chunk column it has loaded at level `MAX_LOD` or finer, as a cheap
//! `Shared` view (the chunks are `Arc`s, nothing is copied). The map thread summarises them into its `MapStore`,
//! draws the tiles the views show (`terrane_core::map::raster`), builds the coarser levels from the finer ones, and
//! saves the store beside the world. The views tell it which tiles they show; it sends back RGBA images, and only for
//! those. The frame thread only uploads finished images, a few per frame.
pub mod draw;
mod render_cache;
#[cfg(test)]
mod stress;

use egui::{ColorImage, Context, TextureFilter, TextureHandle, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};
use terrane_core::block::BlockId;
use terrane_core::map::{self, raster_many, Look, MapStore, LEVELS, TILE_PX};
use terrane_core::world::Shared;
use terrane_core::{ChunkPos, CS, WORLD_CHUNKS_Y};

/// The coarsest level of detail the map reads. Level 1 cells are two blocks wide. Coarser rings reach to the horizon,
/// and the map marks only what the player has been near as explored.
pub const MAX_LOD: u8 = 1;
/// The most tile images the map thread keeps (each 256 KB).
const THREAD_IMAGES: usize = 192;
/// The most cloud images kept (each 256 KB). Clouds are not repeated, so each unexplored tile has its own.
const CLOUD_IMAGES: usize = 256;
/// The most tile textures the views keep on the GPU (each 256 KB; 320 after the PC bench on 9 Dec, 0 drops against 8 at 160). `TERRANE_MAP_TEXTURES` sets it.
const TEXTURES: usize = 320;
/// Tile images uploaded per frame at most, so a burst of tiles never stalls a frame. `TERRANE_MAP_UPLOADS` sets it.
const UPLOADS_PER_FRAME: usize = 6;

/// `TERRANE_MAP_TEXTURES` / `TERRANE_MAP_UPLOADS` as a number, or the default.
fn env_or(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(default)
}
/// The fade of a tile revealed at `start`, at time `now` (seconds): None once it has finished.
pub fn reveal_amount(start: f64, now: f64) -> Option<f32> {
    let t = ((now - start) / REVEAL_SECS).clamp(0.0, 1.0) as f32;
    if t >= 1.0 {
        return None;
    }
    // Ease out: the ground arrives quickly and settles.
    Some(1.0 - (1.0 - t).powi(3))
}

/// How long a newly explored tile takes to fade in from cloud, in seconds.
pub const REVEAL_SECS: f64 = 0.45;
/// Most tiles that reveal at once. Beyond this a new tile appears at once, so a big reveal cannot stall the map.
const REVEALS: usize = 48;
/// The map thread spends at most this long drawing before it reads its messages again.
const DRAW_SLICE: Duration = Duration::from_millis(12);
/// Most new level-0 tiles drawn in one parallel round, so a feed waiting behind a round waits about this long at most.
/// A round always finishes its first requested tile, even when that tile alone is larger than this.
const PREFETCH_LEAVES: usize = 256;
/// The store is saved this often, and when the world closes.
const SAVE_EVERY: Duration = Duration::from_secs(30);

/// A tile: map level, then its x and z in tiles of that level.
pub type Key = (u8, i32, i32);

/// What the map thread is told.
pub enum Feed {
    /// Chunk columns (level of detail, x, z) the world thread has loaded, and a view holding their chunks.
    Columns {
        view: Shared,
        cols: Vec<(u8, i32, i32)>,
        /// When the world thread sent this feed, for the lag log (`TERRANE_MAP_LOG`).
        sent: Instant,
    },
    /// The tiles view `slot` shows now, and those of them it has no texture for (sent again even if sent before).
    Show {
        slot: usize,
        keys: Vec<Key>,
        missing: Vec<Key>,
    },
    Save,
    Quit,
}

/// Threads that draw map tiles: `TERRANE_MAP_THREADS` if set (1 turns the parallel draw off), else the machine's cores,
/// at most 8.
fn map_threads() -> usize {
    match std::env::var("TERRANE_MAP_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        Some(n) => n.max(1),
        None => std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(8),
    }
}

/// Whether a tile overlaps the world border (see `worker::world_limit`).
fn tile_inside_border(k: &Key) -> bool {
    let span = (terrane_core::map::TILE << k.0) as f32;
    crate::worker::world_limit().overlaps_square(k.1 as f32 * span, k.2 as f32 * span, span)
}

/// A finished tile image, `TILE_PX` square, RGBA.
pub struct Image {
    pub key: Key,
    pub rgba: Vec<u8>,
    /// The tile's ground was just explored (it changed since it was last sent), so the view can reveal it.
    pub fresh: bool,
}

/// What the map reads blocks with: each block's colour (the game's palette), the walk-through blocks it looks past,
/// and the map's own colours.
#[derive(Clone, Copy)]
pub struct Palette {
    pub color: fn(BlockId) -> [u8; 3],
    pub water: BlockId,
    pub look: Look,
}

/// The chunk columns among `batch` that the map reads, each once.
pub fn columns_of(batch: impl Iterator<Item = ChunkPos>) -> Vec<(u8, i32, i32)> {
    let mut seen = HashSet::new();
    batch
        .filter(|p| p.lod <= MAX_LOD)
        .map(|p| (p.lod, p.x, p.z))
        .filter(|c| seen.insert(*c))
        .collect()
}

/// Every chunk position of the chunk columns `cols`, bottom to top: what the map needs in its view.
pub fn positions_of(cols: &[(u8, i32, i32)]) -> Vec<ChunkPos> {
    cols.iter()
        .flat_map(|&(lod, x, z)| (0..stack(lod)).map(move |y| ChunkPos::new(lod, x, y, z)))
        .collect()
}

/// Chunks in one column at level `lod`.
fn stack(lod: u8) -> i32 {
    (WORLD_CHUNKS_Y + (1 << lod) - 1) >> lod
}

/// Start the map thread. `dir` is where the store is kept (None: not saved, for captures).
pub fn start(dir: Option<PathBuf>, pal: Palette) -> (Link, thread::JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let (img_tx, img_rx) = mpsc::channel();
    let explored = Arc::new(AtomicUsize::new(0));
    let count = explored.clone();
    // The saved tiles are read on the map thread, not here: a world with a large explored map took up to 1.4 s to
    // read on the menu frame that switches to it (PC, 16 Dec). Until it has loaded, the store is empty.
    let store = Arc::new(Mutex::new(MapStore::default()));
    let thread_store = store.clone();
    let handle = thread::Builder::new()
        .name("map".into())
        .spawn(move || Worker::new(dir, pal, img_tx, count, thread_store).run(rx))
        .expect("start map thread");
    (
        Link {
            tx,
            rx: img_rx,
            explored,
            store,
        },
        handle,
    )
}

/// The views' end of the map thread: requests out, finished tiles in, and the count of explored chunk columns.
pub struct Link {
    pub tx: mpsc::Sender<Feed>,
    pub rx: mpsc::Receiver<Image>,
    pub explored: Arc<AtomicUsize>,
    store: Arc<Mutex<MapStore>>,
}

struct Worker {
    dir: Option<PathBuf>,
    pal: Palette,
    /// Threads that draw tiles together (`TERRANE_MAP_THREADS`; 1 draws one tile at a time, as before).
    threads: usize,
    /// Where rendered tiles are kept between runs (`render/` beside the store), or None (`TERRANE_MAP_RENDER_CACHE=0`).
    render_dir: Option<PathBuf>,
    /// The key of the look the cached tiles were drawn with (`render_cache::key_for`).
    render_key: u64,
    /// Coarse tiles drawn from the saved cells at their own scale, not from their children
    /// (`terrane_core::map::summary_store`). `TERRANE_MAP_SUMMARY=1`; off by default until the PC bench.
    summary: bool,
    /// Tiles drawn since the last save, compressed and ready to write. They are written after the store that
    /// they were drawn from, so a crash never leaves a rendered tile ahead of its cells.
    pending: HashMap<Key, Vec<u8>>,
    /// Tiles whose cells changed since the last save: their cached files are deleted at the next save.
    stale: HashSet<Key>,
    out: mpsc::Sender<Image>,
    /// Shared with the views (`MapView::surface_at`), which read it on a click. Held only for one tile at a time.
    store: Arc<Mutex<MapStore>>,
    /// Tiles at every level that hold some explored ground (others are plain cloud).
    occupied: HashSet<Key>,
    images: HashMap<Key, (Vec<u8>, u64)>,
    /// Tiles whose ground changed since they were last sent: the next send says so, for the discovery reveal.
    fresh: HashSet<Key>,
    clouds: HashMap<Key, Vec<u8>>,
    shown: [HashSet<Key>; 2],
    sent: HashSet<Key>,
    tick: u64,
    last_save: Instant,
    explored: Arc<AtomicUsize>,
    log: Log,
}

/// Timing for the map thread, printed every two seconds when `TERRANE_MAP_LOG` is set. Off by default; it costs
/// two `Instant` reads per tile when on and nothing when off.
struct Log {
    on: bool,
    since: Instant,
    tiles: u32,
    levels: [u32; LEVELS as usize],
    total: Duration,
    worst: Duration,
    saves: u32,
    save_total: Duration,
    lags: u32,
    lag_worst: Duration,
    lag_last: Duration,
    /// Worst time inside `columns` for one feed, and the worst save, since the last print (what a waiting feed sits behind).
    cols_worst: Duration,
    save_worst: Duration,
    /// Tiles dropped from the cache since the last print, and when the current view request began.
    evicted: u32,
    view_since: Option<Instant>,
}

impl Log {
    fn new() -> Self {
        Self {
            on: std::env::var_os("TERRANE_MAP_LOG").is_some(),
            since: Instant::now(),
            tiles: 0,
            levels: [0; LEVELS as usize],
            total: Duration::ZERO,
            worst: Duration::ZERO,
            saves: 0,
            save_total: Duration::ZERO,
            lags: 0,
            lag_worst: Duration::ZERO,
            lag_last: Duration::ZERO,
            cols_worst: Duration::ZERO,
            save_worst: Duration::ZERO,
            evicted: 0,
            view_since: None,
        }
    }

    fn tile(&mut self, level: u8, took: Duration) {
        if !self.on {
            return;
        }
        self.tiles += 1;
        self.levels[level as usize] += 1;
        self.total += took;
        self.worst = self.worst.max(took);
        self.flush();
    }

    /// How long a column feed waited between the world thread and this thread: the new-land latency.
    fn lag(&mut self, waited: Duration) {
        if self.on {
            self.lags += 1;
            self.lag_worst = self.lag_worst.max(waited);
            self.lag_last = waited;
        }
    }

    /// A tile dropped from the cache.
    fn evict(&mut self) {
        if self.on {
            self.evicted += 1;
        }
    }

    /// A view asked for tiles: the time from here to the last of them is the view's completion time.
    fn view_asked(&mut self) {
        if self.on && self.view_since.is_none() {
            self.view_since = Some(Instant::now());
        }
    }

    /// Every tile the views ask for is sent. Prints how long the view took, once per request.
    fn view_done(&mut self, tiles: usize) {
        if let Some(t) = self.view_since.take() {
            eprintln!(
                "map: view complete at {:.0} ms, {} tiles",
                t.elapsed().as_secs_f64() * 1e3,
                tiles
            );
        }
    }

    /// A parallel round: how many tiles it drew and how long it took.
    fn tiles_at_once(&mut self, n: usize, took: Duration) {
        if self.on {
            self.tiles += n as u32;
            self.total += took;
            self.worst = self.worst.max(took);
        }
    }

    fn cols(&mut self, took: Duration) {
        if self.on {
            self.cols_worst = self.cols_worst.max(took);
        }
    }

    fn save(&mut self, took: Duration) {
        if self.on {
            self.save_worst = self.save_worst.max(took);
            self.saves += 1;
            self.save_total += took;
        }
    }

    fn flush(&mut self) {
        if self.since.elapsed() < Duration::from_secs(2) {
            return;
        }
        if self.lags > 0 {
            eprintln!(
                "map: {} column feeds, lag {:.0} ms last, {:.0} ms worst; columns() worst {:.0} ms, save worst {:.0} ms",
                self.lags,
                self.lag_last.as_secs_f64() * 1e3,
                self.lag_worst.as_secs_f64() * 1e3,
                self.cols_worst.as_secs_f64() * 1e3,
                self.save_worst.as_secs_f64() * 1e3,
            );
            self.cols_worst = Duration::ZERO;
            self.save_worst = Duration::ZERO;
            self.lags = 0;
            self.lag_worst = Duration::ZERO;
        }
        if self.evicted > 0 {
            eprintln!("map: {} tiles dropped from the cache", self.evicted);
            self.evicted = 0;
        }
        if self.tiles > 0 || self.saves > 0 {
            eprintln!(
                "map: {} tiles by level {:?}, {:.1} ms total, {:.1} ms worst; {} saves, {:.1} ms",
                self.tiles,
                self.levels,
                self.total.as_secs_f64() * 1e3,
                self.worst.as_secs_f64() * 1e3,
                self.saves,
                self.save_total.as_secs_f64() * 1e3,
            );
        }
        *self = Self {
            on: self.on,
            since: Instant::now(),
            ..Self::new()
        };
    }
}

impl Worker {
    fn new(
        dir: Option<PathBuf>,
        pal: Palette,
        out: mpsc::Sender<Image>,
        explored: Arc<AtomicUsize>,
        store: Arc<Mutex<MapStore>>,
    ) -> Self {
        let t = Instant::now();
        *store.lock().unwrap_or_else(|e| e.into_inner()) =
            dir.as_deref().map(MapStore::load).unwrap_or_default();
        let log = Log::new();
        if log.on {
            eprintln!(
                "map: loaded {} tiles in {:.1} ms",
                store.lock().unwrap().len(),
                t.elapsed().as_secs_f64() * 1e3
            );
        }
        let render_dir = (std::env::var("TERRANE_MAP_RENDER_CACHE").as_deref() != Ok("0"))
            .then(|| dir.as_ref().map(|d| d.join("render")))
            .flatten();
        let render_key = render_cache::key_for(&pal.look);
        let mut w = Self {
            dir,
            pal,
            threads: map_threads(),
            render_dir,
            render_key,
            summary: std::env::var("TERRANE_MAP_SUMMARY").as_deref() == Ok("1"),
            pending: HashMap::new(),
            stale: HashSet::new(),
            out,
            store,
            occupied: HashSet::new(),
            images: HashMap::new(),
            fresh: HashSet::new(),
            clouds: HashMap::new(),
            shown: Default::default(),
            sent: HashSet::new(),
            tick: 0,
            last_save: Instant::now(),
            explored,
            log,
        };
        let keys: Vec<(i32, i32)> = w.store().tiles().map(|(k, _)| *k).collect();
        for k in keys {
            w.occupy(k);
        }
        w.count();
        w
    }

    /// Counts the explored chunk columns for the views.
    fn count(&self) {
        let n: usize = self
            .store()
            .tiles()
            .map(|(_, t)| t.detail.iter().filter(|&&d| d != 255).count())
            .sum();
        self.explored.store(n, Ordering::Relaxed);
    }

    fn store(&self) -> MutexGuard<'_, MapStore> {
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn occupy(&mut self, k: (i32, i32)) {
        for l in 0..LEVELS {
            self.occupied.insert((l, k.0 >> l, k.1 >> l));
        }
    }

    fn run(mut self, rx: mpsc::Receiver<Feed>) {
        loop {
            let busy = self.wanted().next().is_some();
            let first = if busy {
                rx.try_recv().ok()
            } else {
                match rx.recv_timeout(Duration::from_millis(250)) {
                    Ok(f) => Some(f),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        self.save();
                        return;
                    }
                }
            };
            for feed in first.into_iter().chain(rx.try_iter()) {
                match feed {
                    Feed::Columns { view, cols, sent } => {
                        self.log.lag(sent.elapsed());
                        let t = Instant::now();
                        self.columns(&view, &cols);
                        self.log.cols(t.elapsed());
                    }
                    Feed::Show {
                        slot,
                        keys,
                        missing,
                    } => {
                        if !keys.is_empty() {
                            self.log.view_asked();
                        }
                        for m in missing {
                            self.sent.remove(&m);
                        }
                        self.shown[slot.min(1)] = keys.into_iter().collect();
                    }
                    Feed::Save => self.save(),
                    Feed::Quit => {
                        self.save();
                        return;
                    }
                }
            }
            if self.last_save.elapsed() >= SAVE_EVERY {
                self.save();
            }
            // Draw what the views show and lack, nearest the front of their lists first, for one slice.
            let start = Instant::now();
            let mut todo: Vec<Key> = self.wanted().collect();
            // Coarse first: one coarse tile covers a lot of screen, so a zoom step has something to show at once.
            todo.sort_by_key(|k| std::cmp::Reverse(k.0));
            if self.threads > 1 {
                self.prefetch(&todo);
            }
            for k in todo {
                if start.elapsed() > DRAW_SLICE {
                    break;
                }
                let t = Instant::now();
                let rgba = self.image(k).to_vec();
                self.log.tile(k.0, t.elapsed());
                self.sent.insert(k);
                let fresh = self.fresh.remove(&k);
                if self
                    .out
                    .send(Image {
                        key: k,
                        rgba,
                        fresh,
                    })
                    .is_err()
                {
                    return;
                }
            }
            if self.log.view_since.is_some() && self.wanted().next().is_none() {
                let n = self.shown[0].union(&self.shown[1]).count();
                self.log.view_done(n);
            }
        }
    }

    /// Tiles shown by a view and not sent since they last changed.
    fn wanted(&self) -> impl Iterator<Item = Key> + '_ {
        self.shown[0]
            .union(&self.shown[1])
            .copied()
            .filter(|k| !self.sent.contains(k))
    }

    fn save(&mut self) {
        self.last_save = Instant::now();
        if let Some(rd) = self.render_dir.clone() {
            for k in self.stale.drain() {
                render_cache::remove(&rd, k);
            }
        }
        if let Some(dir) = &self.dir {
            let t = Instant::now();
            if let Err(e) = self.store().save(dir) {
                eprintln!("map: could not save to {}: {e}", dir.display());
            }
            self.log.save(t.elapsed());
        }
        if let Some(rd) = self.render_dir.clone() {
            for (k, bytes) in self.pending.drain() {
                if let Err(e) = render_cache::write(&rd, k, &bytes) {
                    eprintln!("map: could not write tile cache: {e}");
                    break;
                }
            }
        }
    }

    fn columns(&mut self, view: &Shared, cols: &[(u8, i32, i32)]) {
        let water = self.pal.water;
        let color = self.pal.color;
        let mut changed: HashSet<(i32, i32)> = HashSet::new();
        for &(lod, cx, cz) in cols {
            let chunks: Vec<_> = (0..stack(lod))
                .map(|y| view.loaded(ChunkPos::new(lod, cx, y, cz)))
                .collect();
            if chunks.iter().all(|c| c.is_none()) {
                continue;
            }
            let ground = view.gen().columns(lod, cx, cz);
            let blend = |b: BlockId, x: i32, z: i32| {
                if crate::ground_color::is_blended(b as usize) {
                    let lx = (x >> lod) - cx * CS as i32;
                    let lz = (z >> lod) - cz * CS as i32;
                    ground[(lx + lz * CS as i32) as usize].grass
                } else {
                    color(b)
                }
            };
            let read = map::Reader {
                skip: &terrane_core::block::is_prop_block,
                is_water: &|b| b == water,
                is_leaf: &terrane_core::block::is_tree,
                color: &blend,
            };
            let cells = map::summarize(lod, cx, cz, &chunks, &read);
            changed.extend(self.store().put(lod, cx, cz, &cells));
        }
        if !changed.is_empty() {
            self.count();
        }
        for k in changed {
            for l in 0..LEVELS {
                self.fresh.insert((l, k.0 >> l, k.1 >> l));
            }
            self.occupy(k);
            let deps = self.store().dependents(k);
            for d in deps {
                for l in 0..LEVELS {
                    let key = (l, d.0 >> l, d.1 >> l);
                    self.images.remove(&key);
                    self.sent.remove(&key);
                    self.pending.remove(&key);
                    self.stale.insert(key);
                }
            }
        }
    }

    /// Builds the tiles `todo` needs, bottom-up, on `self.threads` threads, and keeps them. A coarse tile is built from
    /// its four children, down to level 0. Each requested tile brings its whole set of children with it, so a round
    /// always finishes at least one tile: the cache can never drop a child before its parent is built (that was a
    /// livelock: the same leaves drawn again every round). A round stops after `PREFETCH_LEAVES` new level-0 tiles.
    fn prefetch(&mut self, todo: &[Key]) {
        let requested: HashSet<Key> = todo.iter().copied().collect();
        let mut planned: HashSet<Key> = HashSet::new();
        let mut plan: Vec<Vec<Key>> = vec![Vec::new(); LEVELS as usize];
        let mut built: HashMap<Key, Vec<u8>> = HashMap::new();
        let mut leaves = 0usize;
        let mut chosen = 0usize;
        for &k in todo {
            let mut need = Vec::new();
            let mut loaded = HashMap::new();
            let mut seen = HashSet::new();
            self.need(k, &mut need, &mut seen, &mut loaded);
            if need.is_empty() && loaded.is_empty() {
                continue;
            }
            // A level-0 tile is one unit of work. A coarse summary is about 16 (a 2 x 2 block of level-0 costs,
            // plus the 3 x 3 sampling), so a round with summaries holds fewer coarse tiles.
            let new_leaves: usize = need
                .iter()
                .filter(|t| !planned.contains(*t))
                .map(|t| match (t.0, self.summary) {
                    (0, _) => 1,
                    (_, true) => 16,
                    _ => 0,
                })
                .sum();
            if chosen > 0 && leaves + new_leaves > PREFETCH_LEAVES {
                break;
            }
            leaves += new_leaves;
            chosen += 1;
            built.extend(loaded);
            for t in need {
                if planned.insert(t) {
                    plan[t.0 as usize].push(t);
                }
            }
        }
        if planned.is_empty() && built.is_empty() {
            return;
        }
        let t = Instant::now();
        let look = self.pal.look;
        // Tiles drawn here (not read from disk), to be compressed and kept for the next run.
        let mut fresh: Vec<Key> = Vec::new();
        if !plan[0].is_empty() {
            let xz: Vec<(i32, i32)> = plan[0].iter().map(|k| (k.1, k.2)).collect();
            let rgba = {
                let store = self.store();
                raster_many(&store, &xz, &look, self.threads)
            };
            for (k, img) in plan[0].iter().zip(rgba) {
                built.insert(*k, img);
                fresh.push(*k);
            }
        }
        // Summaries: every coarse tile of the round at once, on the draw threads (they do not depend on each other).
        if self.summary {
            let coarse: Vec<Key> = plan[1..].iter().flatten().copied().collect();
            if !coarse.is_empty() {
                let rgba = {
                    let store = self.store();
                    terrane_core::map::raster_summaries(&store, &coarse, &look, self.threads)
                };
                for (k, img) in coarse.into_iter().zip(rgba) {
                    built.insert(k, img);
                    fresh.push(k);
                }
            }
        }
        // Coarser levels: each tile from its four children, which are built, read from disk, or (not near ground) cloud.
        for level in 1..LEVELS as usize {
            if self.summary {
                break;
            }
            for &k in &plan[level] {
                if self.summary {
                    let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
                    let sum = map::summary_store(&self.store(), (k.1, k.2), k.0);
                    map::raster_smooth(&sum, (k.1, k.2), &look, &mut out);
                    built.insert(k, out);
                    fresh.push(k);
                    continue;
                }
                let l = (level - 1) as u8;
                let kids = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dz)| {
                    let c = (l, k.1 * 2 + dx, k.2 * 2 + dz);
                    match built.get(&c) {
                        Some(img) => img.clone(),
                        None => self.image(c).to_vec(),
                    }
                });
                let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
                map::downsample([&kids[0], &kids[1], &kids[2], &kids[3]], &mut out);
                built.insert(k, out);
                fresh.push(k);
            }
        }
        // Compression on the same number of threads, then the pending writes (see `keep`).
        if self.render_dir.is_some() && !fresh.is_empty() {
            let imgs: Vec<Vec<u8>> = fresh.iter().map(|k| built[k].clone()).collect();
            let packed = render_cache::encode_many(self.render_key, &imgs, self.threads);
            for (k, bytes) in fresh.iter().zip(packed) {
                self.pending.insert(*k, bytes);
            }
        }
        self.log.tiles_at_once(fresh.len(), t.elapsed());
        // Only the requested tiles are kept in the view cache. The children built on the way up are dropped here: with
        // the render cache on they are on disk after the save (see `keep`), otherwise they are drawn again if needed.
        // Keeping them pushed out tiles the views show (1,856 drops in one cold stress run before this).
        for (k, img) in built {
            if !requested.contains(&k) {
                continue;
            }
            self.tick += 1;
            self.images.insert(k, (img, self.tick));
        }
        self.trim_images(None);
    }

    /// The tiles `k` needs that are not kept yet: `k` itself and, down to level 0, its children that hold ground. A
    /// tile already on disk for this look is read into `loaded` and its children are not needed.
    fn need(
        &self,
        k: Key,
        out: &mut Vec<Key>,
        seen: &mut HashSet<Key>,
        loaded: &mut HashMap<Key, Vec<u8>>,
    ) {
        if self.images.contains_key(&k) || !self.near_ground(k) || !seen.insert(k) {
            return;
        }
        if let Some(img) = self.cached(k) {
            loaded.insert(k, img);
            return;
        }
        out.push(k);
        if k.0 > 0 && !self.summary {
            let l = k.0 - 1;
            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                self.need((l, k.1 * 2 + dx, k.2 * 2 + dz), out, seen, loaded);
            }
        }
    }

    /// Drops the least recently used images that no view shows, until the cache is within its limit. `keep` is never
    /// dropped: it is the image just drawn, which the caller is about to read.
    fn trim_images(&mut self, keep: impl Into<Option<Key>>) {
        let keep = keep.into();
        // A view can ask for more tiles than the cache holds (the fullscreen map zoomed in). The limit then grows with
        // what the views show, so the tiles on screen are never dropped and drawn again every frame.
        let shown = self.shown[0].len() + self.shown[1].len();
        let limit = THREAD_IMAGES.max(2 * shown + 64);
        while self.images.len() > limit {
            let old = self
                .images
                .iter()
                .filter(|(k, _)| {
                    Some(**k) != keep && !self.shown[0].contains(*k) && !self.shown[1].contains(*k)
                })
                .min_by_key(|(_, (_, t))| *t)
                .map(|(k, _)| *k);
            let Some(old) = old else { break };
            self.images.remove(&old);
            self.log.evict();
        }
    }

    /// Whether tile `k` or any tile beside it holds explored ground.
    fn near_ground(&self, k: Key) -> bool {
        (-1..=1).any(|dz| (-1..=1).any(|dx| self.occupied.contains(&(k.0, k.1 + dx, k.2 + dz))))
    }

    /// The image of tile `k`, drawn now if it is not kept.
    fn image(&mut self, k: Key) -> &[u8] {
        self.tick += 1;
        if !self.images.contains_key(&k) {
            let img = if !self.near_ground(k) {
                self.cloud(k)
            } else if let Some(img) = self.cached(k) {
                img
            } else if k.0 == 0 {
                let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
                map::raster(&self.store(), (k.1, k.2), &self.pal.look, &mut out);
                self.keep(k, &out);
                out
            } else if self.summary {
                let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
                let sum = map::summary_store(&self.store(), (k.1, k.2), k.0);
                map::raster_smooth(&sum, (k.1, k.2), &self.pal.look, &mut out);
                self.keep(k, &out);
                out
            } else {
                let l = k.0 - 1;
                let kids = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dz)| {
                    let c = (l, k.1 * 2 + dx, k.2 * 2 + dz);
                    self.image(c).to_vec()
                });
                let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
                map::downsample([&kids[0], &kids[1], &kids[2], &kids[3]], &mut out);
                self.keep(k, &out);
                out
            };
            self.images.insert(k, (img, self.tick));
            self.trim_images(k);
        }
        let e = self.images.get_mut(&k).expect("kept by trim_images");
        e.1 = self.tick;
        &e.0
    }

    /// A tile drawn before, from the pending writes or the cache on disk, if it is still valid for this look.
    fn cached(&self, k: Key) -> Option<Vec<u8>> {
        if let Some(bytes) = self.pending.get(&k) {
            return render_cache::decode(self.render_key, bytes);
        }
        let dir = self.render_dir.as_ref()?;
        render_cache::read(dir, k, self.render_key)
    }

    /// Keeps a tile just drawn, to be written at the next save (see `pending`).
    fn keep(&mut self, k: Key, rgba: &[u8]) {
        if self.render_dir.is_some() {
            self.pending
                .insert(k, render_cache::encode(self.render_key, rgba));
        }
    }

    /// Plain cloud for a tile far from any explored ground. The cloud is procedural and does not repeat, so each tile
    /// has its own image. The images are kept for a while, and the cache is cleared when it grows past its cap.
    fn cloud(&mut self, k: Key) -> Vec<u8> {
        if self.clouds.len() >= CLOUD_IMAGES {
            self.clouds.clear();
        }
        let look = self.pal.look;
        self.clouds
            .entry(k)
            .or_insert_with(|| {
                let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
                map::cloud_tile((k.1, k.2), k.0, &look, &mut out);
                out
            })
            .clone()
    }
}

/// The views' side: the link to the map thread and the tile textures.
pub struct MapView {
    tx: mpsc::Sender<Feed>,
    rx: mpsc::Receiver<Image>,
    explored: Arc<AtomicUsize>,
    store: Arc<Mutex<MapStore>>,
    textures: HashMap<Key, (TextureHandle, u64)>,
    /// Tiles revealed from cloud: when each started, and whether it is still running (see `reveal`).
    reveals: HashMap<Key, f64>,
    frame: u64,
    /// Texture cap and upload budget per frame (see `TEXTURES`, `UPLOADS_PER_FRAME`).
    texture_cap: usize,
    upload_budget: usize,
    /// Textures dropped since the last report, and the report switch (`TERRANE_MAP_LOG`).
    dropped: u64,
    log_on: bool,
    shown: [Vec<Key>; 2],
    asked: [u64; 2],
    /// The fullscreen map's state.
    pub full: draw::Full,
    /// How far the minimap has grown in, 0 (hidden) to 1 (shown). It shrinks into its corner while the inventory is
    /// open and grows back out when it closes.
    pub mini: f32,
}

impl MapView {
    pub fn new(link: Link) -> Self {
        Self {
            tx: link.tx,
            rx: link.rx,
            explored: link.explored,
            store: link.store,
            textures: HashMap::new(),
            reveals: HashMap::new(),
            frame: 0,
            texture_cap: env_or("TERRANE_MAP_TEXTURES", TEXTURES),
            upload_budget: env_or("TERRANE_MAP_UPLOADS", UPLOADS_PER_FRAME),
            dropped: 0,
            log_on: std::env::var_os("TERRANE_MAP_LOG").is_some(),
            shown: Default::default(),
            asked: [0; 2],
            full: draw::Full::default(),
            mini: 0.0,
        }
    }

    /// A new world: a new map thread, and none of the old world's tiles.
    pub fn reset(&mut self, link: Link) {
        let full = std::mem::take(&mut self.full);
        *self = Self::new(link);
        self.full.open = full.open;
    }

    /// The surface block height at block column (x, z) as the map knows it (water included), or None where the
    /// map has no ground yet. Read when the player picks a spot on the map, so it is a single cell lookup.
    pub fn surface_at(&self, x: i32, z: i32) -> Option<i32> {
        let cell = self
            .store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .cell(x, z);
        cell.known().then(|| cell.surface())
    }

    /// Steps the minimap's growth toward `want` by `dt` seconds and returns it (0 hidden to 1 shown).
    pub fn step_mini(&mut self, dt: f32, want: bool) -> f32 {
        self.mini = if want {
            (self.mini + dt / terrane_ui::motion::BASE).min(1.0)
        } else {
            (self.mini - dt / terrane_ui::motion::CLOSE).max(0.0)
        };
        self.mini
    }

    /// Chunk columns explored in this world.
    pub fn explored(&self) -> usize {
        self.explored.load(Ordering::Relaxed)
    }

    /// Uploads a few finished tiles. Call once per frame, before drawing a view.
    pub fn pump(&mut self, ctx: &Context) {
        self.frame += 1;
        let opts = TextureOptions {
            magnification: TextureFilter::Nearest,
            minification: TextureFilter::Linear,
            ..TextureOptions::LINEAR
        };
        for img in self.rx.try_iter().take(self.upload_budget) {
            let image = ColorImage::from_rgba_unmultiplied([TILE_PX, TILE_PX], &img.rgba);
            match self.textures.get_mut(&img.key) {
                Some((t, used)) => {
                    t.set(image, opts);
                    *used = self.frame;
                }
                None => {
                    let t = ctx.load_texture(format!("map-{:?}", img.key), image, opts);
                    self.textures.insert(img.key, (t, self.frame));
                    // New ground replaces cloud: fade it in. A repaint of known ground does not fade.
                    if img.fresh && self.reveals.len() < REVEALS {
                        self.reveals.insert(img.key, ctx.input(|i| i.time));
                    }
                }
            }
        }
        if self.textures.len() > self.texture_cap {
            let mut by_age: Vec<(Key, u64)> =
                self.textures.iter().map(|(k, (_, t))| (*k, *t)).collect();
            by_age.sort_by_key(|e| e.1);
            let over = self.textures.len() - self.texture_cap;
            for (k, t) in by_age.into_iter().take(over) {
                if t + 2 < self.frame {
                    self.textures.remove(&k);
                    self.dropped += 1;
                }
            }
        }
        // Every 2 s at 60 fps: how many textures were dropped, and how many are held, when `TERRANE_MAP_LOG` is set.
        if self.log_on && self.frame.is_multiple_of(120) {
            eprintln!(
                "map view: {} textures held (cap {}), {} dropped since last report, upload budget {}",
                self.textures.len(),
                self.texture_cap,
                self.dropped,
                self.upload_budget
            );
            self.dropped = 0;
        }
    }

    /// How far a newly explored tile has faded in from cloud, 0 (still cloud) to 1 (its ground), or None when it is
    /// not revealing. Finished reveals are dropped here, so the caller only repaints while one runs.
    pub fn reveal(&mut self, key: Key, now: f64) -> Option<f32> {
        let start = *self.reveals.get(&key)?;
        let v = reveal_amount(start, now);
        if v.is_none() {
            self.reveals.remove(&key);
        }
        v
    }

    /// Whether any tile is still revealing, so the map asks for another frame.
    pub fn revealing(&self) -> bool {
        !self.reveals.is_empty()
    }

    /// The texture for `key`, or the nearest coarser one that covers it, with its key.
    pub(crate) fn texture(&mut self, key: Key) -> Option<(Key, egui::TextureId)> {
        let mut k = key;
        loop {
            if let Some((t, used)) = self.textures.get_mut(&k) {
                *used = self.frame;
                return Some((k, t.id()));
            }
            if k.0 + 1 >= LEVELS {
                return None;
            }
            k = (k.0 + 1, k.1 >> 1, k.2 >> 1);
        }
    }

    /// Tells the map thread which tiles view `slot` (0 the minimap, 1 the fullscreen map) shows this frame.
    pub(crate) fn show(&mut self, slot: usize, keys: Vec<Key>) {
        // Tiles wholly past the world border are never asked for, so nothing there is read or drawn.
        let keys: Vec<Key> = keys.into_iter().filter(tile_inside_border).collect();
        let missing: Vec<Key> = keys
            .iter()
            .copied()
            .filter(|k| !self.textures.contains_key(k))
            .collect();
        // Ask again when the set changes, and now and then while some are missing (a texture may have been dropped).
        let again = !missing.is_empty() && self.frame >= self.asked[slot] + 30;
        if keys != self.shown[slot] || again {
            self.asked[slot] = self.frame;
            let _ = self.tx.send(Feed::Show {
                slot,
                keys: keys.clone(),
                missing,
            });
            self.shown[slot] = keys;
        }
    }

    /// A view is closed: its tiles need no updates.
    pub fn hide(&mut self, slot: usize) {
        if !self.shown[slot].is_empty() {
            self.shown[slot].clear();
            let _ = self.tx.send(Feed::Show {
                slot,
                keys: Vec::new(),
                missing: Vec::new(),
            });
        }
    }

    /// Tiles uploaded now, for the debug readout and tests.
    pub fn textures(&self) -> usize {
        self.textures.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_names_each_column_once_and_skips_far_levels() {
        let batch = [
            ChunkPos::new(0, 1, 2, 3),
            ChunkPos::new(0, 1, 3, 3),
            ChunkPos::new(1, 1, 0, 3),
            ChunkPos::new(3, 0, 0, 0),
        ];
        assert_eq!(columns_of(batch.into_iter()), vec![(0, 1, 3), (1, 1, 3)]);
        assert_eq!(positions_of(&[(0, 1, 3)]).len(), WORLD_CHUNKS_Y as usize);
        assert_eq!(positions_of(&[(1, 1, 3)]).len(), 5);
    }
}

#[cfg(test)]
mod reveal_tests {
    use super::*;

    #[test]
    fn a_reveal_eases_from_cloud_to_ground_and_then_ends() {
        assert_eq!(reveal_amount(10.0, 10.0), Some(0.0));
        let mid = reveal_amount(10.0, 10.0 + REVEAL_SECS / 2.0).unwrap();
        assert!(mid > 0.8 && mid < 1.0, "ease out is quick: {mid}");
        assert_eq!(reveal_amount(10.0, 10.0 + REVEAL_SECS), None);
        assert_eq!(reveal_amount(10.0, 99.0), None);
    }
}
