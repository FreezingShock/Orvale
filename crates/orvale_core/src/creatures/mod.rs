//! Creatures: the animals and monsters that walk Orvale. Rules only, no graphics and no clock of its own: the app
//! hands `Creatures::update` the frame time, a view of the blocks (`World`) and what it knows of the player
//! (`Senses`), and draws what `shown` lists with the engine's figure path (`actor::Frame`).
//!
//! - Bodies are the engine's (`terrane_core::entity::Body`): fixed 1/30 s ticks, collision, a one-block step up and
//!   knockback that dies away. The mind of each kind picks the body's wished speed (`sheep::think`).
//! - Spawning is deterministic (`spawn`): herds live in fixed slots of the world, chosen from the seed. A herd
//!   appears when its slot comes within `SPAWN_RANGE` of the player on loaded, grassy, dry ground, and leaves when
//!   the player is `DESPAWN_RANGE` away. Creatures are never saved; a killed one comes back after `REST_TIME`.
//! - Caps: `SHEEP_CAP` sheep at once and `HARD_CAP` creatures in all, so a crowd can never cost the frame.
//! - Far creatures think less often (`FAR`): every third tick, staggered by id. Their bodies still move every tick.
//! - Damage comes in through `hit` (the app works out the amount with `damage`), and the hit flash, the knockback,
//!   the health bar and the floating number follow from it. Shearing is `shear`.
//!
//! Numbers are Nate's (12 Dec 2026): sheep 20 health. The rest are placeholders for the balance pass, written where
//! the rule is.

pub mod damage;
pub mod look;
mod sheep;
pub mod spawn;

use look::{Gait, LookKey};
use terrane_core::anim::Pose;
use terrane_core::entity::{Body, Drive, Ground, MAX_TICKS, TICK};
use terrane_core::terrain::Biome;

/// Herds appear when their spot is this close to the player, in blocks (level distance).
pub const SPAWN_RANGE: f32 = 56.0;
/// Creatures further than this from the player leave the world.
pub const DESPAWN_RANGE: f32 = 80.0;
/// Creatures further than this think every third tick.
pub const FAR: f32 = 32.0;
/// Most sheep alive at once.
pub const SHEEP_CAP: usize = 12;
/// Most creatures alive at once, of every kind.
pub const HARD_CAP: usize = 48;
/// Seconds before a herd that lost members to the player is whole again.
pub const REST_TIME: f32 = 300.0;
/// Seconds between looks for herd slots coming into range.
pub const SPAWN_EVERY: f32 = 1.0;
/// No herd spawns closer to the world's origin than this (the spawn plaza).
pub const PLAZA_CLEAR: f32 = 18.0;
/// Seconds a hit creature cannot be hit again.
pub const HIT_COOLDOWN: f32 = 0.3;
/// Seconds of the red hit flash.
pub const FLASH: f32 = 0.22;
/// Seconds a dying creature takes to fall on its side and go.
pub const DEATH_TIME: f32 = 0.9;
/// Seconds the health bar stays after the last hit, the last of them fading.
pub const BAR_TIME: f32 = 4.0;
/// Seconds a floating damage number rises and fades.
pub const POPUP_TIME: f32 = 0.9;
/// The highest block a creature may stand on: one above the sea (sea level 47, water top 48).
pub const SEA_TOP: i32 = 48;
/// A player holding wheat draws sheep within this many blocks.
pub const LURE_RANGE: f32 = 10.0;
/// Falls longer than this many blocks hurt a creature.
pub const SAFE_FALL: f32 = 3.5;

/// A kind of creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Sheep,
}

/// A kind's fixed numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Def {
    pub name: &'static str,
    pub health: f32,
    /// Half width and height of the body box, in blocks.
    pub half: f32,
    pub height: f32,
    /// Walking and running speed, blocks per second.
    pub walk: f32,
    pub run: f32,
    /// Combat XP for a kill.
    pub xp: u64,
}

const SHEEP: Def = Def {
    name: "Sheep",
    health: 20.0,
    half: 0.42,
    height: 1.25,
    walk: 1.1,
    run: 3.4,
    xp: 2,
};

impl Kind {
    pub const ALL: [Kind; 1] = [Kind::Sheep];

    pub fn def(self) -> &'static Def {
        match self {
            Kind::Sheep => &SHEEP,
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// The kind named `s` (case does not matter), for `/summon`.
    pub fn from_name(s: &str) -> Option<Kind> {
        Kind::ALL
            .into_iter()
            .find(|k| k.name().eq_ignore_ascii_case(s))
    }
}

/// A sheep's fleece colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fleece {
    Cream,
    Grey,
    Brown,
    Dusk,
}

impl Fleece {
    pub const ALL: [Fleece; 4] = [Fleece::Cream, Fleece::Grey, Fleece::Brown, Fleece::Dusk];
}

/// What a creature is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mind {
    /// Standing, for `t` more seconds.
    Idle { t: f32 },
    /// Walking to a spot, giving up after `t` seconds.
    Walk { to: [f32; 2], t: f32 },
    /// Head down in the grass for `t` more seconds.
    Graze { t: f32 },
    /// Running from `from` for `t` more seconds.
    Flee { t: f32, from: [f32; 2] },
    /// Following the player, who holds wheat.
    Follow,
}

/// One creature.
#[derive(Clone, Debug)]
pub struct Creature {
    pub id: u32,
    pub kind: Kind,
    pub body: Body,
    pub health: f32,
    /// Where it faces, as a yaw (it looks along (cos, 0, sin)).
    pub yaw: f32,
    pub fleece: Fleece,
    pub shorn: bool,
    pub(crate) mind: Mind,
    /// The herd it belongs to (its slot's cell), if any. Summoned creatures have none.
    pub herd: Option<(i32, i32)>,
    rng: u64,
    drive: Drive,
    phase: f32,
    graze: f32,
    turn: f32,
    /// Seconds left of the hit flash, of the hit cooldown, and since the last hit.
    flash: f32,
    cooldown: f32,
    since_hit: f32,
    /// Seconds since it died, while it falls over.
    dying: Option<f32>,
    bleat_in: f32,
}

impl Creature {
    fn new(id: u32, kind: Kind, feet: [f32; 3], fleece: Fleece, seed: u64) -> Creature {
        let d = kind.def();
        let mut c = Creature {
            id,
            kind,
            body: Body::new(feet, d.half, d.height),
            health: d.health,
            yaw: 0.0,
            fleece,
            shorn: false,
            mind: Mind::Idle { t: 1.0 },
            herd: None,
            rng: spawn::mix(seed ^ u64::from(id).wrapping_mul(0x9E37_79B9)),
            drive: Drive::default(),
            phase: 0.0,
            graze: 0.0,
            turn: 0.0,
            flash: 0.0,
            cooldown: 0.0,
            since_hit: f32::INFINITY,
            dying: None,
            bleat_in: 0.0,
        };
        c.yaw = c.roll() * std::f32::consts::TAU;
        c.mind = Mind::Idle {
            t: 0.5 + c.roll() * 2.0,
        };
        c.bleat_in = 6.0 + c.roll() * 14.0;
        c
    }

    /// A number in 0..1 from the creature's own stream.
    pub(crate) fn roll(&mut self) -> f32 {
        self.rng = spawn::mix(self.rng);
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Whether it is alive (not falling over after its death).
    pub fn alive(&self) -> bool {
        self.dying.is_none()
    }

    /// Horizontal distance to `p`.
    fn level_dist(&self, p: [f32; 3]) -> f32 {
        let dx = self.body.feet[0] - p[0];
        let dz = self.body.feet[2] - p[2];
        (dx * dx + dz * dz).sqrt()
    }

    pub fn look(&self) -> LookKey {
        LookKey {
            kind: self.kind,
            fleece: self.fleece,
            shorn: self.shorn,
        }
    }
}

/// What the creatures read from the world, beyond the body's cells.
pub trait World: Ground {
    /// The top of the highest solid block in column (x, z) at or below `from` (the y of the floor a body would stand
    /// on is this plus one), or None while the column's chunk has not arrived.
    fn top(&mut self, x: i32, z: i32, from: i32) -> Option<i32>;
    /// The top of the open ground in column (x, z), under any tree crown: where a herd may stand. The default reads
    /// from the sky down, which suits a world without trees; the game starts just above the generated surface, so a
    /// herd in a forest stands on the forest floor, not on the leaves.
    fn surface(&mut self, x: i32, z: i32) -> Option<i32> {
        self.top(x, z, 255)
    }
    /// The biome of column (x, z).
    fn biome(&mut self, x: i32, z: i32) -> Biome;
}

/// What the creatures know of the player this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Senses {
    /// The player's feet.
    pub player: [f32; 3],
    /// The player holds wheat (sheep follow).
    pub lure: bool,
    /// New herds may appear (off in captures, in Creative's spectator, and when creatures are turned off).
    pub spawning: bool,
}

/// Something that happened this frame, for the app's sounds and effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A creature bleats (a sheep's call), at its head.
    Call { kind: Kind, at: [f32; 3] },
    /// A dead creature has fallen and goes: a puff at its body.
    Gone {
        kind: Kind,
        at: [f32; 3],
        fleece: Fleece,
    },
    /// Shorn wool grew back while grazing.
    Regrown { at: [f32; 3] },
}

/// The answer to a hit that landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Struck {
    pub kind: Kind,
    /// The body's middle.
    pub at: [f32; 3],
    pub killed: bool,
    /// Wool a kill drops (shorn sheep drop none).
    pub wool: u32,
    /// Combat XP a kill gives.
    pub xp: u64,
}

/// A floating damage number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Popup {
    pub at: [f32; 3],
    pub amount: f32,
    pub crit: bool,
    /// Seconds since the hit.
    pub age: f32,
}

/// One creature as the app draws it.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub id: u32,
    pub look: LookKey,
    pub pose: Pose,
    /// Feet, between the last two ticks.
    pub feet: [f32; 3],
    /// 0 to 1: the red hit flash.
    pub flash: f32,
    /// The health bar: 0 to 1 of its fade, and the health share, when it shows.
    pub bar: Option<(f32, f32)>,
    pub health: f32,
    pub max: f32,
    pub height: f32,
}

/// A herd in the world: its slot and the ids of its members still alive.
#[derive(Clone, Debug)]
struct Herd {
    slot: spawn::Slot,
    members: Vec<u32>,
}

/// Every creature, and the herds they came from.
pub struct Creatures {
    pub seed: u64,
    list: Vec<Creature>,
    herds: Vec<Herd>,
    /// Herd cells already looked at and found empty or unfit, with the clock time to look again.
    unfit: Vec<((i32, i32), f32)>,
    /// Herds that lost members: when they are whole again, and how many they lost.
    rest: Vec<((i32, i32), f32, u8)>,
    pub popups: Vec<Popup>,
    next_id: u32,
    acc: f32,
    spawn_in: f32,
    clock: f32,
    ticks: u64,
    /// The creature under the player's aim, which shows its bar.
    pub aimed: Option<u32>,
    rng: u64,
}

impl Creatures {
    pub fn new(seed: u64) -> Creatures {
        Creatures {
            seed,
            list: Vec::new(),
            herds: Vec::new(),
            unfit: Vec::new(),
            rest: Vec::new(),
            popups: Vec::new(),
            next_id: 1,
            acc: 0.0,
            spawn_in: 0.0,
            clock: 0.0,
            ticks: 0,
            aimed: None,
            rng: spawn::mix(seed ^ 0xC0FF_EE11),
        }
    }

    /// A number in 0..1, for crit rolls.
    pub fn roll(&mut self) -> f32 {
        self.rng = spawn::mix(self.rng);
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Forget every creature (a new seed, a respawn far away, creatures turned off).
    pub fn clear(&mut self) {
        let seed = self.seed;
        *self = Creatures::new(seed);
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Creature> {
        self.list.iter()
    }

    pub fn get(&self, id: u32) -> Option<&Creature> {
        self.list.iter().find(|c| c.id == id)
    }

    fn count(&self, kind: Kind) -> usize {
        self.list.iter().filter(|c| c.kind == kind).count()
    }

    /// How far between the last two ticks the drawing is, 0 to 1.
    pub fn alpha(&self) -> f32 {
        (self.acc / TICK).clamp(0.0, 1.0)
    }

    /// One frame: timers, the ticks that fit in `dt`, despawning and spawning. Returns what happened.
    pub fn update(&mut self, w: &mut impl World, s: &Senses, dt: f32) -> Vec<Event> {
        let mut events = Vec::new();
        let dt = dt.clamp(0.0, 0.25);
        self.clock += dt;
        for p in &mut self.popups {
            p.age += dt;
        }
        self.popups.retain(|p| p.age < POPUP_TIME);
        for c in &mut self.list {
            c.flash = (c.flash - dt).max(0.0);
            c.cooldown = (c.cooldown - dt).max(0.0);
            c.since_hit += dt;
            if let Some(d) = c.dying.as_mut() {
                *d += dt;
            }
        }
        self.acc += dt;
        let mut n = (self.acc / TICK) as u32;
        if n > MAX_TICKS {
            n = MAX_TICKS;
            self.acc = 0.0;
        } else {
            self.acc -= n as f32 * TICK;
        }
        for _ in 0..n {
            self.tick(w, s, &mut events);
        }
        // The dead go once they have fallen over.
        let mut gone = Vec::new();
        self.list.retain(|c| {
            let keep = c.dying.is_none_or(|d| d < DEATH_TIME);
            if !keep {
                gone.push(Event::Gone {
                    kind: c.kind,
                    at: c.body.centre(),
                    fleece: c.fleece,
                });
            }
            keep
        });
        events.extend(gone);
        self.despawn(s);
        self.spawn_in -= dt;
        if self.spawn_in <= 0.0 {
            self.spawn_in = SPAWN_EVERY;
            if s.spawning {
                self.spawn_herds(w, s);
            }
        }
        events
    }

    fn tick(&mut self, w: &mut impl World, s: &Senses, events: &mut Vec<Event>) {
        self.ticks += 1;
        let centres: Vec<((i32, i32), [f32; 2])> = self
            .herds
            .iter()
            .filter_map(|h| {
                let (mut x, mut z, mut n) = (0.0, 0.0, 0.0);
                for c in self
                    .list
                    .iter()
                    .filter(|c| h.members.contains(&c.id) && c.alive())
                {
                    x += c.body.feet[0];
                    z += c.body.feet[2];
                    n += 1.0;
                }
                (n > 0.0).then(|| (h.slot.cell, [x / n, z / n]))
            })
            .collect();
        let ticks = self.ticks;
        for c in &mut self.list {
            let dist = c.level_dist(s.player);
            if c.alive() {
                // Far creatures think every third tick, staggered, and keep their last wish between.
                let think = dist < FAR || (ticks + u64::from(c.id)) % 3 == 0;
                if think {
                    let step = if dist < FAR { TICK } else { TICK * 3.0 };
                    let herd = c
                        .herd
                        .and_then(|h| centres.iter().find(|e| e.0 == h).map(|e| e.1));
                    c.drive = match c.kind {
                        Kind::Sheep => sheep::think(c, w, s, herd, step, events),
                    };
                }
            } else {
                c.drive = Drive {
                    wish: [0.0; 2],
                    accel: 6.0,
                    jump: false,
                };
            }
            c.body.tick(w, c.drive);
            // Turn toward the way it moves (a fleeing or walking body), smoothly.
            let (vx, vz) = (c.body.vel[0], c.body.vel[2]);
            let speed = (vx * vx + vz * vz).sqrt();
            let want = (c.drive.wish[0].powi(2) + c.drive.wish[1].powi(2)).sqrt();
            if c.alive() && want > 0.2 && speed > 0.2 {
                turn_toward(&mut c.yaw, vz.atan2(vx), 7.0 * TICK);
            }
            c.phase += speed * TICK * 4.2;
            // A long fall hurts.
            if c.body.on_ground && c.body.landed_from > SAFE_FALL && c.alive() {
                c.health -= (c.body.landed_from - SAFE_FALL) * 4.0;
                c.flash = FLASH;
                if c.health <= 0.0 {
                    c.dying = Some(0.0);
                }
            }
            if c.body.on_ground {
                c.body.landed_from = 0.0;
            }
        }
    }

    /// Removes creatures too far from the player and herds with no members left.
    fn despawn(&mut self, s: &Senses) {
        let before = self.list.len();
        self.list
            .retain(|c| c.level_dist(s.player) <= DESPAWN_RANGE || c.dying.is_some());
        if self.list.len() != before || !self.herds.is_empty() {
            let alive: Vec<u32> = self.list.iter().map(|c| c.id).collect();
            for h in &mut self.herds {
                h.members.retain(|id| alive.contains(id));
            }
            self.herds.retain(|h| !h.members.is_empty());
        }
        let clock = self.clock;
        self.rest.retain(|r| r.1 > clock);
        self.unfit.retain(|u| u.1 > clock);
    }

    /// Looks for herd slots within `SPAWN_RANGE` that have no herd yet, and puts their sheep down.
    fn spawn_herds(&mut self, w: &mut impl World, s: &Senses) {
        let r = (SPAWN_RANGE / spawn::CELL as f32).ceil() as i32;
        let (pcx, pcz) = spawn::cell_of(s.player[0], s.player[2]);
        for cx in pcx - r..=pcx + r {
            for cz in pcz - r..=pcz + r {
                let cell = (cx, cz);
                if self.count(Kind::Sheep) >= SHEEP_CAP || self.list.len() >= HARD_CAP {
                    return;
                }
                if self.herds.iter().any(|h| h.slot.cell == cell)
                    || self.unfit.iter().any(|u| u.0 == cell)
                {
                    continue;
                }
                let Some(slot) = spawn::slot(self.seed, cell) else {
                    self.unfit.push((cell, f32::INFINITY));
                    continue;
                };
                let (x, z) = (slot.at[0] as f32 + 0.5, slot.at[1] as f32 + 0.5);
                let d = ((x - s.player[0]).powi(2) + (z - s.player[2]).powi(2)).sqrt();
                if d > SPAWN_RANGE {
                    continue;
                }
                match self.place_herd(w, &slot) {
                    Placed::Done => {}
                    // Not loaded yet: try again on the next look.
                    Placed::Waiting => {}
                    // Wrong ground: do not read the biome again for a while.
                    Placed::Unfit => self.unfit.push((cell, self.clock + 30.0)),
                }
            }
        }
    }

    fn place_herd(&mut self, w: &mut impl World, slot: &spawn::Slot) -> Placed {
        let [x, z] = slot.at;
        if ((x * x + z * z) as f32).sqrt() < PLAZA_CLEAR {
            return Placed::Unfit;
        }
        let Some(top) = w.surface(x, z) else {
            return Placed::Waiting;
        };
        if top < SEA_TOP || !grassy(w.biome(x, z)) {
            return Placed::Unfit;
        }
        let lost = self
            .rest
            .iter()
            .find(|r| r.0 == slot.cell)
            .map_or(0, |r| r.2);
        let mut members = Vec::new();
        for i in 0..slot.size.saturating_sub(lost) {
            if self.count(Kind::Sheep) >= SHEEP_CAP {
                break;
            }
            let o = spawn::offset(slot, i);
            let (fx, fz) = (x as f32 + 0.5 + o[0], z as f32 + 0.5 + o[1]);
            let Some(t) = w.top(fx.floor() as i32, fz.floor() as i32, top + 2) else {
                continue;
            };
            if t < SEA_TOP || (t - top).abs() > 3 {
                continue;
            }
            let id = self.next_id;
            self.next_id += 1;
            let mut c = Creature::new(
                id,
                Kind::Sheep,
                [fx, t as f32 + 1.0, fz],
                spawn::fleece(slot, i),
                self.seed ^ slot.salt,
            );
            c.herd = Some(slot.cell);
            c.body.on_ground = true;
            if c.body.overlaps(w) {
                continue;
            }
            members.push(id);
            self.list.push(c);
        }
        if members.is_empty() {
            return Placed::Unfit;
        }
        self.herds.push(Herd {
            slot: *slot,
            members,
        });
        Placed::Done
    }

    /// Puts a creature down at `feet` (a command, a capture). Returns its id, or None at the cap.
    pub fn summon(&mut self, kind: Kind, feet: [f32; 3], fleece: Fleece) -> Option<u32> {
        if self.list.len() >= HARD_CAP {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        let mut c = Creature::new(id, kind, feet, fleece, self.seed);
        c.body.on_ground = true;
        self.list.push(c);
        Some(id)
    }

    /// Sets a creature's facing and what it is doing, for a capture's still scene.
    pub fn pose_for_capture(&mut self, id: u32, yaw: f32, grazing: bool, shorn: bool, hurt: f32) {
        if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            c.yaw = yaw;
            c.shorn = shorn;
            c.graze = if grazing { 1.0 } else { 0.0 };
            c.mind = if grazing {
                Mind::Graze { t: 1e9 }
            } else {
                Mind::Idle { t: 1e9 }
            };
            if hurt > 0.0 {
                c.health = (c.kind.def().health - hurt).max(1.0);
                c.since_hit = 0.5;
            }
        }
    }

    /// The nearest living creature along the ray (origin, unit `dir`) within `max` blocks, and its distance.
    pub fn aim(&self, origin: [f32; 3], dir: [f32; 3], max: f32) -> Option<(u32, f32)> {
        self.list
            .iter()
            .filter(|c| c.alive())
            .filter_map(|c| c.body.ray(origin, dir, max).map(|t| (c.id, t)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Living creatures whose middle is within `radius` of `at` and inside the cone of half-angle `cone` (radians)
    /// around the level direction `dir` (x, z); `cone` at PI or more takes every direction. Nearest first.
    pub fn around(&self, at: [f32; 3], dir: [f32; 2], radius: f32, cone: f32) -> Vec<u32> {
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-5);
        let (fx, fz) = (dir[0] / len, dir[1] / len);
        let mut hits: Vec<(u32, f32)> = self
            .list
            .iter()
            .filter(|c| c.alive())
            .filter_map(|c| {
                let m = c.body.centre();
                let (dx, dy, dz) = (m[0] - at[0], m[1] - at[1], m[2] - at[2]);
                let d = (dx * dx + dy * dy + dz * dz).sqrt();
                let reach = radius + c.body.half;
                if d > reach {
                    return None;
                }
                let flat = (dx * dx + dz * dz).sqrt();
                if cone < std::f32::consts::PI && flat > c.body.half {
                    let cos = (dx * fx + dz * fz) / flat;
                    if cos < cone.cos() {
                        return None;
                    }
                }
                Some((c.id, d))
            })
            .collect();
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        hits.into_iter().map(|h| h.0).collect()
    }

    /// A hit of `amount` on creature `id` from a point `from` (the attacker's feet), pushing it `knock` blocks a
    /// second. Ignored (None) inside the creature's hit cooldown or when it is already dying.
    pub fn hit(
        &mut self,
        id: u32,
        amount: f32,
        from: [f32; 3],
        crit: bool,
        knock: f32,
    ) -> Option<Struck> {
        let i = self.list.iter().position(|c| c.id == id)?;
        let c = &mut self.list[i];
        if !c.alive() || c.cooldown > 0.0 {
            return None;
        }
        c.health -= amount;
        c.flash = FLASH;
        c.cooldown = HIT_COOLDOWN;
        c.since_hit = 0.0;
        if knock > 0.0 {
            let dir = [c.body.feet[0] - from[0], c.body.feet[2] - from[2]];
            c.body.knock(dir, knock, 4.5);
        }
        // The number starts above the health bar, nudged sideways so quick hits do not stack.
        let side = (c.roll() - 0.5) * 0.6;
        let top = [
            c.body.feet[0] + side,
            c.body.feet[1] + c.body.height + 0.95,
            c.body.feet[2] - side,
        ];
        self.popups.push(Popup {
            at: top,
            amount,
            crit,
            age: 0.0,
        });
        let c = &mut self.list[i];
        let kind = c.kind;
        let at = c.body.centre();
        let killed = c.health <= 0.0;
        let mut wool = 0;
        if killed {
            c.dying = Some(0.0);
            c.health = 0.0;
            if kind == Kind::Sheep && !c.shorn {
                wool = 1 + (c.roll() < 0.5) as u32;
            }
            if let Some(cell) = c.herd {
                match self.rest.iter_mut().find(|r| r.0 == cell) {
                    Some(r) => {
                        r.1 = self.clock + REST_TIME;
                        r.2 = r.2.saturating_add(1);
                    }
                    None => self.rest.push((cell, self.clock + REST_TIME, 1)),
                }
            }
        } else {
            c.mind = Mind::Flee {
                t: 4.0,
                from: [from[0], from[2]],
            };
            // The herd scatters too.
            if let Some(cell) = c.herd {
                let centre = c.body.feet;
                for o in self.list.iter_mut() {
                    if o.id != id
                        && o.alive()
                        && o.herd == Some(cell)
                        && o.level_dist(centre) < 10.0
                    {
                        o.mind = Mind::Flee {
                            t: 3.0,
                            from: [from[0], from[2]],
                        };
                    }
                }
            }
        }
        Some(Struck {
            kind,
            at,
            killed,
            wool,
            xp: if killed { kind.def().xp } else { 0 },
        })
    }

    /// Shears sheep `id`: returns the wool it gives (1 to 3), or None if it is not a sheep with a fleece.
    pub fn shear(&mut self, id: u32) -> Option<u32> {
        let c = self.list.iter_mut().find(|c| c.id == id)?;
        if c.kind != Kind::Sheep || c.shorn || !c.alive() {
            return None;
        }
        c.shorn = true;
        let n = 1 + (c.roll() * 3.0).min(2.99) as u32;
        Some(n)
    }

    /// Every creature as it should be drawn this frame.
    pub fn shown(&self) -> Vec<Shown> {
        let alpha = self.alpha();
        self.list
            .iter()
            .map(|c| {
                let d = c.kind.def();
                let (vx, vz) = (c.body.vel[0], c.body.vel[2]);
                let gait = Gait {
                    phase: c.phase,
                    speed: if c.body.on_ground {
                        (vx * vx + vz * vz).sqrt()
                    } else {
                        0.0
                    },
                    walk: d.walk,
                    graze: c.graze,
                    turn: c.turn,
                    airborne: !c.body.on_ground && !c.body.in_water && c.body.vel[1].abs() > 1.0,
                    dying: c.dying.map_or(0.0, |t| (t / (DEATH_TIME * 0.5)).min(1.0)),
                    time: self.clock + c.id as f32 * 1.7,
                };
                let aimed = self.aimed == Some(c.id) && c.alive();
                let bar = if c.since_hit < BAR_TIME || aimed {
                    let fade = if aimed {
                        1.0
                    } else {
                        ((BAR_TIME - c.since_hit) / 1.0).clamp(0.0, 1.0)
                    };
                    Some((fade, (c.health / d.health).clamp(0.0, 1.0)))
                } else {
                    None
                };
                Shown {
                    id: c.id,
                    look: c.look(),
                    pose: look::pose(c.kind, c.yaw, &gait),
                    feet: c.body.shown(alpha),
                    flash: (c.flash / FLASH).clamp(0.0, 1.0),
                    bar,
                    health: c.health.max(0.0),
                    max: d.health,
                    height: d.height,
                }
            })
            .collect()
    }
}

enum Placed {
    Done,
    Waiting,
    Unfit,
}

/// Biomes with grass for a flock.
pub fn grassy(b: Biome) -> bool {
    matches!(
        b,
        Biome::Meadow
            | Biome::Forest
            | Biome::Autumn
            | Biome::Steppe
            | Biome::Highland
            | Biome::PineForest
    )
}

/// Turns `yaw` toward `want` by at most `step` radians, the short way round.
pub(crate) fn turn_toward(yaw: &mut f32, want: f32, step: f32) {
    use std::f32::consts::{PI, TAU};
    let d = (want - *yaw + PI).rem_euclid(TAU) - PI;
    *yaw += d.clamp(-step, step);
    *yaw = yaw.rem_euclid(TAU);
}

#[cfg(test)]
mod tests;
