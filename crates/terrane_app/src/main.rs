//! Terrane window. A worker thread owns the world and turns chunks into vertices;
//! this thread only uploads them and draws. Run: cargo run --release -p terrane_app -- <seed>
//!
//! Controls: click to capture the mouse, WASD to fly, Space up, C down, Shift fast,
//! left click to dig, V to toggle vsync. Esc opens the pause menu (Esc again closes it).
//! F6 starts a new world with a random seed. F7 opens the seed prompt in the pause menu.
mod frame_stats;
mod memory;
mod menu;
mod pacing;
mod seed;

use glam::{Mat4, Vec3};
use orvale::settings::Settings;
use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use terrane_core::{
    block::COLORS, gencache::GenCache, lod, mesh::Mesh, plan::WorldPlan, region::RegionStore,
    world::World, ChunkPos, CS,
};
mod capture;
mod cull;
use capture::{Capture, Shot};
use terrane_ui::glass::{Glass, Panel};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

mod gpu_cull;
mod gpu_time;
mod ground_color;
mod pool;
use pool::{Ranges, LEAVES, OPAQUE};
mod water;

const WATER: u8 = 17;
const SHADOW_SIZE: u32 = 4096; // shadow map resolution
const SHADOW_REACH: f32 = 300.0; // blocks from the camera that receive shadows
/// Size of one shadow texel in blocks (600 / 4096 = 0.146 now). The shadow box is snapped to whole texels.
const SHADOW_TEXEL: f32 = 2.0 * SHADOW_REACH / SHADOW_SIZE as f32;
/// The shadow box moves in steps of this many texels, so the map is redrawn rarely while walking.
const SHADOW_STEP: i32 = 16;
/// Blocks the shadow depth range reaches either side of the box centre, along the sun.
const SHADOW_DEPTH: f32 = 700.0;
const SUN: [f32; 3] = [0.74, 0.34, 0.42];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 3],
    color: [u8; 4],
} // color.a carries the face direction 0..5
const _: () = assert!(std::mem::size_of::<Vertex>() as u64 == pool::VERTEX_BYTES);

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    cam: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
    fwd: [f32; 4],
    sun: [f32; 4],
    light_vp: [[f32; 4]; 4],
}

enum Cmd {
    Camera([i32; 3]),
    /// Leaf quality 0 to 3 (see `Settings::leaf_quality`).
    Leaf(u8),
    Dig {
        eye: [f32; 3],
        dir: [f32; 3],
    },
    /// Capture mode: answer with `Msg::Synced(id)` once every chunk asked for so far is sent.
    Sync(u64),
    /// New view distance and detail levels, from the settings menu.
    View((i32, u8)),
    Quit,
}
enum Msg {
    Mesh(ChunkPos, Vec<Vertex>, Ranges, water::Extra),
    Drop(ChunkPos),
    Synced(u64),
}

/// How the leaf pass treats a face. Carried in the vertex alpha above the face number (bits 3 and up),
/// read again by `fs_leaf` in shader.wgsl: 0 solid, 1 holes in the face, 2 holes in an inner face,
/// 3 a bushy shell standing off the face, 4 a second, sparser shell farther out.
const LEAF_HOLES: u8 = 1;
const LEAF_INNER: u8 = 2;
const LEAF_SHELL: u8 = 3;
const LEAF_SHELL2: u8 = 4;
/// How far a bushy shell stands out from its leaf face, and how far it reaches past the face's edges (blocks).
const SHELL_OUT: f32 = 0.3;
const SHELL_GROW: f32 = 0.3;
const SHELL2_OUT: f32 = 0.6;
const SHELL2_GROW: f32 = 0.2;

/// Whether a leaf face gets the second, sparser shell: not under the canopy, and about every other face,
/// picked from the face's own position so it is the same every time the chunk is meshed.
fn shell2_wanted(q: u64) -> bool {
    (q >> 28) & 7 != 3 && ((q ^ (q >> 7) ^ (q >> 13)) & 1) == 0
}

/// Unpack the mesher's rectangles into triangles in world space. Opaque first, then the leaf pass:
/// outer leaves, inner leaves, bushy shells (the finest ring only, see `world::mesh_seams`).
fn expand(
    pos: ChunkPos,
    mesh: &Mesh,
    gen: &terrane_core::gen::Generator,
    leaf: u8,
) -> (Vec<Vertex>, Ranges) {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    // Holes apply at every level; inner faces and shells are the finest ring only (they cost quads).
    // `leaf` is the leaf quality: 0 solid, 1 holes, 2 holes + shell, 3 adds the second shell and inner faces.
    let bushy = pos.lod == 0 && leaf >= 2;
    let mut out = Vec::with_capacity((mesh.quads.len() + mesh.cutout.len() * 2) * 6);
    let mut ground = ground_color::GroundColor::new(gen, pos);
    // One rectangle as two triangles. `mode` 0 is a plain face; `out_by` pushes it out along its normal and
    // `grow` widens it on all sides (both in blocks, for bushy shells). The colour is taken at the face's
    // own corners, so shells match the leaf blocks and the biome blend exactly.
    let mut emit = |out: &mut Vec<Vertex>, q: u64, mode: u8, out_by: f32, grow: f32| {
        let mut base = [
            (q & 63) as f32,
            ((q >> 6) & 63) as f32,
            ((q >> 12) & 63) as f32,
        ];
        let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
        let face = ((q >> 28) & 7) as usize;
        let block = ((q >> 32) & 255) as usize;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
        if face % 2 == 0 {
            base[d] += 1.0;
        }
        let rgb = COLORS[block.min(COLORS.len() - 1)];
        let grass = ground_color::is_blended(block);
        let mut corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            let rgb = if grass { ground.corner_rgb(p) } else { rgb };
            p[u] += grow * (2.0 * a - 1.0);
            p[v] += grow * (2.0 * b - 1.0);
            p[d] += sign * out_by;
            let color = [rgb[0], rgb[1], rgb[2], face as u8 | (mode << 3)];
            Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color,
            }
        };
        out.extend_from_slice(&[
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ]);
    };
    for &q in &mesh.quads {
        emit(&mut out, q, 0, 0.0, 0.0);
    }
    let solid = out.len() as u32;
    for &q in &mesh.cutout {
        emit(
            &mut out,
            q,
            if leaf >= 1 { LEAF_HOLES } else { 0 },
            0.0,
            0.0,
        );
    }
    let shadow = out.len() as u32;
    for &q in &mesh.inner {
        emit(&mut out, q, LEAF_INNER, 0.0, 0.0);
    }
    if bushy {
        // Never under the canopy: nobody sees a shell hanging below a face that looks down.
        for &q in mesh.cutout.iter().filter(|&&q| (q >> 28) & 7 != 3) {
            emit(&mut out, q, LEAF_SHELL, SHELL_OUT, SHELL_GROW);
        }
        // The sparser outer shell goes on the sun-facing and side faces only (not under the canopy), and only
        // the finest ring: it is the most expensive layer and the least seen.
        if leaf >= 3 {
            for &q in mesh.cutout.iter().filter(|&&q| shell2_wanted(q)) {
                emit(&mut out, q, LEAF_SHELL2, SHELL2_OUT, SHELL2_GROW);
            }
        }
    }
    let total = out.len() as u32;
    (
        out,
        Ranges {
            solid,
            shadow,
            total,
        },
    )
}

/// Start the world thread for `seed`. Returns its channels and handle.
fn start_world(
    seed: u64,
    view: (i32, u8),
    leaf: u8,
) -> (
    mpsc::Sender<Cmd>,
    mpsc::Receiver<Msg>,
    std::thread::JoinHandle<()>,
) {
    let (to_world, world_rx) = mpsc::channel();
    let (world_tx, from_world) = mpsc::channel();
    let thread = std::thread::Builder::new()
        .name("world".into())
        .spawn(move || worker(seed, view, leaf, world_rx, world_tx))
        .expect("start world thread");
    (to_world, from_world, thread)
}

/// The world thread: follows the camera, meshes what comes into view, drops what leaves it.
/// `view` is (chunks each way per level, detail levels) from the settings file.
fn worker(
    seed: u64,
    mut view: (i32, u8),
    mut leaf: u8,
    rx: mpsc::Receiver<Cmd>,
    tx: mpsc::Sender<Msg>,
) {
    let store = RegionStore::open(format!("saves/seed_{seed}")).ok();
    let budget = memory::budget();
    if budget.low_memory {
        eprintln!("8 GB or less of memory: keeping {} MB of chunks in memory", budget.world_bytes >> 20);
    }
    let mut world = World::new(seed, budget.world_bytes, store).with_gen_cache(GenCache::open_default(seed));
    world.inner_leaves = leaf >= 3;
    let mut cam = [0i32, 64, 0];
    let mut sent: HashSet<ChunkPos> = HashSet::new();
    let mut wanted: HashSet<ChunkPos> = HashSet::new(); // every chunk the current view draws
    let mut masks: HashMap<ChunkPos, [bool; 6]> = HashMap::new(); // faces each sent chunk was meshed with
    let mut queue: Vec<ChunkPos> = Vec::new();
    let mut stale: Vec<ChunkPos> = Vec::new(); // left the view, still on screen until their replacements are ready
    let mut queued: HashSet<ChunkPos> = HashSet::new(); // the same chunks as `queue`, for overlap tests
    let mut dirty = true;
    let mut hold = lod::Hold::default(); // keeps each ring still until the camera leaves its band
    let mut last_save = Instant::now();
    let mut sync: Option<u64> = None;
    loop {
        let first = if queue.is_empty() && !dirty {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(c) => Some(c),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            None
        };
        let mut cmds: Vec<Cmd> = first.into_iter().collect();
        cmds.extend(rx.try_iter());
        for c in cmds {
            match c {
                Cmd::Camera(p) => {
                    cam = p;
                    dirty = true;
                }
                Cmd::Sync(id) => sync = Some(id),
                Cmd::View(v) => {
                    view = v;
                    dirty = true;
                }
                Cmd::Leaf(q) => {
                    // Every chunk is drawn again with the new leaf quality.
                    leaf = q;
                    world.inner_leaves = q >= 3;
                    sent.clear();
                    masks.clear();
                    dirty = true;
                }
                Cmd::Quit => {
                    let _ = world.flush();
                    return;
                }
                Cmd::Dig { eye, dir } => {
                    for step in 0..200 {
                        let t = step as f32 * 0.5;
                        let p = [
                            (eye[0] + dir[0] * t).floor() as i32,
                            (eye[1] + dir[1] * t).floor() as i32,
                            (eye[2] + dir[2] * t).floor() as i32,
                        ];
                        if p[1] < 1 || p[1] > 318 {
                            continue;
                        }
                        let b = world.get_block(p[0], p[1], p[2]);
                        if b == 0 || b == WATER {
                            continue;
                        }
                        for y in -3i32..=3 {
                            for z in -3i32..=3 {
                                for x in -3i32..=3 {
                                    if x * x + y * y + z * z <= 10 && p[1] + y >= 1 {
                                        world.set_block(p[0] + x, p[1] + y, p[2] + z, 0);
                                    }
                                }
                            }
                        }
                        let c = CS as i32;
                        for y in [-4, 4] {
                            for z in [-4, 4] {
                                for x in [-4, 4] {
                                    sent.remove(&ChunkPos::new(
                                        0,
                                        (p[0] + x).div_euclid(c),
                                        (p[1] + y).div_euclid(c),
                                        (p[2] + z).div_euclid(c),
                                    ));
                                }
                            }
                        }
                        dirty = true;
                        break;
                    }
                }
            }
        }
        // Save edits every 30 seconds, not only on quit, so a crash loses at most that much.
        if last_save.elapsed() >= Duration::from_secs(30) {
            last_save = Instant::now();
            if let Err(e) = world.flush() {
                eprintln!("save failed: {e}");
            }
        }
        if dirty {
            dirty = false;
            let selection = hold.select((cam[0], cam[1], cam[2]), view.0, view.1);
            wanted = selection.iter().copied().collect();
            // Nothing is removed from the screen the moment it leaves the view. It waits in `stale`
            // until every chunk that covers the same ground has been meshed and sent, so no holes open.
            sent.retain(|p| {
                if wanted.contains(p) {
                    true
                } else {
                    stale.push(*p);
                    false
                }
            });
            stale.retain(|p| {
                if wanted.contains(p) {
                    sent.insert(*p);
                    false
                } else {
                    true
                }
            });
            // A chunk's side walls depend on whether its neighbours are drawn at the same level.
            // When a neighbour changes level, the chunk is meshed again with the new walls.
            let changed: Vec<ChunkPos> = sent
                .iter()
                .copied()
                .filter(|p| masks.get(p) != Some(&lod::open_faces(&wanted, *p)))
                .collect();
            for p in changed {
                sent.remove(&p);
            }
            // Build order: the ground under the camera, then the coarsest rings first so the horizon fills
            // early, then finer rings nearest first (`lod::load_order`). `pop` takes from the end, so reverse.
            let pending: Vec<ChunkPos> = selection
                .into_iter()
                .filter(|p| !sent.contains(p))
                .collect();
            queue = lod::load_order((cam[0], cam[1], cam[2]), pending);
            queue.reverse();
            queued = queue.iter().copied().collect();
        }
        for _ in 0..12 {
            let Some(p) = queue.pop() else { break };
            queued.remove(&p);
            let open = lod::open_faces(&wanted, p);
            let mesh = world.mesh_seams(p, open);
            sent.insert(p);
            masks.insert(p, open);
            let extra = water::Extra {
                water: water::water_vertices(p, &mesh.water, &mesh.water_corners),
                props: water::prop_vertices(&terrane_core::seabed::props(&world.gen, p)),
            };
            let (verts, ranges) = expand(p, &mesh, &world.gen, leaf);
            if tx.send(Msg::Mesh(p, verts, ranges, extra)).is_err() {
                return;
            }
        }
        if !stale.is_empty() {
            let top = queued.iter().map(|p| p.lod).max();
            let mut dropped: Vec<ChunkPos> = Vec::new();
            stale.retain(|s| {
                if top.is_some_and(|t| covered(*s, &queued, t)) {
                    true
                } else {
                    dropped.push(*s);
                    false
                }
            });
            for s in dropped {
                masks.remove(&s);
                let _ = tx.send(Msg::Drop(s));
            }
        }
        if let Some(id) = sync {
            if queue.is_empty() && stale.is_empty() && !dirty {
                let _ = tx.send(Msg::Synced(id));
                sync = None;
            }
        }
    }
}

/// True when a chunk in `queued` covers some of the ground `s` covers. Each level's cells are aligned
/// to the level below, so the only candidates are the one coarser chunk that contains `s` and the finer
/// cells inside `s`. `top` is the coarsest level in `queued`. This replaces a scan of the whole queue
/// for every stale chunk, which was quadratic.
fn covered(s: ChunkPos, queued: &HashSet<ChunkPos>, top: u8) -> bool {
    for lod in 0..=top {
        if lod >= s.lod {
            let f = 1i32 << (lod - s.lod);
            let p = ChunkPos::new(lod, s.x.div_euclid(f), s.y.div_euclid(f), s.z.div_euclid(f));
            if queued.contains(&p) {
                return true;
            }
        } else {
            let f = 1i32 << (s.lod - lod);
            for x in s.x * f..(s.x + 1) * f {
                for y in s.y * f..(s.y + 1) * f {
                    for z in s.z * f..(s.z + 1) * f {
                        if queued.contains(&ChunkPos::new(lod, x, y, z)) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box test the worker used before `covered`. Kept here to check the new code against it.
    fn overlaps(a: &ChunkPos, b: &ChunkPos) -> bool {
        let (ax, ay, az) = a.origin();
        let s = CS as i32 * a.cell();
        let (bx, by, bz) = b.origin();
        let t = CS as i32 * b.cell();
        ax < bx + t && bx < ax + s && ay < by + t && by < ay + s && az < bz + t && bz < az + s
    }

    #[test]
    fn covered_matches_the_box_test() {
        let mut seed = 1u64;
        let mut rnd = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let pos = |rnd: &mut dyn FnMut(u64) -> u64| {
            ChunkPos::new(
                rnd(4) as u8,
                rnd(12) as i32 - 6,
                rnd(4) as i32 - 2,
                rnd(12) as i32 - 6,
            )
        };
        for _ in 0..300 {
            let n = rnd(30) as usize;
            let queued: Vec<ChunkPos> = (0..n).map(|_| pos(&mut rnd)).collect();
            let set: HashSet<ChunkPos> = queued.iter().copied().collect();
            let top = set.iter().map(|p| p.lod).max();
            for _ in 0..60 {
                let s = pos(&mut rnd);
                let want = queued.iter().any(|q| overlaps(&s, q));
                let got = top.is_some_and(|t| covered(s, &set, t));
                assert_eq!(want, got, "stale {s:?} against queued {queued:?}");
            }
        }
    }

    /// Where a world point lands on the shadow map, in texels.
    fn texel(m: Mat4, p: Vec3) -> (f32, f32) {
        let c = m.project_point3(p);
        let n = SHADOW_SIZE as f32;
        ((c.x + 1.0) * 0.5 * n, (1.0 - c.y) * 0.5 * n)
    }

    #[test]
    fn shadow_texels_stay_on_the_same_world_lines() {
        // Two camera positions in different boxes: every world point must move by whole steps
        // of the texel grid, so the map is the same picture shifted, never resampled.
        let sun = Vec3::from_array(SUN).normalize();
        let (ma, ka) = shadow_matrix(Vec3::new(100.3, 60.0, -40.7), sun);
        let (mb, kb) = shadow_matrix(Vec3::new(131.9, 58.2, -17.2), sun);
        assert_ne!(ka, kb);
        for p in [
            Vec3::new(3.7, 12.1, -8.4),
            Vec3::new(-240.2, 40.0, 95.5),
            Vec3::new(510.0, 2.5, 33.3),
        ] {
            let (ax, ay) = texel(ma, p);
            let (bx, by) = texel(mb, p);
            for d in [ax - bx, ay - by] {
                let whole = (d / SHADOW_STEP as f32).round() * SHADOW_STEP as f32;
                assert!((d - whole).abs() < 0.01, "shift {d} is not whole steps");
            }
        }
    }

    #[test]
    fn shadow_matrix_is_unchanged_for_small_moves() {
        let sun = Vec3::from_array(SUN).normalize();
        let c = Vec3::new(100.3, 60.0, -40.7);
        let (m1, k1) = shadow_matrix(c, sun);
        let (m2, k2) = shadow_matrix(c + Vec3::splat(0.001), sun);
        assert_eq!(k1, k2);
        assert_eq!(m1.to_cols_array(), m2.to_cols_array());
    }

    #[test]
    fn chunks_outside_the_sun_box_are_culled() {
        let sun = Vec3::from_array(SUN).normalize();
        let (light, _) = shadow_matrix(Vec3::new(16.0, 30.0, 16.0), sun);
        assert!(chunk_in_light(&light, &ChunkPos::new(0, 0, 0, 0)));
        assert!(!chunk_in_light(&light, &ChunkPos::new(0, 300, 0, 300)));
        assert!(!chunk_in_light(&light, &ChunkPos::new(1, 100, 0, 100)));
    }
}

/// The light's view and projection for the shadow map, and the integer key of its snapped box.
///
/// The sun fixes one frame of axes. The camera is put in that frame and rounded to a whole number
/// of `SHADOW_STEP` texels, and the box is centred on that point. Texel edges are then the same
/// lines in the world for every frame, so shadows do not shimmer as the camera moves. The key
/// changes only when the box moves, and the map is redrawn only then.
fn shadow_matrix(cam: Vec3, sun: Vec3) -> (Mat4, [i32; 3]) {
    let frame = Mat4::look_at_rh(Vec3::ZERO, -sun, Vec3::Y);
    let step = SHADOW_TEXEL * SHADOW_STEP as f32;
    let k = (frame.transform_point3(cam) / step).round();
    let s = k * step;
    let view = Mat4::from_translation(Vec3::new(-s.x, -s.y, -s.z - SHADOW_DEPTH)) * frame;
    let proj = Mat4::orthographic_rh(
        -SHADOW_REACH,
        SHADOW_REACH,
        -SHADOW_REACH,
        SHADOW_REACH,
        1.0,
        2.0 * SHADOW_DEPTH,
    );
    (proj * view, [k.x as i32, k.y as i32, k.z as i32])
}

/// Whether a chunk's box lies inside the light's clip volume, so it can cast into the shadow map.
fn chunk_in_light(light: &Mat4, pos: &ChunkPos) -> bool {
    let (ox, oy, oz) = pos.origin();
    let lo = Vec3::new(ox as f32, oy as f32, oz as f32);
    let hi = lo + Vec3::splat((CS as i32 * pos.cell()) as f32);
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for i in 0..8u32 {
        let c = Vec3::new(
            if i & 1 == 0 { lo.x } else { hi.x },
            if i & 2 == 0 { lo.y } else { hi.y },
            if i & 4 == 0 { lo.z } else { hi.z },
        );
        let p = light.project_point3(c);
        min = min.min(p);
        max = max.max(p);
    }
    max.x >= -1.0 && min.x <= 1.0 && max.y >= -1.0 && min.y <= 1.0 && max.z >= 0.0 && min.z <= 1.0
}

struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    depth: wgpu::TextureView,
    world_pipeline: wgpu::RenderPipeline,
    /// Leaves: the same vertices, with holes cut by `fs_leaf`. Drawn after the opaque world.
    leaf_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    bind: wgpu::BindGroup,
    shadow_view: wgpu::TextureView,
    shadow_bind: wgpu::BindGroup,
    shadow_pipeline: wgpu::RenderPipeline,
    /// Chunk geometry in shared pages. The chunks on screen are `pool.chunks`.
    pool: pool::Pool,
    /// GPU culling (frustum and Hi-Z), when the device supports it. None means the CPU path.
    culler: Option<gpu_cull::Culler>,
    cull_mode: gpu_cull::Mode,
    /// Debug output of the culling counts, from TERRANE_CULL_STATS.
    cull_stats: bool,
    stat_frame: u32,
    /// Draw calls issued for the last frame.
    calls: u32,
    /// GPU pass timings, from TERRANE_GPU_TIME. None when off or unsupported.
    timer: Option<gpu_time::GpuTimer>,
    present_modes: Vec<wgpu::PresentMode>,
    /// Translucent water surface and seabed props, drawn after the solid world.
    water: water::Renderer,
    /// The egui layer for the pause menu, drawn over the world.
    ui: terrane_ui::Ui,
    /// Liquid glass menus: blurs the world and draws the panels (see `terrane_ui::glass`).
    glass: Glass,
    /// The surface can be copied, so the glass menu can blur the frame. False falls back to stone.
    glass_ok: bool,
    /// The snapped shadow box the depth map was last drawn for. None means it must be drawn again.
    shadow_key: Option<[i32; 3]>,
    /// Set when a shadow caster (level 0 or 1 chunk) arrives or leaves.
    shadow_dirty: bool,
}
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

fn make_depth(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("depth"),
            size: wgpu::Extent3d {
                width: config.width.max(1),
                height: config.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            // TEXTURE_BINDING: the depth pyramid for occlusion culling reads it.
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

#[allow(clippy::too_many_arguments)]
fn make_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    targets: &[Option<wgpu::ColorTargetState>],
    label: &str,
    vs: &str,
    fs: &str,
    buffers: &[wgpu::VertexBufferLayout<'_>],
    depth_write: bool,
    compare: wgpu::CompareFunction,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vs),
            buffers,
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fs),
            targets,
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: depth_write,
            depth_compare: compare,
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

impl Gpu {
    async fn new(window: Arc<Window>, capture: bool) -> Gpu {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let surface = instance
            .create_surface(window.clone())
            .expect("create surface");
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("no graphics adapter found");
        // Multi-draw is an optional feature. Ask for it only where the culler will use it.
        let cull_mode = gpu_cull::Mode::from_env();
        let gpu_cull = gpu_cull::use_gpu(
            cull_mode,
            adapter
                .features()
                .contains(wgpu::Features::MULTI_DRAW_INDIRECT),
            adapter.get_info().backend,
        );
        let timing =
            gpu_time::enabled(adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY));
        let mut features = if gpu_cull {
            wgpu::Features::MULTI_DRAW_INDIRECT
        } else {
            wgpu::Features::empty()
        };
        if timing {
            features |= wgpu::Features::TIMESTAMP_QUERY;
        }
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    required_features: features,
                    ..Default::default()
                },
                None,
            )
            .await
            .expect("request device");
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("surface not supported");
        // Colors are authored as final screen values, so pick a format that does not re-encode them.
        let caps = surface.get_capabilities(&adapter);
        // Capture mode copies each frame out of the surface, and the glass menu copies it to blur it.
        let can_copy = caps.usages.contains(wgpu::TextureUsages::COPY_SRC);
        if capture {
            assert!(can_copy, "this surface cannot be read back for capture");
        }
        if can_copy {
            config.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        if let Some(f) = caps.formats.iter().copied().find(|f| !f.is_srgb()) {
            config.format = f;
        }
        // Vsync on by default: each frame waits for the monitor's refresh, so nothing tears.
        config.present_mode = pacing::present_mode(true, &caps.present_modes);
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("terrane"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        // Shadow map: the scene's depth as seen from the sun.
        let shadow_view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("shadow"),
                size: wgpu::Extent3d {
                    width: SHADOW_SIZE,
                    height: SHADOW_SIZE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
        });
        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&layout],
                push_constant_ranges: &[],
            });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout, &shadow_layout],
            push_constant_ranges: &[],
        });
        let targets = [Some(wgpu::ColorTargetState {
            format: config.format,
            blend: Some(wgpu::BlendState::REPLACE),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attributes,
        };
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_shadow"),
                buffers: &[vertex_layout.clone()],
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let world_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            &targets,
            "world",
            "vs_main",
            "fs_main",
            &[vertex_layout.clone()],
            true,
            wgpu::CompareFunction::Less,
        );
        let leaf_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            &targets,
            "leaf",
            "vs_main",
            "fs_leaf",
            &[vertex_layout.clone()],
            true,
            wgpu::CompareFunction::Less,
        );
        let sky_pipeline = make_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            &targets,
            "sky",
            "vs_sky",
            "fs_sky",
            &[],
            false,
            wgpu::CompareFunction::Always,
        );
        let water = water::Renderer::new(&device, config.format, &layout, &shadow_layout);
        let depth = make_depth(&device, &config);
        let culler = gpu_cull.then(|| {
            gpu_cull::Culler::new(
                &device,
                cull_mode == gpu_cull::Mode::Full,
                config.width,
                config.height,
            )
        });
        let timer = timing.then(|| gpu_time::GpuTimer::new(&device, &queue));
        let ui = terrane_ui::Ui::new(&window, &device, config.format);
        let glass = Glass::new(&device, config.format);
        Gpu {
            window,
            surface,
            device,
            queue,
            config,
            depth,
            world_pipeline,
            leaf_pipeline,
            sky_pipeline,
            globals,
            bind,
            shadow_view,
            shadow_bind,
            shadow_pipeline,
            pool: pool::Pool::new(),
            culler,
            cull_mode,
            cull_stats: std::env::var_os("TERRANE_CULL_STATS").is_some(),
            stat_frame: 0,
            calls: 0,
            timer,
            present_modes: caps.present_modes,
            water,
            ui,
            glass,
            glass_ok: can_copy,
            shadow_key: None,
            shadow_dirty: true,
        }
    }
    /// Forget every chunk on screen, used when the seed changes.
    fn reset_world(&mut self) {
        self.pool.clear();
        self.water.clear();
        self.shadow_dirty = true;
    }
    /// Turn vsync on or off. Reconfigures the surface only when the mode actually changes.
    fn set_vsync(&mut self, on: bool) {
        let mode = pacing::present_mode(on, &self.present_modes);
        if mode != self.config.present_mode {
            self.config.present_mode = mode;
            self.surface.configure(&self.device, &self.config);
        }
    }
    fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        self.depth = make_depth(&self.device, &self.config);
        if let Some(c) = self.culler.as_mut() {
            c.resize(&self.device, w, h);
        }
    }
    /// `key` and `light` come from `shadow_matrix`. The sun's depth map is drawn only when the
    /// snapped box moved or a shadow caster changed; otherwise last frame's map is still valid.
    /// Returns the triangle count, or None when no frame could be acquired. With `shot`, the frame
    /// is also copied to the shot's buffer for capture mode.
    fn draw(
        &mut self,
        g: &Globals,
        key: [i32; 3],
        light: Mat4,
        frustum: &cull::Frustum,
        shot: Option<&Shot>,
        panels: &[Panel],
    ) -> Option<u32> {
        self.queue
            .write_buffer(&self.globals, 0, bytemuck::bytes_of(g));
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(_) => {
                self.surface.configure(&self.device, &self.config);
                self.shadow_key = None; // this frame's shadow pass never ran: draw it next time
                return None;
            }
        };
        let redraw_shadow = self.shadow_dirty || self.shadow_key != Some(key);
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        if redraw_shadow {
            self.shadow_key = Some(key);
            self.shadow_dirty = false;
            // Pass 1: depth from the sun. Only the two finest levels cast shadows, and only those
            // inside the sun's box are drawn.
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            for (pos, e) in self.pool.chunks.iter() {
                if pos.lod > 1 || !chunk_in_light(&light, pos) {
                    continue;
                }
                pass.set_vertex_buffer(0, self.pool.pages[e.page].vertices.slice(..));
                pass.draw(e.first..e.first + e.ranges.shadow, 0..1);
            }
        }
        // Pass A. On the GPU path the culler decides from last frame's depth and this camera; on the
        // CPU path the frustum test runs here. Culling off draws every chunk.
        let vp = Mat4::from_cols_array_2d(&g.view_proj);
        let cpu_frustum =
            (self.culler.is_none() && self.cull_mode != gpu_cull::Mode::Off).then_some(frustum);
        let mut calls = 0;
        if let Some(c) = self.culler.as_mut() {
            c.write_params(&self.queue, vp, frustum);
            let timing = self.timer.as_ref().map(|t| t.compute(gpu_time::CULL_A));
            c.cull(&self.device, &mut encoder, &self.pool, 0, timing);
        }
        {
            let timing = self.timer.as_ref().map(|t| t.render(gpu_time::MAIN));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            pass.set_pipeline(&self.sky_pipeline);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.world_pipeline);
            calls += match self.culler {
                Some(_) => self.pool.draw_indirect(&mut pass, 0, OPAQUE),
                None => self.pool.draw_visible(&mut pass, cpu_frustum, OPAQUE),
            };
            // Leaves after the opaque world, so the holes' early depth tests have something to reject against.
            pass.set_pipeline(&self.leaf_pipeline);
            calls += match self.culler {
                Some(_) => self.pool.draw_indirect(&mut pass, 0, LEAVES),
                None => self.pool.draw_visible(&mut pass, cpu_frustum, LEAVES),
            };
        }
        // Pass B (GPU, occlusion on): rebuild the depth pyramid from what pass A drew, then draw the
        // chunks it hid that are visible now. Water comes last so it blends over all the opaque world.
        let occluded = match self.culler.as_mut() {
            Some(c) if c.occlusion => {
                let hiz = self.timer.as_ref().map(|t| t.compute(gpu_time::HIZ_CULL_B));
                c.build_hiz(&self.device, &mut encoder, &self.depth, hiz);
                c.cull(&self.device, &mut encoder, &self.pool, 1, None);
                true
            }
            _ => false,
        };
        {
            let timing = self.timer.as_ref().map(|t| t.render(gpu_time::PASS_2));
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main 2"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            if occluded {
                pass.set_pipeline(&self.world_pipeline);
                calls += self.pool.draw_indirect(&mut pass, 1, OPAQUE);
                pass.set_pipeline(&self.leaf_pipeline);
                calls += self.pool.draw_indirect(&mut pass, 1, LEAVES);
            }
            self.water.draw(&self.queue, &mut pass);
        }
        // Next frame's pass A tests against the pyramid built in pass B (see gpu_cull.rs).
        if let Some(c) = self.culler.as_mut() {
            c.finish(vp);
        }
        if let Some(t) = self.timer.as_mut() {
            t.resolve(&mut encoder, occluded);
        }
        self.calls = calls;
        let triangles = self
            .pool
            .triangles(if self.cull_mode == gpu_cull::Mode::Off {
                None
            } else {
                Some(&frustum)
            });
        if self.glass_ok && !panels.is_empty() {
            // Liquid glass: blur the finished world, then draw the glass panels over it.
            let size = [self.config.width, self.config.height];
            self.glass.draw(
                &self.device,
                &self.queue,
                &mut encoder,
                &frame.texture,
                &view,
                size,
                panels,
            );
        }
        // The pause menu, drawn over the world (and over any glass). Nothing happens when it is closed.
        let ui_cmds = self.ui.paint(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            [self.config.width, self.config.height],
        );
        if let Some(shot) = shot {
            shot.record(&mut encoder, &frame.texture);
        }
        self.queue
            .submit(ui_cmds.into_iter().chain(Some(encoder.finish())));
        if let Some(t) = self.timer.as_mut() {
            t.after_submit();
            t.collect(&self.device);
        }
        frame.present();
        if self.cull_stats {
            self.stat_frame += 1;
            if self.stat_frame % 60 == 0 {
                if let Some(c) = self.culler.as_ref() {
                    let st = c.read_stats(&self.device, &self.queue, &self.pool);
                    eprintln!(
                        "cull: {} chunks, pass A drew {}, Hi-Z held back {}, pass B drew {}, draw calls {}",
                        st.chunks, st.drawn_a, st.held_back, st.drawn_b, self.calls
                    );
                }
            }
        }
        Some(triangles)
    }
}

struct App {
    seed: u64,
    /// The ground height function for `seed`, used to keep the camera above the ground.
    terrain: terrane_core::terrain::Terrain,
    settings: Settings,
    gpu: Option<Gpu>,
    to_world: mpsc::Sender<Cmd>,
    from_world: mpsc::Receiver<Msg>,
    world_thread: Option<std::thread::JoinHandle<()>>,
    /// Worker threads of worlds that were replaced by a seed change. Each one saves its chunks in the
    /// background; they are joined when the app closes.
    retired: Vec<std::thread::JoinHandle<()>>,
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    keys: HashSet<KeyCode>,
    grabbed: bool,
    last: Instant,
    pacer: pacing::Pacer,
    vsync: bool,
    hz: f32,
    last_cell: [i32; 3],
    frames: u32,
    fps_at: Instant,
    /// Set when TERRANE_FRAME_LOG is set: frame-time percentiles go to that file.
    frame_stats: Option<frame_stats::FrameStats>,
    triangles: u32,
    /// Set when TERRANE_CAPTURE is on: the camera is then driven by the script, not by input.
    capture: Option<Capture>,
    menu: menu::Menu,
    /// Set by "Save and quit" in the menu; the loop closes the window on the next turn.
    want_quit: bool,
}
impl App {
    fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }
    fn grab(&mut self, on: bool) {
        let Some(gpu) = &self.gpu else { return };
        if on {
            let _ = gpu
                .window
                .set_cursor_grab(CursorGrabMode::Confined)
                .or_else(|_| gpu.window.set_cursor_grab(CursorGrabMode::Locked));
        } else {
            let _ = gpu.window.set_cursor_grab(CursorGrabMode::None);
        }
        gpu.window.set_cursor_visible(!on);
        self.grabbed = on;
    }
    /// Leave the pause menu and take the mouse back, as a click does.
    fn resume(&mut self) {
        self.menu.close();
        self.grab(true);
    }
    /// Stop the world thread. It saves every changed chunk before it returns.
    fn shutdown(&mut self) {
        let _ = self.to_world.send(Cmd::Quit);
        if let Some(t) = self.world_thread.take() {
            let _ = t.join();
        }
        for t in self.retired.drain(..) {
            let _ = t.join();
        }
    }
    /// Let the current world's thread finish its save in the background, without waiting for it here.
    /// Waiting on the UI thread stalled every seed change by 20 to 40 ms or more.
    fn retire_world(&mut self) {
        let _ = self.to_world.send(Cmd::Quit);
        if let Some(t) = self.world_thread.take() {
            self.retired.push(t);
        }
    }
    /// Start a new world for `seed` at the plaza. The old world is saved first, in the background.
    fn set_seed(&mut self, seed: u64) {
        self.retire_world();
        self.seed = seed;
        self.terrain = terrane_core::terrain::Terrain {
            plan: Arc::new(WorldPlan::new(seed)),
        };
        let ground = WorldPlan::new(seed).landmarks[0].ground;
        let (eye, yaw, pitch) = terrane_core::village::spawn_view(ground);
        self.pos = Vec3::new(eye[0], eye[1], eye[2]);
        self.yaw = yaw;
        self.pitch = pitch;
        let view = (self.settings.view_distance, self.settings.detail_levels);
        let (to_world, from_world, thread) = start_world(seed, view, self.settings.leaf_quality);
        let _ = to_world.send(Cmd::Camera([
            self.pos.x as i32,
            self.pos.y as i32,
            self.pos.z as i32,
        ]));
        self.to_world = to_world;
        self.from_world = from_world;
        self.world_thread = Some(thread);
        self.last_cell = [i32::MAX; 3];
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.reset_world();
        }
    }
    /// Save the settings file and apply the changes the menu made.
    fn apply_settings(&mut self, before: &Settings) {
        let now = self.settings.clone();
        if now.view_distance != before.view_distance || now.detail_levels != before.detail_levels {
            let _ = self
                .to_world
                .send(Cmd::View((now.view_distance, now.detail_levels)));
        }
        if now.leaf_quality != before.leaf_quality {
            let _ = self.to_world.send(Cmd::Leaf(now.leaf_quality));
        }
        if now.vsync != before.vsync {
            self.vsync = now.vsync;
            if let Some(gpu) = self.gpu.as_mut() {
                gpu.set_vsync(now.vsync);
            }
        }
        if now.fullscreen != before.fullscreen {
            if let Some(gpu) = self.gpu.as_ref() {
                let mode = now
                    .fullscreen
                    .then(|| winit::window::Fullscreen::Borderless(None));
                gpu.window.set_fullscreen(mode);
            }
        }
        if let Err(e) = now.save() {
            eprintln!("settings not saved: {e}");
        }
    }
    /// Run the pause menu for this frame and act on what the player chose.
    fn menu_frame(&mut self) {
        if !self.menu.open {
            return;
        }
        let before = self.settings.clone();
        let seed = self.seed;
        let Some(gpu) = self.gpu.as_mut() else { return };
        if !gpu.glass_ok {
            self.menu.glass = false;
        }
        let acts = gpu.ui.run(&gpu.window, |ctx| {
            menu::show(ctx, &mut self.menu, &mut self.settings, seed)
        });
        for act in acts {
            match act {
                menu::Act::Resume => self.resume(),
                menu::Act::UseSeed(text) => {
                    self.set_seed(seed::from_text(&text));
                    self.resume();
                }
                menu::Act::RandomSeed => {
                    self.set_seed(seed::random());
                    self.resume();
                }
                menu::Act::Quit => self.want_quit = true,
            }
        }
        if self.settings != before {
            self.apply_settings(&before);
        }
    }
    fn frame(&mut self) {
        // Capture mode: a `seed` line starts a new world before its pose.
        let seed_change = self.capture.as_ref().and_then(|c| {
            if !c.done && !c.posed {
                c.current().seed
            } else {
                None
            }
        });
        if let Some(seed) = seed_change {
            self.set_seed(seed);
        }
        // Capture mode: put the camera on the next pose and ask the world to say when it has caught up.
        if let Some(c) = self.capture.as_mut() {
            if !c.done && !c.posed {
                let p = c.current().clone();
                c.posed = true;
                c.synced = false;
                c.waited = 0;
                c.sync_id += 1;
                let id = c.sync_id;
                self.pos = p.pos;
                self.yaw = p.yaw;
                self.pitch = p.pitch;
                // Menu presets show a screen over the start view; every other preset has no menu.
                match menu::preset_page(p.name.as_str()) {
                    Some(preset) => {
                        self.menu.open(preset.page);
                        self.menu.tab = preset.tab;
                        self.menu.glass = preset.glass;
                    }
                    None => self.menu.close(),
                }
                let _ = self.to_world.send(Cmd::Camera([
                    p.pos.x as i32,
                    p.pos.y as i32,
                    p.pos.z as i32,
                ]));
                let _ = self.to_world.send(Cmd::Sync(id));
            }
        }
        self.menu_frame();
        let now = Instant::now();
        // A smoothed step, so each frame moves the camera the same distance (see pacing.rs).
        let dt = self.pacer.step((now - self.last).as_secs_f32());
        self.last = now;
        let fwd = self.forward();
        let right = fwd.cross(Vec3::Y).normalize();
        let up = right.cross(fwd);
        let held = |k: KeyCode| self.keys.contains(&k);
        let mut mv = Vec3::ZERO;
        if held(KeyCode::KeyW) {
            mv += fwd;
        }
        if held(KeyCode::KeyS) {
            mv -= fwd;
        }
        if held(KeyCode::KeyD) {
            mv += right;
        }
        if held(KeyCode::KeyA) {
            mv -= right;
        }
        if held(KeyCode::Space) {
            mv += Vec3::Y;
        }
        if held(KeyCode::KeyC) {
            mv -= Vec3::Y;
        }
        let speed = if held(KeyCode::ShiftLeft) {
            220.0
        } else {
            34.0
        };
        // The pause menu freezes the world: no movement while it is open.
        if mv.length_squared() > 0.0 && !self.menu.open {
            self.pos += mv.normalize() * speed * dt;
        }
        // The camera stays above the ground under it (so it cannot sink into rock or fall out of the
        // world) and below the top chunk. Water and the sea floor are ground too, so swimming works.
        let (ground_here, _) = self.terrain.height(self.pos.x, self.pos.z);
        let top = (terrane_core::WORLD_CHUNKS_Y * CS as i32 - 2) as f32;
        self.pos.y = self.pos.y.max(ground_here.floor() + 1.5).min(top);
        let cell = [
            (self.pos.x / 16.0).floor() as i32,
            (self.pos.y / 16.0).floor() as i32,
            (self.pos.z / 16.0).floor() as i32,
        ];
        if cell != self.last_cell {
            self.last_cell = cell;
            let _ = self.to_world.send(Cmd::Camera([
                self.pos.x as i32,
                self.pos.y as i32,
                self.pos.z as i32,
            ]));
        }
        let Some(gpu) = self.gpu.as_mut() else { return };
        // Take finished chunks from the world thread, a limited number per frame so frames stay even.
        for _ in 0..48 {
            match self.from_world.try_recv() {
                Ok(Msg::Mesh(p, verts, ranges, extra)) => {
                    if p.lod <= 1 {
                        gpu.shadow_dirty = true; // a shadow caster changed: redraw the sun's depth map
                    }
                    gpu.water.upload(&gpu.device, p, &extra);
                    gpu.pool.insert(
                        &gpu.device,
                        &gpu.queue,
                        p,
                        bytemuck::cast_slice(&verts),
                        ranges,
                    );
                }
                Ok(Msg::Drop(p)) => {
                    if p.lod <= 1 {
                        gpu.shadow_dirty = true;
                    }
                    gpu.pool.remove(&gpu.queue, p);
                    gpu.water.remove(p);
                }
                Ok(Msg::Synced(id)) => {
                    if let Some(c) = self.capture.as_mut() {
                        if id == c.sync_id {
                            c.synced = true;
                        }
                    }
                }
                Err(_) => break,
            }
        }
        let aspect = gpu.config.width as f32 / gpu.config.height.max(1) as f32;
        let fov = self.settings.fov_rad();
        let tan = (fov / 2.0).tan();
        let view_proj = Mat4::perspective_rh(fov, aspect, 0.3, 9000.0)
            * Mat4::look_to_rh(self.pos, fwd, Vec3::Y);
        let sun = Vec3::from_array(SUN).normalize();
        let (light_vp, key) = shadow_matrix(self.pos, sun);
        let frustum = cull::Frustum::new(view_proj);
        let g = Globals {
            view_proj: view_proj.to_cols_array_2d(),
            cam: [
                self.pos.x,
                self.pos.y,
                self.pos.z,
                // 1.0 when the eye is under the water surface (SEA + 1 less the surface drop).
                if self.pos.y < terrane_core::SEA as f32 + 0.88 {
                    1.0
                } else {
                    0.0
                },
            ],
            right: [right.x, right.y, right.z, tan * aspect],
            up: [up.x, up.y, up.z, tan],
            fwd: [fwd.x, fwd.y, fwd.z, 0.0],
            sun: [sun.x, sun.y, sun.z, 0.0],
            light_vp: light_vp.to_cols_array_2d(),
        };
        // Capture mode: once the world has answered for this pose, let the frame be read back.
        let shooting = match self.capture.as_mut() {
            Some(c) if !c.done && c.posed => {
                if c.synced {
                    c.waited += 1;
                }
                c.waited >= 3 && !c.noimage
            }
            _ => false,
        };
        if let Some(c) = self.capture.as_mut() {
            if c.noimage && !c.done && c.synced && c.waited >= 33 {
                c.skip();
            }
        }
        let bgra = matches!(
            gpu.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let shot =
            shooting.then(|| Shot::new(&gpu.device, gpu.config.width, gpu.config.height, bgra));
        // The glass panels of this frame's menu, if the menu is open.
        let panels: &[Panel] = if self.menu.open {
            &self.menu.panels
        } else {
            &[]
        };
        let Some(triangles) = gpu.draw(&g, key, light_vp, &frustum, shot.as_ref(), panels) else {
            return;
        };
        self.triangles = triangles;
        if let (Some(shot), Some(c)) = (shot.as_ref(), self.capture.as_mut()) {
            let rgba = shot.read(&gpu.device);
            match c.save(&rgba, shot.width, shot.height) {
                Ok(path) => eprintln!("saved {}", path.display()),
                Err(e) => {
                    eprintln!("capture failed: {e}");
                    c.done = true;
                }
            }
        }
        self.frames += 1;
        if let Some(fs) = self.frame_stats.as_mut() {
            fs.tick(now, gpu.pool.chunks.len(), self.triangles);
        }
        if (now - self.fps_at).as_secs_f32() >= 0.5 {
            let fps = self.frames as f32 / (now - self.fps_at).as_secs_f32();
            let sync = if self.vsync { "on" } else { "off" };
            gpu.window.set_title(&format!("Orvale {}  |  seed {}  |  {:.0} fps  |  {} chunks  |  {} draws  |  {:.2} M triangles  |  x {:.0}  y {:.0}  z {:.0}  |  vsync {} at {:.0} Hz", orvale::version::label(), self.seed, fps, gpu.pool.chunks.len(), gpu.calls, self.triangles as f32 / 1e6, self.pos.x, self.pos.y, self.pos.z, sync, self.hz));
            self.frames = 0;
            self.fps_at = now;
        }
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let fullscreen = self
            .settings
            .fullscreen
            .then(|| winit::window::Fullscreen::Borderless(None));
        // Capture mode never shows the window: it draws offscreen-style and exits.
        let attrs = Window::default_attributes()
            .with_title(format!("Orvale {}", orvale::version::label()))
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0))
            .with_fullscreen(fullscreen)
            .with_visible(self.capture.is_none());
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
        self.hz = pacing::monitor_hz(&window);
        self.pacer.set_hz(self.hz);
        self.gpu = Some(pollster::block_on(Gpu::new(window, self.capture.is_some())));
        if let Some(gpu) = self.gpu.as_ref() {
            menu::apply_look(gpu.ui.ctx());
        }
        // The saved V-sync setting replaces the default of on. Capture runs turn it off, so their frame
        // times show the work done, not the monitor's refresh. TERRANE_CAPTURE_VSYNC=1 keeps it on.
        let capture_vsync_off =
            self.capture.is_some() && std::env::var_os("TERRANE_CAPTURE_VSYNC").is_none();
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.set_vsync(self.vsync && !capture_vsync_off);
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // egui sees every event first. While the pause menu is open it takes the pointer and keys.
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.ui.on_event(&gpu.window, &event);
        }
        match event {
            WindowEvent::CloseRequested => {
                self.shutdown(); // waits for edits to be saved
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.resize(size.width, size.height);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    if event.state == ElementState::Pressed {
                        self.keys.insert(code);
                        if code == KeyCode::Escape && !event.repeat {
                            if self.menu.open {
                                if self.menu.escape() {
                                    self.resume();
                                }
                            } else {
                                self.menu.open(menu::Page::Pause);
                                self.grab(false);
                            }
                        }
                        if code == KeyCode::F7 && !event.repeat {
                            self.menu.open(menu::Page::Seed);
                            self.grab(false);
                        }
                        if code == KeyCode::F6 && !event.repeat {
                            self.set_seed(seed::random());
                        }
                        if code == KeyCode::KeyV && !event.repeat && !self.menu.open {
                            let before = self.settings.clone();
                            self.settings.vsync = !self.settings.vsync;
                            self.apply_settings(&before);
                        }
                    } else {
                        self.keys.remove(&code);
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if self.menu.open {
                    // The menu takes the click; egui has already handled it.
                } else if !self.grabbed {
                    self.grab(true);
                } else {
                    let f = self.forward();
                    let _ = self.to_world.send(Cmd::Dig {
                        eye: [self.pos.x, self.pos.y, self.pos.z],
                        dir: [f.x, f.y, f.z],
                    });
                }
            }
            WindowEvent::Focused(false) => self.grab(false),
            WindowEvent::Moved(_) => {
                // Another monitor may have another refresh rate.
                if let Some(gpu) = self.gpu.as_ref() {
                    let hz = pacing::monitor_hz(&gpu.window);
                    if hz != self.hz {
                        self.hz = hz;
                        self.pacer.set_hz(hz);
                    }
                }
            }
            WindowEvent::RedrawRequested => self.frame(),
            _ => {}
        }
    }
    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event {
            if self.grabbed {
                let look = 0.0022 * self.settings.mouse_sensitivity;
                self.yaw += delta.0 as f32 * look;
                self.pitch = (self.pitch - delta.1 as f32 * look).clamp(-1.5, 1.5);
            }
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.capture.as_ref().is_some_and(|c| c.done) {
            event_loop.exit();
            return;
        }
        if self.want_quit {
            self.shutdown();
            event_loop.exit();
            return;
        }
        if self.capture.is_some() {
            // A hidden window gets no paint events, so capture mode draws from here and keeps polling.
            event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
            self.frame();
        }
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let ground = WorldPlan::new(seed).landmarks[0].ground;
    let settings = Settings::load();
    let view = (settings.view_distance, settings.detail_levels);
    let (to_world, from_world, world_thread) = start_world(seed, view, settings.leaf_quality);
    // Start on the plaza, looking at the cairn (see `village::spawn_view`).
    let (eye, start_yaw, start_pitch) = terrane_core::village::spawn_view(ground);
    let pos = Vec3::new(eye[0], eye[1], eye[2]);
    let _ = to_world.send(Cmd::Camera([pos.x as i32, pos.y as i32, pos.z as i32]));
    let capture_on = std::env::var_os("TERRANE_CAPTURE").is_some();
    let capture = match Capture::from_env(ground) {
        Some(Ok(c)) => Some(c),
        Some(Err(e)) => {
            eprintln!("TERRANE_CAPTURE: {e}");
            std::process::exit(2);
        }
        None => None,
    };
    let mut app = App {
        seed,
        terrain: terrane_core::terrain::Terrain {
            plan: Arc::new(WorldPlan::new(seed)),
        },
        vsync: settings.vsync,
        settings,
        gpu: None,
        to_world,
        from_world,
        world_thread: Some(world_thread),
        retired: Vec::new(),
        pos,
        yaw: start_yaw,
        pitch: start_pitch,
        keys: HashSet::new(),
        grabbed: false,
        last: Instant::now(),
        pacer: pacing::Pacer::new(pacing::FALLBACK_HZ),
        hz: pacing::FALLBACK_HZ,
        last_cell: [i32::MAX; 3],
        frames: 0,
        fps_at: Instant::now(),
        frame_stats: frame_stats::FrameStats::from_env(),
        triangles: 0,
        capture,
        // The title screen opens first, except in capture mode, where the preset picks the screen.
        menu: if capture_on {
            menu::Menu::default()
        } else {
            menu::Menu::title()
        },
        want_quit: false,
    };
    // TERRANE_MENU_THEME=glass draws the menus as liquid glass. Stone is the default.
    app.menu.glass = menu::wanted_by_env();
    let event_loop = EventLoop::new().expect("create event loop");
    event_loop.run_app(&mut app).expect("run");
    // Capture mode leaves without a close event, so stop the world thread here (a no-op otherwise).
    if let Some(t) = app.world_thread.take() {
        let _ = app.to_world.send(Cmd::Quit);
        let _ = t.join();
    }
    for t in app.retired.drain(..) {
        let _ = t.join();
    }
}
