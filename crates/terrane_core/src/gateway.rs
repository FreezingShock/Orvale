//! A conjured gateway: hands trace circles, their sparks join into a spinning ring, the ring tears open into a
//! standing gateway, it stands a while and closes. This module is the clock, the shape and the sparks. A game gives
//! it two colours (the rim and the swirl's heart), a place, and draws what it fills in; it names no world.
//!
//! No graphics and no dependencies. Every spread is hashed from a counter (`particles::hash`), never a clock or a
//! random source, so the same steps make the same picture and captures repeat.
//!
//! Units: blocks and seconds. The gateway stands in the right-up plane of its `Place` and faces back along forward
//! (toward whoever conjured it).

use crate::particles::{hash, Curve, Particle, Place, Pool, V3};
use std::f32::consts::TAU;

/// Seconds for the arms to rise into view.
pub const RISE: f32 = 0.25;
/// When the hands start tracing circles, and when the traced sparks start joining into one ring.
pub const TRACE: f32 = 0.25;
pub const JOIN: f32 = 0.70;
/// The ring snaps open here (the pop and the flash).
pub const SNAP: f32 = 1.10;
/// Seconds the opening takes after the snap.
pub const OPEN: f32 = 0.30;
/// The arms start lowering here, and are gone `RISE` later.
pub const LOWER: f32 = 1.40;
/// How long the gateway stands once open, and how long it takes to close.
pub const STAND: f32 = 10.0;
pub const CLOSE: f32 = 0.5;
/// The gateway's radius at full size: three blocks tall.
pub const RADIUS: f32 = 1.5;
/// Spacing of the swirl's cells, in blocks (fine voxels).
const CELL: f32 = 0.11;
/// Sparks a second from each fingertip while the hands trace.
const TRAIL_RATE: f32 = 150.0;
/// Sparks a second spilling off the rim while it stands.
const SPILL_RATE: f32 = 40.0;

/// Something the gateway did this step that a game may want to hear or show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// The hands came up: the hum starts.
    Begin,
    /// The trails joined: the hum rises.
    Join,
    /// The ring tore open: a pop and a flash.
    Snap,
    /// It started closing.
    Closing,
    /// It is gone.
    Gone,
}

/// The two colours of one gateway: the rim and sparks, and the heart of the swirl (the far side's sky).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tint {
    pub rim: [u8; 3],
    pub heart: [u8; 3],
}

/// What the first-person arms do this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arms {
    /// 0 below the screen, 1 raised.
    pub raise: f32,
    /// How far round its circle each hand is, radians (right hand clockwise, left counter-clockwise as seen).
    pub turn: f32,
    /// The circle's size, 0 still to 1 full.
    pub reach: f32,
}

/// One gateway, from the first raise of the hands to gone.
#[derive(Clone, Debug)]
pub struct Gateway {
    /// Seconds since the conjuring began.
    pub t: f32,
    /// Seconds into closing, once it has begun.
    closing: Option<f32>,
    pub place: Place,
    pub tint: Tint,
    /// The counter sparks hash from.
    count: u32,
    /// Fractional sparks owed from earlier steps.
    owe: f32,
    gone: bool,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn mix(a: [u8; 3], b: [u8; 3], k: f32) -> [u8; 3] {
    let k = k.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

fn lift(c: [u8; 3], k: f32) -> [u8; 3] {
    mix(c, [255, 250, 235], k)
}

impl Gateway {
    /// A gateway starting now at `place` (its centre), in `tint`.
    pub fn new(place: Place, tint: Tint) -> Gateway {
        Gateway {
            t: 0.0,
            closing: None,
            place,
            tint,
            count: 0,
            owe: 0.0,
            gone: false,
        }
    }

    /// Whether it has finished closing.
    pub fn gone(&self) -> bool {
        self.gone
    }

    /// Whether it is open enough to walk through.
    pub fn passable(&self) -> bool {
        self.aperture() > 0.8 && self.closing.is_none()
    }

    /// Start closing now (walked through, cancelled, or a new one asked for).
    pub fn close(&mut self) {
        if self.closing.is_none() {
            self.closing = Some(0.0);
        }
    }

    /// Whether it has begun closing.
    pub fn is_closing(&self) -> bool {
        self.closing.is_some()
    }

    /// The arms' pose.
    pub fn arms(&self) -> Arms {
        let t = self.t;
        let up = smooth(t / RISE);
        let down = smooth((t - LOWER) / RISE);
        let reach = smooth((t - TRACE) / 0.2) * (1.0 - smooth((t - SNAP) / 0.3));
        // The hands quicken as the ring forms: about one and a half turns a second, rising to two and a half.
        let turn = TAU * (1.5 * (t - TRACE).max(0.0) + 0.5 * ((t - JOIN).max(0.0)).powi(2));
        Arms {
            raise: if self.closing.is_some() && t < LOWER {
                0.0
            } else {
                up * (1.0 - down)
            },
            turn,
            reach,
        }
    }

    /// The ring's radius as a share of `RADIUS`, 0 before the trails join.
    pub fn ring(&self) -> f32 {
        let grow = smooth((self.t - JOIN) / (SNAP - JOIN));
        let base = 0.32 + 0.33 * grow;
        let snap = smooth((self.t - SNAP) / OPEN);
        let r = if self.t < JOIN {
            0.0
        } else {
            base + (1.0 - base) * snap
        };
        r * (1.0 - self.close_share())
    }

    /// How open the swirl is, 0 shut to 1 open.
    pub fn aperture(&self) -> f32 {
        smooth((self.t - SNAP) / OPEN) * (1.0 - self.close_share())
    }

    /// A white flash at the snap, 1 at its height and gone in a fifth of a second.
    pub fn flash(&self) -> f32 {
        let d = self.t - SNAP;
        if d < 0.0 {
            0.0
        } else {
            (1.0 - d / 0.22).max(0.0).powi(2)
        }
    }

    fn close_share(&self) -> f32 {
        self.closing.map_or(0.0, |c| smooth(c / CLOSE))
    }

    /// The spin of the rim, radians.
    fn spin(&self) -> f32 {
        let t = self.t;
        0.9 * t + 2.2 * (t - JOIN).max(0.0)
    }

    /// Where the hands' sparks are traced, in the gateway's plane (right, up), for the hand on `side` (1 right,
    /// -1 left). Each hand draws its own small circle beside the centre; the two slide together as they join.
    fn fingertip(&self, side: f32) -> (f32, f32) {
        let a = self.arms();
        let join = smooth((self.t - JOIN) / (SNAP - JOIN));
        let cx = side * RADIUS * 0.36 * (1.0 - join);
        let r = RADIUS * (0.2 + 0.25 * join) * a.reach.max(join);
        let ang = side * a.turn;
        (cx + r * ang.cos(), r * ang.sin())
    }

    fn at(&self, x: f32, y: f32) -> V3 {
        let r = self.place.right();
        let u = self.place.up;
        let c = self.place.at;
        [
            c[0] + r[0] * x + u[0] * y,
            c[1] + r[1] * x + u[1] * y,
            c[2] + r[2] * x + u[2] * y,
        ]
    }

    fn rand(&self, k: u32) -> f32 {
        hash(0x6A7E, self.count, k)
    }

    /// Moves the gateway on by `dt` seconds, throws its sparks into `sparks` and steps them, and reports what
    /// happened (`fire`).
    pub fn step(&mut self, dt: f32, sparks: &mut Pool, mut fire: impl FnMut(Cue)) {
        if self.gone {
            return;
        }
        let before = self.t;
        self.t += dt;
        let crossed = |at: f32| before < at && self.t >= at || (before == 0.0 && at == 0.0);
        if crossed(0.0) {
            fire(Cue::Begin);
        }
        if crossed(JOIN) {
            fire(Cue::Join);
        }
        if crossed(SNAP) && self.closing.is_none() {
            fire(Cue::Snap);
            self.snap_burst(sparks);
        }
        if self.closing.is_none() && self.t >= SNAP + OPEN + STAND {
            self.close();
        }
        if let Some(c) = self.closing.as_mut() {
            if *c == 0.0 {
                fire(Cue::Closing);
            }
            *c += dt;
            if *c >= CLOSE {
                self.gone = true;
                fire(Cue::Gone);
            }
        }
        // The hands' trails, while they trace.
        let tracing = self.t >= TRACE && self.t < SNAP && self.closing.is_none();
        let rate = if tracing {
            TRAIL_RATE * 2.0
        } else if self.aperture() > 0.5 {
            SPILL_RATE
        } else {
            0.0
        };
        self.owe += rate * dt;
        while self.owe >= 1.0 {
            self.owe -= 1.0;
            self.count = self.count.wrapping_add(1);
            let p = if tracing {
                self.trail_spark()
            } else {
                self.spill_spark()
            };
            sparks.add(p);
        }
        sparks.step(dt);
    }

    fn trail_spark(&mut self) -> Particle {
        let side = if self.count.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let (x, y) = self.fingertip(side);
        let j = (self.rand(1) - 0.5) * 0.05;
        let pos = self.at(x + j, y - j);
        // Thrown a little along the circle and out of the plane toward the viewer, slowing fast.
        let out = self.place.dir([0.0, 0.0, -1.0]);
        let s = 0.3 + 0.5 * self.rand(2);
        let vel = [out[0] * s, out[1] * s + 0.15, out[2] * s];
        let c = if self.rand(3) < 0.3 {
            lift(self.tint.rim, 0.6)
        } else {
            self.tint.rim
        };
        Particle::new(pos, vel, 0.5 + 0.35 * self.rand(4), 0.05, c)
            .glow()
            .drag(3.0)
            .gravity(0.6)
            .fade_to(mix(self.tint.rim, self.tint.heart, 0.5))
    }

    fn spill_spark(&mut self) -> Particle {
        let a = self.rand(1) * TAU;
        let r = RADIUS * self.ring();
        let pos = self.at(r * a.cos(), r * a.sin());
        let out = [a.cos() * 0.5, a.sin() * 0.5 + 0.2, -0.4 * self.rand(2)];
        let vel = self.place.dir([out[0], out[1], out[2]]);
        Particle::new(
            pos,
            vel,
            0.6 + 0.4 * self.rand(3),
            0.045,
            lift(self.tint.rim, 0.3),
        )
        .glow()
        .drag(1.5)
        .gravity(1.2)
        .fade_to(self.tint.rim)
    }

    fn snap_burst(&mut self, sparks: &mut Pool) {
        for i in 0..90u32 {
            self.count = self.count.wrapping_add(1);
            let a = i as f32 / 90.0 * TAU + self.rand(1) * 0.1;
            let r = RADIUS * 0.65;
            let pos = self.at(r * a.cos(), r * a.sin());
            let s = 2.0 + 2.5 * self.rand(2);
            let vel = self
                .place
                .dir([a.cos() * s, a.sin() * s, -0.8 * self.rand(3)]);
            let c = if i % 3 == 0 {
                [255, 246, 228]
            } else {
                lift(self.tint.rim, 0.25)
            };
            sparks.add(
                Particle::new(pos, vel, 0.45 + 0.3 * self.rand(4), 0.06, c)
                    .glow()
                    .drag(4.0)
                    .streak(0.05)
                    .fade_to(self.tint.rim),
            );
        }
    }

    /// Fills `shape` (cleared first) with this frame's ring and swirl, as still particles for the one particle draw.
    /// Nothing moves in `shape`: it is rebuilt every frame and never stepped.
    pub fn shape(&self, shape: &mut Pool) {
        shape.clear();
        if self.gone {
            return;
        }
        let ring = self.ring();
        if ring <= 0.0 {
            return;
        }
        let spin = self.spin();
        let r = RADIUS * ring;
        // The rim: two counter-turning bands of cells, the outer one broken into dashes.
        let n = ((TAU * r) / (CELL * 0.9)).ceil().max(12.0) as u32;
        let fill = if self.t < SNAP {
            smooth((self.t - JOIN) / (SNAP - JOIN)).max(0.25)
        } else {
            1.0
        };
        for i in 0..n {
            let share = i as f32 / n as f32;
            if share > fill {
                continue;
            }
            let a = share * TAU + spin;
            let wob = 1.0 + 0.03 * (a * 5.0 + self.t * 6.0).sin();
            let c = if i % 5 == 0 {
                lift(self.tint.rim, 0.55)
            } else {
                self.tint.rim
            };
            shape.add(still(
                self.at(r * wob * a.cos(), r * wob * a.sin()),
                0.1,
                c,
                1.0,
            ));
            if i % 4 != 3 {
                let b = share * TAU - spin * 1.4;
                let r2 = r * 1.09;
                shape.add(still(
                    self.at(r2 * b.cos(), r2 * b.sin()),
                    0.065,
                    lift(self.tint.rim, 0.3),
                    0.85,
                ));
            }
        }
        // The swirl: rings of cells inward, each turned more the nearer the centre, from the rim colour to the heart.
        let open = self.aperture();
        if open <= 0.0 {
            return;
        }
        let inner = r * 0.96 * open;
        let rings = (inner / CELL).floor() as u32;
        for k in 1..=rings {
            let rk = k as f32 * CELL;
            let depth = 1.0 - rk / inner.max(0.01);
            let count = ((TAU * rk) / CELL).ceil().max(6.0) as u32;
            let twist = spin * (0.4 + 1.6 * depth) + depth * 4.0;
            for j in 0..count {
                let a = j as f32 / count as f32 * TAU + twist;
                // Spiral arms: a brighter band every third of a turn, darker lanes between them.
                let arm = ((a * 3.0 - rk * 5.0).sin() * 0.5 + 0.5).powi(3);
                let c = mix(self.tint.rim, self.tint.heart, depth.powf(0.6));
                let c = lift(c, arm * 0.4);
                let alpha = (0.45 + 0.5 * arm) * open;
                // The heart is lit, not light, so a dark sky beyond reads dark; the outer swirl and the arms shine.
                let mut p = still(self.at(rk * a.cos(), rk * a.sin()), CELL * 1.05, c, alpha);
                p.glow = depth < 0.45 || arm > 0.6;
                shape.add(p);
            }
        }
    }

    /// Whether a point (a player's feet plus a little) has passed through the open swirl: within the ring and less
    /// than half a block from its plane.
    pub fn contains(&self, p: V3) -> bool {
        if !self.passable() {
            return false;
        }
        let c = self.place.at;
        let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let f = self.place.forward;
        let r = self.place.right();
        let u = self.place.up;
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (x, y, z) = (dot(d, r), dot(d, u), dot(d, f));
        z.abs() < 0.5 && x * x + y * y < (RADIUS * self.ring() * 0.85).powi(2)
    }
}

/// A particle that only stands and shines this frame.
fn still(pos: V3, size: f32, rgb: [u8; 3], alpha: f32) -> Particle {
    let mut p = Particle::new(pos, [0.0; 3], 1.0, size, rgb)
        .glow()
        .opacity(alpha);
    p.curve = Curve::Hold;
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate() -> Gateway {
        Gateway::new(
            Place::facing([0.0, 1.6, -2.5], [0.0, 0.0, 1.0]),
            Tint {
                rim: [255, 170, 0],
                heart: [40, 30, 80],
            },
        )
    }

    fn run(g: &mut Gateway, secs: f32, sparks: &mut Pool) -> Vec<Cue> {
        let mut cues = Vec::new();
        let steps = (secs * 120.0).round() as usize;
        for _ in 0..steps {
            g.step(1.0 / 120.0, sparks, |c| cues.push(c));
        }
        cues
    }

    #[test]
    fn the_beats_come_in_order_and_it_closes_by_itself() {
        let mut g = gate();
        let mut sparks = Pool::with_cap(4000);
        let cues = run(&mut g, SNAP + OPEN + STAND + CLOSE + 0.2, &mut sparks);
        assert_eq!(
            cues,
            vec![Cue::Begin, Cue::Join, Cue::Snap, Cue::Closing, Cue::Gone]
        );
        assert!(g.gone());
    }

    #[test]
    fn the_hands_rise_trace_and_lower() {
        let mut g = gate();
        let mut sparks = Pool::with_cap(4000);
        run(&mut g, 0.1, &mut sparks);
        assert!(g.arms().raise < 1.0 && g.arms().reach == 0.0);
        run(&mut g, 0.5, &mut sparks);
        assert!(g.arms().raise > 0.99 && g.arms().reach > 0.9);
        assert!(!sparks.is_empty(), "the fingertips leave trails");
        run(&mut g, 1.2, &mut sparks);
        assert!(g.arms().raise < 0.01, "the arms are down once it stands");
    }

    #[test]
    fn it_opens_after_the_snap_and_can_be_walked_through() {
        let mut g = gate();
        let mut sparks = Pool::with_cap(4000);
        let mut shape = Pool::with_cap(8000);
        run(&mut g, 0.9, &mut sparks);
        assert!(g.ring() > 0.0 && g.aperture() == 0.0);
        g.shape(&mut shape);
        let rim_only = shape.len();
        assert!(!g.contains([0.0, 1.6, -2.5]));
        run(&mut g, 0.6, &mut sparks);
        g.shape(&mut shape);
        assert!(shape.len() > rim_only * 3, "the swirl fills the ring");
        assert!(g.contains([0.0, 1.6, -2.5]));
        assert!(!g.contains([0.0, 1.6, -4.0]), "behind it is not inside it");
        assert!(!g.contains([3.0, 1.6, -2.5]), "beside it is not inside it");
    }

    #[test]
    fn the_same_steps_make_the_same_sparks() {
        let (mut a, mut b) = (gate(), gate());
        let (mut pa, mut pb) = (Pool::with_cap(4000), Pool::with_cap(4000));
        run(&mut a, 1.3, &mut pa);
        run(&mut b, 1.3, &mut pb);
        let la: Vec<_> = pa.visible().map(|p| p.look()).collect();
        let lb: Vec<_> = pb.visible().map(|p| p.look()).collect();
        assert_eq!(la, lb);
    }

    #[test]
    fn closing_early_shrinks_it_away() {
        let mut g = gate();
        let mut sparks = Pool::with_cap(4000);
        run(&mut g, 2.0, &mut sparks);
        g.close();
        assert!(!g.passable());
        let cues = run(&mut g, CLOSE + 0.05, &mut sparks);
        assert!(cues.contains(&Cue::Gone));
        let mut shape = Pool::with_cap(100);
        g.shape(&mut shape);
        assert!(shape.is_empty());
    }

    /// The cost of one open gateway: `cargo test --release -p terrane_core gateway_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn gateway_cost() {
        let mut g = gate();
        let mut sparks = Pool::with_cap(1200);
        let mut shape = Pool::with_cap(1600);
        run(&mut g, 2.0, &mut sparks);
        let n = 600;
        let t = std::time::Instant::now();
        for _ in 0..n {
            g.step(1.0 / 120.0, &mut sparks, |_| {});
            g.shape(&mut shape);
        }
        let us = t.elapsed().as_secs_f64() * 1e6 / n as f64;
        eprintln!(
            "open gateway: {us:.1} us a frame, {} shape cells, {} sparks",
            shape.len(),
            sparks.len()
        );
    }
}
