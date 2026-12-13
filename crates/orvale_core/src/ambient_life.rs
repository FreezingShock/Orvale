//! Ambient life: the small things that make a quiet place feel lived in. Fireflies at dusk, leaves falling under
//! trees, dust motes in the sunlight, butterflies by day and birds that scatter when you run at them.
//!
//! Everything here is the game's (which biome gets what, which season, which hour). The drawing is the engine's:
//! each frame `Life::update` rebuilds a `terrane_core::particles::Pool` of tiny cubes and streaks and the renderer
//! draws it like any other particle. No graphics, no clock, no random source: a counter hashed per use, so a capture
//! repeats exactly.
//!
//! Cost is bounded by caps (about 150 cubes at the most), by a short list of ground lookups per second (a column
//! is asked for only when something spawns, and each critter re-checks its ground every half second), and by
//! `Life::density` (0 turns it all off). Fine voxels (a tenth of a block) are what everything is made of.

use std::f32::consts::TAU;
use terrane_core::particles::{hash, Curve, Particle, Pool};
use terrane_core::terrain::Biome;

type V3 = [f32; 3];

/// The ground at a column, as much as the critters need.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    /// The y of the top of the ground (the walkable surface).
    pub top: f32,
    pub biome: Biome,
    /// How many trees grow here, 0 to 1.
    pub trees: f32,
    /// The grass colour here (leaves share it).
    pub grass: [u8; 3],
    /// Under water (a lake, river or sea): nothing lives here.
    pub wet: bool,
}

/// What the world looks like this frame.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub dt: f32,
    pub eye: V3,
    /// Where the player looks, radians (x = cos, z = sin). Most spawns go in front, where they can be seen.
    pub yaw: f32,
    /// Ground speed of the player, blocks per second.
    pub speed: f32,
    pub sprinting: bool,
    /// Hour of the day, 0 to 24.
    pub hour: f32,
    /// 0 spring, 1 summer, 2 autumn, 3 winter.
    pub season: u32,
    /// Sky overhead, 0 (sealed) to 1 (open).
    pub open: f32,
    /// Foliage near, 0 to 1 (`sound::Surround::leaves`).
    pub leaves: f32,
    pub submerged: bool,
    /// The wind, blocks per second on x and z. Gentle drift for motes and leaves.
    pub wind: [f32; 2],
    /// Rain or snow falling: fireflies, butterflies and birds hide.
    pub rain: bool,
}

impl Scene {
    pub fn calm(eye: V3, hour: f32, season: u32) -> Scene {
        Scene {
            dt: 1.0 / 60.0,
            eye,
            yaw: 0.0,
            speed: 0.0,
            sprinting: false,
            hour,
            season,
            open: 1.0,
            leaves: 0.0,
            submerged: false,
            wind: [0.0, 0.0],
            rain: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Firefly,
    Leaf,
    Mote,
    Butterfly,
    Bird,
}

const KINDS: [Kind; 5] = [
    Kind::Firefly,
    Kind::Leaf,
    Kind::Mote,
    Kind::Butterfly,
    Kind::Bird,
];

/// Most of each kind alive at once.
pub const fn cap(k: Kind) -> usize {
    match k {
        Kind::Firefly => 60,
        Kind::Leaf => 34,
        Kind::Mote => 38,
        Kind::Butterfly => 18,
        Kind::Bird => 10,
    }
}

/// Spawn ring round the eye, in blocks: nearest and furthest.
const fn ring(k: Kind) -> (f32, f32) {
    match k {
        Kind::Firefly => (2.5, 15.0),
        Kind::Leaf => (2.0, 15.0),
        Kind::Mote => (1.5, 9.0),
        Kind::Butterfly => (2.5, 11.0),
        Kind::Bird => (5.0, 14.0),
    }
}

/// A critter further than this from the eye is removed.
const LEAVE: f32 = 34.0;
/// Seconds between a critter's looks at its ground.
const LOOK_EVERY: f32 = 0.5;
/// Seconds between two spawns of one kind while it is below its target.
const SPAWN_EVERY: f32 = 0.18;
/// Wings and legs: scatter distance for butterflies and birds, in blocks.
const SCARE_WALK: f32 = 3.2;
const SCARE_RUN: f32 = 9.0;
/// Ground speed that counts as running, blocks per second.
const RUNNING: f32 = 4.4;

/// Chance a bird that takes off in fright sheds a feather where it sat.
const SHED_CHANCE: f32 = 0.125;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    /// Wandering, or (a bird) sitting on the ground.
    Calm,
    /// Frightened and flying off.
    Flee,
    /// A leaf on the ground.
    Landed,
    /// A bird gliding in slow circles overhead (against the sky, where it is seen).
    Glide,
}

#[derive(Clone, Copy, Debug)]
struct Critter {
    kind: Kind,
    pos: V3,
    vel: V3,
    heading: f32,
    phase: f32,
    age: f32,
    alpha: f32,
    ground: f32,
    look_in: f32,
    /// Allowed to stay (checked at each look); false fades it out.
    keep: bool,
    mood: Mood,
    timer: f32,
    rgb: [u8; 3],
}

/// A soft round glow drawn facing the camera (a firefly's light).
#[derive(Clone, Copy, Debug)]
pub struct Halo {
    pub pos: V3,
    pub radius: f32,
    pub rgb: [u8; 3],
    /// 0 to 1, strongest at the middle.
    pub strength: f32,
}

/// The ambient life round the eye, and the particles it makes this frame.
pub struct Life {
    halos: Vec<Halo>,
    list: Vec<Critter>,
    out: Pool,
    clock: f32,
    ctr: u32,
    spawn_in: [f32; 5],
    /// 0 off, 1 full. Share of every cap.
    pub density: f32,
    /// Scales the spawn rings: 1 normal, less keeps everything close (a capture, or a look from nearby).
    pub range: f32,
    last_eye: Option<V3>,
    /// Ground lookups made since `new`, for the bench.
    pub lookups: u64,
    /// Where startled birds shed a feather since the last `take_shed`.
    shed: Vec<V3>,
}

impl Default for Life {
    fn default() -> Life {
        Life::new()
    }
}

fn idx(k: Kind) -> usize {
    k as usize
}

/// Smooth 0 to 1 between `a` and `b`.
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 1 when it is dark enough for fireflies: ramps in over the dusk, out over the dawn.
pub fn dark(hour: f32) -> f32 {
    let h = hour.rem_euclid(24.0);
    if h >= 12.0 {
        smooth(18.3, 19.8, h)
    } else {
        1.0 - smooth(4.6, 5.9, h)
    }
}

/// 1 in the day, for butterflies and birds.
pub fn day(hour: f32, from: f32, to: f32) -> f32 {
    let h = hour.rem_euclid(24.0);
    smooth(from, from + 1.0, h) * (1.0 - smooth(to - 1.2, to, h))
}

/// How much of each kind the scene wants, 0 to 1 (before the biome). Season and time of day live here.
pub fn want(k: Kind, s: &Scene) -> f32 {
    if s.submerged {
        return 0.0;
    }
    let shy = if s.rain { 0.0 } else { 1.0 };
    match k {
        Kind::Firefly => {
            let season = [0.8, 1.0, 0.35, 0.0][(s.season % 4) as usize];
            dark(s.hour) * season * shy
        }
        Kind::Leaf => {
            // Autumn drops the most; winter's bare crowns have few left; rain knocks a few more down.
            [0.55, 0.45, 1.0, 0.25][(s.season % 4) as usize] * s.leaves.min(1.0)
        }
        Kind::Mote => {
            // Sunlight through foliage, and a long low sun over open ground.
            let sun = day(s.hour, 6.8, 18.2);
            let low = if !(9.5..=15.5).contains(&s.hour) {
                1.0
            } else {
                0.55
            };
            let cover = (0.25 + 0.75 * s.leaves.min(1.0)) * low;
            sun * cover * (1.0 - 0.8 * (s.rain as u32 as f32)) * (0.4 + 0.6 * s.open.max(s.leaves))
        }
        Kind::Butterfly => {
            let season = [1.0, 1.0, 0.6, 0.0][(s.season % 4) as usize];
            day(s.hour, 7.0, 18.0) * season * shy
        }
        Kind::Bird => {
            let season = [1.0, 1.0, 0.8, 0.45][(s.season % 4) as usize];
            day(s.hour, 5.8, 19.2) * season * shy
        }
    }
}

/// How well a biome suits a kind, 0 to 1.
pub fn biome_fit(k: Kind, b: Biome) -> f32 {
    use Biome::*;
    match (k, b) {
        (_, Ocean) => 0.0,
        (Kind::Firefly, Meadow) => 1.0,
        (Kind::Firefly, Marsh) => 1.0,
        (Kind::Firefly, Forest) => 0.8,
        (Kind::Firefly, Steppe) => 0.8,
        (Kind::Firefly, PineForest | Autumn) => 0.5,
        (Kind::Firefly, _) => 0.0,
        (Kind::Leaf, Forest | Autumn | Meadow | Marsh | PineForest | Steppe) => 1.0,
        (Kind::Leaf, _) => 0.0,
        (Kind::Mote, Desert | Snow) => 0.35,
        (Kind::Mote, _) => 1.0,
        (Kind::Butterfly, Meadow) => 1.0,
        (Kind::Butterfly, Forest | Marsh) => 0.9,
        (Kind::Butterfly, Steppe | Autumn) => 0.8,
        (Kind::Butterfly, _) => 0.0,
        (Kind::Bird, Meadow | Forest | Autumn) => 1.0,
        (Kind::Bird, Steppe | PineForest | Marsh | Highland) => 0.9,
        (Kind::Bird, Beach) => 0.5,
        (Kind::Bird, _) => 0.0,
    }
}

impl Life {
    pub fn new() -> Life {
        Life {
            list: Vec::with_capacity(160),
            halos: Vec::with_capacity(48),
            out: Pool::with_cap(1024),
            clock: 0.0,
            ctr: 1,
            spawn_in: [0.0; 5],
            density: 1.0,
            range: 1.0,
            last_eye: None,
            lookups: 0,
            shed: Vec::new(),
        }
    }

    /// The soft glows to draw this frame (fireflies).
    pub fn halos(&self) -> &[Halo] {
        &self.halos
    }

    /// The cubes and streaks to draw this frame.
    pub fn pool(&self) -> &Pool {
        &self.out
    }

    pub fn count(&self, k: Kind) -> usize {
        self.list.iter().filter(|c| c.kind == k).count()
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The places birds startled since the last call shed a feather, for the game to leave on the ground. A bird sheds
    /// at most one, and about one in eight does (so a flock rising leaves a feather or two, not a pillow).
    pub fn take_shed(&mut self) -> Vec<V3> {
        std::mem::take(&mut self.shed)
    }

    pub fn clear(&mut self) {
        self.list.clear();
        self.out.clear();
        self.halos.clear();
        self.last_eye = None;
    }

    fn rnd(&mut self, k: u32) -> f32 {
        self.ctr = self.ctr.wrapping_add(1);
        hash(0x0A17_B1FE, self.ctr, k)
    }

    /// Runs `secs` of the world in 0.1 s steps, so a capture (or the first frame in a world) starts with a crowd.
    pub fn prewarm(
        &mut self,
        scene: &Scene,
        secs: f32,
        ground: &mut impl FnMut(i32, i32) -> Ground,
    ) {
        let mut s = *scene;
        s.dt = 0.1;
        let mut t = 0.0;
        self.last_eye = Some(scene.eye);
        while t < secs {
            self.step(&s, ground);
            t += s.dt;
        }
        self.build(scene);
    }

    /// True when the eye is somewhere new (the first look, or a jump of over 40 blocks: a teleport, a seed switch, the
    /// next capture pose). The crowd is cleared then. A capture run answers it with `prewarm`, so a shot taken a few
    /// frames after the move already shows a full crowd (spawning takes seconds of game time, and a fast machine
    /// has run only a few frames of it by then).
    pub fn jumped(&mut self, eye: V3) -> bool {
        let far = match self.last_eye {
            None => true,
            Some(e) => ((e[0] - eye[0]).powi(2) + (e[2] - eye[2]).powi(2)).sqrt() > 40.0,
        };
        if far {
            self.list.clear();
        }
        self.last_eye = Some(eye);
        far
    }

    /// Moves everything by `scene.dt`, spawns and removes, and rebuilds `pool()`.
    pub fn update(&mut self, scene: &Scene, ground: &mut impl FnMut(i32, i32) -> Ground) {
        let mut s = *scene;
        s.dt = s.dt.clamp(0.0, 0.1);
        // A jump (a teleport, a seed switch): start fresh round the new place.
        if let Some(e) = self.last_eye {
            let d = ((e[0] - s.eye[0]).powi(2) + (e[2] - s.eye[2]).powi(2)).sqrt();
            if d > 40.0 {
                self.list.clear();
            }
        }
        self.last_eye = Some(s.eye);
        self.step(&s, ground);
        self.build(&s);
    }

    fn step(&mut self, s: &Scene, ground: &mut impl FnMut(i32, i32) -> Ground) {
        let dt = s.dt;
        self.clock += dt;
        if self.density <= 0.0 {
            self.list.clear();
            return;
        }
        // Wants and targets.
        let mut target = [0usize; 5];
        for k in KINDS {
            let w = want(k, s) * self.density.min(1.0);
            target[idx(k)] = (cap(k) as f32 * w).round() as usize;
        }
        // Each critter.
        let mut i = 0;
        while i < self.list.len() {
            let mut c = self.list[i];
            let alive = self.move_one(&mut c, s, ground, &target);
            if alive {
                self.list[i] = c;
                i += 1;
            } else {
                self.list.swap_remove(i);
            }
        }
        // Spawns, one per kind per tick at most, while under target.
        for k in KINDS {
            self.spawn_in[idx(k)] -= dt;
            if self.spawn_in[idx(k)] > 0.0 {
                continue;
            }
            let have = self.list.iter().filter(|c| c.kind == k && c.keep).count();
            if have >= target[idx(k)] {
                continue;
            }
            self.spawn_in[idx(k)] = SPAWN_EVERY;
            self.spawn(k, s, ground);
        }
    }

    fn spawn(&mut self, k: Kind, s: &Scene, ground: &mut impl FnMut(i32, i32) -> Ground) {
        let (r0, r1) = ring(k);
        let (r0, r1) = (r0 * self.range, r1 * self.range);
        let mut a = self.rnd(1) * TAU;
        // Four in five go in front, within the view, so they are seen and not only behind the head.
        if self.rnd(8) < 0.8 {
            a = s.yaw + (self.rnd(10) - 0.5) * 1.5;
        }
        let r = r0 + (r1 - r0) * self.rnd(2).sqrt();
        let (x, z) = (s.eye[0] + a.cos() * r, s.eye[2] + a.sin() * r);
        let g = ground(x.floor() as i32, z.floor() as i32);
        self.lookups += 1;
        let fit = biome_fit(k, g.biome);
        if g.wet || self.rnd(3) >= fit {
            return;
        }
        // Leaves fall only where trees are.
        if k == Kind::Leaf && g.trees < 0.03 + 0.22 * self.rnd(4) {
            return;
        }
        let (u, v, w) = (self.rnd(5), self.rnd(6), self.rnd(7));
        let mut c = Critter {
            kind: k,
            pos: [x, g.top, z],
            vel: [0.0; 3],
            heading: u * TAU,
            phase: v * TAU,
            age: 0.0,
            alpha: 0.0,
            ground: g.top,
            look_in: LOOK_EVERY * w,
            keep: true,
            mood: Mood::Calm,
            timer: 0.0,
            rgb: [255, 255, 255],
        };
        match k {
            Kind::Firefly => {
                c.pos[1] = g.top + 0.5 + 1.8 * v;
                c.rgb = if w < 0.7 {
                    [255, 238, 120]
                } else {
                    [200, 255, 140]
                };
            }
            Kind::Leaf => {
                // From the crown: a tree's leaves start three to eight blocks up.
                c.pos[1] = g.top + 3.5 + 4.5 * v;
                c.rgb = leaf_colour(&g, s.season, w);
                c.timer = 0.0;
            }
            Kind::Mote => {
                c.pos[1] = (s.eye[1] - 1.8 + 4.2 * v).max(g.top + 0.3);
                c.timer = 5.0 + 5.0 * w; // life
                c.rgb = if u < 0.5 {
                    [255, 238, 186]
                } else {
                    [255, 226, 160]
                };
            }
            Kind::Butterfly => {
                c.pos[1] = g.top + 0.7 + 1.2 * v;
                c.rgb = BUTTERFLY[((w * BUTTERFLY.len() as f32) as usize).min(BUTTERFLY.len() - 1)];
            }
            Kind::Bird => {
                c.pos[1] = g.top;
                c.rgb = BIRD[((w * BIRD.len() as f32) as usize).min(BIRD.len() - 1)];
                c.timer = 1.0 + 3.0 * u; // until its next hop
                                         // Four in ten glide overhead in slow circles instead of sitting.
                if self.rnd(16) < 0.4 {
                    c.mood = Mood::Glide;
                    c.pos[1] = g.top + 3.5 + 4.0 * v;
                    c.timer = 0.0;
                }
            }
        }
        self.list.push(c);
    }

    /// One critter's step. False when it is gone.
    fn move_one(
        &mut self,
        c: &mut Critter,
        s: &Scene,
        ground: &mut impl FnMut(i32, i32) -> Ground,
        target: &[usize; 5],
    ) -> bool {
        let dt = s.dt;
        c.age += dt;
        // Distance to the eye (flat).
        let (dx, dz) = (c.pos[0] - s.eye[0], c.pos[2] - s.eye[2]);
        let flat = (dx * dx + dz * dz).sqrt();
        if flat > LEAVE {
            return false;
        }
        // Look at the ground now and then, and decide if it may stay.
        c.look_in -= dt;
        if c.look_in <= 0.0 {
            c.look_in = LOOK_EVERY;
            let g = ground(c.pos[0].floor() as i32, c.pos[2].floor() as i32);
            self.lookups += 1;
            c.ground = g.top;
            let w = want(c.kind, s);
            c.keep = !g.wet && biome_fit(c.kind, g.biome) > 0.0 && w > 0.0 && !s.submerged;
            // A flock too big for what the scene wants thins out (the day ends, the rain begins).
            if c.kind != Kind::Leaf
                && self.list_over(c.kind, target)
                && c.mood != Mood::Flee
                && self.rnd(9) < 0.35
            {
                c.keep = false;
            }
        }
        let fade = match c.kind {
            Kind::Firefly => 1.6,
            Kind::Leaf => 1.0,
            Kind::Mote => 1.2,
            Kind::Butterfly => 1.2,
            Kind::Bird => 0.6,
        };
        let goal = if c.keep { 1.0 } else { 0.0 };
        if c.alpha < goal {
            c.alpha = (c.alpha + dt / fade).min(goal);
        } else if c.alpha > goal {
            c.alpha = (c.alpha - dt / fade).max(goal);
        }
        if !c.keep && c.alpha <= 0.0 {
            return false;
        }
        let t = self.clock;
        match c.kind {
            Kind::Firefly => {
                // A lazy wander: the heading turns slowly and the height bobs between waist and head.
                c.heading += (hash(c.phase.to_bits(), (t * 0.7) as u32, 1) - 0.5) * 2.4 * dt;
                let sp = 0.35 + 0.15 * (c.phase + t * 0.9).sin();
                c.pos[0] += c.heading.cos() * sp * dt + s.wind[0] * 0.2 * dt;
                c.pos[2] += c.heading.sin() * sp * dt + s.wind[1] * 0.2 * dt;
                let want_y = c.ground + 0.9 + 0.7 * (c.phase + t * 0.31).sin();
                c.pos[1] += (want_y - c.pos[1]).clamp(-0.5, 0.5) * dt * 0.8;
                c.pos[1] = c.pos[1].max(c.ground + 0.35);
            }
            Kind::Leaf => match c.mood {
                Mood::Landed => {
                    c.timer += dt;
                    if c.timer > 2.5 {
                        c.keep = false;
                    }
                }
                _ => {
                    // Falls slowly, rocking side to side, pushed by the wind.
                    let sway = (c.phase + t * 1.7).sin();
                    c.pos[0] +=
                        (sway * 0.55 + s.wind[0] * 0.8) * dt * c.heading.cos().signum().max(0.4);
                    c.pos[2] += (((c.phase * 2.0 + t * 1.3).cos()) * 0.35 + s.wind[1] * 0.8) * dt;
                    c.pos[1] -= (0.85 + 0.25 * sway.abs()) * dt;
                    if c.pos[1] <= c.ground + 0.04 {
                        c.pos[1] = c.ground + 0.04;
                        c.mood = Mood::Landed;
                        c.timer = 0.0;
                    }
                }
            },
            Kind::Mote => {
                c.timer -= dt;
                if c.timer <= 0.0 {
                    c.keep = false;
                }
                c.pos[0] += (0.06 * (c.phase + t * 0.5).sin() + s.wind[0] * 0.25) * dt;
                c.pos[2] += (0.06 * (c.phase * 1.7 + t * 0.4).cos() + s.wind[1] * 0.25) * dt;
                c.pos[1] += 0.03 * (c.phase + t * 0.35).sin() * dt;
            }
            Kind::Butterfly => self.fly_butterfly(c, s),
            Kind::Bird => self.move_bird(c, s),
        }
        true
    }

    fn list_over(&self, k: Kind, target: &[usize; 5]) -> bool {
        self.list.iter().filter(|c| c.kind == k).count() > target[idx(k)]
    }

    fn scare(&self, c: &Critter, s: &Scene) -> Option<f32> {
        let (dx, dz) = (c.pos[0] - s.eye[0], c.pos[2] - s.eye[2]);
        let flat = (dx * dx + dz * dz).sqrt();
        let near = if s.speed > RUNNING || s.sprinting {
            SCARE_RUN
        } else {
            SCARE_WALK
        };
        (flat < near).then(|| dz.atan2(dx))
    }

    fn fly_butterfly(&mut self, c: &mut Critter, s: &Scene) {
        let dt = s.dt;
        let t = self.clock;
        if c.mood == Mood::Calm {
            if let Some(away) = self.scare(c, s) {
                c.mood = Mood::Flee;
                c.timer = 2.2 + 1.2 * self.rnd(11);
                c.heading = away + (self.rnd(12) - 0.5) * 1.2;
            }
        }
        let (speed, climb) = if c.mood == Mood::Flee {
            c.timer -= dt;
            if c.timer <= 0.0 {
                c.mood = Mood::Calm;
            }
            (3.4, 1.1)
        } else {
            // Lazy loops: the heading drifts and the path bobs.
            c.heading +=
                (0.9 * (c.phase + t * 0.6).sin() + 0.6 * (t * 1.9 + c.phase * 3.0).sin()) * dt;
            (0.9 + 0.3 * (t * 0.8 + c.phase).sin(), 0.0)
        };
        c.pos[0] += c.heading.cos() * speed * dt + s.wind[0] * 0.15 * dt;
        c.pos[2] += c.heading.sin() * speed * dt + s.wind[1] * 0.15 * dt;
        let want_y = c.ground + 1.1 + 0.55 * (c.phase + t * 1.3).sin() + climb * c.timer.min(1.5);
        c.pos[1] += (want_y - c.pos[1]).clamp(-1.5, 1.5) * dt * 2.2;
        c.pos[1] = c.pos[1].max(c.ground + 0.3);
    }

    fn move_bird(&mut self, c: &mut Critter, s: &Scene) {
        let dt = s.dt;
        if c.mood == Mood::Glide {
            // Slow circles: the heading turns steadily (one way or the other by bird), the height eases to a cruise
            // between 3.5 and 7.5 blocks over the ground, and it never lands. A runner does not bother it.
            let turn = if c.phase.sin() > 0.0 { 0.55 } else { -0.55 };
            c.heading += turn * dt;
            c.pos[0] += c.heading.cos() * 2.6 * dt;
            c.pos[2] += c.heading.sin() * 2.6 * dt;
            let cruise = c.ground + 5.5 + 2.0 * (c.phase * 2.0 + self.clock * 0.25).sin();
            c.pos[1] += (cruise - c.pos[1]).clamp(-1.0, 1.0) * dt * 0.8;
            return;
        }
        if c.mood == Mood::Calm {
            if let Some(away) = self.scare(c, s) {
                c.mood = Mood::Flee;
                c.timer = 0.0;
                c.heading = away + (self.rnd(13) - 0.5) * 0.9;
                c.vel = [0.0, 3.2, 0.0];
                if c.keep && self.rnd(16) < SHED_CHANCE && self.shed.len() < 4 {
                    self.shed.push([c.pos[0], c.ground, c.pos[2]]);
                }
            }
            // Sitting: hop now and then, and turn a little.
            c.timer -= dt;
            if c.timer <= 0.0 {
                c.timer = 1.2 + 3.0 * self.rnd(14);
                c.vel = [0.0, 1.7, 0.0];
                c.heading += (self.rnd(15) - 0.5) * 1.4;
                c.phase = 1.0; // hop in flight
            }
            if c.vel[1] != 0.0 || c.pos[1] > c.ground + 0.001 {
                c.vel[1] -= 9.0 * dt;
                c.pos[1] += c.vel[1] * dt;
                let hop = if c.phase > 0.5 { 0.9 } else { 0.0 };
                c.pos[0] += c.heading.cos() * hop * dt;
                c.pos[2] += c.heading.sin() * hop * dt;
                if c.pos[1] <= c.ground {
                    c.pos[1] = c.ground;
                    c.vel[1] = 0.0;
                    c.phase = 0.0;
                }
            }
        } else {
            // Flying off: up and away, then out of sight.
            c.timer += dt;
            let sp = 5.5;
            c.pos[0] += c.heading.cos() * sp * dt;
            c.pos[2] += c.heading.sin() * sp * dt;
            let lift = if c.timer < 2.6 { 3.0 } else { 0.8 };
            c.pos[1] += lift * dt + 0.5 * (c.timer * 9.0).sin() * dt;
            if c.timer > 3.0 {
                c.keep = false;
            }
        }
    }

    /// Rebuilds the pool: one cube or streak for each visible part.
    fn build(&mut self, s: &Scene) {
        self.out.clear();
        self.halos.clear();
        let t = self.clock;
        for c in &self.list {
            let a = c.alpha;
            if a <= 0.0 {
                continue;
            }
            match c.kind {
                Kind::Firefly => {
                    // A soft pulse: on for a while, dim between.
                    let pulse = (0.5
                        + 0.5 * (t * (2.2 + 0.5 * c.phase.sin()) + c.phase * 5.0).sin())
                    .powi(3);
                    let on = 0.2 + 0.8 * pulse;
                    put(&mut self.out, c.pos, 0.075 + 0.04 * on, c.rgb, a * on, true);
                    self.halos.push(Halo {
                        pos: c.pos,
                        radius: 0.34 + 0.2 * on,
                        rgb: c.rgb,
                        strength: 0.75 * a * on,
                    });
                }
                Kind::Mote => {
                    // Fade in and out over the life; twinkle.
                    let born = (c.age / 1.4).min(1.0);
                    let dying = (c.timer / 1.4).clamp(0.0, 1.0);
                    let tw = 0.65 + 0.35 * (t * 1.6 + c.phase * 4.0).sin();
                    let size = 0.03 + 0.02 * (c.phase * 3.0).sin().abs();
                    put(
                        &mut self.out,
                        c.pos,
                        size,
                        c.rgb,
                        a * born * dying * tw * 0.75,
                        true,
                    );
                }
                Kind::Leaf => {
                    let spin = c.phase + t * 2.3;
                    let tumble = if c.mood == Mood::Landed { 0.0 } else { 1.0 };
                    let dir = [
                        (spin.cos() * tumble).max(-1.0),
                        0.25 * tumble + 0.01,
                        (spin.sin() * tumble).max(-1.0) + (1.0 - tumble),
                    ];
                    let fade = if c.mood == Mood::Landed {
                        (1.0 - (c.timer - 1.5).max(0.0)).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    streak(
                        &mut self.out,
                        c.pos,
                        dir,
                        0.17,
                        0.07,
                        c.rgb,
                        a * fade,
                        false,
                    );
                }
                Kind::Butterfly => {
                    let flap = if c.mood == Mood::Flee { 24.0 } else { 15.0 };
                    let open = (t * flap + c.phase).sin();
                    // The wings: two streaks that swing between up and flat; a dark body between them.
                    let (hs, hc) = c.heading.sin_cos();
                    let right = [-hs, 0.0, hc];
                    let ang = 0.25 + 0.95 * (0.5 + 0.5 * open);
                    for side in [-1.0f32, 1.0] {
                        let d = [
                            right[0] * side * ang.cos(),
                            ang.sin(),
                            right[2] * side * ang.cos(),
                        ];
                        let at = [
                            c.pos[0] + d[0] * 0.12,
                            c.pos[1] + d[1] * 0.12,
                            c.pos[2] + d[2] * 0.12,
                        ];
                        streak(&mut self.out, at, d, 0.25, 0.17, c.rgb, a, false);
                    }
                    let fwd = [hc, 0.0, hs];
                    streak(&mut self.out, c.pos, fwd, 0.2, 0.06, [60, 42, 56], a, false);
                }
                Kind::Bird => bird_parts(&mut self.out, c, t, a),
            }
        }
        let _ = s;
    }
}

const BUTTERFLY: [[u8; 3]; 5] = [
    [255, 168, 62],
    [124, 172, 255],
    [250, 228, 96],
    [240, 238, 250],
    [236, 118, 168],
];
const BIRD: [[u8; 3]; 4] = [
    [150, 108, 78],
    [92, 116, 168],
    [206, 92, 74],
    [226, 216, 196],
];

fn leaf_colour(g: &Ground, season: u32, r: f32) -> [u8; 3] {
    const AUTUMN: [[u8; 3]; 4] = [[217, 112, 42], [198, 78, 38], [232, 164, 52], [170, 62, 40]];
    let pick =
        |r: f32, list: &[[u8; 3]]| list[((r * list.len() as f32) as usize).min(list.len() - 1)];
    match g.biome {
        Biome::Autumn => pick(r, &AUTUMN),
        Biome::PineForest => [52, 96, 64],
        _ => match season % 4 {
            2 => pick(r, &AUTUMN),
            3 => [150, 118, 82],
            _ => {
                let k = 0.85 + 0.3 * r;
                [
                    (g.grass[0] as f32 * k).min(255.0) as u8,
                    (g.grass[1] as f32 * k).min(255.0) as u8,
                    (g.grass[2] as f32 * k).min(255.0) as u8,
                ]
            }
        },
    }
}

/// A bird: body, head, tail, and two wings that flap in flight and fold when it sits.
fn bird_parts(out: &mut Pool, c: &Critter, t: f32, a: f32) {
    let (hs, hc) = c.heading.sin_cos();
    let fwd = [hc, 0.0, hs];
    let right = [-hs, 0.0, hc];
    let flying = c.mood == Mood::Flee || c.pos[1] > c.ground + 0.05;
    // Birds draw this much bigger than a sparrow's true size, so they read from a few blocks away.
    const K: f32 = 1.5;
    let at = |f: f32, up: f32, r: f32| {
        [
            c.pos[0] + fwd[0] * f * K + right[0] * r * K,
            c.pos[1] + up * K,
            c.pos[2] + fwd[2] * f * K + right[2] * r * K,
        ]
    };
    let belly = [
        (c.rgb[0] as f32 * 0.8) as u8,
        (c.rgb[1] as f32 * 0.8) as u8,
        (c.rgb[2] as f32 * 0.8) as u8,
    ];
    let lift = 0.12;
    streak(
        out,
        at(0.0, lift, 0.0),
        fwd,
        0.28 * K,
        0.14 * K,
        c.rgb,
        a,
        false,
    );
    // Sitting birds peck: the head dips now and then.
    let peck = if flying {
        0.0
    } else {
        0.04 * (t * 5.0 + c.phase * 3.0).sin().max(0.6) * (0.5 + 0.5 * (t * 0.7 + c.phase).sin())
    };
    put(
        out,
        at(0.13, lift + 0.05 - peck, 0.0),
        0.085 * K,
        c.rgb,
        a,
        false,
    );
    put(
        out,
        at(0.18, lift + 0.04 - peck, 0.0),
        0.03 * K,
        [232, 190, 80],
        a,
        false,
    );
    streak(
        out,
        at(-0.22, lift, 0.0),
        fwd,
        0.16 * K,
        0.07 * K,
        belly,
        a,
        false,
    );
    let gliding = c.mood == Mood::Glide;
    let ang = if gliding {
        // A slow, shallow beat now and then, wings mostly out flat.
        0.1 + 0.35 * (t * 4.0 + c.phase).sin().max(-0.3)
    } else if flying {
        -0.5 + 1.6 * (t * 17.0 + c.phase).sin()
    } else {
        -1.15
    };
    for side in [-1.0f32, 1.0] {
        let d = [
            right[0] * side * ang.cos(),
            ang.sin(),
            right[2] * side * ang.cos(),
        ];
        let reach = (if flying { 0.18 } else { 0.1 }) * K;
        let p = at(0.0, lift, 0.0);
        let centre = [
            p[0] + d[0] * reach + fwd[0] * -0.02,
            p[1] + d[1] * reach,
            p[2] + d[2] * reach + fwd[2] * -0.02,
        ];
        let len = (if flying { 0.36 } else { 0.2 }) * K;
        streak(out, centre, d, len, 0.08 * K, belly, a, false);
    }
}

fn put(out: &mut Pool, pos: V3, size: f32, rgb: [u8; 3], alpha: f32, glow: bool) {
    if alpha <= 0.004 {
        return;
    }
    out.add(
        Particle::new(pos, [0.0; 3], 1.0, size, rgb)
            .curve(Curve::Hold)
            .opacity(alpha.min(1.0))
            .lit(glow),
    );
}

#[allow(clippy::too_many_arguments)]
fn streak(
    out: &mut Pool,
    pos: V3,
    dir: V3,
    length: f32,
    width: f32,
    rgb: [u8; 3],
    alpha: f32,
    glow: bool,
) {
    if alpha <= 0.004 {
        return;
    }
    // A moving particle draws as a streak along its velocity; `streak(1)` with speed length/1 gives that length.
    let n = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
        .sqrt()
        .max(1e-4);
    let v = [
        dir[0] / n * length,
        dir[1] / n * length,
        dir[2] / n * length,
    ];
    out.add(
        Particle::new(pos, v, 1.0, width, rgb)
            .streak(1.0)
            .curve(Curve::Hold)
            .opacity(alpha.min(1.0))
            .lit(glow),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(biome: Biome) -> impl FnMut(i32, i32) -> Ground {
        move |_, _| Ground {
            top: 60.0,
            biome,
            trees: 0.8,
            grass: [96, 150, 70],
            wet: false,
        }
    }

    fn run(life: &mut Life, s: &Scene, secs: f32, g: &mut impl FnMut(i32, i32) -> Ground) {
        let mut t = 0.0;
        while t < secs {
            life.update(s, g);
            t += s.dt;
        }
    }

    fn scene(hour: f32, season: u32) -> Scene {
        let mut s = Scene::calm([0.0, 62.0, 0.0], hour, season);
        s.leaves = 0.8;
        s
    }

    #[test]
    fn fireflies_come_at_dusk_in_meadows_and_not_at_noon_or_in_winter() {
        let mut g = flat(Biome::Meadow);
        let mut l = Life::new();
        run(&mut l, &scene(22.0, 1), 12.0, &mut g);
        assert!(l.count(Kind::Firefly) >= 20, "{}", l.count(Kind::Firefly));
        let mut l = Life::new();
        run(&mut l, &scene(12.0, 1), 12.0, &mut g);
        assert_eq!(l.count(Kind::Firefly), 0);
        let mut l = Life::new();
        run(&mut l, &scene(22.0, 3), 12.0, &mut g);
        assert_eq!(l.count(Kind::Firefly), 0);
        let mut d = flat(Biome::Desert);
        let mut l = Life::new();
        run(&mut l, &scene(22.0, 1), 12.0, &mut d);
        assert_eq!(l.count(Kind::Firefly), 0);
    }

    #[test]
    fn rain_hides_the_living_things() {
        let mut g = flat(Biome::Meadow);
        let mut l = Life::new();
        run(&mut l, &scene(22.0, 1), 12.0, &mut g);
        assert!(l.count(Kind::Firefly) > 0);
        let mut s = scene(22.0, 1);
        s.rain = true;
        run(&mut l, &s, 6.0, &mut g);
        assert_eq!(l.count(Kind::Firefly), 0);
    }

    #[test]
    fn leaves_fall_to_the_ground_and_autumn_leaves_are_orange() {
        let mut g = flat(Biome::Forest);
        let mut l = Life::new();
        run(&mut l, &scene(13.0, 2), 10.0, &mut g);
        assert!(l.count(Kind::Leaf) > 5);
        for c in l.list.iter().filter(|c| c.kind == Kind::Leaf) {
            assert!(c.pos[1] >= 60.0, "below ground {}", c.pos[1]);
            assert!(c.rgb[0] > c.rgb[1], "autumn leaf {:?}", c.rgb);
        }
        // A spring leaf wears the grass colour.
        let mut l = Life::new();
        run(&mut l, &scene(13.0, 0), 10.0, &mut g);
        assert!(l
            .list
            .iter()
            .any(|c| c.kind == Kind::Leaf && c.rgb[1] > c.rgb[0]));
    }

    #[test]
    fn a_runner_scatters_birds_and_butterflies() {
        let mut g = flat(Biome::Meadow);
        let mut l = Life::new();
        run(&mut l, &scene(12.0, 1), 20.0, &mut g);
        assert!(l.count(Kind::Bird) > 0 && l.count(Kind::Butterfly) > 0);
        // Run in place: speed above the running mark, everything within the scare radius flees.
        let mut s = scene(12.0, 1);
        s.speed = 6.0;
        s.sprinting = true;
        let near = l
            .list
            .iter()
            .filter(|c| matches!(c.kind, Kind::Bird | Kind::Butterfly) && c.mood != Mood::Glide)
            .filter(|c| (c.pos[0].powi(2) + c.pos[2].powi(2)).sqrt() < SCARE_RUN)
            .count();
        l.update(&s, &mut g);
        let fled = l.list.iter().filter(|c| c.mood == Mood::Flee).count();
        assert_eq!(fled, near);
    }

    #[test]
    fn the_pool_stays_small_and_off_means_nothing() {
        let mut g = flat(Biome::Meadow);
        let mut l = Life::new();
        run(&mut l, &scene(19.5, 1), 30.0, &mut g);
        assert!(l.pool().len() < 330, "{}", l.pool().len());
        l.density = 0.0;
        l.update(&scene(19.5, 1), &mut g);
        assert!(l.is_empty() && l.pool().is_empty());
    }

    #[test]
    fn a_jump_asks_for_a_warm_start() {
        let mut g = flat(Biome::Meadow);
        let mut l = Life::new();
        let s = scene(12.0, 1);
        assert!(l.jumped(s.eye), "first look is a jump");
        l.prewarm(&s, 14.0, &mut g);
        assert!(l.count(Kind::Butterfly) >= 5 && l.count(Kind::Bird) >= 4);
        assert!(!l.jumped(s.eye));
        assert!(l.jumped([200.0, 62.0, 0.0]));
        assert!(l.is_empty());
    }

    #[test]
    fn some_birds_glide_overhead_and_stay_up() {
        let mut g = flat(Biome::Meadow);
        let mut l = Life::new();
        run(&mut l, &scene(12.0, 1), 25.0, &mut g);
        let gliders: Vec<_> = l.list.iter().filter(|c| c.mood == Mood::Glide).collect();
        assert!(
            !gliders.is_empty(),
            "no glider among {} birds",
            l.count(Kind::Bird)
        );
        assert!(
            gliders.iter().all(|c| c.pos[1] > 62.5),
            "a glider came down"
        );
    }

    #[test]
    fn same_run_same_picture() {
        let mut g = flat(Biome::Meadow);
        let (mut a, mut b) = (Life::new(), Life::new());
        run(&mut a, &scene(20.0, 1), 8.0, &mut g);
        run(&mut b, &scene(20.0, 1), 8.0, &mut g);
        let pa: Vec<_> = a.pool().visible().map(|p| p.pos).collect();
        let pb: Vec<_> = b.pool().visible().map(|p| p.pos).collect();
        assert_eq!(pa, pb);
    }

    /// Cost of ambient life with the real generator as the ground (the bench above uses a flat one), in woods with
    /// full caps. Ignored by default:
    /// `cargo test --release -p orvale_core --lib -- --ignored ambient_real_ground_bench --nocapture`.
    #[test]
    #[ignore]
    fn ambient_real_ground_bench() {
        use std::sync::Arc;
        let terrain =
            terrane_core::terrain::Terrain::new(Arc::new(terrane_core::plan::WorldPlan::new(7)));
        let calls = std::cell::Cell::new(0u32);
        let mut ground = |x: i32, z: i32| {
            calls.set(calls.get() + 1);
            let c = terrain.column(x, z, 0);
            Ground {
                top: c.height as f32 + 1.0,
                biome: c.biome,
                trees: c.tree_density,
                grass: c.grass,
                wet: c.height < c.water,
            }
        };
        for (hour, name) in [(21.0, "dusk"), (12.0, "noon")] {
            let mut life = Life::new();
            let mut s = scene(hour, 1);
            s.eye = [-229.0, 134.0, -229.0];
            s.leaves = 1.0;
            let frames = 3600;
            let mut worst = 0.0_f64;
            let t0 = std::time::Instant::now();
            for _ in 0..frames {
                let t = std::time::Instant::now();
                life.update(&s, &mut ground);
                worst = worst.max(t.elapsed().as_secs_f64() * 1000.0);
            }
            let total = t0.elapsed().as_secs_f64() * 1000.0;
            println!(
                "ambient_real_ground_bench {name}: {:.4} ms per frame, worst {:.3} ms, {:.1} ground calls per frame, {} cubes",
                total / frames as f64,
                worst,
                calls.get() as f64 / frames as f64,
                life.pool().len()
            );
            calls.set(0);
        }
    }

    /// `cargo test --release -p orvale_core --lib -- --ignored ambient_bench --nocapture`
    #[test]
    #[ignore]
    fn ambient_bench() {
        let mut g = flat(Biome::Meadow);
        let mut l = Life::new();
        let s = scene(19.5, 1);
        run(&mut l, &s, 20.0, &mut g);
        let n = 20_000;
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            l.update(&s, &mut g);
        }
        let per = t0.elapsed().as_secs_f64() / n as f64 * 1e6;
        println!(
            "ambient_bench: {per:.2} us per update, {} critters, {} cubes",
            l.len(),
            l.pool().len()
        );
    }
}
