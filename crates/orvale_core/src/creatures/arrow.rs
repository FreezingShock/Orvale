//! Skeleton arrows: real projectiles that fly, fall under gravity, stick in blocks, and hit the player's body box.
//! The skeleton aims where the player will be, but only half way (`lead`), with a little spread, so a player who
//! strafes or jumps can dodge.

use super::{World, ARROW_DAMAGE};
use terrane_core::entity::{ray_box, TICK};

/// Launch speed, blocks per second, and the pull down, blocks per second squared.
pub const SPEED: f32 = 24.0;
pub const GRAVITY: f32 = 16.0;
/// Most arrows in the world at once.
pub const CAP: usize = 24;
/// Seconds an arrow stays stuck in a block, and the longest it may fly.
pub const STUCK_TIME: f32 = 4.0;
pub const LIFE: f32 = 5.0;
/// Knockback of an arrow on the player, blocks per second.
pub const KNOCK: f32 = 2.5;

/// One arrow in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrow {
    /// The skeleton that shot it.
    pub from: u32,
    pub pos: [f32; 3],
    pub prev: [f32; 3],
    pub vel: [f32; 3],
    /// Seconds since it was shot, or since it stuck.
    pub age: f32,
    pub stuck: bool,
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
            from,
            pos: at,
            prev: at,
            vel,
            age: 0.0,
            stuck: false,
        })
    }

    /// The way it points (along its flight; a stuck arrow keeps the way it flew in).
    pub fn dir(&self) -> [f32; 3] {
        let [x, y, z] = self.vel;
        let len = (x * x + y * y + z * z).sqrt().max(1e-5);
        [x / len, y / len, z / len]
    }

    /// Where to draw it, between the last two ticks.
    pub fn shown(&self, alpha: f32) -> [f32; 3] {
        let l = |a: f32, b: f32| a + (b - a) * alpha;
        [
            l(self.prev[0], self.pos[0]),
            l(self.prev[1], self.pos[1]),
            l(self.prev[2], self.pos[2]),
        ]
    }

    /// The damage it does to the player.
    pub fn damage(&self) -> f32 {
        ARROW_DAMAGE
    }

    /// One tick: fall, move, and stop at a block or the player's box (min and max corners; None when the player
    /// cannot be hit).
    pub(super) fn step(&mut self, w: &mut impl World, player: Option<[f32; 6]>) -> Flight {
        self.age += TICK;
        self.prev = self.pos;
        if self.stuck {
            return Flight::Flying;
        }
        self.vel[1] -= GRAVITY * TICK;
        let d = [self.vel[0] * TICK, self.vel[1] * TICK, self.vel[2] * TICK];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-5);
        let unit = [d[0] / len, d[1] / len, d[2] / len];
        let hit_at = player
            .and_then(|b| ray_box(self.pos, unit, b))
            .filter(|&t| t <= len);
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
                Flight::Hit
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
        if self.stuck {
            self.age > STUCK_TIME
        } else {
            self.age > LIFE
        }
    }
}
