//! gateway travel between the main world and a dimension (dimensions plan, PR 3).
//!
//! Fastest path, no new streaming code: when a gateway to a dimension is conjured, that world's thread starts at
//! once (`worker::start_world_in`) and generates around its spawn while the conjure plays (about 2.5 s to the
//! snap). Walking through swaps to it on the spot: no screen ring and no reveal, the gateway's colour wash covers the
//! frame, and chunks appear as they arrive (`Pool::begin_plain`). The old world's thread saves on its way out.
//! Coming home works the same way: any gateway conjured inside a dimension stages the main world around the spot the
//! player left from, so the ground by the return point is ready at the walk-in.
//! Timing lines go to the pool log as `dim:`; `TERRANE_DIM_LOG=1` also prints them.

use super::*;
use terrane_core::dimension::DimensionSpec;

/// A world started for a trip, generating while the conjure plays.
pub(crate) struct Trip {
    st: Staged,
    /// Where it goes: a dimension, or `None` for home.
    dim: Option<DimensionSpec>,
    eye: [f32; 3],
    yaw: f32,
    pitch: f32,
    /// Finished chunks taken off the staged world's channel during the conjure, so its back-pressure
    /// (`worker::MESH_BACKLOG`) never stops it: the whole view is generated and meshed before the walk-in.
    held: std::collections::VecDeque<Msg>,
}

/// Most messages a trip holds (`TERRANE_DIM_HOLD_MAX`). The staged world builds nearest first (`near_first`), so this
/// is the near rings; past it the staged world's own back-pressure takes over and the rest streams after the walk-in.
/// Holding 1280 saves no memory (PC, 21 Dec: peak 2387-2395 MB, against 2362-2372 MB for 2560 coarse first; near chunks
/// are far heavier than distant ones). Kept for the sharper arrival (Nate, 21 Dec).
const HOLD_MAX: usize = 1280;

fn hold_max() -> usize {
    std::env::var("TERRANE_DIM_HOLD_MAX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(HOLD_MAX)
}

/// Off with `TERRANE_DIM_PREDRAIN=0`: the staged world stops at the back-pressure limit as before.
fn predrain_on() -> bool {
    std::env::var("TERRANE_DIM_PREDRAIN").map_or(true, |v| v != "0")
}

/// The staged world builds nearest first, so what a trip holds is everything round the arrival and the far side
/// fills outward after the walk-in (Nate, 21 Dec). `TERRANE_DIM_ORDER=coarse` restores the horizon-first build.
fn near_first() -> bool {
    std::env::var("TERRANE_DIM_ORDER").as_deref() != Ok("coarse")
}

fn counts(m: &Msg) -> bool {
    matches!(m, Msg::Mesh(..) | Msg::Solid(..) | Msg::Props(..))
}

/// The held meshes counted per detail level, finest first ("L0 310 L1 120"), for the `dim: swap` line.
fn levels_of(held: &std::collections::VecDeque<Msg>) -> String {
    let mut n = std::collections::BTreeMap::new();
    for m in held {
        if let Msg::Mesh(pos, ..) = m {
            *n.entry(pos.lod).or_insert(0usize) += 1;
        }
    }
    n.iter()
        .map(|(l, c)| format!("L{l} {c}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Bytes of chunk data a trip holds (vertices, collision bits and plants), for the `dim: swap` line.
fn bytes_of(held: &std::collections::VecDeque<Msg>) -> usize {
    use std::mem::{size_of, size_of_val};
    held.iter()
        .map(|m| match m {
            Msg::Mesh(_, verts, ..) => size_of_val(verts.as_slice()),
            Msg::Solid(..) => size_of::<crate::player::Bits>(),
            Msg::Props(_, props, ids) => {
                size_of_val(props.as_slice()) + size_of_val(ids.as_slice())
            }
            _ => 0,
        })
        .sum()
}

/// Where the player is: in a dimension, with the main-world spot to return to.
#[derive(Default)]
pub(crate) struct Travel {
    pub trip: Option<Trip>,
    pub inside: Option<(DimensionSpec, [f32; 3], f32)>,
    /// Chunks held during the conjure, replayed into the pool first after the walk-in.
    pub held: std::collections::VecDeque<Msg>,
    /// When the walk-in happened, while held chunks are still replaying (for the `dim: full` line).
    pub replay_since: Option<Instant>,
}

fn dim_log(text: &str) {
    // Memory at each step, for the trim work (audit item 3): heap the program holds, and the OS working set (Windows).
    let (heap, _) = crate::mem_log::heap_bytes();
    let (_, ws) = crate::mem_log::os_bytes();
    let text = &format!(
        "{text} | heap {} MB, working set {} MB",
        heap >> 20,
        ws >> 20
    );
    crate::pool::log_mark(text);
    if std::env::var_os("TERRANE_DIM_LOG").is_some() {
        eprintln!("{text}");
    }
}

impl App {
    /// Starts the world a trip goes to (`dim`, or `None` for home) around `eye`, while the conjure plays. The game
    /// side (`character.rs`, `travel_preload`) picks the place.
    pub(super) fn travel_start(
        &mut self,
        dim: Option<DimensionSpec>,
        plan: Arc<WorldPlan>,
        eye: [f32; 3],
        yaw: f32,
        pitch: f32,
    ) {
        let t0 = Instant::now();
        let view = (self.settings.view_distance, self.settings.detail_levels);
        let leaf = self.settings.effective_leaf_quality(self.saver());
        self.travel_cancel();
        let (to_world, from_world, thread, link, backlog) =
            crate::worker::start_world_in(self.seed, view, leaf, Some(plan.clone()), dim.clone());
        if near_first() {
            let _ = to_world.send(Cmd::NearFirst);
        }
        let _ = to_world.send(Cmd::Camera([eye[0] as i32, eye[1] as i32, eye[2] as i32]));
        dim_log(&format!(
            "dim: preload {} in {:.1} ms",
            dim.as_ref()
                .map_or("home".to_string(), |d| d.id.to_string()),
            t0.elapsed().as_secs_f32() * 1e3
        ));
        self.travel.trip = Some(Trip {
            st: Staged {
                seed: dim.as_ref().map_or(self.seed, |d| d.seed),
                plan,
                to_world,
                from_world,
                thread,
                link,
                backlog,
                since: Instant::now(),
            },
            dim,
            eye,
            yaw,
            pitch,
            held: Default::default(),
        });
    }

    /// Each frame while a trip is staged: move its finished chunks into the trip's hold so the staged world keeps
    /// generating at full speed. Cheap: messages are moved, not uploaded.
    pub(super) fn travel_hold(&mut self) {
        self.travel.hold();
    }
}

impl Travel {
    /// See `App::travel_hold`.
    pub(super) fn hold(&mut self) {
        if !predrain_on() {
            return;
        }
        let Some(trip) = self.trip.as_mut() else {
            return;
        };
        let max = hold_max();
        while trip.held.len() < max {
            let Ok(m) = trip.st.from_world.try_recv() else {
                break;
            };
            if counts(&m) {
                trip.st
                    .backlog
                    .fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            }
            trip.held.push_back(m);
        }
    }

    /// The next message for the frame: held chunks first, then the live channel.
    pub(super) fn next(&mut self, live: &mpsc::Receiver<Msg>) -> Result<Msg, mpsc::TryRecvError> {
        if let Some(m) = self.held.pop_front() {
            if self.held.is_empty() {
                if let Some(t) = self.replay_since.take() {
                    dim_log(&format!(
                        "dim: full, held chunks uploaded {:.0} ms after the walk-in",
                        t.elapsed().as_secs_f32() * 1e3
                    ));
                }
            }
            return Ok(m);
        }
        live.try_recv()
    }
}

impl App {
    /// The save folder name of the dimension the player is in (inside the world's folder), `None` in the main world.
    pub(super) fn travel_dimension_dir(&self) -> Option<&str> {
        self.travel
            .inside
            .as_ref()
            .map(|(d, _, _)| d.save_dir.as_str())
            .filter(|d| !d.is_empty())
    }

    /// The dimension the player is in, `None` in the main world.
    pub(super) fn travel_dimension(&self) -> Option<u32> {
        self.travel.inside.as_ref().map(|(d, _, _)| d.id)
    }

    /// Throws away a trip that was not taken (the gateway closed, or another was conjured).
    pub(super) fn travel_cancel(&mut self) {
        if let Some(t) = self.travel.trip.take() {
            let _ = t.st.to_world.send(Cmd::Quit);
            self.retired.push(t.st.thread);
        }
    }

    /// The player walked through: swap to the staged world now. False when no trip was staged.
    pub(super) fn travel_enter(&mut self) -> bool {
        self.travel_hold();
        let Some(mut trip) = self.travel.trip.take() else {
            return false;
        };
        let held = std::mem::take(&mut trip.held);
        let held_n = held.len();
        let by_level = levels_of(&held);
        let held_mb = bytes_of(&held) >> 20;
        // Replayed messages are taken off the backlog again by the frame, so count them back on.
        let held_counted = held.iter().filter(|m| counts(m)).count();
        trip.st
            .backlog
            .fetch_add(held_counted, std::sync::atomic::Ordering::Relaxed);
        let t0 = Instant::now();
        let ready = trip.st.backlog.load(std::sync::atomic::Ordering::Relaxed);
        let age = trip.st.since.elapsed().as_secs_f32() * 1e3;
        // The old world's chests, signs and banners go to its own folder before the world changes.
        self.world_files_save();
        // Leaving home: remember the spot to come back to. Coming home: forget the dimension.
        match &trip.dim {
            Some(spec) => {
                if self.travel.inside.is_none() {
                    self.travel.inside =
                        Some((spec.clone(), self.player.body.feet, self.player.yaw));
                } else if let Some(inside) = self.travel.inside.as_mut() {
                    inside.0 = spec.clone();
                }
            }
            None => self.travel.inside = None,
        }
        self.retire_world();
        self.terrain = terrane_core::terrain::Terrain::new(trip.st.plan.clone());
        self.player
            .set_eye(Vec3::new(trip.eye[0], trip.eye[1], trip.eye[2]));
        self.player.yaw = trip.yaw;
        self.player.pitch = trip.pitch;
        let old = std::mem::take(&mut self.collision);
        let _ = std::thread::Builder::new()
            .name("collision-free".into())
            .spawn(move || drop(old));
        self.light.mark_dirty();
        self.rain.mark_dirty();
        self.spawn_settle = true;
        self.map.reset(trip.st.link);
        self.to_world = trip.st.to_world;
        self.from_world = trip.st.from_world;
        self.backlog = trip.st.backlog;
        self.world_thread = Some(trip.st.thread);
        self.sent_centre = [i32::MAX; 3];
        self.sent_preload = None;
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.reset_world();
            gpu.pool.begin_plain(trip.eye);
        }
        // A dimension has its own sky: clear weather there, the world's own again at home.
        self.weather.forced = if self.travel.inside.is_some() {
            Some((
                crate::app::weather::Forced::Kind(terrane_core::weather::Kind::Clear),
                None,
            ))
        } else {
            None
        };
        self.world_files_load();
        self.travel.held = held;
        self.travel.replay_since = (held_n > 0).then(Instant::now);
        dim_log(&format!(
            "dim: swap {:.1} ms, {} messages ready, {} held ({} MB; chunks by level {}), preloaded {:.0} ms before",
            t0.elapsed().as_secs_f32() * 1e3,
            ready,
            held_n,
            held_mb,
            by_level,
            age
        ));
        true
    }
}
