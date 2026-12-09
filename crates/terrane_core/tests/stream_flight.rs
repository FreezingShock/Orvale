//! A model of the streaming loop in a fast flight, to compare what the render side draws against what it should.
//!
//! It follows the world thread (`terrane_app::worker`): a selection per camera step, a queue built in
//! `lod::load_order_within` order, chunks meshed at a fixed rate, stale chunks kept until their replacement is on
//! screen, ring bounds sent either at once (`Policy::Eager`, what a loader that outruns nothing would do) or level by
//! level (`Policy::Staged`, `lod::staged`). Each tick it samples ground points around the camera and asks, with the
//! same `lod::keep` the shaders mirror, whether some chunk on screen draws them. A point no chunk draws is a hole.
use std::collections::{HashSet, VecDeque};
use terrane_core::lod::{self, Bounds};
use terrane_core::{ChunkPos, CS};

#[derive(Clone, Copy, PartialEq)]
enum Policy {
    Eager,
    Staged,
}

const RADIUS: i32 = 6;
const LEVELS: u8 = 5;

fn covers(a: &ChunkPos, b: &ChunkPos) -> bool {
    let (ax, ay, az) = a.origin();
    let s = CS as i32 * a.cell();
    let (bx, by, bz) = b.origin();
    let t = CS as i32 * b.cell();
    ax < bx + t && bx < ax + s && ay < by + t && by < ay + s && az < bz + t && bz < az + s
}

/// Whether `pos` holds the point `p`.
fn holds(pos: &ChunkPos, p: [f32; 3]) -> bool {
    let (ox, oy, oz) = pos.origin();
    let s = (CS as i32 * pos.cell()) as f32;
    p[0] >= ox as f32
        && p[0] < ox as f32 + s
        && p[1] >= oy as f32
        && p[1] < oy as f32 + s
        && p[2] >= oz as f32
        && p[2] < oz as f32 + s
}

/// The chunk of level `l` that holds `p`.
fn chunk_at(l: u8, p: [f32; 3]) -> ChunkPos {
    let s = (CS as i32 * (1 << l)) as f32;
    ChunkPos::new(
        l,
        (p[0] / s).floor() as i32,
        (p[1] / s).floor() as i32,
        (p[2] / s).floor() as i32,
    )
}

struct Run {
    hold: lod::Hold,
    shown_chunks: HashSet<ChunkPos>,
    wanted: HashSet<ChunkPos>,
    stale: Vec<ChunkPos>,
    queue: VecDeque<ChunkPos>,
    bounds_shown: Vec<Bounds>,
    bounds_latest: Vec<Bounds>,
    sel_cam: [i32; 3],
}

/// Holes at one moment: sample points (every 16 blocks horizontally, out to a third of the outermost ring) at the
/// camera's height, each tested with four dither thresholds.
fn holes(run: &Run, cam: [f32; 3]) -> (u32, u32) {
    let (mut bad, mut total) = (0, 0);
    let reach = 1100.0;
    let mut dx = -reach;
    while dx <= reach {
        let mut dz = -reach;
        while dz <= reach {
            let p = [cam[0] + dx, cam[1] - 24.0, cam[2] + dz];
            total += 1;
            let mut hole = false;
            for t in [0.03, 0.3, 0.6, 0.93] {
                let drawn = (0..LEVELS).any(|l| {
                    let c = chunk_at(l, p);
                    run.shown_chunks.contains(&c)
                        && (run.bounds_shown.is_empty()
                            || lod::keep(&run.bounds_shown, l as usize, p, t))
                });
                if !drawn {
                    hole = true;
                }
            }
            if hole {
                bad += 1;
            }
            dz += 16.0;
        }
        dx += 16.0;
    }
    (bad, total)
}

fn simulate(policy: Policy, urgency: bool, speed: f32, rate: f32) -> (f32, f32) {
    let mut cam = [0.0f32, 100.0, 0.0];
    let mut run = Run {
        hold: lod::Hold::default(),
        shown_chunks: HashSet::new(),
        wanted: HashSet::new(),
        stale: Vec::new(),
        queue: VecDeque::new(),
        bounds_shown: Vec::new(),
        bounds_latest: Vec::new(),
        sel_cam: [i32::MIN / 2; 3],
    };
    let dt = 0.05;
    let mut budget = 0.0f32;
    let (mut worst, mut sum, mut n) = (0.0f32, 0.0f32, 0u32);
    let ticks = ((8.0 + 24.0) / dt) as u32;
    for tick in 0..ticks {
        let t = tick as f32 * dt;
        // 8 s standing, then 24 s of flight along +x.
        if t >= 8.0 {
            cam[0] += speed * dt;
        }
        let ci = [cam[0] as i32, cam[1] as i32, cam[2] as i32];
        if (0..3).any(|a| (ci[a] - run.sel_cam[a]).abs() >= 4) {
            run.sel_cam = ci;
            let sel = run.hold.select((ci[0], ci[1], ci[2]), RADIUS, LEVELS);
            run.bounds_latest = run.hold.bounds(RADIUS);
            run.wanted = sel.iter().copied().collect();
            let gone: Vec<ChunkPos> = run
                .shown_chunks
                .iter()
                .copied()
                .filter(|p| !run.wanted.contains(p) && !run.stale.contains(p))
                .collect();
            run.stale.extend(gone);
            let wanted = run.wanted.clone();
            run.stale.retain(|p| !wanted.contains(p));
            let pending: Vec<ChunkPos> = sel
                .into_iter()
                .filter(|p| !run.shown_chunks.contains(p))
                .collect();
            let settled = t > 7.0;
            run.queue = if settled && urgency {
                let shown = run.shown_chunks.clone();
                lod::urgency_order((ci[0], ci[1], ci[2]), pending, |p| {
                    let (ox, oy, oz) = p.origin();
                    let h = (CS as i32 * p.cell() / 2) as f32;
                    let c = [ox as f32 + h, oy as f32 + h, oz as f32 + h];
                    !(0..LEVELS).any(|l| shown.contains(&chunk_at(l, c)))
                })
                .into()
            } else {
                let near = if settled { lod::NEAR_BLOCKS } else { 1 << 30 };
                lod::load_order_within((ci[0], ci[1], ci[2]), pending, near).into()
            };
        }
        // The mesher.
        budget += rate * dt;
        while budget >= 1.0 {
            let Some(p) = run.queue.pop_front() else {
                budget = 0.0;
                break;
            };
            budget -= 1.0;
            if run.wanted.contains(&p) {
                run.shown_chunks.insert(p);
            }
        }
        // Housekeeping.
        let levels = run.bounds_latest.len();
        let mut waiting = vec![0u32; levels];
        for p in &run.queue {
            if let Some(n) = waiting.get_mut(p.lod as usize) {
                *n += 1;
            }
        }
        let ready: Vec<bool> = waiting.iter().map(|n| *n == 0).collect();
        let next = match policy {
            Policy::Eager => run.bounds_latest.clone(),
            Policy::Staged => {
                if run.bounds_shown.is_empty() {
                    if ready.iter().all(|r| *r) {
                        run.bounds_latest.clone()
                    } else {
                        Vec::new()
                    }
                } else {
                    lod::staged(&run.bounds_shown, &run.bounds_latest, &ready)
                }
            }
        };
        if !next.is_empty() {
            run.bounds_shown = next;
        }
        let queue_set: Vec<ChunkPos> = run.queue.iter().copied().collect();
        let shown_bounds = run.bounds_shown.clone();
        let mut dropped = Vec::new();
        run.stale.retain(|s| {
            let waiting = queue_set.iter().any(|q| covers(s, q));
            if waiting || lod::drawn_under(&shown_bounds, *s) {
                true
            } else {
                dropped.push(*s);
                false
            }
        });
        for d in dropped {
            run.shown_chunks.remove(&d);
        }
        // After the first view has loaded, measure.
        if t > 7.5 && tick % 4 == 0 {
            let (bad, total) = holes(&run, cam);
            let f = bad as f32 / total as f32;
            worst = worst.max(f);
            sum += f;
            n += 1;
        }
    }
    (worst, sum / n as f32)
}

#[test]
#[ignore]
fn flight_holes() {
    for speed in [150.0f32, 300.0, 600.0] {
        for rate in [100.0f32, 200.0, 400.0, 1500.0] {
            let (ew, em) = simulate(Policy::Eager, false, speed, rate);
            let (sw, sm) = simulate(Policy::Staged, false, speed, rate);
            let (uw, um) = simulate(Policy::Staged, true, speed, rate);
            eprintln!(
                "speed {speed:>4} b/s, {rate:>5} chunks/s: eager holes worst {:.1}% mean {:.2}% | staged worst {:.1}% mean {:.2}% | staged+urgency worst {:.1}% mean {:.2}%",
                ew * 100.0,
                em * 100.0,
                sw * 100.0,
                sm * 100.0,
                uw * 100.0,
                um * 100.0
            );
        }
    }
}

/// A fast flight with a loader that is slower than the flight needs. Level by level bounds and building bare ground
/// first keep the ground drawn; the eager policy shows large holes in the same flight.
#[test]
fn staged_bounds_and_urgent_order_keep_the_ground_drawn() {
    let (_, eager) = simulate(Policy::Eager, false, 300.0, 400.0);
    let (_, kept) = simulate(Policy::Staged, true, 300.0, 400.0);
    assert!(eager > 0.10, "the model no longer shows the holes: {eager}");
    assert!(kept < 0.005, "holes in the flight: {kept}");
}
