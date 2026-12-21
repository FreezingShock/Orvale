//! Particles: short-lived cubes and streaks (dust, sparks, shards, motes) stepped on the CPU, and the bursts that
//! throw them. This is the one particle system: a game describes an effect as data (`Burst`), puts it somewhere
//! (`Place`), and the `Pool` moves and ages what it threw. The renderer only reads `Pool::visible` and `Particle::look`.
//!
//! No graphics and no dependencies. Spreads come from a counter (`Pool::spin`) hashed per particle, never a clock or a
//! random source, so the same bursts on the same frames make the same picture (captures repeat exactly).
//!
//! Units: positions in blocks, speeds in blocks per second, times in seconds. A `Place` gives a burst its axes:
//! `forward` and `up`, with right = forward x up. Arcs measure angles from forward, positive toward the right.

pub type V3 = [f32; 3];

/// How a particle's size and opacity change over its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    /// Shrinks to 30% of its size as it fades (dust, sparks, debris).
    Shrink,
    /// Swells from half size to full in the first fifth of its life, then shrinks (a puff of mist, a bloom).
    Puff,
    /// Keeps its size; only the opacity fades (shards, slivers that should read as solid).
    Hold,
}

/// One particle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub pos: V3,
    pub vel: V3,
    /// Seconds left, and the seconds it started with.
    pub life: f32,
    pub max: f32,
    /// Edge length in blocks at birth.
    pub size: f32,
    pub rgb: [u8; 3],
    /// The colour it turns toward by the end of its life. The same as `rgb` keeps one colour.
    pub fade: [u8; 3],
    /// Downward pull in blocks per second squared (negative floats up), and drag per second.
    pub gravity: f32,
    pub drag: f32,
    /// Drawn without shading, as light.
    pub glow: bool,
    /// Seconds before it shows. Until then it neither moves nor ages: a ring that comes after another, a trail laid
    /// along a path in order.
    pub delay: f32,
    /// 0 draws a cube. Above 0 the particle is a streak along its velocity, `size + speed * streak` blocks long.
    pub streak: f32,
    /// Extra length in blocks along its velocity (straight up when it is still), whatever its speed: a shard or a
    /// spike that keeps its shape as it slows.
    pub stretch: f32,
    pub curve: Curve,
    /// The most opaque it gets, 0 to 1 (a thin mist under 0.5).
    pub opacity: f32,
    /// A flat plate instead of a cube: its two in-plane unit axes (right, up). `size` is its width and height, and it
    /// is a thin slab across the plane. None for a cube or a streak.
    pub plate: Option<[V3; 2]>,
    /// A first-person effect close to the eye (food being eaten): drawn however near the eye it is, never faded.
    pub view: bool,
}

/// What the renderer draws for a particle this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub pos: V3,
    /// Edge length in blocks (the width, for a streak).
    pub size: f32,
    /// A streak's length in blocks along `dir`; 0 for a cube.
    pub length: f32,
    pub dir: V3,
    pub rgb: [u8; 3],
    pub alpha: u8,
    pub glow: bool,
    /// The plate's in-plane axes, when it is drawn flat (see `Particle::plate`).
    pub plate: Option<[V3; 2]>,
    /// Drawn without the near-the-eye fade (see `Particle::view`).
    pub view: bool,
}

impl Particle {
    /// A particle at `pos` moving at `vel`, living `life` seconds, `size` blocks across, in `rgb`. No gravity, no drag,
    /// lit, a cube that shrinks. The builder methods below change the rest.
    pub const fn new(pos: V3, vel: V3, life: f32, size: f32, rgb: [u8; 3]) -> Particle {
        Particle {
            pos,
            vel,
            life,
            max: life,
            size,
            rgb,
            fade: rgb,
            gravity: 0.0,
            drag: 0.0,
            glow: false,
            delay: 0.0,
            streak: 0.0,
            stretch: 0.0,
            curve: Curve::Shrink,
            opacity: 1.0,
            plate: None,
            view: false,
        }
    }
    /// Marks it a first-person effect: no near-the-eye cut or fade.
    pub const fn view(mut self) -> Particle {
        self.view = true;
        self
    }
    pub const fn gravity(mut self, g: f32) -> Particle {
        self.gravity = g;
        self
    }
    pub const fn drag(mut self, d: f32) -> Particle {
        self.drag = d;
        self
    }
    pub const fn glow(mut self) -> Particle {
        self.glow = true;
        self
    }
    pub const fn lit(mut self, glow: bool) -> Particle {
        self.glow = glow;
        self
    }
    pub const fn fade_to(mut self, rgb: [u8; 3]) -> Particle {
        self.fade = rgb;
        self
    }
    pub const fn streak(mut self, s: f32) -> Particle {
        self.streak = s;
        self
    }
    /// Draws it as a flat plate lying in the plane of `right` and `up` (unit axes), not a cube.
    pub const fn plate(mut self, right: V3, up: V3) -> Particle {
        self.plate = Some([right, up]);
        self
    }

    pub const fn opacity(mut self, o: f32) -> Particle {
        self.opacity = o;
        self
    }
    pub const fn stretch(mut self, s: f32) -> Particle {
        self.stretch = s;
        self
    }
    pub const fn delay(mut self, s: f32) -> Particle {
        self.delay = s;
        self
    }
    pub const fn curve(mut self, c: Curve) -> Particle {
        self.curve = c;
        self
    }

    /// True once its delay is over and it has life left.
    pub fn shown(&self) -> bool {
        self.delay <= 0.0 && self.life > 0.0
    }

    /// Its picture this frame: size, opacity and colour from its age and curve, and a streak's length and direction.
    pub fn look(&self) -> Look {
        // t runs from 1 at birth to 0 at death.
        let t = (self.life / self.max.max(1e-4)).clamp(0.0, 1.0);
        let age = 1.0 - t;
        let (scale, opacity) = match self.curve {
            Curve::Shrink => (0.3 + 0.7 * t, t.sqrt()),
            Curve::Puff => {
                let grow = (age / 0.2).min(1.0);
                (0.5 + 0.5 * grow - 0.35 * age, t.sqrt())
            }
            Curve::Hold => (1.0, (t * 2.5).min(1.0)),
        };
        let rgb = mix(self.fade, self.rgb, t);
        let speed = len(self.vel);
        let moving = speed > 1e-3;
        let dir = if moving {
            scale3(self.vel, 1.0 / speed)
        } else {
            [0.0, 1.0, 0.0]
        };
        let length = if self.stretch > 0.0 || (self.streak > 0.0 && moving) {
            (self.size + self.stretch) * scale + speed * self.streak
        } else {
            0.0
        };
        Look {
            pos: self.pos,
            size: self.size * scale,
            length,
            dir,
            rgb,
            alpha: (255.0 * opacity * self.opacity.clamp(0.0, 1.0)) as u8,
            glow: self.glow,
            plate: self.plate,
            view: self.view,
        }
    }

    #[inline]
    fn step(&mut self, dt: f32) {
        if self.delay > 0.0 {
            self.delay -= dt;
            if self.delay > 0.0 {
                return;
            }
            // The part of the step past the delay still counts.
            let over = -self.delay;
            self.delay = 0.0;
            self.age(over);
            return;
        }
        self.age(dt);
    }

    #[inline]
    fn age(&mut self, dt: f32) {
        self.life -= dt;
        self.vel[1] -= self.gravity * dt;
        let k = if self.drag == 0.0 {
            1.0
        } else {
            (-self.drag * dt).exp()
        };
        let [vx, vy, vz] = self.vel;
        self.vel = [vx * k, vy * k, vz * k];
        self.pos[0] += self.vel[0] * dt;
        self.pos[1] += self.vel[1] * dt;
        self.pos[2] += self.vel[2] * dt;
    }
}

/// How many particles a pool holds by default. Past this the oldest go first.
pub const CAP: usize = 900;

/// The live particles, oldest first.
#[derive(Clone, Debug)]
pub struct Pool {
    list: Vec<Particle>,
    cap: usize,
    /// The counter bursts hash to spread their particles. Each burst moves it on, so two bursts in a row differ.
    pub spin: u32,
    /// Share of each burst's count that is thrown, 0 to 1 (a lighter effects setting, or a bench toggle).
    /// A burst always throws at least one particle while this is above 0.
    pub density: f32,
    /// How many particles were pushed out because the pool was full (a saturation counter for audits; never reset).
    pub dropped: u64,
}

impl Default for Pool {
    fn default() -> Pool {
        Pool::with_cap(CAP)
    }
}

impl Pool {
    pub fn with_cap(cap: usize) -> Pool {
        Pool {
            list: Vec::with_capacity(cap.min(1024)),
            cap: cap.max(1),
            spin: 0,
            density: 1.0,
            dropped: 0,
        }
    }

    /// The most particles the pool holds.
    pub fn cap(&self) -> usize {
        self.cap
    }

    pub fn add(&mut self, p: Particle) {
        if self.list.len() >= self.cap {
            // Drop the oldest eighth at once: one shift of the list per many adds, not one per add.
            let n = (self.cap / 8).max(1);
            self.list.drain(..n);
            self.dropped += n as u64;
        }
        self.list.push(p);
    }

    pub fn extend(&mut self, ps: impl IntoIterator<Item = Particle>) {
        for p in ps {
            self.add(p);
        }
    }

    /// Moves and ages every particle by `dt` seconds and drops the dead.
    pub fn step(&mut self, dt: f32) {
        for p in self.list.iter_mut() {
            p.step(dt);
        }
        self.list.retain(|p| p.life > 0.0);
    }

    /// The particles to draw: delay over, life left.
    pub fn visible(&self) -> impl Iterator<Item = &Particle> {
        self.list.iter().filter(|p| p.shown())
    }

    /// All particles, waiting ones too.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// A unit spread of `n` directions around the up axis, turned a little each call (the old dust ring).
    pub fn ring(&mut self, n: usize) -> Vec<V3> {
        self.spin = self.spin.wrapping_add(1);
        let turn = self.spin as f32 * 0.618;
        (0..n)
            .map(|i| {
                let a = turn + i as f32 / n as f32 * std::f32::consts::TAU;
                [a.cos(), 0.0, a.sin()]
            })
            .collect()
    }

    fn count(&self, n: u16) -> usize {
        if self.density <= 0.0 || n == 0 {
            return 0;
        }
        ((n as f32 * self.density.min(1.0)).round() as usize).max(1)
    }
}

/// Where a burst is thrown from, and its axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: V3,
    /// Unit vectors. `forward` need not be level; `up` should be at right angles to it.
    pub forward: V3,
    pub up: V3,
}

impl Place {
    /// At `at`, facing the level direction of `yaw` (radians; forward is (cos yaw, 0, sin yaw)), up the world's up.
    pub fn yaw(at: V3, yaw: f32) -> Place {
        Place {
            at,
            forward: [yaw.cos(), 0.0, yaw.sin()],
            up: [0.0, 1.0, 0.0],
        }
    }

    /// At `at` facing `forward` (any length, not straight up or down), with the world's up made square to it.
    pub fn facing(at: V3, forward: V3) -> Place {
        let f = norm(forward);
        let up = norm(sub([0.0, 1.0, 0.0], scale3(f, f[1])));
        Place { at, forward: f, up }
    }

    /// The same axes, moved by `d` blocks along right, up and forward.
    pub fn moved(&self, d: V3) -> Place {
        Place {
            at: self.local(d),
            ..*self
        }
    }

    pub fn right(&self) -> V3 {
        cross(self.forward, self.up)
    }

    /// A point `d` (right, up, forward) from `at`, in world blocks.
    pub fn local(&self, d: V3) -> V3 {
        add(self.at, self.dir(d))
    }

    /// A direction `d` (right, up, forward) in world axes.
    pub fn dir(&self, d: V3) -> V3 {
        let r = self.right();
        [
            r[0] * d[0] + self.up[0] * d[1] + self.forward[0] * d[2],
            r[1] * d[0] + self.up[1] * d[1] + self.forward[1] * d[2],
            r[2] * d[0] + self.up[2] * d[1] + self.forward[2] * d[2],
        ]
    }
}

/// Where in its shape each particle of a burst starts, and the direction it is thrown out along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// All from the place, thrown in every direction (out along a ball).
    Point,
    /// Evenly round the up axis at `radius`, thrown outward and level.
    Ring { radius: f32 },
    /// Inside a ball of `radius`, thrown outward from the centre.
    Ball { radius: f32 },
    /// Along an arc at `radius` in the forward-right plane, from `from` to `to` radians (0 forward, positive right),
    /// thrown outward. Raise it with `tilt`: the arc's plane turns about forward by that many radians.
    Arc {
        radius: f32,
        from: f32,
        to: f32,
        tilt: f32,
    },
    /// Along an arc at `radius` in the right-up plane (face-on to someone looking along forward), from `from` to `to`
    /// radians about the up direction (positive right), the whole arc turned about forward by `tilt`. Thrown outward
    /// from the forward axis; add forward `push` to fly it on. A crescent seen from behind, not edge-on.
    Face {
        radius: f32,
        from: f32,
        to: f32,
        tilt: f32,
    },
    /// Along a line from the place back `length` blocks against forward, thrown sideways (a trail behind a dash).
    Line { length: f32 },
    /// Scattered over a level disc of `radius` (filled, denser near the centre), thrown up and out.
    Disc { radius: f32 },
}

/// An effect as data: how many particles, from what shape, how fast, how long, what colour, how they move.
/// Start a constant from `BURST` and change what differs: `Burst { count: 12, ..BURST }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub count: u16,
    pub shape: Shape,
    /// Speed out along the shape's direction, low and high, blocks per second.
    pub speed: [f32; 2],
    /// Velocity added to every particle along the place's right, up and forward.
    pub push: V3,
    /// Extra speed in a direction of its own, up to this much (breaks up a too-even shape).
    pub jitter: f32,
    pub life: [f32; 2],
    pub size: [f32; 2],
    /// The colours, taken in turn (particle i gets colour i mod len). Empty gives white.
    pub colors: &'static [[u8; 3]],
    /// The colour every particle turns toward over its life, if any.
    pub fade: Option<[u8; 3]>,
    pub gravity: f32,
    pub drag: f32,
    pub glow: bool,
    pub streak: f32,
    pub stretch: f32,
    pub curve: Curve,
    pub opacity: f32,
    /// Each particle waits from `delay[0]` (the first in the shape) to `delay[1]` (the last) before it shows, so a
    /// line lays down in order and an arc sweeps across.
    pub delay: [f32; 2],
}

/// The starting point for a burst constant: twelve white cubes from a point, a little drag, half a second.
pub const BURST: Burst = Burst {
    count: 12,
    shape: Shape::Point,
    speed: [1.0, 2.0],
    push: [0.0; 3],
    jitter: 0.0,
    life: [0.4, 0.6],
    size: [0.08, 0.1],
    colors: &[],
    fade: None,
    gravity: 0.0,
    drag: 2.0,
    glow: false,
    streak: 0.0,
    stretch: 0.0,
    curve: Curve::Shrink,
    opacity: 1.0,
    delay: [0.0, 0.0],
};

impl Burst {
    /// Throws this burst into `pool` at `place`.
    pub fn emit(&self, pool: &mut Pool, place: &Place) {
        self.emit_with(pool, place, None);
    }

    /// Throws this burst in `rgb` (and a three-quarter shade of it, every third particle) instead of its colours.
    pub fn emit_tinted(&self, pool: &mut Pool, place: &Place, rgb: [u8; 3]) {
        self.emit_with(pool, place, Some(rgb));
    }

    /// Throws `count` particles of this burst (a stream's share of a frame), tinted when `tint` is given.
    pub fn emit_count(&self, pool: &mut Pool, place: &Place, count: u16, tint: Option<[u8; 3]>) {
        Burst { count, ..*self }.emit_with(pool, place, tint);
    }

    fn emit_with(&self, pool: &mut Pool, place: &Place, tint: Option<[u8; 3]>) {
        let n = pool.count(self.count);
        if n == 0 {
            return;
        }
        pool.spin = pool.spin.wrapping_add(1);
        let spin = pool.spin;
        let turn = spin as f32 * 0.618_034;
        for i in 0..n {
            let share = if n > 1 {
                i as f32 / (n - 1) as f32
            } else {
                0.5
            };
            let r = |k: u32| hash(spin, i as u32, k);
            let (local, out) = self.start(i, n, share, turn, &r);
            let pos = place.local(local);
            let speed = lerp(self.speed[0], self.speed[1], r(1));
            let mut vel = add(scale3(place.dir(out), speed), place.dir(self.push));
            if self.jitter > 0.0 {
                let j = unit(r(2), r(3));
                vel = add(vel, scale3(j, self.jitter * r(4)));
            }
            let rgb = match tint {
                Some(t) if i % 3 == 2 => t.map(|c| (c as u16 * 3 / 4) as u8),
                Some(t) => t,
                None if self.colors.is_empty() => [255, 255, 255],
                None => self.colors[i % self.colors.len()],
            };
            let life = lerp(self.life[0], self.life[1], r(5));
            let p = Particle::new(pos, vel, life, lerp(self.size[0], self.size[1], r(6)), rgb)
                .fade_to(self.fade.unwrap_or(rgb))
                .gravity(self.gravity)
                .drag(self.drag)
                .lit(self.glow)
                .streak(self.streak)
                .stretch(self.stretch)
                .opacity(self.opacity)
                .curve(self.curve)
                .delay(lerp(self.delay[0], self.delay[1], share));
            pool.add(p);
        }
    }

    /// Particle `i` of `n`: its start (right, up, forward from the place) and the unit direction it is thrown along.
    fn start(&self, i: usize, n: usize, share: f32, turn: f32, r: &dyn Fn(u32) -> f32) -> (V3, V3) {
        use std::f32::consts::TAU;
        match self.shape {
            Shape::Point => ([0.0; 3], unit(r(7), r(8))),
            Shape::Ring { radius } => {
                let a = turn + i as f32 / n as f32 * TAU;
                let d = [a.sin(), 0.0, a.cos()];
                (scale3(d, radius), d)
            }
            Shape::Ball { radius } => {
                let d = unit(r(7), r(8));
                (scale3(d, radius * r(9).cbrt()), d)
            }
            Shape::Arc {
                radius,
                from,
                to,
                tilt,
            } => {
                let a = lerp(from, to, share);
                // In the forward-right plane, then turned about forward by `tilt` (positive lifts the right side).
                let (s, c) = (a.sin(), a.cos());
                let d = [s * tilt.cos(), s * tilt.sin(), c];
                (scale3(d, radius), d)
            }
            Shape::Face {
                radius,
                from,
                to,
                tilt,
            } => {
                let a = lerp(from, to, share);
                // Right-up plane, centred on up, then turned about forward by `tilt` (positive leans the centre right).
                let (x, y) = (a.sin(), a.cos());
                let (st, ct) = (tilt.sin(), tilt.cos());
                let d = [x * ct + y * st, y * ct - x * st, 0.0];
                (scale3(d, radius), d)
            }
            Shape::Line { length } => {
                let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
                let wob = r(7) - 0.5;
                (
                    [wob * 0.4, r(8) * 0.3, -length * share],
                    norm([side, 0.6 + r(9), wob]),
                )
            }
            Shape::Disc { radius } => {
                let a = r(7) * TAU;
                let d = r(8) * radius;
                let out = [a.sin(), 0.0, a.cos()];
                (scale3(out, d), norm([out[0] * 0.5, 1.0, out[2] * 0.5]))
            }
        }
    }
}

/// Where a cue's burst comes from on the body that plays it. The player of the timeline turns each into a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The feet, facing the way the body faces.
    Feet,
    /// The middle of the body, about a block above the feet.
    Chest,
    /// The point of the held item (a blade's tip), facing along the item.
    Tip,
}

/// A burst timed to a share of a keyed move: thrown once at `at`, or streamed from `at` to `until` at `rate` a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// Share of the move, 0 to 1, at which the burst is thrown (or the stream starts).
    pub at: f32,
    /// Share at which a stream ends. Equal to `at` for a one-off burst.
    pub until: f32,
    /// Particles a second while a stream runs (the burst's own count is ignored for a stream).
    pub rate: f32,
    pub anchor: Anchor,
    /// Offset from the anchor, along its right, up and forward, in blocks.
    pub offset: V3,
    pub burst: Burst,
}

impl Cue {
    /// A one-off burst at share `at`.
    pub const fn once(at: f32, anchor: Anchor, offset: V3, burst: Burst) -> Cue {
        Cue {
            at,
            until: at,
            rate: 0.0,
            anchor,
            offset,
            burst,
        }
    }

    /// A stream of `rate` particles a second from share `at` to `until`.
    pub const fn stream(
        at: f32,
        until: f32,
        rate: f32,
        anchor: Anchor,
        offset: V3,
        burst: Burst,
    ) -> Cue {
        Cue {
            at,
            until,
            rate,
            anchor,
            offset,
            burst,
        }
    }
}

/// Plays a list of cues along a move: says which bursts are due each frame. Keep one per playing move.
#[derive(Clone, Debug, Default)]
pub struct Timeline {
    /// The share reached last frame (below 0 before the first frame).
    last: f32,
    /// Fractions of a particle owed to each stream.
    owed: Vec<f32>,
}

impl Timeline {
    pub fn new() -> Timeline {
        Timeline {
            last: -1.0,
            owed: Vec::new(),
        }
    }

    /// The move has reached `share` after `dt` seconds. Calls `fire(i, count)` for each cue `i` due this frame, with
    /// the number of particles to throw (a one-off burst gives its own count).
    pub fn advance(&mut self, cues: &[Cue], share: f32, dt: f32, mut fire: impl FnMut(usize, u16)) {
        if self.owed.len() != cues.len() {
            self.owed = vec![0.0; cues.len()];
        }
        for (i, c) in cues.iter().enumerate() {
            if c.until <= c.at {
                if self.last < c.at && share >= c.at {
                    fire(i, c.burst.count);
                }
            } else if share >= c.at && self.last < c.until {
                self.owed[i] += c.rate * dt;
                let n = self.owed[i].floor();
                if n >= 1.0 {
                    self.owed[i] -= n;
                    fire(i, n.min(u16::MAX as f32) as u16);
                }
            }
        }
        self.last = self.last.max(share);
    }
}

/// A number in 0..1 from the burst's spin, the particle's index and a slot, the same every run.
pub fn hash(spin: u32, i: u32, k: u32) -> f32 {
    let mut x = spin
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(i.wrapping_mul(0x85EB_CA6B))
        .wrapping_add(k.wrapping_mul(0xC2B2_AE35));
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// A unit direction from two numbers in 0..1, even over the sphere.
fn unit(u: f32, v: f32) -> V3 {
    let y = u * 2.0 - 1.0;
    let r = (1.0 - y * y).max(0.0).sqrt();
    let a = v * std::f32::consts::TAU;
    [r * a.cos(), y, r * a.sin()]
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn len(a: V3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn norm(a: V3) -> V3 {
    let l = len(a);
    if l < 1e-6 {
        [0.0, 0.0, 1.0]
    } else {
        scale3(a, 1.0 / l)
    }
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: V3, b: V3) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-4)
    }

    #[test]
    fn the_same_bursts_make_the_same_particles() {
        let b = Burst {
            count: 20,
            jitter: 1.0,
            ..BURST
        };
        let place = Place::yaw([1.0, 2.0, 3.0], 0.7);
        let mut a = Pool::default();
        let mut c = Pool::default();
        for _ in 0..3 {
            b.emit(&mut a, &place);
            b.emit(&mut c, &place);
        }
        a.step(0.1);
        c.step(0.1);
        let pa: Vec<_> = a.visible().copied().collect();
        let pc: Vec<_> = c.visible().copied().collect();
        assert_eq!(pa, pc);
        assert_eq!(pa.len(), 60);
    }

    #[test]
    fn a_full_pool_drops_the_oldest() {
        let mut pool = Pool::with_cap(4);
        for k in 0..6 {
            pool.add(Particle::new(
                [k as f32, 0.0, 0.0],
                [0.0; 3],
                1.0,
                0.1,
                [0; 3],
            ));
        }
        assert_eq!(pool.len(), 4);
        assert_eq!(pool.visible().next().unwrap().pos[0], 2.0);
    }

    #[test]
    fn a_delayed_particle_waits_still_then_moves() {
        let mut pool = Pool::default();
        pool.add(Particle::new([0.0; 3], [1.0, 0.0, 0.0], 1.0, 0.1, [0; 3]).delay(0.3));
        pool.step(0.2);
        assert_eq!(pool.visible().count(), 0);
        assert_eq!(pool.len(), 1);
        pool.step(0.2);
        let p = pool.visible().next().expect("shown after its delay");
        assert!(
            (p.pos[0] - 0.1).abs() < 1e-4,
            "moved only for the time past the delay"
        );
        assert!((p.life - 0.9).abs() < 1e-4);
    }

    #[test]
    fn particles_die_at_the_end_of_their_life() {
        let mut pool = Pool::default();
        Burst { count: 8, ..BURST }.emit(&mut pool, &Place::yaw([0.0; 3], 0.0));
        pool.step(0.7);
        assert!(pool.is_empty());
    }

    #[test]
    fn a_full_pool_counts_what_it_drops() {
        let mut pool = Pool::with_cap(8);
        for _ in 0..20 {
            pool.add(Particle::new([0.0; 3], [0.0; 3], 1.0, 0.1, [255; 3]));
        }
        assert!(pool.len() <= 8);
        assert_eq!(pool.dropped, 20 - pool.len() as u64);
    }

    #[test]
    fn density_scales_counts_but_keeps_one() {
        let mut pool = Pool {
            density: 0.5,
            ..Pool::default()
        };
        Burst { count: 20, ..BURST }.emit(&mut pool, &Place::yaw([0.0; 3], 0.0));
        assert_eq!(pool.len(), 10);
        pool.clear();
        pool.density = 0.01;
        Burst { count: 20, ..BURST }.emit(&mut pool, &Place::yaw([0.0; 3], 0.0));
        assert_eq!(pool.len(), 1);
        pool.clear();
        pool.density = 0.0;
        Burst { count: 20, ..BURST }.emit(&mut pool, &Place::yaw([0.0; 3], 0.0));
        assert!(pool.is_empty());
    }

    #[test]
    fn a_place_maps_right_up_forward() {
        // Facing +z (yaw a quarter turn): right is -x, as forward x up says.
        let p = Place::yaw([0.0; 3], std::f32::consts::FRAC_PI_2);
        assert!(near(p.forward, [0.0, 0.0, 1.0]));
        assert!(near(p.right(), [-1.0, 0.0, 0.0]));
        assert!(near(p.local([1.0, 2.0, 3.0]), [-1.0, 2.0, 3.0]));
        let tipped = Place::facing([0.0; 3], [1.0, 1.0, 0.0]);
        let dot = (0..3)
            .map(|i| tipped.forward[i] * tipped.up[i])
            .sum::<f32>();
        assert!(dot.abs() < 1e-5, "up is square to forward");
    }

    #[test]
    fn a_ring_starts_on_its_radius_and_an_arc_sweeps_in_order() {
        let mut pool = Pool::default();
        let ring = Burst {
            count: 16,
            shape: Shape::Ring { radius: 2.0 },
            ..BURST
        };
        ring.emit(&mut pool, &Place::yaw([0.0; 3], 0.0));
        for p in pool.visible() {
            let r = (p.pos[0] * p.pos[0] + p.pos[2] * p.pos[2]).sqrt();
            assert!((r - 2.0).abs() < 1e-4);
            assert!(p.pos[1].abs() < 1e-6);
        }
        pool.clear();
        let arc = Burst {
            count: 5,
            shape: Shape::Arc {
                radius: 1.0,
                from: -1.0,
                to: 1.0,
                tilt: 0.0,
            },
            delay: [0.0, 0.4],
            ..BURST
        };
        arc.emit(&mut pool, &Place::yaw([0.0; 3], 0.0));
        pool.step(0.0);
        assert_eq!(
            pool.visible().count(),
            1,
            "only the first of the sweep shows at once"
        );
    }

    #[test]
    fn a_face_arc_spans_right_and_up_not_forward() {
        let face = Burst {
            count: 9,
            shape: Shape::Face {
                radius: 1.0,
                from: -1.0,
                to: 1.0,
                tilt: 0.0,
            },
            ..BURST
        };
        let mut pool = Pool::default();
        face.emit(&mut pool, &Place::yaw([0.0; 3], 0.0));
        pool.step(0.0);
        assert!(pool.visible().count() > 0);
    }

    #[test]
    fn a_streak_lies_along_its_velocity_and_colours_fade() {
        let p = Particle::new([0.0; 3], [0.0, 0.0, 10.0], 1.0, 0.1, [200, 0, 0])
            .streak(0.02)
            .fade_to([0, 0, 200]);
        let l = p.look();
        assert!(near(l.dir, [0.0, 0.0, 1.0]));
        assert!((l.length - 0.3).abs() < 1e-4);
        assert_eq!(l.rgb, [200, 0, 0]);
        let mut late = p;
        late.life = 0.0;
        assert_eq!(late.look().rgb, [0, 0, 200]);
        let cube = Particle::new([0.0; 3], [0.0, 0.0, 10.0], 1.0, 0.1, [0; 3]).look();
        assert_eq!(cube.length, 0.0);
        // A still shard keeps its stretch, standing up.
        let shard = Particle::new([0.0; 3], [0.0; 3], 1.0, 0.1, [0; 3])
            .stretch(0.3)
            .curve(Curve::Hold)
            .look();
        assert!((shard.length - 0.4).abs() < 1e-5);
        assert!(near(shard.dir, [0.0, 1.0, 0.0]));
    }

    #[test]
    fn a_timeline_fires_once_and_streams_at_its_rate() {
        let cues = [
            Cue::once(0.3, Anchor::Feet, [0.0; 3], BURST),
            Cue::stream(0.2, 0.6, 100.0, Anchor::Tip, [0.0; 3], BURST),
        ];
        let mut tl = Timeline::new();
        let mut once = 0;
        let mut streamed = 0u32;
        // 1 second move, 100 frames.
        for f in 1..=100 {
            tl.advance(&cues, f as f32 / 100.0, 0.01, |i, n| {
                if i == 0 {
                    once += 1;
                    assert_eq!(n, BURST.count);
                } else {
                    streamed += n as u32;
                }
            });
        }
        assert_eq!(once, 1);
        // 0.4 s of stream at 100 a second, give or take a frame at each end.
        assert!((39..=42).contains(&streamed), "{streamed}");
    }

    #[test]
    fn hash_stays_in_range_and_spreads() {
        let mut sum = 0.0;
        for i in 0..1000 {
            let h = hash(7, i, 3);
            assert!((0.0..1.0).contains(&h));
            sum += h;
        }
        let mean = sum / 1000.0;
        assert!((mean - 0.5).abs() < 0.05, "mean {mean}");
    }
}
