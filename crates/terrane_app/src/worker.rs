//! The world thread. It owns the `World`, follows the camera, meshes the chunks in view and sends them to
//! the render side. Commands come in on a channel (`Cmd`); finished chunks go back as `Msg`.
//! Digging happens here too, because the world is only ever changed on this thread.
use crate::mesh::{expand, Vertex};
use crate::pool::Ranges;
use crate::{memory, water};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use terrane_core::{gencache::GenCache, lod, region::RegionStore, world::World, ChunkPos, CS};

/// The block id of water. Digging ignores it, so the ray passes through the sea.
const WATER: u8 = 17;

pub(crate) enum Cmd {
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

pub(crate) enum Msg {
    Mesh(ChunkPos, Vec<Vertex>, Ranges, water::Extra),
    Drop(ChunkPos),
    /// The solid and water bits of a finest-level chunk, for the player's collision. Sent before its `Mesh`.
    Solid(ChunkPos, Box<crate::player::Bits>),
    Synced(u64),
}

/// Start the world thread for `seed`. Returns its channels and handle.
pub(crate) fn start_world(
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
        eprintln!(
            "8 GB or less of memory: keeping {} MB of chunks in memory",
            budget.world_bytes >> 20
        );
    }
    let mut world =
        World::new(seed, budget.world_bytes, store).with_gen_cache(GenCache::open_default(seed));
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
                    if dig(&mut world, &mut sent, eye, dir) {
                        dirty = true;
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
            // Finest chunks also send their solid and water bits, so the player can walk on what is drawn.
            if p.lod == 0
                && tx
                    .send(Msg::Solid(
                        p,
                        crate::player::Bits::from_chunk(world.chunk(p)),
                    ))
                    .is_err()
            {
                return;
            }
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

/// Carve the first solid block the eye's ray meets: a ball of radius about 3 around it becomes air.
/// Returns true when a block was dug, so the caller re-meshes the chunks it touched.
fn dig(world: &mut World, sent: &mut HashSet<ChunkPos>, eye: [f32; 3], dir: [f32; 3]) -> bool {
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
        return true;
    }
    false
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
}
