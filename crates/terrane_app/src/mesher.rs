//! Builds the meshes of a batch of chunks on several threads. The world thread first prepares every chunk the
//! batch reads (saved edits, the disk cache, generation: `World::prepare`). Then each chunk is meshed, expanded
//! and packed on its own thread, against the same shared world. Results come back in the batch's order.
use crate::mesh::{block_light_on, expand, lamp_points, Vertex};
use crate::pool::Ranges;
use crate::{player, water};
use std::sync::Arc;
use terrane_core::block::BlockId;
use terrane_core::{
    block::{prop_block_marks, AIR},
    chunk::{idx, Chunk},
    content::PlantContent,
    fine::Prop,
    par::spawn_map,
    seabed,
    world::{Shared, World},
    ChunkPos, CS,
};

/// Fewest chunks in one batch. The world thread handles its commands between batches, so a batch is the
/// most a break or a camera move can wait for.
const MIN_BATCH: usize = 32;

/// Chunks per thread in one batch. Keeps every thread busy when the thread count grows.
const PER_THREAD: usize = 8;

/// Most threads the batch uses, unless `TERRANE_MESH_THREADS` says otherwise. Measured on the 24-thread PC (14 Dec
/// 2026, spawn preset, 1920x1080, seed 7, median of 3 round-robin, main 500cc870): view 10 all done 10.82 s (near 0.82 s)
/// at 12 threads, 10.52 s (0.94) at 16, 11.34 s (0.69) at 8; view 12 15.32 s (0.86) at 12, 15.90 s (1.06) at 16,
/// 16.0 s (0.76) at 8. Run spread is up to 2 s at view 12. 12 keeps full load close to 16 and the near view close to 8.
const MAX_THREADS: usize = 12;

/// Chunks in one batch for `threads` threads: at least `MIN_BATCH`, and `PER_THREAD` for each thread.
pub(crate) fn batch_size(threads: usize) -> usize {
    (threads * PER_THREAD).max(MIN_BATCH)
}

/// One finished chunk, ready to send to the render side.
/// A batch being meshed on the pool. `wait` returns its chunks in the order they were taken.
pub(crate) type Pending = terrane_core::par::Pending<Built>;

pub(crate) struct Built {
    pub(crate) pos: ChunkPos,
    /// The faces the mesh was made with (see `lod::open_faces`).
    pub(crate) open: [bool; 6],
    /// Whether the leaf cards and inner planes were built (always, unless `TERRANE_LAZY_CARDS=1`).
    pub(crate) near: bool,
    /// Whether the chunk has any leaf cell (cards or not): a chunk without one is the same mesh either way.
    pub(crate) leafy: bool,
    pub(crate) verts: Vec<Vertex>,
    pub(crate) ranges: Ranges,
    pub(crate) extra: water::Extra,
    /// World positions of the chunk's lanterns (finest level only).
    pub(crate) lamps: Vec<[f32; 4]>,
    /// Finest chunks only: the solid and water bits, for the player's collision.
    pub(crate) bits: Option<Box<player::Bits>>,
    /// Finest chunks only: the ground plants, from the game's `PlantContent` checked against the chunk's blocks.
    pub(crate) props: Option<Vec<Prop>>,
    /// Block light at each prop's cell, aligned with `props`: `None` when the prop's cell is outside the chunk or
    /// block light is off (then the prop is drawn as before).
    pub(crate) prop_light: Vec<u16>,
    /// Finest lit chunks only: what of the chunk's blocks the light depends on (`light_sig`). The world thread
    /// compares it with the last mesh to relight the neighbours only when the light can have changed.
    pub(crate) light_sig: Option<Box<LightSig>>,
}

/// Sub-blocks a side in a light signature: the chunk is cut into `SIG_N`³ boxes of `SIG_EDGE` cells.
pub(crate) const SIG_N: usize = 4;
/// Cells a side of one signature box.
pub(crate) const SIG_EDGE: usize = CS / SIG_N;
/// One hash per box of what the light depends on: each cell's step cost (`light::cost`) and its emission.
pub(crate) type LightSig = [u64; SIG_N * SIG_N * SIG_N];

/// The light signature of a finest chunk, from its padded blocks. Two meshes of a chunk with the same signature
/// let the same light through and emit the same light, so its neighbours' light is unchanged: a crop growing or a
/// door changing colour costs nothing extra, a wall built or a lantern placed relights the boxes it is in.
pub(crate) fn light_sig(padded: &[BlockId]) -> Box<LightSig> {
    use terrane_core::mesh::pidx;
    let mut sig = Box::new([0u64; SIG_N * SIG_N * SIG_N]);
    for y in 0..CS {
        for z in 0..CS {
            for x in 0..CS {
                let b = padded[pidx(x + 1, y + 1, z + 1)];
                let cost = terrane_core::light::cost(b).unwrap_or(255) as u64;
                let v = cost | (terrane_core::block::light_level(b) as u64) << 8;
                let i = (x / SIG_EDGE) + (z / SIG_EDGE) * SIG_N + (y / SIG_EDGE) * SIG_N * SIG_N;
                // Order-dependent mix: the same values in other cells give another hash.
                sig[i] = (sig[i].rotate_left(5) ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            }
        }
    }
    sig
}

/// Most threads a batch gets while the player is in the world. More of them get in each other's way and hold up the
/// main thread, with nothing done sooner: portal trips on a 24-thread PC (21 Dec 2026, two runs a side) had 78 and 95
/// frames over 50 ms at 12 threads and 17 and 21 at 5, and the world settled no later.
const PLAY_THREADS: usize = 5;

/// True while the player is in the world, where an even frame matters more than the last bit of load time.
static PLAYING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// True for a moment after a walk through a portal (`calm`).
static CALM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Threads a batch gets in that moment, and how long it lasts. The frame is then taking in the thousands of chunks
/// that waited behind the portal: on the PC (22 Dec 2026, portal_pc_G1 and G2) 35 of 36 frames over 50 ms came after
/// arriving in the Garden while it was still being built, and none while the same threads built it before the walk-in.
const CALM_THREADS: usize = 2;
const CALM_MS: u64 = 1500;

/// Whether an arrival `since` ago is still settling in. `TERRANE_CALM_MS` replaces the length; 0 is off, the old way.
pub(crate) fn calm(since: Option<std::time::Duration>) -> bool {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let ms = *MS.get_or_init(|| {
        std::env::var("TERRANE_CALM_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(CALM_MS)
    });
    since.is_some_and(|t| t.as_millis() < ms as u128)
}

/// The app says each frame whether the player is in the world (not on the title or waiting for the ground), and
/// whether they have only just walked in through a portal.
pub(crate) fn set_playing(on: bool, calm: bool) {
    PLAYING.store(on, std::sync::atomic::Ordering::Relaxed);
    CALM.store(calm, std::sync::atomic::Ordering::Relaxed);
}

/// Threads in play for `cores` logical cores: half of them, between one and `PLAY_THREADS`, and never more than the
/// `full` count of a loading screen.
fn play_threads(cores: usize, full: usize) -> usize {
    (cores / 2).clamp(1, PLAY_THREADS).min(full)
}

/// `TERRANE_PLAY_THREADS=<n>` replaces the count used in play; 12 is the old way on a big machine.
fn play_override() -> Option<usize> {
    static N: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("TERRANE_PLAY_THREADS")
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|&n| n >= 1)
    })
}

/// Threads for a batch taken now. On a loading screen: the logical cores less two, between one and `MAX_THREADS`. In
/// play: `play_threads`. The environment variable `TERRANE_MESH_THREADS` (a number of at least one) replaces both, for
/// measuring.
pub(crate) fn threads() -> usize {
    if let Some(n) = std::env::var("TERRANE_MESH_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n >= 1)
    {
        return n;
    }
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    let full = cores.saturating_sub(2).clamp(1, MAX_THREADS);
    if PLAYING.load(std::sync::atomic::Ordering::Relaxed) {
        let n = play_override().unwrap_or_else(|| play_threads(cores, full));
        if CALM.load(std::sync::atomic::Ordering::Relaxed) {
            n.min(CALM_THREADS)
        } else {
            n
        }
    } else {
        full
    }
}

/// Prepares `jobs` (a chunk and its open faces) on the world thread, then starts meshing them on the pool and returns
/// at once. The caller collects the batch with `Pending::wait`. In between, the world thread may prepare the next batch,
/// which is the overlap: the mesh reads its own owned view (`World::shared_for`), not the world.
pub(crate) fn start(
    world: &mut World,
    jobs: Vec<(ChunkPos, [bool; 6])>,
    near: Vec<bool>,
    leaf: u8,
    threads: usize,
    plants: &'static dyn PlantContent,
    colors: fn(BlockId) -> [u8; 3],
) -> Pending {
    let mut reads: Vec<ChunkPos> = jobs
        .iter()
        .flat_map(|&(p, open)| World::padding_positions(p, open))
        .collect();
    // Block light reads the 26 neighbours of each finest chunk (`block_light`), so their edits must be in the view too.
    for &(p, _) in &jobs {
        if lit_chunk(&world.gen, p) {
            if p.lod == 0 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        for dx in -1..=1 {
                            reads.push(ChunkPos::new(0, p.x + dx, p.y + dy, p.z + dz));
                        }
                    }
                }
            }
        }
    }
    world.prepare(&reads, threads);
    // A game's diagonal connections (a fence rail across a chunk's corner column) read the chunk across both x and z.
    // Those are only taken into the view when already in memory: nothing is generated for them (`TERRANE_STATE_CORNERS=off`
    // leaves them out).
    let mut view = reads;
    if corners_on() {
        for &(p, _) in &jobs {
            if p.lod == 0 {
                for (dx, dz) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    view.push(ChunkPos::new(0, p.x + dx, p.y, p.z + dz));
                }
            }
        }
    }
    let shared = Arc::new(world.shared_for(&view));
    // `near[i]` says whether job i builds its leaf cards (lazy_cards.rs); one flag per job.
    let jobs: Vec<(ChunkPos, [bool; 6], bool)> = jobs
        .into_iter()
        .zip(near)
        .map(|((p, o), n)| (p, o, n))
        .collect();
    spawn_map(jobs, threads, move |&(pos, open, near)| {
        let t = std::time::Instant::now();
        let built = build_one(&shared, pos, open, near, leaf, plants, colors);
        crate::load_log::add(crate::load_log::Stage::Mesh, t.elapsed());
        built
    })
}

/// The padded block light of a chunk (`PADDED_LEN`, the mesher's layout). The finest level reads its 26 neighbours
/// so a lantern across a border lights this chunk; coarser levels flood their own padding.
/// Whether a chunk bakes block light: always with `TERRANE_BLOCK_LIGHT=1`, and always inside an authored zone (the
/// character hall), whose warm fire-lit look needs it.
fn lit_chunk(gen: &terrane_core::gen::Generator, pos: ChunkPos) -> bool {
    block_light_on() || gen.in_zone(pos)
}

fn block_light(world: &Shared, pos: ChunkPos, padded: &[BlockId]) -> Option<Vec<u8>> {
    use terrane_core::light::{crop, flood_n, REACH};
    // No light source in reach: no light array at all, so the expander and the props skip every light lookup and the
    // chunk costs what it did before block light (`None` reads as dark everywhere). An all-air chunk (the sky over a
    // town) has no face and no prop to light.
    if padded.iter().all(|&b| b == terrane_core::block::AIR) {
        return None;
    }
    if pos.lod != 0 {
        let marks = terrane_core::block::lamp_marks();
        if !padded
            .iter()
            .any(|&b| marks[(b >> 6) as usize] & (1 << (b & 63)) != 0)
        {
            return None;
        }
        // A coarse cell is `cell()` blocks wide, so a step costs that many levels: the pool keeps its size in blocks.
        let mut l = vec![0u8; padded.len()];
        terrane_core::light::flood_step(padded, &mut l, terrane_core::mesh::P, pos.cell() as u8);
        return Some(l);
    }
    let wide = world.wide_padded(pos)?;
    let n = terrane_core::CS + 2 * REACH;
    let mut l = vec![0u8; wide.len()];
    flood_n(&wide, &mut l, n);
    Some(crop(&l, terrane_core::CS, REACH))
}

/// The block light at a prop's cell, if the cell is in the chunk or its padding.
/// One tag per prop (`terrane_props::tag`): its baked block light, when that is on, and which sides of its cell touch a
/// solid block, so the shader can darken a model block where it meets a wall (contact occlusion). Plants stand in air
/// and are all-open, so only the blocks the game draws as props (a trapdoor, a bed, a sign) are looked at.
/// `TERRANE_PROP_AO=0` leaves the sides off, to compare.
fn prop_tags(pos: ChunkPos, props: &[Prop], padded: &[BlockId], light: Option<&[u8]>) -> Vec<u16> {
    static AO: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let ao = *AO.get_or_init(|| std::env::var("TERRANE_PROP_AO").map_or(true, |v| v.trim() != "0"));
    if light.is_none() && !ao {
        return Vec::new();
    }
    let (ox, oy, oz) = pos.origin();
    props
        .iter()
        .map(|q| {
            let baked = light.and_then(|l| prop_level(l, padded, pos, q));
            let (x, y, z) = (q.x - ox, q.y - oy, q.z - oz);
            let cs = CS as i32;
            let mut sides = 0u8;
            if ao && (0..cs).contains(&x) && (0..cs).contains(&y) && (0..cs).contains(&z) {
                let at = |dx: i32, dy: i32, dz: i32| {
                    padded[terrane_core::mesh::pidx(
                        (x + 1 + dx) as usize,
                        (y + 1 + dy) as usize,
                        (z + 1 + dz) as usize,
                    )]
                };
                if terrane_core::block::is_prop_block(at(0, 0, 0)) {
                    const DIRS: [[i32; 3]; 6] = [
                        [1, 0, 0],
                        [-1, 0, 0],
                        [0, 1, 0],
                        [0, -1, 0],
                        [0, 0, 1],
                        [0, 0, -1],
                    ];
                    for (i, d) in DIRS.iter().enumerate() {
                        if terrane_core::mesh::occludes(at(d[0], d[1], d[2])) {
                            sides |= 1 << i;
                        }
                    }
                }
            }
            terrane_props::tag(baked, sides)
        })
        .collect()
}

/// How many levels a light source's own model gives up of its own light, so a lantern's frame and bracket read as
/// metal by the flame and not as a lump of glowing orange (its flame is the glow texels).
const OWN_LIGHT_DROP: u8 = 5;
/// A weak source keeps up to this level on its own model, so a candle's wax still glows by its flame (a lantern, 14,
/// lands on 9 either way).
const OWN_LIGHT_KEEP: u8 = 9;

fn prop_level(light: &[u8], padded: &[BlockId], pos: ChunkPos, q: &Prop) -> Option<u8> {
    let (ox, oy, oz) = pos.origin();
    let (x, y, z) = (q.x - ox, q.y - oy, q.z - oz);
    let cs = CS as i32;
    let inside = |v: i32| (-1..=cs).contains(&v);
    (inside(x) && inside(y) && inside(z)).then(|| {
        let level = terrane_core::light::local_level(light, x, y, z);
        let cell = terrane_core::mesh::pidx((x + 1) as usize, (y + 1) as usize, (z + 1) as usize);
        if terrane_core::block::light_level(padded[cell]) > 0 {
            level
                .saturating_sub(OWN_LIGHT_DROP)
                .max(level.min(OWN_LIGHT_KEEP))
        } else {
            level
        }
    })
}

fn build_one(
    world: &Shared,
    pos: ChunkPos,
    open: [bool; 6],
    near: bool,
    leaf: u8,
    plants: &dyn PlantContent,
    colors: fn(BlockId) -> [u8; 3],
) -> Built {
    // The padded blocks are read once: the mesh and, when block light is on, the flood fill both use them.
    let padded = world.padded(pos, open);
    let light = if lit_chunk(world.gen(), pos) {
        block_light(world, pos, &padded)
    } else {
        None
    };
    let light_sig = (light.is_some() && pos.lod == 0).then(|| light_sig(&padded));
    let mut mesh = world.mesh_from(pos, open, &padded);
    // A light's pool must show inside merged faces: split the ones whose light varies (mesh.rs `split_lit`).
    if let Some(l) = light.as_deref() {
        crate::mesh::split_lit(&mut mesh.quads, &mut mesh.fringe, l);
    }
    let seed = world.gen().terrain.plan.seed;
    let river_flow = |x: f32, z: f32| terrane_core::terrain::river_current(seed, x, z);
    let extra = water::Extra {
        water: water::water_vertices(
            pos,
            &mesh.water,
            &mesh.water_corners,
            &mesh.water_depths,
            &mesh.water_ramps,
            light.as_deref(),
            (pos.lod == 0).then_some(&river_flow as &dyn Fn(f32, f32) -> Option<(f32, f32, f32)>),
        ),
        glass: {
            // Shaped translucent blocks (panes) draw at the finest ring only, like the other shaped faces.
            let mut g = crate::glass::vertices(pos, &mesh.glass, light.as_deref(), colors);
            if pos.lod == 0 {
                g.extend(crate::glass::shaped_vertices(
                    pos,
                    &mesh.shaped_glass,
                    light.as_deref(),
                    colors,
                ));
            }
            g
        },
        fringe: Vec::new(),
        falls: if pos.lod == 0 {
            water::fall_feet(pos, &mesh.water_falls)
        } else {
            Vec::new()
        },
    };
    let leafy = !mesh.cutout.is_empty();
    let (mut verts, mut ranges, fringe) = expand(
        pos,
        &mesh,
        world.gen(),
        leaf,
        colors,
        light.as_deref(),
        near,
    );
    // Indexed leaf quads (default on, TERRANE_LEAF_INDEXED=0 turns them off): the leaf part keeps four vertices a quad. The pool tells the
    // layouts apart by the vertex count, so a chunk that cannot be expressed this way just stays as it was.
    ranges.dry = dry_ground(world, pos);
    let fringe_slots = verts.len();
    if crate::leaf_index::enabled() {
        if let Some(c) = crate::leaf_index::compact(&verts, ranges.solid as usize) {
            verts = c;
        }
    }
    let mut extra = extra;
    if crate::block_art::blend_enabled() {
        // Two words per 6 vertices: the solid quads come first in `verts`, six vertices each, so slot k is quad k.
        extra.fringe = fringe.iter().flatten().copied().collect();
        extra
            .fringe
            .resize(verts.len().min(fringe_slots).div_ceil(6) * 4, 0);
        log_fringe(
            fringe.len(),
            fringe.iter().filter(|w| w[0] & 255 != 0).count(),
        );
    }
    let lamps = lamp_points(pos, &mesh.lamps);
    let (bits, props, prop_light) = if pos.lod == 0 {
        let chunk = world.chunk(pos);
        let cs = CS as i32;
        plants.chunk_built([pos.x * cs, pos.y * cs, pos.z * cs], &chunk);
        let mut props = ground_props(world, pos, &chunk, plants, &padded);
        // The seabed's rocks and seagrass are drawn by the prop layer too, after the plants.
        // Nothing of the sea grows in an authored zone either.
        if !world.gen().in_zone(pos) && world.gen().authored.is_none() {
            props.extend(plants.seabed(&seabed::props(world.gen(), pos)));
        }
        let prop_light = prop_tags(pos, &props, &padded, light.as_deref());
        (
            Some(player::Bits::from_chunk(&chunk)),
            Some(props),
            prop_light,
        )
    } else {
        (None, None, Vec::new())
    };
    Built {
        pos,
        open,
        near,
        leafy,
        verts,
        ranges,
        extra,
        lamps,
        bits,
        props,
        prop_light,
        light_sig,
    }
}

/// Which biomes never see snow, set once by the game (`app::new`). `None` until then, so nothing is dry.
pub(crate) static NEVER_SNOW: std::sync::OnceLock<fn(terrane_core::terrain::Biome) -> bool> =
    std::sync::OnceLock::new();

/// Whether the ground of `pos` lies where it never snows, read from the biome of the column at the chunk's centre.
/// The weather's settled snow is one number for the player's place, so without this a snowy winter whitens the
/// tops of far desert too. `TERRANE_SNOW_BIOME=off` turns it off.
fn dry_ground(world: &Shared, pos: ChunkPos) -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var("TERRANE_SNOW_BIOME").map_or(true, |v| v != "off")) {
        return false;
    }
    let Some(never) = NEVER_SNOW.get() else {
        return false;
    };
    let cols = world.gen().columns(pos.lod, pos.x, pos.z);
    cols.get(CS / 2 * CS + CS / 2)
        .is_some_and(|c| never(c.biome))
}

fn corners_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_STATE_CORNERS").is_ok_and(|v| v == "off") == false)
}

/// `TERRANE_STATE_SCAN=full`: scan every cell of every chunk for placed props, as before the palette check.
fn scan_all() -> bool {
    static FULL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FULL.get_or_init(|| std::env::var("TERRANE_STATE_SCAN").is_ok_and(|v| v == "full"))
}

/// The ground plants of one finest chunk: the game's `PlantContent` picks them from the generator's level-0 columns,
/// then each one is checked against the blocks, so a plant whose cell was built on, or whose ground was dug away,
/// is dropped. A plant on the chunk's lowest layer is not checked against the chunk below (that would read it).
fn ground_props(
    world: &Shared,
    p: ChunkPos,
    chunk: &Chunk,
    plants: &dyn PlantContent,
    padded: &[BlockId],
) -> Vec<Prop> {
    let cs = CS as i32;
    let gen = world.gen();
    let cols = gen.columns(0, p.x, p.z);
    let (y0, y1) = (p.y * cs, p.y * cs + cs);
    let plan = &gen.terrain.plan;
    // An authored zone (the character hall) or authored world grows nothing: the world's plants are not its. Blocks the game draws as
    // props (walls, lanterns, stairs) are still found by the scan below.
    let mut props = if gen.in_zone(p) || gen.authored.is_some() {
        Vec::new()
    } else {
        plants.candidates(plan, p, cols.as_slice(), y0, y1)
    };
    props.retain(|pr| {
        let (lx, ly, lz) = (
            (pr.x - p.x * cs) as usize,
            (pr.y - y0) as usize,
            (pr.z - p.z * cs) as usize,
        );
        let at = |y: usize| chunk.get(idx(lx, y, lz));
        // A plant the player removed is saved as an edit, and is not drawn.
        at(ly) == AIR && (ly == 0 || at(ly - 1) != AIR) && !world.plant_removed(p, idx(lx, ly, lz))
    });
    // Plants the player put down are blocks the game draws by the prop layer: one prop in each such cell. With no
    // marked blocks (an engine without a game's plants) the scan is skipped.
    let marks = prop_block_marks();
    if marks.iter().all(|&m| m == 0) {
        return props;
    }
    // A chunk whose palette holds no marked block has nothing to scan: the common case, skipped without reading a cell.
    // (TERRANE_STATE_SCAN=full keeps the full scan, to compare.)
    if !scan_all()
        && !chunk
            .palette
            .iter()
            .any(|&b| marks[(b >> 6) as usize] & (1 << (b & 63)) != 0)
    {
        return props;
    }
    for ly in 0..CS {
        for lz in 0..CS {
            for lx in 0..CS {
                let b = chunk.get(idx(lx, ly, lz));
                if marks[(b >> 6) as usize] & (1 << (b & 63)) == 0 {
                    continue;
                }
                let (x, y, z) = (p.x * cs + lx as i32, y0 + ly as i32, p.z * cs + lz as i32);
                let near = |dx: i32, dy: i32, dz: i32| {
                    let (nx, nz) = (lx as i32 + dx, lz as i32 + dz);
                    // The padded grid holds face neighbours only. A diagonal rail at a chunk's corner column reads the
                    // chunk across both x and z, so that cell comes straight from it when it is loaded (air if not).
                    if dy == 0 && !(0..cs).contains(&nx) && !(0..cs).contains(&nz) {
                        let np =
                            ChunkPos::new(0, p.x + nx.div_euclid(cs), p.y, p.z + nz.div_euclid(cs));
                        return world.loaded(np).map_or(AIR, |c| {
                            c.get(idx(
                                nx.rem_euclid(cs) as usize,
                                ly,
                                nz.rem_euclid(cs) as usize,
                            ))
                        });
                    }
                    let at = |l: usize, d: i32| (l as i32 + 1 + d.clamp(-1, 1)) as usize;
                    padded[terrane_core::mesh::pidx(at(lx, dx), at(ly, dy), at(lz, dz))]
                };
                // A prop held back while something else draws it moving is left out.
                if terrane_core::block::prop_held(x, y, z) {
                    continue;
                }
                if let Some(prop) = plants.placed(plan, x, y, z, &cols[lx + lz * CS], b, &near) {
                    props.push(prop);
                }
                plants.placed_more(plan, x, y, z, b, &near, &mut props);
            }
        }
    }
    props
}

/// Connected ground log (TERRANE_BLEND=1): chunks meshed, solid quads and quads that carry a fringe. Printed every 64
/// chunks, only with `TERRANE_FRINGE_LOG=1`, so a run shows whether the fringe reaches the GPU path at all.
fn log_fringe(quads: usize, fringed: usize) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CHUNKS: AtomicUsize = AtomicUsize::new(0);
    static QUADS: AtomicUsize = AtomicUsize::new(0);
    static FRINGED: AtomicUsize = AtomicUsize::new(0);
    // Quiet unless asked: a long play run printed this about 2,500 times (audit 12 Dec).
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var("TERRANE_FRINGE_LOG").as_deref() == Ok("1")) {
        return;
    }
    let n = CHUNKS.fetch_add(1, Ordering::Relaxed) + 1;
    let q = QUADS.fetch_add(quads, Ordering::Relaxed) + quads;
    let f = FRINGED.fetch_add(fringed, Ordering::Relaxed) + fringed;
    if n % 64 == 0 {
        eprintln!(
            "connected ground: {n} chunks meshed, {:.1} fringed quads per chunk ({f} of {q} solid quads)",
            f as f64 / n as f64
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_leaves_cores_for_the_frame() {
        assert_eq!(play_threads(24, 12), 5);
        assert_eq!(play_threads(8, 6), 4);
        assert_eq!(play_threads(4, 2), 2);
        assert_eq!(play_threads(2, 1), 1);
        assert_eq!(play_threads(1, 1), 1);
    }

    #[test]
    fn an_arrival_is_calm_for_a_moment() {
        let after = |ms| calm(Some(std::time::Duration::from_millis(ms)));
        assert!(after(0) && after(CALM_MS - 1));
        assert!(!after(CALM_MS) && !calm(None));
    }
}
