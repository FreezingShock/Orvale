//! Flames on props: the flicker over each wick, a rare ember and a thin curl of smoke, thrown as particles
//! (`terrane_core::particles`) at the flame points the game registered for its props (`terrane_core::flames`). Its own
//! pool, so a table of candles never pushes out a sword's sparks or a fall's spray.
//!
//! Cost is bounded by distance, not by how many flames the world holds: only the `NEAR_MAX` nearest flames within
//! `REACH` throw anything, and flames past `DETAIL` blocks throw only the flicker, at half rate. A busy candle table
//! (two hundred flames) keeps the pool under `CAP`. `TERRANE_FLAME_FX=off` turns all of it off; the voxel flame in
//! the model stays, so a candle still reads as lit.
//!
//! Every spread comes from a hash of the flame's cell and a tick count, never a random source, so captures repeat.
use std::collections::HashMap;
use terrane_core::particles::{hash, Curve, Particle, Pool};

/// Flames further than this from the eye throw nothing.
pub const REACH: f32 = 28.0;
/// Past this distance a flame throws only its flicker, at half the rate.
const DETAIL: f32 = 12.0;
/// At most this many flames throw at once: the nearest.
pub const NEAR_MAX: usize = 96;
/// The pool's size: flicker, embers and smoke together.
const CAP: usize = 1600;
/// Chunks further than this from the eye drop their flame lists (they are sent again when they come back).
const KEEP: f32 = 160.0;

/// Seconds between flicker particles of one flame, between smoke puffs, and on average between embers.
const FLICKER_EVERY: f32 = 0.055;
const SMOKE_EVERY: f32 = 0.42;
const EMBER_EVERY: f32 = 1.7;

/// The flicker: a pale-gold core cooling to orange then to a deep ember red as it rises and shrinks.
const CORE: [u8; 3] = [0xFF, 0xEC, 0xA8];
const HOT: [u8; 3] = [0xFF, 0xC2, 0x5A];
const TIP: [u8; 3] = [0xE8, 0x5A, 0x2A];
/// Embers: bright orange fading to red.
const EMBER: [u8; 3] = [0xFF, 0xA0, 0x3C];
const EMBER_END: [u8; 3] = [0xB8, 0x34, 0x2C];
/// Smoke: deep blue-purple (never black), thinning to lavender grey.
const SMOKE: [u8; 3] = [0x4A, 0x42, 0x5E];
const SMOKE_END: [u8; 3] = [0x9C, 0x96, 0xB0];

/// Whether flame effects run (`TERRANE_FLAME_FX=off` turns them off).
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_FLAME_FX").as_deref() != Ok("off"))
}

pub struct FlameFx {
    pub pool: Pool,
    /// Flame points by finest chunk, in world blocks.
    chunks: HashMap<[i32; 3], Vec<[f32; 3]>>,
    /// Seconds since the effects started; ticks are counted on it.
    clock: f32,
    /// When the far chunks were last dropped.
    pruned: f32,
    /// Scratch: the flames near the eye this frame, with their squared distance.
    near: Vec<(f32, [f32; 3])>,
}

impl Default for FlameFx {
    fn default() -> Self {
        Self::new()
    }
}

/// How many times a tick of `period` seconds, offset by `phase`, starts between `a` and `b`.
fn ticks(a: f32, b: f32, period: f32, phase: f32) -> u32 {
    let n = |t: f32| ((t + phase) / period).floor() as i64;
    (n(b) - n(a)).clamp(0, 4) as u32
}

/// A stable number for a flame from its position (sixteenths of a block), so each flame flickers to its own beat.
fn seed_of(p: [f32; 3]) -> u32 {
    let q = |v: f32| (v * 16.0).round() as i32 as u32;
    q(p[0])
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(q(p[1]).wrapping_mul(0x85EB_CA6B))
        .wrapping_add(q(p[2]).wrapping_mul(0xC2B2_AE35))
}

impl FlameFx {
    pub fn new() -> Self {
        FlameFx {
            pool: Pool::with_cap(CAP),
            chunks: HashMap::new(),
            clock: 0.0,
            pruned: 0.0,
            near: Vec::new(),
        }
    }

    /// The flames of a finest chunk's props, from the props the world just sent for it (replacing what it had).
    pub fn chunk_props(&mut self, chunk: [i32; 3], props: &[terrane_core::fine::Prop]) {
        if !terrane_core::flames::any() {
            return;
        }
        let mut pts = Vec::new();
        for p in props {
            for f in terrane_core::flames::of(p.prop) {
                pts.push([
                    p.x as f32 + p.place.dx + f[0],
                    p.y as f32 + p.place.dy + f[1],
                    p.z as f32 + p.place.dz + f[2],
                ]);
            }
        }
        if pts.is_empty() {
            self.chunks.remove(&chunk);
        } else {
            self.chunks.insert(chunk, pts);
        }
    }

    /// How many flames are known (all chunks).
    pub fn flame_count(&self) -> usize {
        self.chunks.values().map(Vec::len).sum()
    }

    /// Steps the pool and throws this frame's flicker, embers and smoke from the flames near `eye`.
    pub fn update(&mut self, dt: f32, eye: [f32; 3]) {
        let dt = dt.clamp(0.0, 0.1);
        self.pool.step(dt);
        if !on() {
            return;
        }
        let (a, b) = (self.clock, self.clock + dt);
        self.clock = b;
        let d2 = |p: &[f32; 3]| {
            let (x, y, z) = (p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]);
            x * x + y * y + z * z
        };
        if b - self.pruned > 2.0 {
            self.pruned = b;
            let cs = terrane_core::CS as f32;
            self.chunks.retain(|c, _| {
                let mid = [0, 1, 2].map(|k| (c[k] as f32 + 0.5) * cs);
                d2(&mid) < KEEP * KEEP
            });
        }
        // The nearest flames in reach. Whole chunks out of reach are skipped first.
        self.near.clear();
        let cs = terrane_core::CS as f32;
        let chunk_reach = REACH + cs;
        for (c, pts) in &self.chunks {
            let mid = [0, 1, 2].map(|k| (c[k] as f32 + 0.5) * cs);
            if d2(&mid) > chunk_reach * chunk_reach {
                continue;
            }
            for p in pts {
                let d = d2(p);
                if d < REACH * REACH {
                    self.near.push((d, *p));
                }
            }
        }
        if self.near.len() > NEAR_MAX {
            self.near
                .select_nth_unstable_by(NEAR_MAX, |x, y| x.0.total_cmp(&y.0));
            self.near.truncate(NEAR_MAX);
        }
        let near = std::mem::take(&mut self.near);
        for &(d, p) in &near {
            let seed = seed_of(p);
            let phase = (seed % 997) as f32 / 997.0;
            let close = d < DETAIL * DETAIL;
            let every = if close {
                FLICKER_EVERY
            } else {
                FLICKER_EVERY * 2.0
            };
            for k in 0..ticks(a, b, every, phase * every) {
                self.flicker(p, seed, b, k);
            }
            if !close {
                continue;
            }
            for k in 0..ticks(a, b, SMOKE_EVERY, phase * SMOKE_EVERY) {
                self.smoke(p, seed, b, k);
            }
            // Embers come at uneven gaps: a tick every EMBER_EVERY / 4, and one in four of them throws.
            let step = EMBER_EVERY / 4.0;
            let n0 = ((a + phase * EMBER_EVERY) / step).floor() as u32;
            for k in 0..ticks(a, b, step, phase * EMBER_EVERY) {
                if hash(seed, n0.wrapping_add(k + 1), 7) < 0.25 {
                    self.ember(p, seed, n0.wrapping_add(k));
                }
            }
        }
        self.near = near;
    }

    /// One flicker particle: a small glowing cube that rises a hair and shrinks, swaying with the flame's own beat.
    fn flicker(&mut self, p: [f32; 3], seed: u32, now: f32, k: u32) {
        let n = (now * 60.0) as u32 + k;
        let r = |s: u32| hash(seed, n, s);
        let sway = (now * 9.0 + seed as f32 * 0.001).sin() * 0.010 + (r(1) - 0.5) * 0.012;
        let sway_z = (now * 7.3 + seed as f32 * 0.002).cos() * 0.008 + (r(2) - 0.5) * 0.012;
        let rgb = if r(3) < 0.55 { CORE } else { HOT };
        self.pool.add(
            Particle::new(
                [p[0] + sway, p[1] - 0.045 + r(4) * 0.02, p[2] + sway_z],
                [sway * 2.0, 0.30 + r(5) * 0.18, sway_z * 2.0],
                0.16 + r(6) * 0.08,
                0.050 + r(7) * 0.022,
                rgb,
            )
            .fade_to(TIP)
            .glow()
            .curve(Curve::Shrink),
        );
    }

    /// One puff of smoke: a small blue-purple cube that drifts up and swells, thinning as it goes.
    fn smoke(&mut self, p: [f32; 3], seed: u32, now: f32, k: u32) {
        let n = (now * 10.0) as u32 + k;
        let r = |s: u32| hash(seed ^ 0x5bd1_e995, n, s);
        self.pool.add(
            Particle::new(
                [
                    p[0] + (r(1) - 0.5) * 0.02,
                    p[1] + 0.04,
                    p[2] + (r(2) - 0.5) * 0.02,
                ],
                [(r(3) - 0.5) * 0.12, 0.34 + r(4) * 0.16, (r(5) - 0.5) * 0.12],
                1.3 + r(6) * 0.6,
                0.026 + r(7) * 0.016,
                SMOKE,
            )
            .fade_to(SMOKE_END)
            .gravity(-0.05)
            .drag(0.6)
            .opacity(0.62)
            .curve(Curve::Puff),
        );
    }

    /// One ember: a tiny bright fleck that leaps a little higher than the flicker and dims to red.
    fn ember(&mut self, p: [f32; 3], seed: u32, n: u32) {
        let r = |s: u32| hash(seed ^ 0x27d4_eb2f, n, s);
        self.pool.add(
            Particle::new(
                [p[0], p[1] + 0.02, p[2]],
                [(r(1) - 0.5) * 0.3, 0.7 + r(2) * 0.4, (r(3) - 0.5) * 0.3],
                0.7 + r(4) * 0.5,
                0.022,
                EMBER,
            )
            .fade_to(EMBER_END)
            .gravity(0.35)
            .drag(0.9)
            .glow(),
        );
    }

    /// A burst of sparks where a flame was struck (`at` the cell's corner): bright flecks flung up and out.
    pub fn strike(&mut self, at: [i32; 3]) {
        let c = [at[0] as f32 + 0.5, at[1] as f32 + 0.55, at[2] as f32 + 0.5];
        self.pool.spin = self.pool.spin.wrapping_add(1);
        let spin = self.pool.spin;
        for i in 0..14u32 {
            let r = |s: u32| hash(spin, i, s);
            let a = r(1) * std::f32::consts::TAU;
            let s = 0.6 + r(2) * 1.2;
            self.pool.add(
                Particle::new(
                    c,
                    [a.cos() * s, 0.8 + r(3) * 1.4, a.sin() * s],
                    0.25 + r(4) * 0.3,
                    0.025,
                    if i % 3 == 0 { CORE } else { EMBER },
                )
                .fade_to(EMBER_END)
                .gravity(6.0)
                .drag(1.2)
                .glow(),
            );
        }
    }

    /// A puff of smoke where flames were pinched out (`at` the cell's corner).
    pub fn snuff(&mut self, at: [i32; 3]) {
        let c = [at[0] as f32 + 0.5, at[1] as f32 + 0.45, at[2] as f32 + 0.5];
        self.pool.spin = self.pool.spin.wrapping_add(1);
        let spin = self.pool.spin;
        for i in 0..10u32 {
            let r = |s: u32| hash(spin, i, s);
            self.pool.add(
                Particle::new(
                    [
                        c[0] + (r(1) - 0.5) * 0.3,
                        c[1] + r(2) * 0.1,
                        c[2] + (r(3) - 0.5) * 0.3,
                    ],
                    [(r(4) - 0.5) * 0.2, 0.4 + r(5) * 0.3, (r(6) - 0.5) * 0.2],
                    1.2 + r(7) * 0.6,
                    0.05 + r(8) * 0.03,
                    SMOKE,
                )
                .fade_to(SMOKE_END)
                .gravity(-0.05)
                .drag(0.8)
                .opacity(0.7)
                .curve(Curve::Puff),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::fine::Prop;

    #[test]
    fn ticks_count_period_starts() {
        assert_eq!(ticks(0.0, 0.05, 0.1, 0.0), 0);
        assert_eq!(ticks(0.09, 0.11, 0.1, 0.0), 1);
        assert_eq!(ticks(0.0, 0.35, 0.1, 0.0), 3);
    }

    #[test]
    fn a_crowd_of_flames_stays_bounded() {
        let mut fx = FlameFx::new();
        // 204 flame points in one chunk-sized patch, as the candle lab's crowd, without the game's table.
        let pts: Vec<[f32; 3]> = (0..204)
            .map(|i| [(i % 17) as f32, 1.5, (i / 17) as f32])
            .collect();
        fx.chunks.insert([0, 0, 0], pts);
        for _ in 0..600 {
            fx.update(1.0 / 60.0, [8.0, 3.0, 8.0]);
        }
        assert!(fx.pool.len() > 100, "{}", fx.pool.len());
        assert!(fx.pool.len() <= CAP);
        assert_eq!(
            fx.pool.dropped, 0,
            "the pool should hold the crowd without dropping"
        );
    }

    #[test]
    fn chunks_with_no_flames_hold_nothing() {
        let mut fx = FlameFx::new();
        fx.chunk_props([0, 0, 0], &[Prop::at(1, 2, 3, 0)]);
        assert_eq!(fx.flame_count(), 0);
    }

    /// `cargo test --release -p terrane_app --lib flame_fx_bench -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn flame_fx_bench() {
        let mut fx = FlameFx::new();
        let pts: Vec<[f32; 3]> = (0..400)
            .map(|i| [(i % 20) as f32, 1.5, (i / 20) as f32])
            .collect();
        fx.chunks.insert([0, 0, 0], pts);
        for _ in 0..600 {
            fx.update(1.0 / 60.0, [10.0, 3.0, 10.0]);
        }
        let mut frame = crate::actor::Frame::default();
        let n = 2000;
        let (mut up, mut dr) = (0.0, 0.0);
        for _ in 0..n {
            let t0 = std::time::Instant::now();
            fx.update(1.0 / 60.0, [10.0, 3.0, 10.0]);
            let t1 = std::time::Instant::now();
            frame.clear();
            frame.particles(&fx.pool, glam::Vec3::new(10.0, 3.0, 10.0));
            let t2 = std::time::Instant::now();
            up += (t1 - t0).as_secs_f64();
            dr += (t2 - t1).as_secs_f64();
        }
        println!(
            "BENCH flame_fx: 400 flames, {} particles, update {:.4} ms, draw {:.4} ms",
            fx.pool.len(),
            up * 1e3 / n as f64,
            dr * 1e3 / n as f64
        );
    }
}
