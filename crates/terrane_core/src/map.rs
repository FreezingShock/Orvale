//! The world map: a top-down store of the ground the player has seen, and the diorama raster that draws it.
//!
//! - `summarize` turns one loaded chunk column (all its vertical chunks, at any level of detail) into a grid of
//!   `Cell`s: the height and colour of the highest block of each column, and the water over it.
//! - `MapStore` keeps those cells in square tiles of `TILE` blocks, with a mark per chunk column that has been seen.
//!   The marks are the explored mask: ground with no mark is drawn under cloud.
//! - `raster` draws one tile as a fixed-angle diorama: the camera looks north, tilted, so each column shows its top
//!   face and its south face, raised by its height. Only those two faces are drawn, and a south face only where the
//!   column in front of it does not cover it. Shadows fall on the block grid from a fixed sun in the north-west.
//! - `downsample` builds the coarser map levels from four finer tiles, so a zoomed-out map draws few, small images.
//!
//! Everything here is pure CPU work with no dependencies, so the app can run it on its own thread and test it here.
use crate::block::BlockId;
use crate::{chunk::Chunk, CS, SEA};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

/// Blocks per tile edge: two chunks.
pub const TILE: i32 = 64;
/// Chunk columns per tile edge.
pub const TILE_CHUNKS: i32 = TILE / CS as i32;
/// Pixels per block at the finest map level.
pub const PX: i32 = 4;
/// Pixels per tile edge, at every level.
pub const TILE_PX: usize = (TILE * PX) as usize;
/// Pixels a column is raised for each block of height above the ground around it: half a block's width, which reads
/// as a view tilted about 30 degrees from straight down.
pub const LIFT: i32 = 2;
/// The sea's top: the height cloud and open water sit at.
pub const BASE: i32 = SEA + 1;
/// The lift is measured from the average surface within this many blocks, not from sea level. Trees, buildings and
/// cliffs stand up from the land around them, while a whole mountain range is not shifted north by its full height
/// (which would push it off the ground the explored mask says it covers).
pub const REGION: i32 = 24;
/// The most a column is raised, in blocks above the ground around it.
pub const MAX_RISE: i32 = 48;
/// The most a foliage column is raised, in blocks. A canopy is many columns of ragged height: lifting each by its full
/// height stacked the crown into disc-shaped bands, so foliage lifts only this far and draws no south face.
pub const LEAF_RISE: i32 = 10;
/// Map levels: level n tiles cover `TILE << n` blocks in the same `TILE_PX` pixels. Level 4 (1024 blocks a tile) is
/// the far zoom: at the fullscreen map's lowest zoom the view would otherwise need some 350 tiles on screen, more
/// than the caches hold, and the far map flickered to cloud while they were redrawn.
pub const LEVELS: u8 = 5;
/// The cloud pattern repeats every this many tiles, so a tile that has never been seen can share one of a few images.
pub const CLOUD_PERIOD: i32 = 8;

/// What a cell holds when nothing is known: `h` 0.
pub const UNKNOWN: Cell = Cell {
    h: 0,
    rgb: [0; 3],
    water: 0,
    kind: 0,
};
/// `Cell::kind` for foliage: drawn with a little per-block variation, like the canopy in the world.
pub const KIND_LEAF: u8 = 1;

/// One column of the map.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Cell {
    /// One above the highest solid block (the ground under any water). 0 means not known.
    pub h: u16,
    /// Colour of that block's top.
    pub rgb: [u8; 3],
    /// Blocks of water over the ground. The water's top is `h + water`.
    pub water: u8,
    pub kind: u8,
}

impl Cell {
    pub fn known(self) -> bool {
        self.h > 0
    }
    /// Height of the top surface the map shows: the water's top when there is water.
    pub fn surface(self) -> i32 {
        self.h as i32 + self.water as i32
    }
}

/// How `summarize` reads blocks: which it looks through, which are water and foliage, and each block's top colour.
pub struct Reader<'a> {
    pub skip: &'a dyn Fn(BlockId) -> bool,
    pub is_water: &'a dyn Fn(BlockId) -> bool,
    pub is_leaf: &'a dyn Fn(BlockId) -> bool,
    pub color: &'a dyn Fn(BlockId, i32, i32) -> [u8; 3],
}

/// The highest block of each of the 32 x 32 columns of one chunk column, at level of detail `lod`.
///
/// `column[i]` is the chunk at height `i` (in chunks of that level), or None when it is not loaded. A column is read
/// from its top chunk down; `read.skip` names blocks the map looks through (air is always skipped, and a game adds its
/// walk-through plants). `read.color(block, x, z)` is the top colour of `block` at world column (x, z); the app uses it
/// to blend grass between biomes the way the world does. `read.is_water` names the water block. A column with nothing loaded
/// stays `UNKNOWN`.
pub fn summarize(lod: u8, cx: i32, cz: i32, column: &[Option<&Chunk>], read: &Reader) -> Vec<Cell> {
    let cs = CS;
    let cell = 1i32 << lod;
    let mut out = vec![UNKNOWN; cs * cs];
    // Chunks that are all air (or all see-through) need no reading, and most of a column is air.
    let empty: Vec<bool> = column
        .iter()
        .map(|c| c.is_none_or(|c| c.palette.iter().all(|&b| b == 0 || (read.skip)(b))))
        .collect();
    let loaded = column.iter().any(|c| c.is_some());
    if !loaded {
        return out;
    }
    for lz in 0..cs {
        for lx in 0..cs {
            let (wx, wz) = (
                (cx * cs as i32 + lx as i32) * cell,
                (cz * cs as i32 + lz as i32) * cell,
            );
            let mut water_top: Option<i32> = None;
            let mut found: Option<(i32, BlockId)> = None;
            'down: for cy in (0..column.len()).rev() {
                if empty[cy] {
                    continue;
                }
                let c = column[cy].expect("not empty");
                for y in (0..cs).rev() {
                    let b = c.get(crate::chunk::idx(lx, y, lz));
                    if b == 0 || (read.skip)(b) {
                        continue;
                    }
                    let top = ((cy * cs + y) as i32 + 1) * cell;
                    if (read.is_water)(b) {
                        water_top.get_or_insert(top);
                        continue;
                    }
                    found = Some((top, b));
                    break 'down;
                }
            }
            let i = lx + lz * cs;
            match (found, water_top) {
                (Some((top, b)), w) => {
                    let water = w.map_or(0, |w| (w - top).clamp(0, 255));
                    out[i] = Cell {
                        h: top.max(1) as u16,
                        rgb: (read.color)(b, wx, wz),
                        water: water as u8,
                        kind: if (read.is_leaf)(b) { KIND_LEAF } else { 0 },
                    };
                }
                // Water down to the bottom of what is loaded: the floor is out of reach, so call it deep.
                (None, Some(w)) => {
                    let floor = (w - 24).max(1);
                    out[i] = Cell {
                        h: floor as u16,
                        rgb: [40, 46, 70],
                        water: (w - floor) as u8,
                        kind: 0,
                    };
                }
                (None, None) => {}
            }
        }
    }
    out
}

/// One tile of the map store.
#[derive(Clone)]
pub struct Tile {
    /// `TILE` x `TILE` cells, row by row from the north-west corner.
    pub cells: Vec<Cell>,
    /// The level of detail each chunk column was last written from (255: never). A finer level is never overwritten
    /// by a coarser one, so the far rings do not blur ground the player walked over.
    pub detail: [u8; (TILE_CHUNKS * TILE_CHUNKS) as usize],
}

impl Default for Tile {
    fn default() -> Self {
        Self {
            cells: vec![UNKNOWN; (TILE * TILE) as usize],
            detail: [255; (TILE_CHUNKS * TILE_CHUNKS) as usize],
        }
    }
}

impl Tile {
    /// Whether chunk column (i, j) of this tile (each 0 to TILE_CHUNKS - 1) has been seen.
    pub fn seen(&self, i: i32, j: i32) -> bool {
        self.detail[(i + j * TILE_CHUNKS) as usize] != 255
    }
}

/// The tile that holds world column (x, z), and the column's place in it.
pub fn tile_of(x: i32, z: i32) -> ((i32, i32), usize) {
    (
        (x.div_euclid(TILE), z.div_euclid(TILE)),
        (x.rem_euclid(TILE) + z.rem_euclid(TILE) * TILE) as usize,
    )
}

/// Every map tile seen so far, and which of them changed since the last save.
#[derive(Default)]
pub struct MapStore {
    tiles: HashMap<(i32, i32), Tile>,
    unsaved: std::collections::HashSet<(i32, i32)>,
}

impl MapStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tile(&self, key: (i32, i32)) -> Option<&Tile> {
        self.tiles.get(&key)
    }

    pub fn tiles(&self) -> impl Iterator<Item = (&(i32, i32), &Tile)> {
        self.tiles.iter()
    }

    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// The cell at world column (x, z), `UNKNOWN` if not seen.
    pub fn cell(&self, x: i32, z: i32) -> Cell {
        let (k, i) = tile_of(x, z);
        self.tiles.get(&k).map_or(UNKNOWN, |t| t.cells[i])
    }

    /// Whether the chunk column holding world column (x, z) has been seen.
    pub fn seen(&self, x: i32, z: i32) -> bool {
        let (k, _) = tile_of(x, z);
        let (i, j) = (
            x.rem_euclid(TILE) / CS as i32,
            z.rem_euclid(TILE) / CS as i32,
        );
        self.tiles.get(&k).is_some_and(|t| t.seen(i, j))
    }

    /// Writes the cells `summarize` made for chunk column (cx, cz) at level `lod`. Returns the tiles that changed.
    /// Chunk columns already written from a finer level keep their cells.
    pub fn put(&mut self, lod: u8, cx: i32, cz: i32, cells: &[Cell]) -> Vec<(i32, i32)> {
        let cs = CS as i32;
        let span = cs << lod; // blocks across this chunk column
        let (x0, z0) = (cx * span, cz * span);
        let mut changed = Vec::new();
        // Walk the level-0 chunk columns it covers.
        for j in 0..(1 << lod) {
            for i in 0..(1 << lod) {
                let (bx, bz) = (x0 + i * cs, z0 + j * cs);
                let (key, _) = tile_of(bx, bz);
                let tile = self.tiles.entry(key).or_default();
                let slot =
                    (bx.rem_euclid(TILE) / cs + bz.rem_euclid(TILE) / cs * TILE_CHUNKS) as usize;
                if tile.detail[slot] < lod {
                    continue;
                }
                let mut any = tile.detail[slot] != lod;
                tile.detail[slot] = lod;
                for dz in 0..cs {
                    for dx in 0..cs {
                        let (wx, wz) = (bx + dx, bz + dz);
                        let src = cells[(((wx - x0) >> lod) + ((wz - z0) >> lod) * cs) as usize];
                        let (_, at) = tile_of(wx, wz);
                        if src.known() && tile.cells[at] != src {
                            tile.cells[at] = src;
                            any = true;
                        }
                    }
                }
                if any && !changed.contains(&key) {
                    changed.push(key);
                }
            }
        }
        for k in &changed {
            self.unsaved.insert(*k);
        }
        changed
    }

    /// The tiles whose drawing depends on tile `key`: itself and its eight neighbours. A tile reads its neighbours
    /// for shadows, the ground height around each column (`REGION`), and the raised columns south of it.
    pub fn dependents(&self, key: (i32, i32)) -> Vec<(i32, i32)> {
        let mut out = vec![key];
        for dz in -1..=1 {
            for dx in -1..=1 {
                if (dx, dz) != (0, 0) {
                    out.push((key.0 + dx, key.1 + dz));
                }
            }
        }
        out
    }

    /// Writes every changed tile to `dir`, one file each, through a temporary file and a rename. Returns how many.
    pub fn save(&mut self, dir: &Path) -> io::Result<usize> {
        if self.unsaved.is_empty() {
            return Ok(0);
        }
        fs::create_dir_all(dir)?;
        let mut n = 0;
        let keys: Vec<_> = self.unsaved.iter().copied().collect();
        for k in keys {
            if let Some(t) = self.tiles.get(&k) {
                let path = tile_path(dir, k);
                let tmp = path.with_extension("tmp");
                fs::write(&tmp, encode(t))?;
                fs::rename(&tmp, &path)?;
                n += 1;
            }
            self.unsaved.remove(&k);
        }
        Ok(n)
    }

    /// Reads every tile file in `dir`. A missing folder is an empty map; a damaged file is skipped.
    pub fn load(dir: &Path) -> Self {
        let mut s = Self::default();
        let Ok(rd) = fs::read_dir(dir) else {
            return s;
        };
        for e in rd.flatten() {
            let name = e.file_name();
            let Some(key) = name.to_str().and_then(parse_name) else {
                continue;
            };
            if let Some(t) = fs::read(e.path()).ok().and_then(|b| decode(&b)) {
                s.tiles.insert(key, t);
            }
        }
        s
    }
}

const MAGIC: &[u8; 6] = b"TMAP1\n";

fn tile_path(dir: &Path, k: (i32, i32)) -> PathBuf {
    dir.join(format!("t_{}_{}.map", k.0, k.1))
}

fn parse_name(n: &str) -> Option<(i32, i32)> {
    let mid = n.strip_prefix("t_")?.strip_suffix(".map")?;
    let (a, b) = mid.split_once('_')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

/// A tile as bytes: the magic, the detail marks, then each cell as 7 bytes, run-length coded (a count byte, then
/// the cell), since rows of sea and plain repeat.
fn encode(t: &Tile) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 * 1024);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&t.detail);
    let mut i = 0;
    while i < t.cells.len() {
        let c = t.cells[i];
        let mut run = 1;
        while i + run < t.cells.len() && run < 255 && t.cells[i + run] == c {
            run += 1;
        }
        out.push(run as u8);
        out.extend_from_slice(&c.h.to_le_bytes());
        out.extend_from_slice(&c.rgb);
        out.push(c.water);
        out.push(c.kind);
        i += run;
    }
    out
}

fn decode(b: &[u8]) -> Option<Tile> {
    let n = (TILE_CHUNKS * TILE_CHUNKS) as usize;
    if b.len() < MAGIC.len() + n || &b[..MAGIC.len()] != MAGIC {
        return None;
    }
    let mut t = Tile::default();
    t.detail.copy_from_slice(&b[MAGIC.len()..MAGIC.len() + n]);
    let mut p = MAGIC.len() + n;
    let mut i = 0;
    while p + 8 <= b.len() {
        let run = b[p] as usize;
        let c = Cell {
            h: u16::from_le_bytes([b[p + 1], b[p + 2]]),
            rgb: [b[p + 3], b[p + 4], b[p + 5]],
            water: b[p + 6],
            kind: b[p + 7],
        };
        if run == 0 || i + run > t.cells.len() {
            return None;
        }
        t.cells[i..i + run].fill(c);
        i += run;
        p += 8;
    }
    (i == t.cells.len() && p == b.len()).then_some(t)
}

/// The colours the raster draws with. The app fills these from the game's palette.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The colour shade leans to (blue-purple: shade is never black).
    pub shade: [u8; 3],
    /// Shallow and deep water.
    pub water: [u8; 3],
    pub deep: [u8; 3],
    /// The thin light line where water meets land.
    pub foam: [u8; 3],
    /// The cloud over unexplored ground: lit top, middle, and the shaded underside at its edge.
    pub cloud: [[u8; 3]; 3],
}

/// Smoothstep from 0 at 0 to 1 at 1.
fn smooth01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far a shadow is traced toward the sun, in blocks.
const SHADOW_REACH: i32 = 20;
/// Blocks of extra rows read south of a tile, for columns tall enough to rise into it.
const RISE_ROWS: i32 = MAX_RISE * LIFT / PX + 1;

/// A window of cells copied out of the store once, so the raster reads an array instead of the tile map.
struct Window {
    x0: i32,
    z0: i32,
    w: i32,
    h: i32,
    cells: Vec<Cell>,
    seen: Vec<bool>, // per chunk column of the window
    cw: i32,
    /// The average surface within `REGION` of each cell (0 where nothing around is known). Valid `REGION` in from
    /// the window's edges, which is why the window is that much larger than what is drawn.
    ground: Vec<f32>,
}

impl Window {
    fn new(store: &MapStore, x0: i32, z0: i32, w: i32, h: i32) -> Self {
        let mut cells = vec![UNKNOWN; (w * h) as usize];
        // Copy row runs tile by tile, so each tile is looked up once per row run, not once per cell.
        for z in 0..h {
            let wz = z0 + z;
            let mut x = 0;
            while x < w {
                let wx = x0 + x;
                let (key, at) = tile_of(wx, wz);
                let run = (TILE - wx.rem_euclid(TILE)).min(w - x);
                if let Some(t) = store.tiles.get(&key) {
                    let dst = (x + z * w) as usize;
                    cells[dst..dst + run as usize].copy_from_slice(&t.cells[at..at + run as usize]);
                }
                x += run;
            }
        }
        let cs = CS as i32;
        let (cx0, cz0) = (x0.div_euclid(cs), z0.div_euclid(cs));
        let cw = (x0 + w - 1).div_euclid(cs) - cx0 + 1;
        let ch = (z0 + h - 1).div_euclid(cs) - cz0 + 1;
        let mut seen = vec![false; (cw * ch) as usize];
        for j in 0..ch {
            for i in 0..cw {
                seen[(i + j * cw) as usize] = store.seen((cx0 + i) * cs, (cz0 + j) * cs);
            }
        }
        // Box average of the known surfaces, through running sums (integral images).
        let (wu, hu) = (w as usize, h as usize);
        let mut sum = vec![0f64; (wu + 1) * (hu + 1)];
        let mut cnt = vec![0u32; (wu + 1) * (hu + 1)];
        for j in 0..hu {
            for i in 0..wu {
                let c = cells[i + j * wu];
                let (v, n) = if c.known() {
                    (c.surface() as f64, 1)
                } else {
                    (0.0, 0)
                };
                let at = (i + 1) + (j + 1) * (wu + 1);
                sum[at] = v + sum[at - 1] + sum[at - (wu + 1)] - sum[at - wu - 2];
                cnt[at] = n + cnt[at - 1] + cnt[at - (wu + 1)] - cnt[at - wu - 2];
            }
        }
        let r = REGION as usize;
        let mut ground = vec![0f32; wu * hu];
        for j in 0..hu {
            for i in 0..wu {
                let (a, b) = (i.saturating_sub(r), j.saturating_sub(r));
                let (c, d) = ((i + r + 1).min(wu), (j + r + 1).min(hu));
                let rect = |t: &[f64]| {
                    t[c + d * (wu + 1)] - t[a + d * (wu + 1)] - t[c + b * (wu + 1)]
                        + t[a + b * (wu + 1)]
                };
                let n = cnt[c + d * (wu + 1)] + cnt[a + b * (wu + 1)]
                    - cnt[a + d * (wu + 1)]
                    - cnt[c + b * (wu + 1)];
                if n > 0 {
                    ground[i + j * wu] = (rect(&sum) / n as f64) as f32;
                }
            }
        }
        Self {
            x0,
            z0,
            w,
            h,
            cells,
            seen,
            cw,
            ground,
        }
    }

    /// Pixels column `c` at (x, z) is raised: its height over the ground around it, capped at `MAX_RISE`.
    #[inline]
    fn lift(&self, x: i32, z: i32, c: Cell, k: i32) -> i32 {
        let (i, j) = (x - self.x0, z - self.z0);
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return 0;
        }
        let g = self.ground[(i + j * self.w) as usize];
        let cap = if c.kind == KIND_LEAF {
            LEAF_RISE
        } else {
            MAX_RISE
        };
        ((c.surface() as f32 - g).round() as i32).clamp(0, cap) * LIFT * k
    }

    #[inline]
    fn get(&self, x: i32, z: i32) -> Cell {
        let (i, j) = (x - self.x0, z - self.z0);
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return UNKNOWN;
        }
        self.cells[(i + j * self.w) as usize]
    }

    /// Whether world column (x, z)'s chunk column has been seen. Outside the window: not seen.
    #[inline]
    fn seen(&self, x: i32, z: i32) -> bool {
        let cs = CS as i32;
        let (i, j) = (
            x.div_euclid(cs) - self.x0.div_euclid(cs),
            z.div_euclid(cs) - self.z0.div_euclid(cs),
        );
        if i < 0 || j < 0 || i >= self.cw {
            return false;
        }
        self.seen
            .get((i + j * self.cw) as usize)
            .copied()
            .unwrap_or(false)
    }
}

#[inline]
fn mix(a: [f32; 3], b: [u8; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] as f32 - a[0]) * t,
        a[1] + (b[1] as f32 - a[1]) * t,
        a[2] + (b[2] as f32 - a[2]) * t,
    ]
}

#[inline]
fn scale(a: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[inline]
fn f3(c: [u8; 3]) -> [f32; 3] {
    [c[0] as f32, c[1] as f32, c[2] as f32]
}

#[inline]
fn hash(x: i32, z: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (z as u32).wrapping_mul(0xd816_3841) ^ salt;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// Smooth noise that repeats every `period` lattice steps, so cloud tiles join and a handful of images cover any
/// amount of unexplored ground.
fn periodic(x: f32, z: f32, period: i32, salt: u32) -> f32 {
    let (fx, fz) = (x.floor(), z.floor());
    let (ix, iz) = (fx as i32, fz as i32);
    let (tx, tz) = (x - fx, z - fz);
    let (sx, sz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let at = |i: i32, j: i32| hash(i.rem_euclid(period), j.rem_euclid(period), salt);
    let a = at(ix, iz) + (at(ix + 1, iz) - at(ix, iz)) * sx;
    let b = at(ix, iz + 1) + (at(ix + 1, iz + 1) - at(ix, iz + 1)) * sx;
    a + (b - a) * sz
}

/// Unbounded value noise at (x, z), 0 to 1: smooth between hashed lattice points, with no repeat anywhere.
fn value(x: f32, z: f32, salt: u32) -> f32 {
    let (fx, fz) = (x.floor(), z.floor());
    let (ix, iz) = (fx as i32, fz as i32);
    let (tx, tz) = (x - fx, z - fz);
    let (sx, sz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let a = hash(ix, iz, salt) + (hash(ix + 1, iz, salt) - hash(ix, iz, salt)) * sx;
    let b = hash(ix, iz + 1, salt) + (hash(ix + 1, iz + 1, salt) - hash(ix, iz + 1, salt)) * sx;
    a + (b - a) * sz
}

/// Fractal noise over a few octaves of `value`, 0 to 1.
fn fractal(x: f32, z: f32, salt: u32) -> f32 {
    let (mut n, mut amp, mut total) = (0.0, 0.5, 0.0);
    let (mut fx, mut fz) = (x, z);
    for o in 0..4u32 {
        n += value(fx, fz, salt + o * 0x9e37) * amp;
        total += amp;
        amp *= 0.5;
        // Each octave turns a little and doubles, so the layers do not line up on a grid.
        let (c, s) = (0.8f32, 0.6f32);
        let (rx, rz) = (c * fx - s * fz, s * fx + c * fz);
        fx = rx * 2.03 + 17.1;
        fz = rz * 2.03 - 9.7;
    }
    n / total
}

/// Cloud density at world block (x, z), 0 to 1. Procedural and unbounded: a domain warp bends the sample point by two
/// slow noises, so the cloud's shapes have no grid and no repeat. The warp is the same at every map level.
pub fn cloud_density(x: i32, z: i32) -> f32 {
    let (fx, fz) = (x as f32 / 90.0, z as f32 / 90.0);
    let wx = fractal(fx, fz, 0x51ab_1000);
    let wz = fractal(fx + 3.7, fz - 1.9, 0x51ab_2000);
    let (px, pz) = (fx + (wx - 0.5) * 2.4, fz + (wz - 0.5) * 2.4);
    fractal(px * 1.1, pz * 1.1, 0x51ab_3000)
}

/// Fine noise for the cloud's edge, so the explored ground's rim is ragged at the scale of a few blocks.
fn rim(x: i32, z: i32) -> f32 {
    let span = (TILE * CLOUD_PERIOD) as f32;
    let a = periodic(
        x as f32 * 64.0 / span,
        z as f32 * 64.0 / span,
        64,
        0x0e1d_9e00,
    );
    let b = periodic(
        x as f32 * 128.0 / span,
        z as f32 * 128.0 / span,
        128,
        0x0e1d_9e01,
    );
    a * 0.7 + b * 0.3
}

/// The colour of cloud at block (x, z), in three flat bands, and the darker underside where the cloud thins
/// (`edge` 0 to 1, 1 at the rim over explored ground).
fn cloud_rgb(look: &Look, x: i32, z: i32, edge: f32) -> [f32; 3] {
    mix(
        band_rgb(look, cloud_density(x, z)),
        look.shade,
        (edge * 0.3).min(0.3),
    )
}

/// The cloud colour for a density `d`: three palette bands blended across a soft edge rather than stepped, so there
/// are no hard rings.
fn band_rgb(look: &Look, d: f32) -> [f32; 3] {
    let hi = ((d - 0.44) / 0.14).clamp(0.0, 1.0);
    let lo = ((d - 0.30) / 0.14).clamp(0.0, 1.0);
    let (hi, lo) = (hi * hi * (3.0 - 2.0 * hi), lo * lo * (3.0 - 2.0 * lo));
    let lerp = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
    let mid = lerp(f3(look.cloud[2]), f3(look.cloud[1]), lo);
    lerp(mid, f3(look.cloud[0]), hi)
}

/// Draws tile `key` of `store` at the finest level into `out` (`TILE_PX` square, RGBA, row by row). Ground not yet
/// seen is drawn as cloud, with a soft rim where it meets explored ground.
/// Draws every tile in `keys` (see `raster`) on `threads` threads and returns the images in the same order. The store
/// is only read, so the threads share it. With `threads` 1 this is the same as calling `raster` for each tile.
pub fn raster_many(
    store: &MapStore,
    keys: &[(i32, i32)],
    look: &Look,
    threads: usize,
) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = vec![Vec::new(); keys.len()];
    let threads = threads.clamp(1, keys.len().max(1));
    // Each thread takes the next unclaimed tile, so a slow tile does not hold up the rest.
    let work = std::sync::Mutex::new(keys.iter().zip(out.iter_mut()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let item = work.lock().unwrap_or_else(|e| e.into_inner()).next();
                let Some((&key, slot)) = item else { break };
                let mut buf = vec![0u8; TILE_PX * TILE_PX * 4];
                raster(store, key, look, &mut buf);
                *slot = buf;
            });
        }
    });
    out
}

/// `summary_store` and `raster` for many coarse tiles at once, on `threads` threads (as `raster_many`). `keys` are
/// (level, x, z); each tile is drawn from its own summary, so the tiles do not depend on each other.
pub fn raster_summaries(
    store: &MapStore,
    keys: &[(u8, i32, i32)],
    look: &Look,
    threads: usize,
) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = vec![Vec::new(); keys.len()];
    let threads = threads.clamp(1, keys.len().max(1));
    let work = std::sync::Mutex::new(keys.iter().zip(out.iter_mut()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let item = work.lock().unwrap_or_else(|e| e.into_inner()).next();
                let Some((&(level, x, z), slot)) = item else {
                    break;
                };
                let sum = summary_store(store, (x, z), level);
                let mut buf = vec![0u8; TILE_PX * TILE_PX * 4];
                raster_smooth(&sum, (x, z), look, &mut buf);
                *slot = buf;
            });
        }
    });
    out
}

/// The cells of the coarse level `level` around tile `key`, as a store that `raster` can draw. Each summary cell is one
/// sample of the block cell at its centre, so a tile at level `level` is 64 summary cells across (the same 256 px as a
/// level-0 tile, covering `TILE << level` blocks). The 3 x 3 tiles around `key` are included, as `raster` reads its
/// neighbours for shadows. Derived from the saved cells, so nothing is stored or migrated.
pub fn summary_store(src: &MapStore, key: (i32, i32), level: u8) -> MapStore {
    let mut out = MapStore::new();
    let cs = CS as i32;
    let per = TILE_CHUNKS; // chunk columns per tile side
    for dz in -1..=1 {
        for dx in -1..=1 {
            let (tx, tz) = (key.0 + dx, key.1 + dz);
            for j in 0..per {
                for i in 0..per {
                    let (cx, cz) = (tx * per + i, tz * per + j);
                    let cells: Vec<Cell> = (0..cs * cs)
                        .map(|n| {
                            let (sx, sz) = (cx * cs + n % cs, cz * cs + n / cs);
                            summary_cell(src, sx, sz, level)
                        })
                        .collect();
                    out.put(0, cx, cz, &cells);
                }
            }
        }
    }
    out
}

/// One summary cell: the mean of up to 2 x 2 samples across its footprint of `2^level` blocks (1 x 1 at level 1 and
/// below, where the footprint is 2 or 4 blocks). A single sample made one tree or wall block a tall thin column at
/// coarse scale; the mean spreads it, and the colour is the mean too (a sample gave the saturated colour of one block).
fn summary_cell(src: &MapStore, sx: i32, sz: i32, level: u8) -> Cell {
    let step = 1i32 << level;
    // Samples per side inside the footprint: 2, or 1 at level 0 (no summary is drawn there).
    let per = if step >= 2 { 2 } else { 1 };
    let (mut h, mut n) = (0u32, 0u32);
    let (mut rgb, mut water, mut leaves) = ([0u32; 3], 0u32, 0u32);
    for j in 0..per {
        for i in 0..per {
            // The centres of the per x per samples: (2i + 1) / (2 per) of the footprint.
            let bx = sx * step + (2 * i + 1) * step / (2 * per);
            let bz = sz * step + (2 * j + 1) * step / (2 * per);
            let c = src.cell(bx, bz);
            if !c.known() {
                continue;
            }
            n += 1;
            h += c.h as u32;
            for (acc, &v) in rgb.iter_mut().zip(c.rgb.iter()) {
                *acc += v as u32;
            }
            water += c.water as u32;
            leaves += u32::from(c.kind == KIND_LEAF);
        }
    }
    if n == 0 {
        return UNKNOWN;
    }
    Cell {
        h: (h / n) as u16,
        rgb: rgb.map(|v| (v / n) as u8),
        water: (water / n) as u8,
        kind: if leaves * 2 >= n { KIND_LEAF } else { 0 },
    }
}

pub fn raster(store: &MapStore, key: (i32, i32), look: &Look, out: &mut [u8]) {
    raster_scaled(store, key, look, out, 1);
}

/// `raster` drawn at twice the resolution and averaged 2 x 2 down to `TILE_PX`. Block edges and the coast fall between
/// pixels, so the stair-steps that a single sample leaves are softened. Used for the coarse summaries, where a cell is
/// a mean and the edges show most.
pub fn raster_smooth(store: &MapStore, key: (i32, i32), look: &Look, out: &mut [u8]) {
    debug_assert_eq!(out.len(), TILE_PX * TILE_PX * 4);
    const K: usize = 2;
    let side = TILE_PX * K;
    let mut big = vec![0u8; side * side * 4];
    raster_scaled(store, key, look, &mut big, K);
    for y in 0..TILE_PX {
        for x in 0..TILE_PX {
            let mut s = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let i = ((2 * x + dx) + (2 * y + dy) * side) * 4;
                for k in 0..4 {
                    s[k] += big[i + k] as u32;
                }
            }
            let o = (x + y * TILE_PX) * 4;
            for k in 0..4 {
                out[o + k] = ((s[k] + 2) / 4) as u8;
            }
        }
    }
}

/// `raster` at `k` times the pixels: the tile is `TILE_PX * k` square, and every pixel size (cell, lift, band) scales with
/// `k`, so the picture is the same map at a finer grain.
fn raster_scaled(store: &MapStore, key: (i32, i32), look: &Look, out: &mut [u8], k: usize) {
    let side = TILE_PX * k;
    debug_assert_eq!(out.len(), side * side * 4);
    let (x0, z0) = (key.0 * TILE, key.1 * TILE);
    // The window: the tile, the rows south of it whose tall columns rise into it, and a border to the north-west
    // for shadows and the faces' neighbours.
    let pad = SHADOW_REACH.max(1) + 1 + REGION;
    let win = Window::new(
        store,
        x0 - pad,
        z0 - pad,
        TILE + 2 * pad,
        TILE + 2 * pad + RISE_ROWS,
    );
    // Terrain, with alpha 0 where nothing was drawn.
    let mut rgb = vec![[0f32; 3]; side * side];
    let mut drawn = vec![false; side * side];
    let px = PX * k as i32;
    let tp = side as i32;
    let kk = k as i32;
    let mut fill = |x0p: i32, y0: i32, y1: i32, w: i32, c: [f32; 3], rgb: &mut Vec<[f32; 3]>| {
        let (ya, yb) = (y0.max(0), y1.min(tp));
        for y in ya..yb {
            for x in x0p..x0p + w {
                let i = (x + y * tp) as usize;
                rgb[i] = c;
                drawn[i] = true;
            }
        }
    };
    // North to south: a column further south is nearer the viewer and is drawn over the ones behind it.
    for z in z0 - 1..z0 + TILE + RISE_ROWS {
        let row_y = (z - z0) * px;
        for x in x0..x0 + TILE {
            let c = win.get(x, z);
            if !c.known() {
                continue;
            }
            let l = win.lift(x, z, c, kk);
            let top = row_y - l;
            if top >= tp || row_y + px <= 0 {
                continue;
            }
            let s = c.surface();
            let xp = (x - x0) * px;
            if l > 0 && c.kind == KIND_LEAF {
                // A lifted canopy column leaves the ground under it uncovered: fill that strip in shaded ground colour,
                // so it reads as the dim understory and not as a gap showing cloud. The top face is drawn over it.
                // The colour of the open ground beside the tree, shaded: the understory reads as ground, not a wall.
                let beside = [(-1, 0), (0, -1), (1, 0), (0, 1)]
                    .iter()
                    .find_map(|&(dx, dz)| {
                        let n = win.get(x + dx, z + dz);
                        (n.known() && n.kind != KIND_LEAF && n.water == 0).then_some(n.rgb)
                    });
                let under = match beside {
                    Some(g) => mix(scale(f3(g), 0.8), look.shade, 0.2),
                    None => mix(scale(f3(c.rgb), 0.5), look.shade, 0.35),
                };
                fill(xp, top + px, (row_y + px).min(tp), px, under, &mut rgb);
            }
            // Shadow: traced toward a sun in the north-west, 45 degrees up, one block per step.
            // The penumbra: a shadow is darkest right beside the block that casts it and fades with distance, so a
            // cast edge reads as a gradient rather than a hard cut.
            let mut lit = 1.0f32;
            for d in 1..=SHADOW_REACH {
                let o = win.get(x - d, z - d);
                if o.known() && o.surface() >= s + d {
                    let t = d as f32 / SHADOW_REACH as f32;
                    lit = 0.3 + 0.7 * smooth01(t);
                    break;
                }
            }
            // Base colour of the top face.
            let mut col = f3(c.rgb);
            if c.water > 0 {
                let depth = c.water as f32;
                let t = 1.0 - (-depth / 5.0).exp();
                col = mix(col, look.water, 0.62 + 0.3 * t.min(1.0));
                col = mix(col, look.deep, (depth / 24.0).min(1.0) * 0.6);
                // Foam where the water meets land.
                let coast = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| {
                    let n = win.get(x + dx, z + dz);
                    n.known() && n.water == 0
                });
                if coast {
                    col = mix(col, look.foam, 0.35);
                }
            } else if c.kind == KIND_LEAF {
                col = scale(col, 0.9 + 0.16 * hash(x, z, 7));
            } else {
                col = scale(col, 0.97 + 0.05 * hash(x, z, 3));
            }
            // Relief: higher ground a touch brighter; a column with higher neighbours a touch darker.
            col = scale(col, 1.0 + ((s - BASE) as f32 * 0.002).clamp(-0.06, 0.12));
            let higher = [(-1, 0), (1, 0), (0, -1)]
                .iter()
                .filter(|&&(dx, dz)| win.get(x + dx, z + dz).surface() > s)
                .count();
            col = mix(col, look.shade, 0.07 * higher as f32);
            if lit < 1.0 {
                // Shade is blue-purple and never black: the shadow darkens toward the shade colour by depth.
                let k = 1.0 - lit;
                col = mix(scale(col, 1.0 - 0.16 * k), look.shade, 0.3 * k);
            }
            // South face: from under the top face down to the ground in front, where that ground does not cover it.
            // Foliage has no face: its underside is the understory filled above.
            if l > 0 && c.kind != KIND_LEAF {
                let front = win.get(x, z + 1);
                // Unknown ground in front: draw no face, rather than a wall down to nothing.
                let front_top = if front.known() {
                    (z + 1 - z0) * px - win.lift(x, z + 1, front, kk)
                } else {
                    top + px
                };
                let y_a = top + px;
                let y_b = (row_y + px).min(front_top);
                if y_b > y_a {
                    let base = mix(scale(f3(c.rgb), 0.74), look.shade, 0.3);
                    // One band per block of height, a hair apart in shade, so cliffs read as stacked blocks.
                    let mut y = y_a;
                    let mut k = 0;
                    while y < y_b {
                        let band = (y + LIFT * kk).min(y_b);
                        let j = 0.96 + 0.06 * hash(x, z * 131 + k, 11);
                        fill(xp, y, band, px, scale(base, j), &mut rgb);
                        y = band;
                        k += 1;
                    }
                }
            }
            fill(xp, top, top + px, px, col, &mut rgb);
            // A lit rim on the top face's north edge when the ground behind is lower: a crisp, bevelled edge.
            let back = win.get(x, z - 1);
            if back.known() && back.surface() < s && lit > 0.0 {
                fill(xp, top, top + 1, px, scale(col, 1.1), &mut rgb);
            }
        }
    }
    // Cloud over what has not been seen. Measured per block, so its edge keeps to the block grid.
    let cs = CS as i32;
    for by in 0..TILE {
        for bx in 0..TILE {
            let (wx, wz) = (x0 + bx, z0 + by);
            // Signed distance in blocks to the edge of the explored ground: positive out in the cloud, negative
            // inside. The cloud reaches a little way in, so the edge is soft and never the chunk grid's straight line.
            let (cx, cz) = (wx.div_euclid(cs), wz.div_euclid(cs));
            let inside = win.seen(wx, wz);
            let mut best = f32::MAX;
            for j in -1..=1 {
                for i in -1..=1 {
                    if (i, j) != (0, 0) && win.seen((cx + i) * cs, (cz + j) * cs) != inside {
                        let (ax, az) = ((cx + i) * cs, (cz + j) * cs);
                        let dx = (ax - wx).max(wx - (ax + cs - 1)).max(0) as f32;
                        let dz = (az - wz).max(wz - (az + cs - 1)).max(0) as f32;
                        best = best.min((dx * dx + dz * dz).sqrt());
                    }
                }
            }
            let sd = if inside { -best } else { best };
            // The rim is ragged: cloud density pushes it in and out by several blocks.
            let ragged = sd + (cloud_density(wx, wz) - 0.5) * 10.0 + (rim(wx, wz) - 0.5) * 14.0;
            let fog = crate::noise::smoothstep(-12.0, 1.0, ragged);
            for py in by * px..(by + 1) * px {
                for pxx in bx * px..(bx + 1) * px {
                    let i = (pxx + py * tp) as usize;
                    let ground = if drawn[i] { Some(rgb[i]) } else { None };
                    let f = if ground.is_none() { 1.0 } else { fog };
                    let c = if f <= 0.0 {
                        ground.unwrap()
                    } else {
                        let cl = cloud_rgb(look, wx, wz, 1.0 - fog);
                        match ground {
                            // Ground just outside the cloud sits in its shadow.
                            Some(g) => mix(
                                mix(g, look.shade, 0.25 * (f * 4.0).min(1.0)),
                                [cl[0] as u8, cl[1] as u8, cl[2] as u8],
                                f,
                            ),
                            None => cl,
                        }
                    };
                    out[i * 4] = c[0].clamp(0.0, 255.0) as u8;
                    out[i * 4 + 1] = c[1].clamp(0.0, 255.0) as u8;
                    out[i * 4 + 2] = c[2].clamp(0.0, 255.0) as u8;
                    out[i * 4 + 3] = 255;
                }
            }
        }
    }
}

/// The cloud alone, for a tile never seen, at map level `level`. The pattern repeats every `CLOUD_PERIOD` level-0
/// tiles, so at level 0 the app needs only `CLOUD_PERIOD` squared of these images.
pub fn cloud_tile(key: (i32, i32), level: u8, look: &Look, out: &mut [u8]) {
    // The density is smooth, so it is sampled on a coarse grid and filled in bilinearly. Sampling every pixel
    // cost a few hundred milliseconds a tile at the far zoom.
    const G: usize = 33;
    let span = TILE << level;
    let step = span as f32 / TILE_PX as f32; // blocks per pixel
    let last = (TILE_PX - 1) as f32;
    let mut grid = [0f32; G * G];
    for gy in 0..G {
        for gx in 0..G {
            let wx = key.0 * span + (gx as f32 * last / (G - 1) as f32 * step) as i32;
            let wz = key.1 * span + (gy as f32 * last / (G - 1) as f32 * step) as i32;
            grid[gy * G + gx] = cloud_density(wx, wz);
        }
    }
    for py in 0..TILE_PX {
        let fz = py as f32 * (G - 1) as f32 / last;
        let (z0, tz) = (fz.floor() as usize, fz.fract());
        let z1 = (z0 + 1).min(G - 1);
        for px in 0..TILE_PX {
            let fx = px as f32 * (G - 1) as f32 / last;
            let (x0, tx) = (fx.floor() as usize, fx.fract());
            let x1 = (x0 + 1).min(G - 1);
            let top = grid[z0 * G + x0] + (grid[z0 * G + x1] - grid[z0 * G + x0]) * tx;
            let bot = grid[z1 * G + x0] + (grid[z1 * G + x1] - grid[z1 * G + x0]) * tx;
            let c = band_rgb(look, top + (bot - top) * tz);
            let i = (px + py * TILE_PX) * 4;
            out[i] = c[0] as u8;
            out[i + 1] = c[1] as u8;
            out[i + 2] = c[2] as u8;
            out[i + 3] = 255;
        }
    }
}

/// One level coarser: the four tiles `kids` (north-west, north-east, south-west, south-east), each `TILE_PX` square
/// RGBA, averaged two by two into `out`.
pub fn downsample(kids: [&[u8]; 4], out: &mut [u8]) {
    let h = TILE_PX / 2;
    for (q, kid) in kids.iter().enumerate() {
        let (ox, oy) = ((q % 2) * h, (q / 2) * h);
        for y in 0..h {
            for x in 0..h {
                let mut s = [0u32; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = ((2 * x + dx) + (2 * y + dy) * TILE_PX) * 4;
                    for k in 0..4 {
                        s[k] += kid[i + k] as u32;
                    }
                }
                let o = ((ox + x) + (oy + y) * TILE_PX) * 4;
                for k in 0..4 {
                    out[o + k] = (s[k] / 4) as u8;
                }
            }
        }
    }
}

/// The map's light at a time of day: a colour to multiply the map by. `sun` is the sun's height, -1 (midnight) to
/// 1 (noon); `warm` 0 to 1 is how much the sky is in sunset colours. Night keeps the map readable: it dims to a cool
/// blue-purple, never to black.
pub fn daylight(sun: f32, warm: f32) -> [f32; 3] {
    let day = crate::noise::smoothstep(-0.25, 0.35, sun);
    let night = [0.46, 0.5, 0.72];
    let noon = [1.0, 1.0, 1.0];
    let dusk = [1.0, 0.82, 0.7];
    let mut c = [0.0; 3];
    for k in 0..3 {
        let lit = noon[k] + (dusk[k] - noon[k]) * warm.clamp(0.0, 1.0);
        c[k] = night[k] + (lit - night[k]) * day;
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::idx;

    const LOOK: Look = Look {
        shade: [59, 53, 80],
        water: [60, 140, 190],
        deep: [30, 50, 100],
        foam: [230, 240, 245],
        cloud: [[246, 240, 246], [226, 222, 236], [196, 192, 216]],
    };

    fn col(b: BlockId, _x: i32, _z: i32) -> [u8; 3] {
        [(b * 10) as u8, 100, 100]
    }

    fn column_with(blocks: &[(usize, BlockId)]) -> Chunk {
        let mut d = vec![0 as BlockId; crate::CS3];
        for &(y, b) in blocks {
            for z in 0..CS {
                for x in 0..CS {
                    d[idx(x, y, z)] = b;
                }
            }
        }
        Chunk::from_dense(&d)
    }

    fn sum(column: &[Option<&Chunk>]) -> Vec<Cell> {
        let read = Reader {
            skip: &|b| b == 9,
            is_water: &|b| b == 5,
            is_leaf: &|b| b == 7,
            color: &col,
        };
        summarize(0, 0, 0, column, &read)
    }

    #[test]
    fn the_top_solid_block_is_the_cell() {
        let low = column_with(&[(0, 1), (10, 2)]);
        let air = Chunk::uniform(0);
        let cells = sum(&[Some(&low), Some(&air)]);
        assert_eq!(cells[0].h, 11);
        assert_eq!(cells[0].rgb, [20, 100, 100]);
        assert_eq!(cells[0].water, 0);
    }

    #[test]
    fn see_through_blocks_are_skipped_and_water_has_a_depth() {
        let c = column_with(&[(3, 2), (4, 5), (5, 5), (6, 5), (7, 9)]);
        let cells = sum(&[Some(&c)]);
        assert_eq!(cells[0].h, 4);
        assert_eq!(cells[0].water, 3);
        assert_eq!(cells[0].surface(), 7);
    }

    #[test]
    fn a_column_with_nothing_loaded_stays_unknown() {
        assert!(sum(&[None, None]).iter().all(|c| !c.known()));
    }

    #[test]
    fn a_coarse_column_does_not_overwrite_a_fine_one() {
        let mut s = MapStore::new();
        let fine = vec![
            Cell {
                h: 60,
                rgb: [1, 2, 3],
                water: 0,
                kind: 0
            };
            CS * CS
        ];
        let coarse = vec![
            Cell {
                h: 80,
                rgb: [9, 9, 9],
                water: 0,
                kind: 0
            };
            CS * CS
        ];
        assert_eq!(s.put(0, 0, 0, &fine), vec![(0, 0)]);
        s.put(1, 0, 0, &coarse);
        assert_eq!(s.cell(5, 5).h, 60, "the fine chunk column keeps its cells");
        assert_eq!(s.cell(40, 5).h, 80, "the coarse level fills its neighbour");
        assert!(s.seen(40, 40) && s.seen(0, 0) && !s.seen(70, 0));
        // Writing the same cells again changes nothing.
        assert!(s.put(0, 0, 0, &fine).is_empty());
    }

    #[test]
    fn tiles_save_and_load_the_same() {
        let mut s = MapStore::new();
        let cells: Vec<Cell> = (0..CS * CS)
            .map(|i| Cell {
                h: 50 + (i % 7) as u16,
                rgb: [i as u8, 3, 4],
                water: (i % 3) as u8,
                kind: (i % 2) as u8,
            })
            .collect();
        s.put(0, -1, 2, &cells);
        let dir = std::env::temp_dir().join(format!("terrane_map_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(s.save(&dir).unwrap(), 1);
        assert_eq!(s.save(&dir).unwrap(), 0, "nothing changed, nothing written");
        let back = MapStore::load(&dir);
        for z in 64..96 {
            for x in -32..0 {
                assert_eq!(back.cell(x, z), s.cell(x, z));
            }
        }
        assert!(back.seen(-1, 64) && !back.seen(-33, 64));
        let _ = fs::remove_dir_all(&dir);
    }

    fn plain(h: u16) -> Vec<Cell> {
        vec![
            Cell {
                h,
                rgb: [80, 160, 60],
                water: 0,
                kind: 0
            };
            CS * CS
        ]
    }

    #[test]
    fn an_unseen_tile_is_all_cloud_and_opaque() {
        let s = MapStore::new();
        let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
        raster(&s, (3, 3), &LOOK, &mut out);
        assert!(out.chunks(4).all(|p| p[3] == 255));
        let mut cloud = vec![0u8; TILE_PX * TILE_PX * 4];
        cloud_tile((3, 3), 0, &LOOK, &mut cloud);
        // The shared image samples the density on a grid and fills in between, so it can differ a little from the
        // per-pixel raster. Both are the same cloud: they must agree to within a few levels per channel.
        let worst = out
            .iter()
            .zip(&cloud)
            .enumerate()
            .filter(|(i, _)| i % 4 != 3)
            .map(|(_, (a, b))| (*a as i32 - *b as i32).abs())
            .max()
            .unwrap_or(0);
        assert!(
            worst <= 24,
            "the raster's cloud and the shared cloud images agree (worst {worst})"
        );
    }

    #[test]
    fn a_tall_canopy_lifts_a_little_and_draws_no_wall() {
        let mut s = MapStore::new();
        for cz in 0..2 {
            for cx in 0..2 {
                s.put(0, cx, cz, &plain(BASE as u16));
            }
        }
        // A canopy 40 blocks above the plain, at (20, 20): far taller than the cap on foliage lift.
        let mut cells = plain(BASE as u16);
        cells[20 + 20 * CS] = Cell {
            h: BASE as u16 + 40,
            rgb: [200, 200, 200],
            water: 0,
            kind: KIND_LEAF,
        };
        s.put(0, 0, 0, &cells);
        let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
        raster(&s, (0, 0), &LOOK, &mut out);
        let at = |x: i32, y: i32| {
            let i = ((x + y * TILE_PX as i32) * 4) as usize;
            [out[i], out[i + 1], out[i + 2]]
        };
        let (xp, yp) = (20 * PX + 1, 20 * PX);
        // The top sits at the cap, not at the full 40-block height (which would be 80 pixels up).
        let top = at(xp, yp - LEAF_RISE * LIFT + 1);
        assert!(top[0] > 150, "the canopy top is drawn: {top:?}");
        let uncapped = at(xp, yp - 40 * LIFT + 1);
        assert!(
            uncapped[0] < 150,
            "the canopy is not lifted past the cap: {uncapped:?}"
        );
        // The band below the top is dim understory: drawn, not cloud showing through a gap, and not a leaf wall.
        let under = at(xp, yp - LEAF_RISE * LIFT / 2);
        assert!(under[0] < 120, "understory is drawn, not cloud: {under:?}");
        assert!(
            under[0] < top[0],
            "no wall under the canopy: {under:?} vs {top:?}"
        );
    }

    #[test]
    fn a_raised_block_shows_its_south_face_and_casts_a_shadow() {
        let mut s = MapStore::new();
        for cz in 0..2 {
            for cx in 0..2 {
                s.put(0, cx, cz, &plain(BASE as u16));
            }
        }
        // One tower, 10 blocks above the plain, at (20, 20).
        let mut cells = plain(BASE as u16);
        cells[20 + 20 * CS] = Cell {
            h: BASE as u16 + 10,
            rgb: [200, 200, 200],
            water: 0,
            kind: 0,
        };
        s.put(0, 0, 0, &cells);
        let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
        raster(&s, (0, 0), &LOOK, &mut out);
        let at = |x: i32, y: i32| {
            let i = ((x + y * TILE_PX as i32) * 4) as usize;
            [out[i], out[i + 1], out[i + 2]]
        };
        let (xp, yp) = (20 * PX + 1, 20 * PX);
        let top = at(xp, yp - 10 * LIFT + 1);
        let face = at(xp, yp);
        assert!(top[0] > 150, "the top face is drawn raised: {top:?}");
        assert!(
            face[0] < top[0] && face[0] > 80,
            "the south face is darker: {face:?}"
        );
        // South-east of the tower, on the plain, is in shadow; north-west is lit.
        let shadow = at(22 * PX + 1, 22 * PX + 1);
        let lit = at(17 * PX + 1, 17 * PX + 1);
        assert!(shadow[1] < lit[1], "shadow {shadow:?} vs lit {lit:?}");
        // Shade leans blue-purple, never toward black.
        assert!(
            shadow[2] as f32 / shadow[0] as f32 > lit[2] as f32 / lit[0] as f32,
            "shade leans blue: {shadow:?} vs {lit:?}"
        );
    }

    #[test]
    fn a_tile_depends_on_its_neighbours() {
        let deps = MapStore::new().dependents((0, 2));
        assert!(deps.contains(&(0, 2)) && deps.contains(&(0, 1)) && deps.len() == 9);
    }

    #[test]
    fn a_high_plateau_is_not_shifted_off_its_ground() {
        // Flat ground 100 blocks above the sea: no lift, so each column is drawn on its own block.
        let mut s = MapStore::new();
        for cz in -1..3 {
            for cx in -1..3 {
                s.put(0, cx, cz, &plain(BASE as u16 + 100));
            }
        }
        let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
        raster(&s, (0, 0), &LOOK, &mut out);
        let mut flat = vec![0u8; TILE_PX * TILE_PX * 4];
        let mut low = MapStore::new();
        for cz in -1..3 {
            for cx in -1..3 {
                low.put(0, cx, cz, &plain(BASE as u16));
            }
        }
        raster(&low, (0, 0), &LOOK, &mut flat);
        // Same layout; only the brightness for height differs. Compare where faces would show: none on either.
        let edges = |o: &[u8]| {
            (1..TILE_PX)
                .filter(|&y| o[y * TILE_PX * 4 + 9] != o[(y - 1) * TILE_PX * 4 + 9])
                .count()
        };
        assert_eq!(edges(&out), edges(&flat));
    }

    #[test]
    fn smooth_keeps_the_picture_and_is_opaque() {
        // The smoothed raster averages a 2 x 2 block of a doubled raster: on a plain cloud tile it must still match the
        // plain raster closely, and every pixel stays opaque.
        let s = MapStore::new();
        let mut plain = vec![0u8; TILE_PX * TILE_PX * 4];
        let mut smooth = vec![0u8; TILE_PX * TILE_PX * 4];
        raster(&s, (5, 2), &LOOK, &mut plain);
        raster_smooth(&s, (5, 2), &LOOK, &mut smooth);
        assert!(smooth.chunks(4).all(|p| p[3] == 255));
        let worst = plain
            .iter()
            .zip(&smooth)
            .enumerate()
            .filter(|(i, _)| i % 4 != 3)
            .map(|(_, (a, b))| (*a as i32 - *b as i32).abs())
            .max()
            .unwrap_or(0);
        assert!(worst <= 8, "smoothed cloud differs by {worst} levels");
    }

    #[test]
    fn downsample_halves() {
        let a = vec![200u8; TILE_PX * TILE_PX * 4];
        let b = vec![100u8; TILE_PX * TILE_PX * 4];
        let mut out = vec![0u8; TILE_PX * TILE_PX * 4];
        downsample([&a, &b, &b, &a], &mut out);
        assert_eq!(out[0], 200);
        assert_eq!(out[(TILE_PX - 1) * 4], 100);
    }

    #[test]
    fn night_is_dim_and_blue_never_black() {
        let n = daylight(-1.0, 0.0);
        assert!(n[2] > n[0] && n[0] > 0.3);
        assert_eq!(daylight(1.0, 0.0), [1.0, 1.0, 1.0]);
    }
}
