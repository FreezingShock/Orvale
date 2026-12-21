//! Arrows: real projectiles that fly, fall under gravity, stick in blocks, and hit a body box. A skeleton's arrow
//! hits the player; the aim is where the player will be, but only half way (`lead`), with a little spread, so a
//! player who strafes or jumps can dodge. A player's arrow (`Arrow::fired`, from a `crate::bow::Shot`) hits the
//! first creature in its way instead. Both fly from the same bow table (`crate::bow`), on the same tick, and are
//! drawn between the last two ticks (`shown`), so the flight is smooth at any frame rate.

use super::{World, ARROW_DAMAGE};
use crate::bow;
use terrane_core::entity::{ray_box, TICK};

/// A skeleton's launch speed, blocks per second, and the pull down, blocks per second squared: its bow's draw stage.
pub const SPEED: f32 = bow::OAK_BOW.stages[bow::OAK_BOW.skeleton_stage].speed;
pub const GRAVITY: f32 = bow::OAK_BOW.gravity;
/// Most skeleton arrows in the world at once, and most of the player's.
pub const CAP: usize = 24;
pub const PLAYER_CAP: usize = 32;
/// Seconds an arrow stays stuck in a block (a player's lasts longer, so it can be fetched), and the longest it may
/// fly.
pub const STUCK_TIME: f32 = 4.0;
pub const STUCK_TIME_PLAYER: f32 = 90.0;
pub const LIFE: f32 = 6.0;
/// How near the player's feet pick up a stuck arrow of theirs, horizontally.
pub const PICKUP_REACH: f32 = 1.4;
/// Knockback of an arrow on the player, blocks per second.
pub const KNOCK: f32 = 2.5;

/// Who shot an arrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The skeleton with this id.
    Skeleton(u32),
    Player,
}

/// One arrow in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrow {
    pub owner: Owner,
    /// Damage it does (a skeleton's before Ward and Defense; the player's already scaled by Strength), the knockback
    /// it gives, whether it crits, the pull of gravity on it and its head colour.
    pub damage: f32,
    pub knock: f32,
    pub crit: bool,
    pub gravity: f32,
    pub head: [u8; 3],
    /// Which kind it is, an index into `bow::ARROWS` (0 the plain arrow): what picking it up gives back, and its trail.
    pub kind: u8,
    /// A player's arrow that stuck and survived: walking over it picks it up.
    pub recover: bool,
    pub pos: [f32; 3],
    pub prev: [f32; 3],
    pub vel: [f32; 3],
    /// Seconds since it was shot, or since it stuck.
    pub age: f32,
    pub stuck: bool,
    /// The way a player's arrow pointed when it left the bow (the nocked arrow's own angle): it is drawn turning from
    /// this to its flight line over `TURN_TIME`, so the arrow that leaves the bow is the arrow that was on it.
    pub look: Option<[f32; 3]>,
    /// Stuck in a creature: its id and where the arrow sits against the middle of the foot of its body box. The arrow
    /// rides along each tick; when the creature dies or goes, it drops and falls to the ground (`drop_loose`).
    pub on: Option<(u32, [f32; 3])>,
    /// It has struck once: a falling dropped arrow never hits anything again.
    pub spent: bool,
    /// Seconds after the shot before it is drawn in the world: just off the bow, the hand still draws it sliding off
    /// the string (`HANDOFF`), so there is one arrow on screen, never two and never a gap.
    pub hide: f32,
    /// Stuck in a creature: its facing when the arrow went in, and the arrow's velocity then, so the arrow turns with
    /// the body (`turn_with`).
    pub ride: Option<(f32, [f32; 3])>,
    /// Where it left the bow and how fast, for the first moments of a loosed arrow: it is drawn starting out along the
    /// nocked arrow's own line and easing onto its true flight over `MERGE_TIME` (the bow in the hand does not point
    /// exactly at the crosshair, so a straight jump to the flight line would read as the arrow teleporting).
    pub from: [f32; 3],
    pub speed0: f32,
}

/// Seconds for a loosed arrow's drawn place to ease from the nocked arrow's line onto its true flight.
pub const MERGE_TIME: f32 = 0.16;

/// Seconds the hand keeps drawing a loosed arrow sliding off the bow before the flying arrow takes over.
pub const HANDOFF: f32 = 0.035;

/// Where an arrow stuck in a creature is anchored: the middle of the foot of its body box.
pub fn anchor(b: [f32; 6]) -> [f32; 3] {
    [(b[0] + b[3]) * 0.5, b[1], (b[2] + b[5]) * 0.5]
}

/// How far a stuck arrow's middle is drawn back out of a creature's body from where it met the box, blocks. The
/// arrow is drawn about its middle (0.45 each way), so this leaves the head a fifth of a block in and most of the shaft
/// and the fletching out.
pub const BACK: f32 = 0.25;

/// Seconds a loosed arrow takes to turn from the way it sat on the bow to the way it flies.
pub const TURN_TIME: f32 = 0.16;
/// Seconds for a loosed arrow to grow from the size of the nocked one to full size, and the drawn arrow's length (blocks).
pub const GROW_TIME: f32 = 0.12;
pub const RIG_LENGTH: f32 = 0.9;

/// The unit vector a fraction `t` of the way from `a` to `b` along the great circle between them. For opposite
/// vectors it turns through the vertical, so the arrow tips over rather than collapsing.
pub fn slerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let (a, b) = (norm(a), norm(b));
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    let theta = dot.acos();
    if theta < 1e-4 {
        return b;
    }
    // The turning axis: a x b, or the vertical when they are (nearly) opposite.
    let mut axis = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len < 1e-3 {
        axis = [0.0, 1.0, 0.0];
    } else {
        axis = [axis[0] / len, axis[1] / len, axis[2] / len];
    }
    // Rodrigues: rotate `a` about `axis` by t * theta (theta is pi for opposite vectors).
    let ang = theta * t;
    let (s, c) = ang.sin_cos();
    let k = [
        axis[1] * a[2] - axis[2] * a[1],
        axis[2] * a[0] - axis[0] * a[2],
        axis[0] * a[1] - axis[1] * a[0],
    ];
    let d = axis[0] * a[0] + axis[1] * a[1] + axis[2] * a[2];
    norm([
        a[0] * c + k[0] * s + axis[0] * d * (1.0 - c),
        a[1] * c + k[1] * s + axis[1] * d * (1.0 - c),
        a[2] * c + k[2] * s + axis[2] * d * (1.0 - c),
    ])
}

/// How far ahead of the player's motion a skeleton aims: half of it, so a strafe dodges.
pub fn lead(player_vel: [f32; 3]) -> [f32; 3] {
    [player_vel[0] * 0.5, 0.0, player_vel[2] * 0.5]
}

/// What happened to an arrow in one tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Flight {
    Flying,
    /// It went into a block this tick.
    Stuck,
    /// It met the player's body.
    Hit,
    /// A player's arrow met the creature with this id.
    HitCreature(u32),
    /// It is stuck and waiting (nothing to draw but the arrow).
    Resting,
    /// It is stuck in a creature and moved with it.
    Riding,
    /// Its creature died or went this tick: it fell loose.
    Dropped,
}

impl Arrow {
    /// An arrow from `at` shot to land on `target`, on the low arc for `SPEED` and `GRAVITY`; past the bow's reach it
    /// flies at 45 degrees. `spread` turns the shot by (yaw, pitch) radians. None if the target is the bow itself.
    pub fn aimed(from: u32, at: [f32; 3], target: [f32; 3], spread: [f32; 2]) -> Option<Arrow> {
        let (dx, dy, dz) = (target[0] - at[0], target[1] - at[1], target[2] - at[2]);
        let x = (dx * dx + dz * dz).sqrt();
        if x < 0.2 {
            return None;
        }
        let (v2, g) = (SPEED * SPEED, GRAVITY);
        let disc = v2 * v2 - g * (g * x * x + 2.0 * dy * v2);
        let pitch = if disc < 0.0 {
            std::f32::consts::FRAC_PI_4
        } else {
            ((v2 - disc.sqrt()) / (g * x)).atan()
        } + spread[1];
        let yaw = dz.atan2(dx) + spread[0];
        let vel = [
            pitch.cos() * yaw.cos() * SPEED,
            pitch.sin() * SPEED,
            pitch.cos() * yaw.sin() * SPEED,
        ];
        Some(Arrow {
            owner: Owner::Skeleton(from),
            damage: ARROW_DAMAGE,
            knock: KNOCK,
            crit: false,
            gravity: GRAVITY,
            head: bow::FLINT_ARROW.head,
            kind: 0,
            recover: false,
            pos: at,
            prev: at,
            vel,
            age: 0.0,
            stuck: false,
            look: None,
            on: None,
            spent: false,
            hide: 0.0,
            ride: None,
            from: at,
            speed0: SPEED,
        })
    }

    /// A skeleton's arrow sent back: it flies from `at` to `target` as the player's own, and is not picked up.
    pub fn returned(at: [f32; 3], target: [f32; 3], damage: f32) -> Option<Arrow> {
        Arrow::aimed(0, at, target, [0.0; 2]).map(|a| Arrow {
            owner: Owner::Player,
            damage,
            ..a
        })
    }

    /// A player's arrow loosed from `at` as `shot`, with `damage` already scaled by the player's Strength.
    pub fn fired(shot: bow::Shot, damage: f32, at: [f32; 3], head: [u8; 3]) -> Arrow {
        Arrow {
            owner: Owner::Player,
            damage,
            knock: shot.knock,
            crit: shot.crit,
            gravity: shot.gravity,
            head,
            kind: 0,
            recover: false,
            pos: at,
            prev: at,
            vel: shot.vel,
            age: 0.0,
            stuck: false,
            look: None,
            on: None,
            spent: false,
            hide: 0.0,
            ride: None,
            from: at,
            speed0: (shot.vel[0] * shot.vel[0]
                + shot.vel[1] * shot.vel[1]
                + shot.vel[2] * shot.vel[2])
                .sqrt(),
        }
    }

    /// The same arrow, of kind `k` of `bow::ARROWS`.
    pub fn of_kind(mut self, k: usize) -> Arrow {
        self.kind = k as u8;
        self
    }

    /// Riding in a creature now facing `yaw`: its place about the body's anchor and its direction turn by however far
    /// the body has turned since the arrow went in. Call after `step` returned `Riding`.
    pub(super) fn turn_with(&mut self, yaw: f32) {
        let (Some((_, off)), Some((yaw0, vel0))) = (self.on, self.ride) else {
            return;
        };
        let (s, c) = (yaw - yaw0).sin_cos();
        let rot = |v: [f32; 3]| [v[0] * c - v[2] * s, v[1], v[0] * s + v[2] * c];
        let a = [
            self.pos[0] - off[0],
            self.pos[1] - off[1],
            self.pos[2] - off[2],
        ];
        let o = rot(off);
        self.pos = [a[0] + o[0], a[1] + o[1], a[2] + o[2]];
        self.vel = rot(vel0);
    }

    /// It struck the creature `id` (facing `yaw`) whose body box is `b`: its head stays in and it rides along with it.
    pub(super) fn stick_in(&mut self, id: u32, b: [f32; 6], yaw: f32) {
        self.ride = Some((yaw, self.vel));
        let d = self.dir();
        self.pos = [
            self.pos[0] - d[0] * BACK,
            self.pos[1] - d[1] * BACK,
            self.pos[2] - d[2] * BACK,
        ];
        let a = anchor(b);
        self.on = Some((
            id,
            [self.pos[0] - a[0], self.pos[1] - a[1], self.pos[2] - a[2]],
        ));
        self.stuck = true;
        self.spent = true;
        self.age = 0.0;
    }

    /// Its creature died or went: it falls loose from where it was, tumbling a little, and sticks where it lands.
    pub(super) fn drop_loose(&mut self) {
        self.on = None;
        self.ride = None;
        self.stuck = false;
        self.age = 0.0;
        let d = self.dir();
        // Keeps most of its point-down lean so it lands head first; a small sideways nudge off the body.
        self.vel = [d[0] * 0.6, -0.5, d[2] * 0.6];
    }

    /// The same arrow, drawn leaving the bow at `look` (the nocked arrow's direction), turning to its flight line.
    pub fn leaving(mut self, look: [f32; 3]) -> Arrow {
        self.look = Some(look);
        self.hide = HANDOFF;
        self
    }

    /// The way it is drawn pointing: its flight line, except in the first moments after it leaves the bow, when it
    /// turns from the way it sat on the string (a quarter-turn-safe slerp that eases out).
    pub fn shown_dir(&self) -> [f32; 3] {
        let to = self.dir();
        let Some(from) = self.look else {
            return to;
        };
        if self.stuck || self.age >= TURN_TIME {
            return to;
        }
        let u = (self.age / TURN_TIME).clamp(0.0, 1.0);
        slerp(from, to, u * u * (3.0 - 2.0 * u))
    }

    /// The size to draw it at (1 = full): just off the bow it is the size of the nocked arrow (the length of `look`, so
    /// it is not huge beside the small hand view), growing to full size.
    pub fn shown_size(&self) -> f32 {
        let Some(l) = self.look else {
            return 1.0;
        };
        // It starts a little under the nocked arrow's length: its fletching is a chunkier cross than the hand's thin
        // vanes, so at the same length it would pop larger at the hand-off.
        let from =
            (0.6 * (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt() / RIG_LENGTH).clamp(0.1, 1.0);
        if self.stuck || self.age >= GROW_TIME {
            return 1.0;
        }
        let u = (self.age / GROW_TIME).clamp(0.0, 1.0);
        from + (1.0 - from) * u * u * (3.0 - 2.0 * u)
    }

    /// The way it points (along its flight; a stuck arrow keeps the way it flew in).
    pub fn dir(&self) -> [f32; 3] {
        let [x, y, z] = self.vel;
        let len = (x * x + y * y + z * z).sqrt().max(1e-5);
        [x / len, y / len, z / len]
    }

    /// Where to draw it, between the last two ticks. Just off the bow it starts out along the nocked arrow's line
    /// and eases onto its flight (`MERGE_TIME`).
    pub fn shown(&self, alpha: f32) -> [f32; 3] {
        let l = |a: f32, b: f32| a + (b - a) * alpha;
        let at = [
            l(self.prev[0], self.pos[0]),
            l(self.prev[1], self.pos[1]),
            l(self.prev[2], self.pos[2]),
        ];
        let Some(look) = self.look else {
            return at;
        };
        let age = (self.age - TICK + TICK * alpha).max(0.0);
        if self.stuck || self.on.is_some() || age >= MERGE_TIME {
            return at;
        }
        let n = (look[0] * look[0] + look[1] * look[1] + look[2] * look[2])
            .sqrt()
            .max(1e-5);
        let d = self.speed0 * age / n;
        let line = [
            self.from[0] + look[0] * d,
            self.from[1] + look[1] * d,
            self.from[2] + look[2] * d,
        ];
        let u = age / MERGE_TIME;
        let w = u * u * (3.0 - 2.0 * u);
        [
            line[0] + (at[0] - line[0]) * w,
            line[1] + (at[1] - line[1]) * w,
            line[2] + (at[2] - line[2]) * w,
        ]
    }

    /// Whether the player shot it.
    pub fn is_players(&self) -> bool {
        self.owner == Owner::Player
    }

    /// One tick: fall, move, and stop at a block or the player's box (min and max corners; None when the player
    /// cannot be hit).
    pub(super) fn step(
        &mut self,
        w: &mut impl World,
        player: Option<[f32; 6]>,
        creatures: &[(u32, [f32; 6])],
    ) -> Flight {
        self.age += TICK;
        self.prev = self.pos;
        if let Some((id, off)) = self.on {
            return match creatures.iter().find(|c| c.0 == id) {
                Some(&(_, b)) => {
                    let a = anchor(b);
                    self.pos = [a[0] + off[0], a[1] + off[1], a[2] + off[2]];
                    Flight::Riding
                }
                None => {
                    self.drop_loose();
                    Flight::Dropped
                }
            };
        }
        if self.stuck {
            return Flight::Resting;
        }
        self.vel[1] -= self.gravity * TICK;
        let d = [self.vel[0] * TICK, self.vel[1] * TICK, self.vel[2] * TICK];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-5);
        let unit = [d[0] / len, d[1] / len, d[2] / len];
        let mut hit_at = player
            .filter(|_| !self.is_players())
            .and_then(|b| ray_box(self.pos, unit, b))
            .filter(|&t| t <= len);
        // A player's arrow meets the nearest creature body along the move.
        let mut creature = None;
        if self.is_players() && !self.spent {
            for &(id, b) in creatures {
                if let Some(t) = ray_box(self.pos, unit, b).filter(|&t| t <= len) {
                    if hit_at.is_none_or(|h| t < h) {
                        hit_at = Some(t);
                        creature = Some(id);
                    }
                }
            }
        }
        // The first solid cell along the move, sampled every fifth of a block.
        let n = (len / 0.2).ceil() as i32;
        let mut wall_at = None;
        for i in 1..=n {
            let t = len * i as f32 / n as f32;
            let p = [
                self.pos[0] + unit[0] * t,
                self.pos[1] + unit[1] * t,
                self.pos[2] + unit[2] * t,
            ];
            if w.solid(
                p[0].floor() as i32,
                p[1].floor() as i32,
                p[2].floor() as i32,
            ) {
                wall_at = Some(t);
                break;
            }
        }
        match (hit_at, wall_at) {
            (Some(h), wall) if wall.is_none_or(|w| h <= w) => {
                self.pos = [
                    self.pos[0] + unit[0] * h,
                    self.pos[1] + unit[1] * h,
                    self.pos[2] + unit[2] * h,
                ];
                match creature {
                    Some(id) => Flight::HitCreature(id),
                    None => Flight::Hit,
                }
            }
            (_, Some(t)) => {
                // Sink a little way into the block, so it reads as stuck in it.
                let t = t + 0.15;
                self.pos = [
                    self.pos[0] + unit[0] * t,
                    self.pos[1] + unit[1] * t,
                    self.pos[2] + unit[2] * t,
                ];
                self.stuck = true;
                self.age = 0.0;
                Flight::Stuck
            }
            _ => {
                self.pos = [self.pos[0] + d[0], self.pos[1] + d[1], self.pos[2] + d[2]];
                Flight::Flying
            }
        }
    }

    /// Whether it is done: stuck long enough, or flown too long.
    pub(super) fn done(&self) -> bool {
        if self.on.is_some() {
            // Rides until its creature goes (a creature that never dies keeps it for a long while, then it fades).
            self.age > STUCK_TIME_PLAYER
        } else if self.stuck {
            self.age
                > if self.is_players() {
                    STUCK_TIME_PLAYER
                } else {
                    STUCK_TIME
                }
        } else {
            self.age > LIFE
        }
    }
}
