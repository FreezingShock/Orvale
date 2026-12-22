//! A conjured gateway: hands trace circles, their sparks join into a spinning ring, the ring tears open into a
//! standing gateway, it stands a while and closes. This module is the clock, the shape and the sparks. A game gives
//! it two colours (the rim and the swirl's heart), a place, and draws what it fills in; it names no world.
//!
//! The standing gateway is voxels on one square grid (`CELL`): a frame of chunky blocks round a disc of cells. The
//! cells never move while it stands; the swirl runs through their colour, size and depth, so it reads as blocks and
//! has no gaps. A dark sheet behind the cells keeps it opaque from every side. `Gateway::shape` fills the voxels.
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
/// Edge of the swirl's cells, in blocks (fine voxels). `CELLS_ACROSS` of them reach from the centre to the frame.
const CELL: f32 = RADIUS / CELLS_ACROSS as f32;
const CELLS_ACROSS: i32 = 12;
/// How many cells thick the frame is, outside `RADIUS`.
const FRAME_CELLS: i32 = 2;
/// Past this many blocks from the eye the disc is drawn with cells twice as wide (a cell is about a pixel there).
const FAR: f32 = 48.0;
/// The body passes through once its middle is this close to the gateway's plane: the swirl still fills the whole view
/// (the eye has not reached it), so the frame before the crossing and the frame after it join.
pub const REACH: f32 = 0.5;
/// Arrivals stand this far out of the plane of the gateway they come from: just past `REACH`.
pub const EXIT: f32 = 0.75;
/// How long a gateway stands behind an arrival before it closes.
const LINGER: f32 = 0.9;
/// Seconds an exit's colour takes to turn from the gateway that was walked into.
const MELT: f32 = 1.2;
/// Sparks a second from each fingertip while the hands trace.
const TRAIL_RATE: f32 = 260.0;
/// Sparks a second spilling off the rim while it stands.
const SPILL_RATE: f32 = 110.0;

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

/// One box of the standing gateway: its centre in the world, its half size along the gateway's right, up and forward,
/// its colour, and whether it shines (drawn unshaded).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voxel {
    pub at: V3,
    pub half: V3,
    pub rgb: [u8; 3],
    pub glow: bool,
}

/// How the eye sees a gateway this frame (`Gateway::shape`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// Blocks from the eye to its centre.
    pub distance: f32,
    /// Draw the frame alone: a chase camera looks through it at the figure that just stepped out.
    pub hollow: bool,
}

/// Where a body crossed a gateway: what the far side needs to carry the walk on without a jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    /// The level direction the body went through (unit).
    pub along: V3,
    /// Blocks to the right of the centre, seen along `along`.
    pub side: f32,
}

/// One cell of the disc or the frame, worked out once.
struct Cell {
    x: f32,
    y: f32,
    /// Distance from the centre as a share of `RADIUS`, the angle, and a fixed random share.
    r: f32,
    a: f32,
    h: f32,
}

/// The disc's cells, the same disc in cells twice as wide, the frame's cells, and the half widths of the dark sheet's
/// rows (bottom to top).
struct Grid {
    disc: Vec<Cell>,
    coarse: Vec<Cell>,
    frame: Vec<Cell>,
    rows: Vec<(f32, f32)>,
}

fn grid() -> &'static Grid {
    static GRID: std::sync::OnceLock<Grid> = std::sync::OnceLock::new();
    GRID.get_or_init(|| {
        let cells = |n: i32, size: f32, keep: &dyn Fn(f32) -> bool| {
            let mut out = Vec::new();
            for j in -n..n {
                for i in -n..n {
                    let (x, y) = ((i as f32 + 0.5) * size, (j as f32 + 0.5) * size);
                    let r = x.hypot(y) / RADIUS;
                    if keep(r) {
                        out.push(Cell {
                            x,
                            y,
                            r,
                            a: y.atan2(x),
                            h: hash(0x51ED, (i + 64) as u32, (j + 64) as u32),
                        });
                    }
                }
            }
            out
        };
        let n = CELLS_ACROSS;
        let outer = 1.0 + (FRAME_CELLS as f32 - 0.25) / n as f32;
        let disc = cells(n + 1, CELL, &|r| r <= 1.0);
        let rows = (-n..n)
            .filter_map(|j| {
                let y = (j as f32 + 0.5) * CELL;
                let half = disc
                    .iter()
                    .filter(|c| (c.y - y).abs() < CELL * 0.1)
                    .map(|c| c.x + CELL * 0.5)
                    .fold(0.0, f32::max);
                (half > 0.0).then_some((y, half))
            })
            .collect();
        Grid {
            coarse: cells(n / 2, CELL * 2.0, &|r| r <= 1.0),
            frame: cells(n + FRAME_CELLS, CELL, &|r| r > 1.0 && r <= outer),
            disc,
            rows,
        }
    })
}

/// The swirl's brightness at `r` (share of the radius) and angle `a`, `phase` turns in: 0 the dark lanes, 1 the
/// bright arms and the heart. Three broad arms wind inward, five finer ones run against them, and rings fall in.
fn swirl(r: f32, a: f32, phase: f32) -> f32 {
    let wind = 5.2 * (r + 0.1).ln();
    let arms = (3.0 * a + wind + 2.4 * phase).sin();
    let cross = (5.0 * a - 7.0 * r - 1.5 * phase).sin();
    let rings = (11.0 * r + 3.1 * phase).sin();
    let heart = (1.0 - r / (0.2 + 0.03 * (1.7 * phase).sin())).max(0.0);
    (0.42 + 0.34 * arms + 0.12 * cross + 0.1 * rings + 1.2 * heart).clamp(0.0, 1.0)
}

/// The steps of the swirl's palette, dark to bright, so its colours are flat like a block's.
const STEPS: usize = 7;

/// A gateway's colours, dark lane to bright arm. The dark is the heart sunk into blue-purple, never black.
fn palette(t: Tint) -> [[u8; 3]; STEPS] {
    let deep = mix(t.heart, [44, 30, 84], 0.62);
    [
        deep,
        mix(deep, t.heart, 0.5),
        t.heart,
        mix(t.heart, t.rim, 0.5),
        t.rim,
        lift(t.rim, 0.35),
        lift(t.rim, 0.75),
    ]
}

/// The swirl's flat colour at a point `x`, `y` (shares of the radius): for a screen that is all swirl while a body is
/// between two worlds.
pub fn swirl_rgb(x: f32, y: f32, phase: f32, tint: Tint) -> [u8; 3] {
    let v = swirl(x.hypot(y), y.atan2(x), phase);
    palette(tint)[((v * STEPS as f32) as usize).min(STEPS - 1)]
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
    /// How long it stands once open; infinite for a permanent one.
    stand: f32,
    /// How awake it is, 0 calm (nobody near) to 1: it spins faster, shines more and draws in more sparks.
    wake: f32,
    /// The swirl's own clock. It runs on `wake`, so waking never makes the swirl jump.
    phase: f32,
    /// The colours it is turning from, and the seconds since.
    melt: Option<(Tint, f32)>,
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
            stand: STAND,
            wake: 1.0,
            phase: 0.0,
            melt: None,
        }
    }

    /// A gateway that is already open and never closes by itself, calm until `set_wake`.
    pub fn standing(place: Place, tint: Tint) -> Gateway {
        Gateway {
            t: SNAP + OPEN + 1.0,
            stand: f32::INFINITY,
            wake: 0.0,
            ..Gateway::new(place, tint)
        }
    }

    /// The far end of a gateway just walked through: open at first, closing by itself behind the arrival.
    pub fn exit(place: Place, tint: Tint) -> Gateway {
        Gateway {
            stand: 1.0 + LINGER,
            wake: 1.0,
            ..Gateway::standing(place, tint)
        }
    }

    /// Starts in the colours and at the swirl of the gateway that was walked into, and turns to its own.
    pub fn follow(mut self, from: &Gateway) -> Gateway {
        self.phase = from.phase;
        self.wake = from.wake;
        if from.tint != self.tint {
            self.melt = Some((from.tint, 0.0));
        }
        self
    }

    /// How near somebody is, 0 to 1. It eases there, so a jump in distance never shows.
    pub fn set_wake(&mut self, to: f32, dt: f32) {
        self.wake += (to.clamp(0.0, 1.0) - self.wake) * (1.0 - (-3.0 * dt).exp());
    }

    /// See `set_wake`.
    pub fn wake(&self) -> f32 {
        self.wake
    }

    /// The swirl's clock, for `swirl_rgb`.
    pub fn phase(&self) -> f32 {
        self.phase
    }

    /// The colours it shows now.
    pub fn colours(&self) -> Tint {
        match self.melt {
            Some((from, t)) => {
                let k = smooth(t / MELT);
                Tint {
                    rim: mix(from.rim, self.tint.rim, k),
                    heart: mix(from.heart, self.tint.heart, k),
                }
            }
            None => self.tint,
        }
    }

    /// How strongly it lights the air round it, 0 to 1.
    pub fn light(&self) -> f32 {
        let beat = 0.5 + 0.5 * (self.phase * 1.3).sin();
        (self.aperture() * (0.13 + 0.09 * self.wake + 0.04 * beat) + 0.8 * self.flash()).min(1.0)
    }

    /// Whether it has finished closing.
    pub fn gone(&self) -> bool {
        self.gone
    }

    /// Whether it is open enough to walk through.
    pub fn passable(&self) -> bool {
        self.aperture() > 0.3 && self.closing.is_none()
    }

    /// It stands until it is closed or walked through, however long that takes.
    pub fn keep(&mut self) {
        self.stand = f32::INFINITY;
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

    /// How much of the frame has come together, 0 before the trails join to 1.
    pub fn ring(&self) -> f32 {
        ((self.t - JOIN) / (SNAP - JOIN)).clamp(0.0, 1.0) * (1.0 - self.close_share())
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

    /// Where the hands' sparks are traced, in the gateway's plane (right, up), for the hand on `side` (1 right,
    /// -1 left). Each hand draws its own small circle beside the centre; the two slide together as they join and widen onto the frame.
    fn fingertip(&self, side: f32) -> (f32, f32) {
        let a = self.arms();
        let join = smooth((self.t - JOIN) / (SNAP - JOIN));
        let cx = side * RADIUS * 0.36 * (1.0 - join);
        let r = RADIUS * (0.2 + 0.85 * join) * a.reach.max(join);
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

    /// A point in the gateway's plane, `toward` blocks nearer the conjurer.
    fn near(&self, x: f32, y: f32, toward: f32) -> V3 {
        let p = self.at(x, y);
        let f = self.place.forward;
        [
            p[0] - f[0] * toward,
            p[1] - f[1] * toward,
            p[2] - f[2] * toward,
        ]
    }

    fn rand(&self, k: u32) -> f32 {
        hash(0x6A7E, self.count, k)
    }

    /// Moves the gateway on by `dt` seconds, throws its sparks into `sparks` (the caller steps the pool), and
    /// reports what happened (`fire`).
    pub fn step(&mut self, dt: f32, sparks: &mut Pool, mut fire: impl FnMut(Cue)) {
        if self.gone {
            return;
        }
        let before = self.t;
        self.t += dt;
        // The swirl drags while it is calm, quickens as someone comes near, and races while it opens or closes.
        let rush = self.flash() * 3.0 + if self.closing.is_some() { 3.0 } else { 0.0 };
        self.phase += dt * (0.55 + 0.75 * self.wake + rush);
        if let Some((_, t)) = self.melt.as_mut() {
            *t += dt;
            if *t >= MELT {
                self.melt = None;
            }
        }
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
        if self.closing.is_none() && self.t >= SNAP + OPEN + self.stand {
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
            SPILL_RATE * (0.35 + 0.65 * self.wake)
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
    }

    /// One spark off a fingertip. Three kinds, by turn: small glowing cubes that hang and fall, quick streaks
    /// flicked along the circle, and the odd large glowing voxel that drifts slowly. All solid.
    fn trail_spark(&mut self) -> Particle {
        let tint = self.colours();
        let side = if self.count.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let (x, y) = self.fingertip(side);
        let j = (self.rand(1) - 0.5) * 0.05;
        let pos = self.at(x + j, y - j);
        let out = self.place.dir([0.0, 0.0, -1.0]);
        let s = 0.3 + 0.5 * self.rand(2);
        let kind = self.rand(5);
        let fade = mix(tint.rim, tint.heart, 0.5);
        if kind < 0.25 {
            // A streak flicked along the circle's turn.
            let a = side * self.arms().turn;
            let t = self.place.dir([-a.sin() * side * 1.6, a.cos() * 1.6, -0.3]);
            return Particle::new(
                pos,
                t,
                0.28 + 0.15 * self.rand(4),
                0.035,
                lift(tint.rim, 0.5),
            )
            .glow()
            .drag(4.0)
            .streak(0.06)
            .fade_to(tint.rim);
        }
        if kind > 0.88 {
            // A big slow voxel.
            return Particle::new(
                pos,
                [out[0] * 0.2, 0.1, out[2] * 0.2],
                0.9 + 0.4 * self.rand(4),
                0.1,
                lift(tint.rim, 0.2),
            )
            .glow()
            .drag(2.0)
            .gravity(-0.2)
            .fade_to(fade);
        }
        let vel = [out[0] * s, out[1] * s + 0.15, out[2] * s];
        let c = if self.rand(3) < 0.3 {
            lift(tint.rim, 0.6)
        } else {
            tint.rim
        };
        Particle::new(pos, vel, 0.5 + 0.35 * self.rand(4), 0.055, c)
            .glow()
            .drag(3.0)
            .gravity(0.6)
            .fade_to(fade)
    }

    /// One particle off the standing gateway. Embers fall from the rim, motes rise off it, and heart-coloured motes
    /// are drawn in toward the centre.
    fn spill_spark(&mut self) -> Particle {
        let tint = self.colours();
        let a = self.rand(1) * TAU;
        let r = RADIUS * 1.08;
        let kind = self.rand(5);
        if kind < 0.3 {
            // Drawn inward, toward the swirl's heart, a little in front of it.
            let rr = r * (0.7 + 0.25 * self.rand(2));
            // On either face: a permanent gateway is walked into from both.
            let face = if self.rand(6) < 0.5 { 0.24 } else { -0.24 };
            let pos = self.near(rr * a.cos(), rr * a.sin(), face);
            let s = rr / 1.1;
            let vel = self.place.dir([-a.cos() * s, -a.sin() * s, 0.0]);
            return Particle::new(pos, vel, 0.9, 0.06, lift(tint.heart, 0.5))
                .glow()
                .fade_to(tint.heart);
        }
        let pos = self.at(r * a.cos(), r * a.sin());
        if kind < 0.6 {
            // A mote rising off the rim and swelling.
            let vel = self.place.dir([
                a.cos() * 0.25,
                0.4 + 0.3 * self.rand(2),
                -0.3 * self.rand(3),
            ]);
            let mut p = Particle::new(
                pos,
                vel,
                1.0 + 0.5 * self.rand(4),
                0.07,
                lift(tint.rim, 0.4),
            )
            .glow()
            .drag(1.0)
            .gravity(-0.3)
            .fade_to(tint.rim);
            p.curve = Curve::Puff;
            return p;
        }
        let out = [a.cos() * 0.5, a.sin() * 0.5 + 0.2, -0.4 * self.rand(2)];
        let vel = self.place.dir(out);
        Particle::new(
            pos,
            vel,
            0.6 + 0.4 * self.rand(3),
            0.05,
            lift(tint.rim, 0.3),
        )
        .glow()
        .drag(1.5)
        .gravity(1.2)
        .fade_to(tint.rim)
    }

    fn snap_burst(&mut self, sparks: &mut Pool) {
        let tint = self.colours();
        for i in 0..90u32 {
            self.count = self.count.wrapping_add(1);
            let a = i as f32 / 90.0 * TAU + self.rand(1) * 0.1;
            let r = RADIUS;
            let pos = self.at(r * a.cos(), r * a.sin());
            let s = 2.0 + 2.5 * self.rand(2);
            let vel = self
                .place
                .dir([a.cos() * s, a.sin() * s, -0.8 * self.rand(3)]);
            let c = if i % 3 == 0 {
                [255, 246, 228]
            } else {
                lift(tint.rim, 0.25)
            };
            sparks.add(
                Particle::new(pos, vel, 0.45 + 0.3 * self.rand(4), 0.06, c)
                    .glow()
                    .drag(4.0)
                    .streak(0.05)
                    .fade_to(tint.rim),
            );
        }
    }

    /// Adds this frame's voxels to `out`. Nothing is kept between frames: every motion follows from the clocks.
    pub fn shape(&self, seen: Seen, out: &mut Vec<Voxel>) {
        if self.gone || self.t < JOIN {
            return;
        }
        let shades = palette(self.colours());
        self.frame(&shades, out);
        if !seen.hollow {
            self.disc(&shades, seen.distance > FAR, out);
        }
        self.crown(&shades, out);
    }

    fn voxel(&self, c: [f32; 3], half: V3, rgb: [u8; 3], glow: bool) -> Voxel {
        Voxel {
            at: self.place.local(c),
            half,
            rgb,
            glow,
        }
    }

    /// The frame: blocks fly in along both sides from the foot to the crown and lock onto the grid, then lights run
    /// round them. As it closes they come loose and scatter.
    fn frame(&self, shades: &[[u8; 3]; STEPS], out: &mut Vec<Voxel>) {
        let built = ((self.t - JOIN) / (SNAP - JOIN)).clamp(0.0, 1.0);
        let shut = self.close_share();
        for c in &grid().frame {
            // 0 at the foot, 1 at the crown.
            let climb = (c.y / (RADIUS * 1.15) + 1.0) * 0.5;
            let k = smooth((built - climb * 0.65 - c.h * 0.08) / 0.27);
            let left = (1.0 - k) + shut * (0.6 + 0.8 * c.h);
            let size = k * (1.0 - shut);
            if size <= 0.02 {
                continue;
            }
            // Loose blocks sit further out and a little round the ring from their place.
            let (x, y) = if left > 0.0 {
                let turn = c.a - left * (0.5 + 0.5 * c.h);
                let r = RADIUS * (c.r + left * (0.35 + 0.5 * c.h));
                (r * turn.cos(), r * turn.sin())
            } else {
                (c.x, c.y)
            };
            // Three lights chase round the frame; between them it is a dark and a mid block by turns.
            let chase = (3.0 * c.a - 2.0 * self.phase).sin() * 0.5 + 0.5;
            let hot = chase.powi(4) * (0.55 + 0.45 * self.wake) + left.min(1.0);
            let (rgb, glow) = if hot > 0.7 {
                (shades[6], true)
            } else if hot > 0.4 {
                (shades[5], true)
            } else if c.r < 1.0 + 0.75 / CELLS_ACROSS as f32 {
                // A dark lip sets the frame off from the swirl.
                (shades[0], false)
            } else if c.h < 0.4 {
                (shades[3], true)
            } else {
                (shades[4], true)
            };
            let thick = if c.h > 0.7 { 0.2 } else { 0.165 };
            let half = CELL * 0.5 * size;
            out.push(self.voxel(
                [x, y, left * (c.h - 0.5)],
                [half, half, thick * size],
                rgb,
                glow,
            ));
        }
    }

    /// The disc: it fills from the frame inward as it opens, and drains into its heart as it closes.
    fn disc(&self, shades: &[[u8; 3]; STEPS], far: bool, out: &mut Vec<Voxel>) {
        let open = smooth((self.t - SNAP) / OPEN);
        let shut = self.close_share();
        if open <= 0.0 || shut >= 1.0 {
            return;
        }
        let grid = grid();
        let (cells, size) = if far {
            (&grid.coarse, CELL * 2.0)
        } else {
            (&grid.disc, CELL)
        };
        let whole = open >= 1.0 && shut <= 0.0;
        if whole {
            // The sheet between the cells: nothing behind the gateway ever shows through.
            for &(y, half) in &grid.rows {
                out.push(self.voxel([0.0, y, 0.0], [half, CELL * 0.5, 0.03], shades[0], true));
            }
        }
        for c in cells {
            let fill = smooth((open * 1.4 - (1.0 - c.r) - 0.12 * c.h) / 0.28);
            if fill <= 0.0 {
                continue;
            }
            let v = swirl(c.r, c.a, self.phase);
            let step = ((v * STEPS as f32) as usize).min(STEPS - 1);
            // Bright cells are bigger and stand out further on both faces, in whole steps.
            let up = step as f32 / (STEPS - 1) as f32;
            let half = size * 0.5 * (0.84 + 0.16 * up) * fill * (1.0 - 0.6 * shut);
            let (x, y) = if shut > 0.0 {
                let pull = 1.0 - smooth((shut * 1.3 - 0.3 * c.r).max(0.0));
                let turn = c.a + 2.6 * shut * (1.2 - c.r);
                let r = RADIUS * c.r * pull;
                (r * turn.cos(), r * turn.sin())
            } else {
                (c.x, c.y)
            };
            out.push(self.voxel(
                [x, y, 0.0],
                [half, half, 0.045 + 0.075 * up],
                shades[step],
                true,
            ));
        }
    }

    /// Loose blocks circling just off the frame: close in and slow while it is calm, wide and quick when awake.
    fn crown(&self, shades: &[[u8; 3]; STEPS], out: &mut Vec<Voxel>) {
        const BLOCKS: u32 = 14;
        let size = smooth((self.t - SNAP) / OPEN) * (1.0 - self.close_share());
        if size <= 0.02 {
            return;
        }
        for i in 0..BLOCKS {
            let h = |k: u32| hash(0x7A1C, i, k);
            let way = if i % 3 == 0 { -1.0 } else { 1.0 };
            let a = i as f32 / BLOCKS as f32 * TAU + way * self.phase * (0.35 + 0.3 * h(0));
            let bob = (self.phase * (0.8 + h(1)) + h(2) * TAU).sin();
            let r = RADIUS * 1.2 + (0.1 + 0.2 * h(3)) * (0.5 + 0.5 * self.wake) + 0.04 * bob;
            let half = (0.035 + 0.04 * h(4)) * size;
            out.push(self.voxel(
                [r * a.cos(), r * a.sin(), 0.22 * (h(5) - 0.5) + 0.06 * bob],
                [half; 3],
                shades[4 + (i % 3) as usize],
                true,
            ));
        }
    }

    /// Whether a body whose middle went from `from` to `to` this step passed through the open swirl, from either side.
    /// The whole step counts, so nobody runs through it between two frames; a jump of over 3 blocks is a teleport.
    pub fn crossed(&self, from: V3, to: V3) -> Option<Crossing> {
        if !self.passable() {
            return None;
        }
        let r = self.place.right();
        let u = self.place.up;
        let f = self.place.forward;
        let c = self.place.at;
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let local = |p: V3| {
            let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
            [dot(d, r), dot(d, u), dot(d, f)]
        };
        let (a, b) = (local(from), local(to));
        let step = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        if dot(step, step) > 9.0 {
            return None;
        }
        let through = a[2] * b[2] < 0.0;
        if !through && (b[2].abs() > REACH || b[2].abs() >= a[2].abs()) {
            return None;
        }
        // Where it met the plane, or where it is now when it has not got that far.
        let k = if through { a[2] / (a[2] - b[2]) } else { 1.0 };
        let (x, y) = (a[0] + step[0] * k, a[1] + step[1] * k);
        if x * x + y * y > RADIUS * RADIUS {
            return None;
        }
        let way = if a[2] < 0.0 { 1.0 } else { -1.0 };
        Some(Crossing {
            along: [f[0] * way, 0.0, f[2] * way],
            side: x * way,
        })
    }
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
            sparks.step(1.0 / 120.0);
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
        run(&mut g, 1.0, &mut sparks);
        assert!(g.ring() > 0.0 && g.aperture() == 0.0);
        let rim_only = shape(&g).len();
        assert!(rim_only > 0);
        // It faces +z at z -2.5: walked into from the near side (smaller z) or the far one.
        let (before, at) = ([0.0, 1.0, -3.2], [0.0, 1.0, -2.95]);
        assert_eq!(g.crossed(before, at), None, "not open yet");
        run(&mut g, 0.5, &mut sparks);
        assert!(shape(&g).len() > rim_only * 2, "the swirl fills the ring");
        let c = g.crossed(before, at).expect("walked in");
        assert_eq!(c.along, [0.0, 0.0, 1.0]);
        let back = g.crossed([0.4, 1.0, -1.9], [0.4, 1.0, -2.1]).unwrap();
        assert_eq!(back.along, [0.0, 0.0, -1.0]);
        // The same spot lies on the other hand when it is walked into the other way.
        let ahead = g.crossed([0.4, 1.0, -3.1], [0.4, 1.0, -2.9]).unwrap();
        assert!((ahead.side + back.side).abs() < 1e-6 && ahead.side != 0.0);
        assert_eq!(g.crossed([0.0, 1.0, -4.2], [0.0, 1.0, -4.0]), None);
        assert_eq!(g.crossed([3.0, 1.0, -3.0], [3.0, 1.0, -2.6]), None);
        assert_eq!(g.crossed(at, before), None, "walking away from it");
    }

    #[test]
    fn nobody_runs_through_it_between_two_frames() {
        let g = Gateway::standing(gate().place, gate().tint);
        // Speeds from a walk to a fast flight, at frame rates from 10 to 240: every one is caught.
        for speed in [2.0f32, 4.3, 7.0, 12.0, 25.0] {
            for fps in [10.0f32, 30.0, 60.0, 144.0, 240.0] {
                let mut z = -7.03f32;
                let mut hit = false;
                while z < 2.0 {
                    let next = z + speed / fps;
                    hit |= g.crossed([0.2, 1.0, z], [0.2, 1.0, next]).is_some();
                    z = next;
                }
                assert!(hit, "{speed} blocks a second at {fps} fps");
            }
        }
        // A teleport over it is no crossing.
        assert_eq!(g.crossed([0.0, 1.0, -9.0], [0.0, 1.0, 9.0]), None);
    }

    /// Nothing shows through a standing gateway: every point of the disc is covered by a voxel, near and far.
    #[test]
    fn the_open_swirl_has_no_holes() {
        let mut g = Gateway::standing(gate().place, gate().tint);
        let mut sparks = Pool::with_cap(400);
        for _ in 0..12 {
            run(&mut g, 0.21, &mut sparks);
            for distance in [1.0, 100.0] {
                let mut v = Vec::new();
                let seen = Seen {
                    distance,
                    hollow: false,
                };
                g.shape(seen, &mut v);
                let c = g.place.at;
                let r = g.place.right();
                for i in 0..400 {
                    let a = i as f32 * 2.399;
                    let d = RADIUS * (i as f32 / 400.0).sqrt();
                    let (x, y) = (d * a.cos(), d * a.sin());
                    let covered = v.iter().any(|b| {
                        let bx = (b.at[0] - c[0]) * r[0] + (b.at[2] - c[2]) * r[2];
                        let by = b.at[1] - c[1];
                        (bx - x).abs() <= b.half[0] + 1e-4 && (by - y).abs() <= b.half[1] + 1e-4
                    });
                    assert!(covered, "a hole at {x:.2}, {y:.2}");
                }
            }
        }
    }

    #[test]
    fn it_moves_at_every_stage() {
        let mut g = gate();
        let mut sparks = Pool::with_cap(4000);
        run(&mut g, JOIN + 0.05, &mut sparks);
        let mut last = shape(&g);
        while !g.gone() {
            run(&mut g, 0.1, &mut sparks);
            let now = shape(&g);
            assert_ne!(now, last, "still at {:.2} s", g.t);
            last = now;
        }
        // A permanent one with nobody near still turns.
        let mut g = Gateway::standing(g.place, g.tint);
        let a = shape(&g);
        run(&mut g, 60.0, &mut sparks);
        assert!(!g.gone() && shape(&g) != a);
    }

    #[test]
    fn an_exit_starts_in_the_colours_walked_into_and_closes() {
        let mut from = gate();
        let mut sparks = Pool::with_cap(4000);
        run(&mut from, 3.0, &mut sparks);
        let own = Tint {
            rim: [160, 160, 170],
            heart: [100, 100, 118],
        };
        let mut g = Gateway::exit(from.place, own).follow(&from);
        assert_eq!((g.colours(), g.phase()), (from.tint, from.phase()));
        run(&mut g, 0.3, &mut sparks);
        assert!(g.passable());
        run(&mut g, LINGER + CLOSE, &mut sparks);
        assert!(g.gone());
    }

    fn shape(g: &Gateway) -> Vec<Voxel> {
        let mut v = Vec::new();
        g.shape(Seen::default(), &mut v);
        v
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
        assert!(shape(&g).is_empty());
    }

    /// The cost of one open gateway: `cargo test --release -p terrane_core gateway_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn gateway_cost() {
        let mut g = gate();
        let mut sparks = Pool::with_cap(1200);
        let mut out = Vec::new();
        run(&mut g, 2.0, &mut sparks);
        let n = 600;
        let t = std::time::Instant::now();
        for _ in 0..n {
            g.step(1.0 / 120.0, &mut sparks, |_| {});
            sparks.step(1.0 / 120.0);
            out.clear();
            g.shape(Seen::default(), &mut out);
        }
        let us = t.elapsed().as_secs_f64() * 1e6 / n as f64;
        eprintln!(
            "open gateway: {us:.1} us a frame, {} shape cells, {} sparks",
            out.len(),
            sparks.len()
        );
    }
}
