//! Stream check: the world thread and the real chunk pool run with no window, along scripted camera paths, and the
//! ground in view is checked ten times a second. Set `TERRANE_STREAM_CHECK=all` (or a comma list of scenario names,
//! see `SCENARIOS`) and start the game binary from an empty folder; it prints one report per scenario and writes
//! `stream_check/<scenario>_*.png` coverage maps and `stream_check/<scenario>.csv` timelines, then exits.
//!
//! Why it exists: every earlier "fixed" claim about chunks and levels of detail rested on capture presets, and a capture
//! shows its chunks at once (`Pool::instant`), so the reveal hold, the ring staging and the stale-chunk rules the player
//! sees were never in the picture. Here the pool runs as in play: the same receive budget per frame, the same reveal
//! clock, the same ring bounds. Only drawing is skipped.
//!
//! What a sample is: a ground point (the generator's surface height) on a grid of four points per chunk side at each
//! level, over the whole view. It is a hole when, for some dither threshold, no level draws it: the chunk that holds the
//! surface at that level has not arrived, is held hidden by its reveal, or the shown ring bounds (`lod::keep`) give the
//! fragment to a level that has no chunk there. It lags when the finest level drawing it is coarser than the level the
//! selection wants there (its "ideal" level; the outer chunk of each ring is left out, the hysteresis band).
//!
//! `TERRANE_STREAM_VIEW=radius,levels` sets the view (default: the settings file). `TERRANE_STREAM_LEAF=0..3`.
//! Run with `TERRANE_NO_GEN_CACHE=1` for cold-world numbers.
use crate::pool::Pool;
use crate::worker::{Cmd, Msg};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use terrane_core::lod::{self, Bounds};
use terrane_core::{ChunkPos, CS};

/// One frame of the check, as at 60 fps.
const FRAME: Duration = Duration::from_micros(16_667);
/// Seconds between two ground checks.
const SAMPLE_EVERY: f32 = 0.1;
/// The receive budget of a frame, as in `app/frame.rs`.
const UPLOAD_MIN_MSGS: u32 = 48;
const UPLOAD_MAX_MSGS: u32 = 1024;
const UPLOAD_BUDGET_SECS: f32 = 0.004;
/// Longest the first view may take to settle before a scenario moves on anyway.
const SETTLE_CAP: f32 = 90.0;
/// Dither thresholds a hole is looked for at (a pixel's threshold is one of 16 values in (0, 1)).
const THRESHOLDS: [f32; 3] = [0.03, 0.5, 0.97];
/// Coverage map size in pixels.
const MAP_PX: usize = 360;

/// How the camera moves in a scenario's middle phase.
#[derive(Clone, Copy)]
enum Move {
    /// Stands where it is.
    Still,
    /// Flies along `dir` (a unit vector) at `speed` blocks a second for `secs`.
    Line {
        dir: [f32; 3],
        speed: f32,
        secs: f32,
    },
    /// One step of this many blocks (a teleport).
    Jump([f32; 3]),
    /// A teleport, a settle there, and a teleport back to where it started (the character select's Play is one).
    JumpBack([f32; 3]),
    /// Back and forth along x, `amp` blocks each way, at `speed` blocks a second, for `secs`.
    Zigzag { amp: f32, speed: f32, secs: f32 },
}

struct Scenario {
    name: &'static str,
    /// Wait for the first view to settle before the move (else the move starts at once, with a new world).
    settle_first: bool,
    /// Eye height above the spawn ground.
    lift: f32,
    moves: Move,
    /// Seconds of standing still after the move.
    still: f32,
}

const SCENARIOS: &[Scenario] = &[
    // A new world: the spawn loads from nothing while the camera stands still.
    Scenario {
        name: "spawn",
        settle_first: false,
        lift: 2.0,
        moves: Move::Still,
        still: 60.0,
    },
    // Standing still once everything is loaded: nothing may unload, nothing may stay missing.
    Scenario {
        name: "stand",
        settle_first: true,
        lift: 2.0,
        moves: Move::Still,
        still: 30.0,
    },
    // Farming while standing still: block edits (dirt placed, tilled, sown, fertilized, broken) over a patch of ground
    // under the camera. Nothing in view may unload or open a hole because of an edit (see `farm_step`).
    Scenario {
        name: "farm",
        settle_first: true,
        lift: 12.0,
        moves: Move::Still,
        still: 50.0,
    },
    // The same walk with no edits: the baseline for "farmwalk".
    Scenario {
        name: "walk",
        settle_first: true,
        lift: 12.0,
        moves: Move::Zigzag {
            amp: 24.0,
            speed: 5.0,
            secs: 60.0,
        },
        still: 20.0,
    },
    // The same edits while walking back and forth (the selection moves, chunks are re-meshed and swapped as well).
    Scenario {
        name: "farmwalk",
        settle_first: true,
        lift: 12.0,
        moves: Move::Zigzag {
            amp: 24.0,
            speed: 5.0,
            secs: 60.0,
        },
        still: 20.0,
    },
    // Flight at the plain fly speed and at the sprint fly speed (terrane_core::player FLY_SPEED, FLY_SPRINT_SPEED).
    Scenario {
        name: "fly34",
        settle_first: true,
        lift: 40.0,
        moves: Move::Line {
            dir: [1.0, 0.0, 0.0],
            speed: 34.0,
            secs: 20.0,
        },
        still: 30.0,
    },
    Scenario {
        name: "fly90",
        settle_first: true,
        lift: 40.0,
        moves: Move::Line {
            dir: [0.6, 0.0, 0.8],
            speed: 90.0,
            secs: 15.0,
        },
        still: 40.0,
    },
    // Flying straight up from the ground.
    Scenario {
        name: "flyup",
        settle_first: true,
        lift: 2.0,
        moves: Move::Line {
            dir: [0.0, 1.0, 0.0],
            speed: 34.0,
            secs: 7.0,
        },
        still: 25.0,
    },
    // Diving from high above (the view settled up there) down to the ground: the finer rings must come in on the way.
    Scenario {
        name: "flydown",
        settle_first: true,
        lift: 300.0,
        moves: Move::Line {
            dir: [0.0, -1.0, 0.0],
            speed: 34.0,
            secs: 8.5,
        },
        still: 25.0,
    },
    // A teleport far away.
    Scenario {
        name: "teleport",
        settle_first: true,
        lift: 30.0,
        moves: Move::Jump([3000.0, 0.0, -1200.0]),
        still: 60.0,
    },
    // A teleport far away and back to the first spot: the ground there must refine again to what a fresh view shows.
    Scenario {
        name: "teleport_back",
        settle_first: true,
        lift: 30.0,
        moves: Move::JumpBack([3000.0, 0.0, -1200.0]),
        still: 150.0,
    },
    // Back and forth over the same ground: ring edges cross and recross.
    Scenario {
        name: "zigzag",
        settle_first: true,
        lift: 30.0,
        moves: Move::Zigzag {
            amp: 60.0,
            speed: 34.0,
            secs: 20.0,
        },
        still: 25.0,
    },
];

/// What a ground sample showed at the last check.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Seen {
    /// Drawn, by this level.
    Drawn(u8),
    /// No level draws it, and some level holds it in a chunk that its reveal still hides.
    HoleHidden,
    /// No level draws it, and no level that could has its chunks.
    HoleMissing,
    /// No level draws it, though some level has its chunks: the ring bounds give it away.
    HoleBounds,
}

/// The chunk pool and what the world thread has sent, as the app keeps them.
struct Screen {
    pool: Pool,
    /// Chunks whose mesh has arrived and not been dropped (an empty mesh too: it is air, not a hole).
    present: HashSet<ChunkPos>,
    rings: Vec<Bounds>,
    /// Finest chunks whose solid bits arrived (the app sets the body down on those).
    solid: HashSet<ChunkPos>,
    stats: Option<crate::worker::WorldStats>,
    drops: u32,
    meshes: u32,
    /// Meshes of chunks already on screen (a remesh: new walls, new leaf cards, a level swap of a neighbour).
    remeshes: u32,
    /// Drops of chunks the harness's own selection still wants (with the world thread's hysteresis).
    wanted_drops: u32,
}

impl Screen {
    fn visible(&self, p: ChunkPos) -> bool {
        self.present.contains(&p) && self.pool.chunks.get(&p).is_none_or(|e| !e.hidden)
    }

    fn hidden(&self, p: ChunkPos) -> bool {
        self.present.contains(&p) && self.pool.chunks.get(&p).is_some_and(|e| e.hidden)
    }

    /// The chunks of level `l` that hold the surface at `(x, h, z)`, within two of the level's cells up or down.
    fn surface_chunks(l: u8, x: i32, h: i32, z: i32) -> Vec<ChunkPos> {
        let cell = 1i32 << l;
        let size = CS as i32 * cell;
        let top = (terrane_core::BUILD_TOP_Y - 1).div_euclid(size);
        let lo = (h - 2 * cell)
            .div_euclid(size)
            .max(terrane_core::BUILD_MIN_Y.div_euclid(size));
        let hi = (h + 2 * cell).div_euclid(size).min(top);
        (lo..=hi)
            .map(|y| ChunkPos::new(l, x.div_euclid(size), y, z.div_euclid(size)))
            .collect()
    }

    /// Whether level `l` keeps the fragment at `p`, with the coverage mask its chunk there draws with (as the shaders).
    fn keeps(&self, l: u8, p: [f32; 3], t: f32) -> bool {
        if self.rings.is_empty() {
            return true;
        }
        let size = (CS as i32) << l;
        let c = ChunkPos::new(
            l,
            (p[0].floor() as i32).div_euclid(size),
            (p[1].floor() as i32).div_euclid(size),
            (p[2].floor() as i32).div_euclid(size),
        );
        let m = self
            .pool
            .chunks
            .get(&c)
            .map_or_else(|| self.pool.cover_mask(c), |e| e.mask_bits());
        let o = lod::octant(l, p);
        lod::keep_masked(
            &self.rings,
            l as usize,
            p,
            t,
            (m >> o) & 1 == 1,
            m & crate::pool::PARENT_BIT != 0,
        )
    }

    /// What the ground at `(x, h, z)` shows (`h` is the top block's height).
    fn see(
        &self,
        x: i32,
        h: i32,
        z: i32,
        levels: u8,
        sel: &HashSet<ChunkPos>,
    ) -> (Seen, [bool; 8]) {
        let p = lod::face_point([x as f32 + 0.5, h as f32 + 1.0, z as f32 + 0.5], 2);
        let mut has = [false; 8];
        let mut any_hidden = false;
        for l in 0..levels {
            // Only the chunks this level's selection holds: one it leaves out is drawn by another level.
            let cs: Vec<ChunkPos> = Self::surface_chunks(l, x, h, z)
                .into_iter()
                .filter(|c| sel.contains(c) || self.present.contains(c))
                .collect();
            has[l as usize] = !cs.is_empty() && cs.iter().all(|c| self.visible(*c));
            any_hidden |= cs.iter().any(|c| self.hidden(*c));
        }
        let mut drawn = None;
        for l in 0..levels {
            if has[l as usize] && self.keeps(l, p, 0.0) {
                drawn = Some(l);
                break;
            }
        }
        let hole = THRESHOLDS
            .iter()
            .any(|&t| !(0..levels).any(|l| has[l as usize] && self.keeps(l, p, t)));
        if !hole {
            if let Some(l) = drawn {
                return (Seen::Drawn(l), has);
            }
        }
        let seen = if any_hidden {
            Seen::HoleHidden
        } else if has.iter().any(|h| *h) {
            Seen::HoleBounds
        } else {
            Seen::HoleMissing
        };
        (seen, has)
    }
}

/// One check of the ground.
#[derive(Clone, Copy, Default)]
struct Check {
    t: f32,
    samples: u32,
    holes: u32,
    hidden_holes: u32,
    bounds_holes: u32,
    lag: u32,
    /// Lagging samples whose ideal level has its chunks on screen (held back by the shown ring bounds).
    lag_bounds: u32,
    /// Samples that could lag (not in a ring's outer band).
    lag_base: u32,
    /// The same counts for the samples in front of the player (within 60 degrees of `Run::look`).
    front_samples: u32,
    front_holes: u32,
    front_lag: u32,
    front_base: u32,
    /// Samples drawn at a different level than at the last check (a level switch the player can see).
    switches: u32,
    /// Switches where the new level's chunks were already there at the last check: the ring bounds moved (a ring pop),
    /// not a chunk arriving.
    ring_switches: u32,
    hidden_chunks: u32,
    queued: u32,
    upload_ms: f32,
}

#[derive(Default)]
struct PhaseLog {
    checks: Vec<Check>,
    frame_ms: Vec<f32>,
    drops: u32,
    wanted_drops: u32,
    meshes: u32,
    /// Meshes of chunks already on screen (a remesh: new walls, new leaf cards, a level swap of a neighbour).
    remeshes: u32,
    world_holes: u32,
}

/// The ground sample grid for one view, with the ideal level of each point.
struct Grid {
    points: Vec<(i32, i32, u8, bool)>, // x, z, ideal level, counts for lag
}

fn grid(bounds: &[Bounds]) -> Grid {
    let mut points = Vec::new();
    for (l, b) in bounds.iter().enumerate() {
        let size = b.size as i32;
        let step = (size / 4).max(1);
        let finer = if l > 0 { Some(bounds[l - 1]) } else { None };
        let x0 = (b.lo[0] as i32).div_euclid(step) * step;
        let z0 = (b.lo[2] as i32).div_euclid(step) * step;
        let mut x = x0;
        while x < b.hi[0] as i32 {
            let mut z = z0;
            while z < b.hi[2] as i32 {
                let (px, pz) = (x + step / 2, z + step / 2);
                let inside = |f: &Bounds| {
                    (px as f32) >= f.lo[0]
                        && (px as f32) < f.hi[0]
                        && (pz as f32) >= f.lo[2]
                        && (pz as f32) < f.hi[2]
                };
                if !finer.as_ref().is_some_and(inside) {
                    let inset = (px as f32 - b.lo[0])
                        .min(b.hi[0] - px as f32)
                        .min(pz as f32 - b.lo[2])
                        .min(b.hi[2] - pz as f32);
                    points.push((px, pz, l as u8, inset >= b.size));
                }
                z += step;
            }
            x += step;
        }
    }
    Grid { points }
}

/// The finest level whose ring box holds `p` (in all three axes), and whether `p` is a whole chunk of that level in
/// from the box's horizontal edge (outside the hysteresis band, so it can count as lagging).
fn ideal_level(bounds: &[Bounds], p: [f32; 3]) -> Option<(u8, bool)> {
    bounds.iter().enumerate().find_map(|(l, b)| {
        let inside = (0..3).all(|a| p[a] >= b.lo[a] && p[a] < b.hi[a]);
        inside.then(|| {
            let inset = (p[0] - b.lo[0])
                .min(b.hi[0] - p[0])
                .min(p[2] - b.lo[2])
                .min(b.hi[2] - p[2]);
            (l as u8, inset >= b.size)
        })
    })
}

struct Run<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    to_world: std::sync::mpsc::Sender<Cmd>,
    from_world: std::sync::mpsc::Receiver<Msg>,
    backlog: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    thread: Option<std::thread::JoinHandle<()>>,
    screen: Screen,
    gen: terrane_core::gen::Generator,
    heights: HashMap<(i32, i32), i32>,
    view: (i32, u8),
    hold: lod::Hold,
    hold_cam: [i32; 3],
    sent_cam: [i32; 3],
    clock: Instant,
    last_seen: HashMap<(u8, i32, i32), Seen>,
    /// The selection the world thread's `Hold` makes for the same camera (reselected after the same 4-block step).
    sel: HashSet<ChunkPos>,
    /// Where the player looks (horizontal unit vector): along the flight, kept after it stops. `None` before any move.
    look: Option<[f32; 2]>,
    /// The camera at the last frame.
    eye: [f32; 3],
    /// The level each ground sample showed at the last check, to count how many switch level at once (a pop).
    prev_level: HashMap<(i32, i32), (u8, [bool; 8])>,
    /// The "farm" scenario: the last edit step sent, and the number of edit commands sent.
    farm_done: Option<usize>,
    edits: usize,
}

impl<'a> Run<'a> {
    fn height(&mut self, x: i32, z: i32) -> i32 {
        let gen = &self.gen;
        *self
            .heights
            .entry((x, z))
            .or_insert_with(|| (gen.terrain.height(x as f32, z as f32).0.floor() as i32).max(0))
    }

    /// One frame: the camera goes to the world thread, finished chunks come in under the frame's budget, the pool's
    /// clock moves on. Returns the milliseconds the receive took.
    fn frame(&mut self, cam: [f32; 3], dt: f32) -> f32 {
        self.eye = cam;
        let c = cam.map(|v| v.floor() as i32);
        if c != self.sent_cam {
            self.sent_cam = c;
            let _ = self.to_world.send(Cmd::Camera(c));
        }
        let moved = (0..3)
            .map(|a| (c[a] - self.hold_cam[a]).abs())
            .max()
            .unwrap_or(0);
        if moved >= 4 {
            self.hold_cam = c;
            self.sel = self
                .hold
                .select((c[0], c[1], c[2]), self.view.0, self.view.1)
                .into_iter()
                .collect();
        }
        let t = Instant::now();
        for n in 0..UPLOAD_MAX_MSGS {
            if n >= UPLOAD_MIN_MSGS && t.elapsed().as_secs_f32() > UPLOAD_BUDGET_SECS {
                break;
            }
            let Ok(m) = self.from_world.try_recv() else {
                break;
            };
            if matches!(m, Msg::Mesh(..) | Msg::Solid(..) | Msg::Props(..)) {
                self.backlog.fetch_sub(1, Ordering::Relaxed);
            }
            match m {
                Msg::Pending(b) => self.screen.pool.set_pending(b),
                Msg::Mesh(p, verts, ranges, _extra, lamps) => {
                    self.screen.meshes += 1;
                    if self.screen.present.contains(&p) {
                        self.screen.remeshes += 1;
                    }
                    self.screen.present.insert(p);
                    self.screen.pool.insert(
                        self.device,
                        self.queue,
                        p,
                        bytemuck::cast_slice(&verts),
                        ranges,
                        lamps,
                        &[],
                    );
                }
                Msg::Drop(p) => {
                    self.screen.drops += 1;
                    let still_wanted = {
                        let b = self.hold.bounds(self.view.0);
                        lod::drawn_under(&b, p)
                    };
                    if still_wanted {
                        self.screen.wanted_drops += 1;
                    }
                    self.screen.present.remove(&p);
                    self.screen.pool.remove(self.queue, p);
                    if p.lod == 0 {
                        self.screen.solid.remove(&p);
                    }
                }
                Msg::Solid(p, _) => {
                    self.screen.solid.insert(p);
                }
                Msg::Rings(b) => {
                    self.screen.pool.set_rings(self.queue, &b);
                    self.screen.rings = b;
                }
                Msg::Stats(s) => self.screen.stats = Some(s),
                _ => {}
            }
        }
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        self.screen.pool.set_origin(cam);
        // The app holds the reveal clock until the body is set down on the spawn ground (its chunk has arrived).
        let foot = ChunkPos::new(
            0,
            c[0].div_euclid(CS as i32),
            (c[1] - 3).div_euclid(CS as i32),
            c[2].div_euclid(CS as i32),
        );
        let held = !self.screen.solid.contains(&foot);
        self.screen.pool.advance_held(self.queue, dt, held);
        self.queue.submit([]);
        let _ = self.device.poll(wgpu::PollType::Poll);
        ms
    }

    fn check(&mut self, t: f32) -> Check {
        let bounds = self.hold.bounds(self.view.0);
        let g = grid(&bounds);
        let levels = self.view.1;
        let limit = crate::worker::world_limit();
        let mut c = Check {
            t,
            ..Default::default()
        };
        self.last_seen.clear();
        for (x, z, ideal, lagbase) in g.points {
            if !limit.contains_chunk(ChunkPos::new(
                0,
                x.div_euclid(CS as i32),
                0,
                z.div_euclid(CS as i32),
            )) {
                continue;
            }
            let h = self.height(x, z);
            let grid_level = ideal;
            let (ideal, lagbase) =
                ideal_level(&bounds, [x as f32 + 0.5, h as f32 + 0.99, z as f32 + 0.5])
                    .unwrap_or((ideal, lagbase));
            let (seen, has) = self.screen.see(x, h, z, levels, &self.sel);
            c.samples += 1;
            let front = self.look.is_some_and(|l| {
                let (dx, dz) = (x as f32 + 0.5 - self.eye[0], z as f32 + 0.5 - self.eye[2]);
                let d = (dx * dx + dz * dz).sqrt().max(1e-3);
                (dx * l[0] + dz * l[1]) / d >= 0.5
            });
            if front {
                c.front_samples += 1;
                match seen {
                    Seen::Drawn(l) => {
                        if lagbase {
                            c.front_base += 1;
                            if l > ideal {
                                c.front_lag += 1;
                            }
                        }
                    }
                    _ => {
                        c.front_holes += 1;
                        if lagbase {
                            c.front_base += 1;
                        }
                    }
                }
            }
            if let Seen::Drawn(l) = seen {
                if let Some((old, old_has)) = self.prev_level.insert((x, z), (l, has)) {
                    if old != l {
                        c.switches += 1;
                        if old_has[l as usize] {
                            c.ring_switches += 1;
                        }
                    }
                }
            }
            match seen {
                Seen::Drawn(l) => {
                    if lagbase {
                        c.lag_base += 1;
                        if l > ideal {
                            c.lag += 1;
                            // The ideal level's chunks are there, but the shown ring bounds do not let them draw.
                            if has[ideal as usize] {
                                c.lag_bounds += 1;
                            }
                        }
                    }
                }
                s => {
                    c.holes += 1;
                    if s == Seen::HoleHidden {
                        c.hidden_holes += 1;
                    }
                    if s == Seen::HoleBounds {
                        c.bounds_holes += 1;
                    }
                    if lagbase {
                        c.lag_base += 1;
                    }
                }
            }
            let step = ((CS as i32) << grid_level) / 4;
            // The map colours by how far the drawn level is from the ideal one; keep the drawn level relative to it.
            let shown = match seen {
                Seen::Drawn(l) => Seen::Drawn(grid_level + l.saturating_sub(ideal)),
                s => s,
            };
            self.last_seen
                .insert((grid_level, x.div_euclid(step), z.div_euclid(step)), shown);
        }
        c.hidden_chunks = self
            .screen
            .pool
            .chunks
            .values()
            .filter(|e| e.hidden)
            .count() as u32;
        c.queued = self.screen.stats.map_or(0, |s| s.queued as u32);
        c
    }

    /// The samples that are still wrong, for the report: up to `n` of them, with what each level holds there.
    fn wrong(&mut self, n: usize) -> Vec<String> {
        self.wrong_where(n, false)
    }

    /// `wrong`, holes only when `holes` is set.
    fn wrong_where(&mut self, n: usize, holes: bool) -> Vec<String> {
        let bounds = self.hold.bounds(self.view.0);
        let g = grid(&bounds);
        let levels = self.view.1;
        let mut out = Vec::new();
        for (x, z, ideal, lagbase) in g.points {
            if out.len() >= n {
                break;
            }
            let h = self.height(x, z);
            let (ideal, lagbase) =
                ideal_level(&bounds, [x as f32 + 0.5, h as f32 + 0.99, z as f32 + 0.5])
                    .unwrap_or((ideal, lagbase));
            let (seen, _) = self.screen.see(x, h, z, levels, &self.sel);
            // The world's own rings (the last `Msg::Rings`) can sit a ring step away from this harness's, because the
            // world moved them with the flight lead (`TERRANE_RING_LEAD`) and `Hold` keeps them until the camera moves.
            // Ground right for those rings is not wrong.
            let own = ideal_level(
                &self.screen.rings,
                [x as f32 + 0.5, h as f32 + 0.99, z as f32 + 0.5],
            )
            .map(|(l, _)| l);
            let bad = match seen {
                Seen::Drawn(l) => !holes && lagbase && l > ideal && own.map_or(true, |o| l > o),
                // Outside every one of the world's own rings: beyond its view edge, not a hole.
                _ => self.screen.rings.is_empty() || own.is_some(),
            };
            if !bad {
                continue;
            }
            let mut s = format!("({x},{h},{z}) ideal {ideal} {seen:?}:");
            for l in 0..levels {
                for p in Screen::surface_chunks(l, x, h, z) {
                    let state = if self.screen.hidden(p) {
                        "hidden"
                    } else if self.screen.visible(p) {
                        "shown"
                    } else {
                        "absent"
                    };
                    let mask = self.screen.pool.chunks.get(&p).map(|e| e.mask_bits());
                    let _ = write!(s, " L{l}[{},{},{}]={state}", p.x, p.y, p.z);
                    if let Some(m) = mask {
                        let q =
                            lod::face_point([x as f32 + 0.5, h as f32 + 1.0, z as f32 + 0.5], 2);
                        let o = lod::octant(l, q);
                        let k: Vec<bool> = THRESHOLDS
                            .iter()
                            .map(|&t| {
                                self.screen.rings.is_empty()
                                    || lod::keep_masked(
                                        &self.screen.rings,
                                        l as usize,
                                        q,
                                        t,
                                        (m >> o) & 1 == 1,
                                        m & 256 != 0,
                                    )
                            })
                            .collect();
                        let _ = write!(s, "(mask {m:03x} oct {o} keep {k:?})");
                    }
                }
            }
            out.push(s);
        }
        out
    }

    /// A top-down map of the last check: distance from the camera on a log scale, so the near rings get room.
    /// Debug: for every drawn chunk whose coverage mask is not full, why (child missing, hidden, outside the rings).
    fn mask_census(&self) {
        let pool = &self.screen.pool;
        let rings = &self.screen.rings;
        let inside = |l: usize, p: ChunkPos| {
            let size = ((CS as i32) << p.lod) as f32;
            let c = [
                (p.x as f32 + 0.5) * size,
                (p.y as f32 + 0.5) * size,
                (p.z as f32 + 0.5) * size,
            ];
            rings
                .get(l)
                .is_some_and(|b| (0..3).all(|a| c[a] > b.lo[a] && c[a] < b.hi[a]))
        };
        let mut counts: std::collections::BTreeMap<String, u32> = Default::default();
        let mut shown = 0;
        for (&p, e) in &pool.chunks {
            if e.hidden {
                continue;
            }
            let m = e.mask_bits();
            if p.lod > 0 {
                for o in 0..8u32 {
                    if m & (1 << o) != 0 {
                        continue;
                    }
                    let c = ChunkPos::new(
                        p.lod - 1,
                        p.x * 2 + (o & 1) as i32,
                        p.y * 2 + ((o >> 1) & 1) as i32,
                        p.z * 2 + ((o >> 2) & 1) as i32,
                    );
                    let key = format!(
                        "octant lod{} child {} {}",
                        p.lod,
                        if self.screen.present.contains(&c) {
                            "present"
                        } else {
                            "absent"
                        },
                        if inside(c.lod as usize, c) {
                            "in-fine-box"
                        } else {
                            "outside-fine-box"
                        }
                    );
                    *counts.entry(key.clone()).or_default() += 1;
                    if shown < 12 && inside(c.lod as usize, c) {
                        shown += 1;
                        eprintln!(
                            "  mask census: {p:?} octant {o} child {c:?} present {}",
                            self.screen.present.contains(&c)
                        );
                    }
                }
            }
            if m & (1 << 8) == 0 && (p.lod as usize) + 1 < rings.len() {
                let q = ChunkPos::new(p.lod + 1, p.x >> 1, p.y >> 1, p.z >> 1);
                let key = format!(
                    "parent lod{} {} {}",
                    p.lod,
                    if self.screen.present.contains(&q) {
                        "present"
                    } else {
                        "absent"
                    },
                    if inside(q.lod as usize, q) {
                        "in-box"
                    } else {
                        "outside-box"
                    }
                );
                *counts.entry(key).or_default() += 1;
                if !self.screen.present.contains(&q) {
                    let f = &rings[p.lod as usize];
                    let size = ((CS as i32) << p.lod) as f32;
                    let lo = [p.x as f32 * size, p.z as f32 * size];
                    let hi = [lo[0] + size, lo[1] + size];
                    // Smallest horizontal inset of any point of the chunk, in coarse sizes.
                    let ins = (lo[0] - f.lo[0])
                        .min(f.hi[0] - hi[0])
                        .min(lo[1] - f.lo[2])
                        .min(f.hi[2] - hi[1]);
                    let band = ins < rings[p.lod as usize + 1].size;
                    *counts
                        .entry(format!(
                            "parent lod{} absent, chunk in fade band: {band}",
                            p.lod
                        ))
                        .or_default() += 1;
                    if band && shown < 24 {
                        shown += 1;
                        eprintln!(
                            "  mask census: band chunk {p:?} parent {q:?} inset {ins} fine box y {}..{} coarse box y {}..{} parent sent {}",
                            f.lo[1], f.hi[1], rings[p.lod as usize + 1].lo[1], rings[p.lod as usize + 1].hi[1],
                            self.screen.present.contains(&q)
                        );
                    }
                }
            }
        }
        for (k, n) in counts {
            eprintln!("  mask census: {k}: {n}");
        }
    }

    fn map(&self, cam: [f32; 3], path: &str) {
        let bounds = self.hold.bounds(self.view.0);
        let Some(outer) = bounds.last() else { return };
        let reach = (outer.hi[0] - cam[0])
            .max(cam[0] - outer.lo[0])
            .max(outer.hi[2] - cam[2])
            .max(cam[2] - outer.lo[2]);
        let a = 48.0f32;
        let r_px = MAP_PX as f32 / 2.0;
        let mut rgb = vec![0u8; MAP_PX * MAP_PX * 3];
        for py in 0..MAP_PX {
            for px in 0..MAP_PX {
                let dx = px as f32 + 0.5 - r_px;
                let dy = py as f32 + 0.5 - r_px;
                let r = (dx * dx + dy * dy).sqrt();
                let d = a * ((1.0 + reach / a).powf(r / r_px) - 1.0);
                let (wx, wz) = if r > 0.0 {
                    (cam[0] + d * dx / r, cam[2] + d * dy / r)
                } else {
                    (cam[0], cam[2])
                };
                // The level whose ring owns this point: the finest whose box holds it.
                let lvl = bounds
                    .iter()
                    .position(|b| wx >= b.lo[0] && wx < b.hi[0] && wz >= b.lo[2] && wz < b.hi[2]);
                let colour = match lvl {
                    None => [24, 22, 40],
                    Some(l) => {
                        let step = ((CS as i32) << l) / 4;
                        let key = (
                            l as u8,
                            (wx.floor() as i32).div_euclid(step),
                            (wz.floor() as i32).div_euclid(step),
                        );
                        match self.last_seen.get(&key) {
                            Some(Seen::Drawn(got)) => match got.saturating_sub(l as u8) {
                                0 => [96, 176, 104],
                                1 => [214, 196, 92],
                                2 => [226, 140, 64],
                                _ => [150, 92, 60],
                            },
                            Some(Seen::HoleHidden) => [196, 84, 200],
                            Some(Seen::HoleBounds) => [80, 150, 236],
                            Some(Seen::HoleMissing) => [222, 52, 52],
                            None => [44, 40, 64],
                        }
                    }
                };
                let i = (py * MAP_PX + px) * 3;
                rgb[i..i + 3].copy_from_slice(&colour);
            }
        }
        // The camera.
        for oy in -2i32..=2 {
            for ox in -2i32..=2 {
                let (x, y) = ((r_px as i32 + ox) as usize, (r_px as i32 + oy) as usize);
                let i = (y * MAP_PX + x) * 3;
                rgb[i..i + 3].copy_from_slice(&[255, 255, 255]);
            }
        }
        if let Ok(f) = std::fs::File::create(path) {
            let mut enc =
                png::Encoder::new(std::io::BufWriter::new(f), MAP_PX as u32, MAP_PX as u32);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            if let Ok(mut w) = enc.write_header() {
                let _ = w.write_image_data(&rgb);
            }
        }
    }
}

impl Drop for Run<'_> {
    fn drop(&mut self) {
        let _ = self.to_world.send(Cmd::Quit);
        // Drain so the world thread is never blocked on a full channel while it quits.
        let deadline = Instant::now() + Duration::from_secs(20);
        if let Some(t) = self.thread.take() {
            while !t.is_finished() && Instant::now() < deadline {
                while self.from_world.try_recv().is_ok() {}
                std::thread::sleep(Duration::from_millis(5));
            }
            if t.is_finished() {
                let _ = t.join();
            }
        }
    }
}

fn device() -> (wgpu::Device, wgpu::Queue, String) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .expect("stream check: no GPU adapter");
    let name = adapter.get_info().name;
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("stream check: no device");
    (device, queue, name)
}

fn fringe_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("stream check fringe"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}

fn pct(n: u32, of: u32) -> f32 {
    if of == 0 {
        0.0
    } else {
        100.0 * n as f32 / of as f32
    }
}

/// Seconds into the phase after which `bad` never held again (0 when it never held; the phase length when it held to the
/// end, marked with `end`).
fn clear_after(checks: &[Check], bad: impl Fn(&Check) -> bool) -> (f32, bool) {
    match checks.iter().rposition(&bad) {
        None => (0.0, false),
        Some(i) if i + 1 == checks.len() => (checks[i].t, true),
        Some(i) => (checks[i + 1].t, false),
    }
}

fn summarize(name: &str, phase: &str, log: &PhaseLog) -> String {
    let n = log.checks.len().max(1) as f32;
    let mean = |f: &dyn Fn(&Check) -> f32| log.checks.iter().map(f).sum::<f32>() / n;
    let max = |f: &dyn Fn(&Check) -> f32| log.checks.iter().map(f).fold(0.0, f32::max);
    let hole = |c: &Check| pct(c.holes, c.samples);
    let lag = |c: &Check| pct(c.lag, c.lag_base);
    let (t_hole, hole_end) = clear_after(&log.checks, |c| c.holes > 0);
    let (t_lag, lag_end) = clear_after(&log.checks, |c| pct(c.lag, c.lag_base) > 0.5);
    let fronted = log
        .checks
        .iter()
        .filter(|c| c.front_samples > 0)
        .count()
        .max(1) as f32;
    let front_hole = log
        .checks
        .iter()
        .map(|c| pct(c.front_holes, c.front_samples))
        .sum::<f32>()
        / fronted;
    let front_lag = log
        .checks
        .iter()
        .map(|c| pct(c.front_lag, c.front_base))
        .sum::<f32>()
        / fronted;
    let mut f = log.frame_ms.clone();
    f.sort_by(|a, b| a.total_cmp(b));
    let p99 = f.get(f.len() * 99 / 100).copied().unwrap_or(0.0);
    let fmax = f.last().copied().unwrap_or(0.0);
    let last = log.checks.last().copied().unwrap_or_default();
    format!(
        "{name:9} {phase:6} holes mean {:5.2}% max {:5.1}% (hidden {:4.1}% bounds {:4.1}%) clear {:5.1}s{} | lag mean {:5.2}% (bounds {:4.1}%) max {:5.1}% clear {:5.1}s{} | end holes {} lag {} hidden {} | drops {} wanted-drops {} world-holes {} meshes {} (remeshes {}) | recv p99 {:.1} ms max {:.1} ms | front holes {:5.2}% lag {:5.2}% | switches mean {:5.2}% max {:5.2}% per check (ring moves mean {:5.3}% max {:5.2}%)",
        mean(&hole),
        max(&hole),
        mean(&|c| pct(c.hidden_holes, c.samples)),
        mean(&|c| pct(c.bounds_holes, c.samples)),
        t_hole,
        if hole_end { " NEVER" } else { "" },
        mean(&lag),
        mean(&|c| pct(c.lag_bounds, c.lag_base)),
        max(&lag),
        t_lag,
        if lag_end { " NEVER" } else { "" },
        last.holes,
        last.lag,
        last.hidden_chunks,
        log.drops,
        log.wanted_drops,
        log.world_holes,
        log.meshes,
        log.remeshes,
        p99,
        fmax,
        front_hole,
        front_lag,
        mean(&|c| pct(c.switches, c.samples)),
        max(&|c| pct(c.switches, c.samples)),
        mean(&|c| pct(c.ring_switches, c.samples)),
        max(&|c| pct(c.ring_switches, c.samples)),
    )
}

/// Runs the check (see the module doc) and returns the process exit code.
pub fn main(seed: u64, list: &str, view: (i32, u8), leaf: u8) -> i32 {
    let view = std::env::var("TERRANE_STREAM_VIEW")
        .ok()
        .and_then(|v| {
            let (r, l) = v.split_once(',')?;
            Some((r.trim().parse().ok()?, l.trim().parse().ok()?))
        })
        .unwrap_or(view);
    let leaf = std::env::var("TERRANE_STREAM_LEAF")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(leaf);
    let (device, queue, adapter) = device();
    let layout = fringe_layout(&device);
    let _ = std::fs::create_dir_all("stream_check");
    let threads = std::thread::available_parallelism().map_or(0, |n| n.get());
    let mut report = format!(
        "stream check: seed {seed}, view {} chunks x {} levels, leaf {leaf}, {threads} logical cores, adapter {adapter}, gen cache {}\n",
        view.0,
        view.1,
        if std::env::var_os("TERRANE_NO_GEN_CACHE").is_some() { "off" } else { "on" }
    );
    eprint!("{report}");
    let plan = crate::worker::plan_for(seed);
    let ground = plan.landmarks.first().map_or(64.0, |l| l.ground as f32);
    for sc in SCENARIOS
        .iter()
        .filter(|s| list == "all" || list.split(',').any(|n| n.trim() == s.name))
    {
        let (to_world, from_world, thread, _link, backlog) =
            crate::worker::start_world(seed, view, leaf, Some(plan.clone()));
        // `TERRANE_STREAM_AT=x,y,z` starts every scenario there instead (debugging a capture's view).
        let at: Option<Vec<f32>> = std::env::var("TERRANE_STREAM_AT")
            .ok()
            .map(|v| v.split(',').filter_map(|n| n.trim().parse().ok()).collect());
        let start = match at.as_deref() {
            Some(&[x, y, z]) => [x, y, z],
            _ => [0.5, ground + sc.lift, 0.5],
        };
        let mut run = Run {
            device: &device,
            queue: &queue,
            to_world,
            from_world,
            backlog,
            thread: Some(thread),
            screen: Screen {
                pool: Pool::configured(layout.clone(), false),
                present: HashSet::new(),
                rings: Vec::new(),
                solid: HashSet::new(),
                stats: None,
                drops: 0,
                meshes: 0,
                remeshes: 0,
                wanted_drops: 0,
            },
            gen: terrane_core::gen::Generator::new(plan.clone()),
            heights: HashMap::new(),
            view,
            hold: lod::Hold::default(),
            hold_cam: [i32::MIN / 2; 3],
            sent_cam: [i32::MIN; 3],
            look: None,
            prev_level: HashMap::new(),
            eye: [0.0; 3],
            clock: Instant::now(),
            last_seen: HashMap::new(),
            sel: HashSet::new(),
            farm_done: None,
            edits: 0,
        };
        let mut csv = String::from("phase,t,samples,holes,hidden_holes,bounds_holes,lag,lag_bounds,lag_base,hidden_chunks,queued,recv_ms\n");
        let mut cam = start;
        let mut phases: Vec<(&str, PhaseLog)> = Vec::new();
        // Phase 1: the first view (a new world), unless the scenario measures it itself.
        let mut first_settle = None;
        if sc.settle_first {
            let log = run_phase(
                &mut run,
                sc.name,
                "settle",
                &mut csv,
                &mut cam,
                Move::Still,
                SETTLE_CAP,
                true,
                &[],
            );
            first_settle = log.checks.last().map(|c| c.t);
            phases.push(("settle", log));
        }
        let shots_move: &[f32] = &[0.5, 1.0, 2.0, 4.0, 8.0, 12.0];
        let shots_still: &[f32] = &[0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 30.0];
        if !matches!(sc.moves, Move::Still) {
            let secs = match sc.moves {
                Move::Line { secs, .. } | Move::Zigzag { secs, .. } => secs,
                _ => 0.0,
            };
            if let Move::Jump(d) | Move::JumpBack(d) = sc.moves {
                for a in 0..3 {
                    cam[a] += d[a];
                }
                let log = run_phase(
                    &mut run,
                    sc.name,
                    "jump",
                    &mut csv,
                    &mut cam,
                    Move::Still,
                    sc.still,
                    false,
                    shots_still,
                );
                phases.push(("jump", log));
                if matches!(sc.moves, Move::JumpBack(_)) {
                    for a in 0..3 {
                        cam[a] -= d[a];
                    }
                    let log = run_phase(
                        &mut run,
                        sc.name,
                        "back",
                        &mut csv,
                        &mut cam,
                        Move::Still,
                        sc.still,
                        false,
                        shots_still,
                    );
                    phases.push(("back", log));
                }
            } else {
                let log = run_phase(
                    &mut run, sc.name, "move", &mut csv, &mut cam, sc.moves, secs, false,
                    shots_move,
                );
                phases.push(("move", log));
            }
        }
        if !matches!(sc.moves, Move::Jump(_) | Move::JumpBack(_)) {
            let log = run_phase(
                &mut run,
                sc.name,
                "still",
                &mut csv,
                &mut cam,
                Move::Still,
                sc.still,
                false,
                shots_still,
            );
            phases.push(("still", log));
        }
        for (phase, log) in &phases {
            let line = summarize(sc.name, phase, log);
            eprintln!("{line}");
            report.push_str(&line);
            report.push('\n');
        }
        if let Some(t) = first_settle {
            let line = format!("{:9} first view settled in {t:.1} s", sc.name);
            eprintln!("{line}");
            report.push_str(&line);
            report.push('\n');
        }
        let wrong = run.wrong(8);
        for w in &wrong {
            let line = format!("{:9}   still wrong at the end: {w}", sc.name);
            eprintln!("{line}");
            report.push_str(&line);
            report.push('\n');
        }
        let _ = std::fs::write(format!("stream_check/{}.csv", sc.name), csv);
        drop(run);
    }
    let _ = std::fs::write("stream_check/report.txt", &report);
    0
}

/// Farming edits for the "farm" scenario: every 0.2 s one command on a 6 x 6 patch of ground under the camera, aimed
/// straight down from 20 blocks up (the world's reach is raised to match). Per cell, in order: place dirt, till it, sow,
/// fertilize three times, break the crop. Each command re-meshes the chunks around the cell.
fn farm_step(run: &mut Run, cam: [f32; 3], t: f32) {
    use crate::worker::UseKind;
    const OPS: usize = 7;
    let n = (t / 0.2) as usize;
    if run.farm_done == Some(n) {
        return;
    }
    run.farm_done = Some(n);
    if n == 0 {
        let _ = run.to_world.send(Cmd::Reach(60.0));
    }
    let cell = (n / OPS) % 36;
    let cx = cam[0].floor() as i32 - 3 + (cell % 6) as i32;
    let cz = cam[2].floor() as i32 - 3 + (cell / 6) as i32;
    let eye = [cx as f32 + 0.5, cam[1] + 20.0, cz as f32 + 0.5];
    let dir = [0.0, -1.0, 0.0];
    let use_ = |kind| Cmd::Use {
        eye,
        dir,
        kind,
        slot: None,
    };
    let cmd = match n % OPS {
        0 => Cmd::Place {
            eye,
            dir,
            block: terrane_core::block::Block::Dirt as _,
            slot: None,
            sneak: false,
        },
        1 => use_(UseKind::Till),
        2 => use_(UseKind::Plant(0)),
        3..=5 => use_(UseKind::Fertilize),
        _ => Cmd::Break {
            eye,
            dir,
            expect: None,
            sweep: 1.0,
            reap: 0.0,
        },
    };
    run.edits += 1;
    let _ = run.to_world.send(cmd);
}

/// Runs one phase for `secs` seconds (or, with `until_settled`, until the view is settled, at most `secs`), moving the
/// camera by `moves`. Writes the coverage map at the `shots` times.
#[allow(clippy::too_many_arguments)]
fn run_phase(
    run: &mut Run,
    scenario: &str,
    phase: &str,
    csv: &mut String,
    cam: &mut [f32; 3],
    moves: Move,
    secs: f32,
    until_settled: bool,
    shots: &[f32],
) -> PhaseLog {
    let mut log = PhaseLog::default();
    let begin = Instant::now();
    let (drops0, wanted0, meshes0) = (run.screen.drops, run.screen.wanted_drops, run.screen.meshes);
    let remeshes0 = run.screen.remeshes;
    let world_holes0 = run.screen.stats.map_or(0, |s| s.holes);
    let origin = *cam;
    let mut next_check = 0.0f32;
    let mut shot = 0usize;
    let mut last = Instant::now();
    let mut good_for = 0u32;
    loop {
        let t = begin.elapsed().as_secs_f32();
        if t >= secs {
            break;
        }
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        match moves {
            Move::Line { dir, speed, .. } => {
                for a in 0..3 {
                    cam[a] = origin[a] + dir[a] * speed * t;
                }
            }
            Move::Zigzag { amp, speed, .. } => {
                let period = 4.0 * amp / speed;
                let ph = (t % period) / period;
                let tri = if ph < 0.25 {
                    ph * 4.0
                } else if ph < 0.75 {
                    2.0 - ph * 4.0
                } else {
                    ph * 4.0 - 4.0
                };
                cam[0] = origin[0] + amp * tri;
            }
            _ => {}
        }
        match moves {
            Move::Line { dir, .. } => {
                let h = (dir[0] * dir[0] + dir[2] * dir[2]).sqrt();
                if h > 0.1 {
                    run.look = Some([dir[0] / h, dir[2] / h]);
                }
            }
            Move::Zigzag { amp, speed, .. } => {
                let period = 4.0 * amp / speed;
                let ph = (t % period) / period;
                let out = !(0.25..0.75).contains(&ph);
                run.look = Some([if out { 1.0 } else { -1.0 }, 0.0]);
            }
            _ => {}
        }
        if scenario.starts_with("farm") && phase != "settle" {
            farm_step(run, *cam, t);
        }
        let ms = run.frame(*cam, dt);
        log.frame_ms.push(ms);
        if t >= next_check {
            next_check += SAMPLE_EVERY;
            let mut c = run.check(t);
            c.upload_ms = ms;
            let _ = writeln!(
                csv,
                "{phase},{:.2},{},{},{},{},{},{},{},{},{},{:.2}",
                t,
                c.samples,
                c.holes,
                c.hidden_holes,
                c.bounds_holes,
                c.lag,
                c.lag_bounds,
                c.lag_base,
                c.hidden_chunks,
                c.queued,
                ms
            );
            log.checks.push(c);
            if shot < shots.len() && t >= shots[shot] {
                run.map(
                    *cam,
                    &format!("stream_check/{scenario}_{phase}_{:04.1}s.png", shots[shot]),
                );
                shot += 1;
            }
            let quiet = run.screen.stats.is_some_and(|s| s.on_screen);
            let clean = c.holes == 0 && pct(c.lag, c.lag_base) <= 0.5 && c.hidden_chunks == 0;
            good_for = if quiet && clean { good_for + 1 } else { 0 };
            if c.holes > 0
                && !until_settled
                && phase == "move"
                && std::env::var_os("TERRANE_STREAM_DEBUG").is_some()
                && log.checks.len() % 20 == 0
            {
                for w in run.wrong_where(4, true) {
                    eprintln!("  t {t:.1} hole: {w}");
                }
            }
            if until_settled && good_for >= 5 {
                break;
            }
        }
        let spent = last.elapsed();
        if spent < FRAME {
            std::thread::sleep(FRAME - spent);
        }
    }
    if until_settled && std::env::var_os("TERRANE_STREAM_DEBUG").is_some() {
        run.mask_census();
    }
    let _ = run.clock;
    log.drops = run.screen.drops - drops0;
    log.wanted_drops = run.screen.wanted_drops - wanted0;
    log.meshes = run.screen.meshes - meshes0;
    log.remeshes = run.screen.remeshes - remeshes0;
    log.world_holes = run.screen.stats.map_or(0, |s| s.holes) - world_holes0;
    log
}
