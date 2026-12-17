//! The player's body: gravity, jumping, swimming, stepping up one block, and collision with the block grid.
//! Pure math over a block lookup, so it has no window, no GPU and no dependencies.
//!
//! Units: one block is one metre, time is in seconds. The body is an axis-aligned box whose `feet` is the
//! centre of its bottom face. Water is passable and makes the body swim; air is passable; every other block
//! is solid. Everything below y = 0 counts as solid, so the body cannot fall out of the world.
//!
//! Fly mode drops gravity. It still collides with blocks unless `noclip` is set, which makes a free camera that
//! passes through them.

use crate::block::BlockId;
use crate::block::AIR;
use crate::world::World;

/// Half the body's width. The body is 0.6 blocks wide.
pub const HALF_WIDTH: f32 = 0.3;
/// Full height of the body, feet to top of head.
pub const HEIGHT: f32 = 1.8;
/// Eye height above the feet.
pub const EYE_HEIGHT: f32 = 1.62;
/// Downward acceleration in blocks per second squared.
pub const GRAVITY: f32 = 32.0;
/// Height a jump reaches, in blocks.
pub const JUMP_HEIGHT: f32 = 1.25;
/// The tallest ledge the body climbs without jumping.
pub const STEP_UP: f32 = 1.0;
/// Walking speed in blocks per second, and sprinting speed. Both are multiplied by `Input::speed`.
pub const WALK_SPEED: f32 = 4.6;
/// How fast the body climbs a ladder (jump up, crouch down), in blocks a second.
pub const CLIMB_SPEED: f32 = 3.2;
pub const SPRINT_SPEED: f32 = 7.0;
/// How fast the walking speed builds (on ground) and changes (in the air), in blocks per second squared.
pub const GROUND_ACCEL: f32 = 40.0;
pub const AIR_ACCEL: f32 = 8.0;
/// The snappy feel (`Input::snappy`): steering in the air with a direction held, drifting in the air with none held,
/// and moving through water. The old values are `AIR_ACCEL` for all three.
pub const SNAPPY_AIR_ACCEL: f32 = 20.0;
pub const SNAPPY_AIR_COAST: f32 = 10.0;
pub const SNAPPY_WATER_ACCEL: f32 = 18.0;
/// How fast the body brakes on the ground when no direction is held and `Input::crisp_stop` is on, in blocks per
/// second squared. A sprint (7 b/s) stops in 0.07 s and about a quarter block; a walk in 0.05 s. Air keeps `AIR_ACCEL`.
pub const GROUND_STOP_ACCEL: f32 = 100.0;
/// The speed a fall levels off at, in blocks per second. A fall speeds up more slowly the faster it goes (see
/// `gravity_step`), so it approaches this speed instead of hitting a hard cap. Never exceeded.
pub const MAX_FALL: f32 = 60.0;
/// Walking through water is slower by this factor.
pub const WATER_SPEED_FACTOR: f32 = 0.6;
/// Swimming speeds in blocks per second: up while jump is held, down while sneak is held, and the slow
/// sink when neither is held.
pub const SWIM_UP: f32 = 2.6;
pub const SWIM_DIVE: f32 = 2.6;
pub const SWIM_SINK: f32 = 0.8;
/// How fast the swim speed changes, in blocks per second squared.
pub const SWIM_ACCEL: f32 = 8.0;
/// The same with the snappy feel: the vertical swim speed is reached in about 0.15 s instead of 0.33 s.
pub const SNAPPY_SWIM_ACCEL: f32 = 18.0;
/// Fly mode speeds, the same as the old free camera.
pub const FLY_SPEED: f32 = 34.0;
pub const FLY_SPRINT_SPEED: f32 = 90.0;
/// Holding boost (Tab) while flying multiplies the flying speed by up to this.
pub const FLY_BOOST: f32 = 6.0;
/// Extra flight speed from full momentum (holding a direction about 2.5 s).
pub const FLY_MOMENTUM: f32 = 0.6;

// ---- Stamina: sprinting drains it, resting refills it ----

/// Stamina used per second of sprinting. A full bar lasts about six seconds.
pub const SPRINT_DRAIN: f32 = 0.16;
/// Stamina regained per second once `REGEN_DELAY` seconds have passed without spending any.
pub const STAMINA_REGEN: f32 = 0.35;
pub const REGEN_DELAY: f32 = 0.7;
/// An empty bar locks sprinting until it refills to this level.
pub const EXHAUST_RECOVER: f32 = 0.35;
/// Stamina a slide costs.
pub const SLIDE_COST: f32 = 0.08;

// ---- Jumps ----

/// A jump still works this long after walking off an edge (coyote time).
pub const COYOTE_TIME: f32 = 0.1;
/// A jump pressed this long before landing happens on landing.
pub const JUMP_BUFFER: f32 = 0.12;
/// Jumps allowed in the air before landing again.
pub const AIR_JUMPS: u8 = 1;
/// Height the air jump adds, in blocks.
pub const AIR_JUMP_HEIGHT: f32 = 1.05;
/// A landing faster than this (blocks per second, downward) is hard: the body is slowed for a moment.
pub const HARD_LANDING: f32 = 17.0;
pub const HARD_LANDING_TIME: f32 = 0.18;
/// The snappy feel: a hard landing slows the body for less time, and to a higher fraction of its speed (old: 0.18 s, 0.5).
pub const SNAPPY_HARD_LANDING_TIME: f32 = 0.12;
pub const SNAPPY_HARD_LANDING_SPEED: f32 = 0.7;

// ---- Slide ----

/// Ground speed needed to start a slide, as a fraction of the sprint speed. A slide also needs a sprint, so
/// crouching at a walk only crouches.
pub const SLIDE_START: f32 = 0.6;
/// Crouching (crouch held, not sliding) walks at this fraction of the walking speed.
pub const CROUCH_FACTOR: f32 = 0.4;
/// A slide starts this much faster than the run that started it, up to `SLIDE_MAX` times the sprint speed.
pub const SLIDE_BOOST: f32 = 1.3;
pub const SLIDE_MAX: f32 = 1.6;
/// How fast a slide loses speed, in blocks per second squared.
pub const SLIDE_FRICTION: f32 = 6.0;
/// A slide ends below this speed, or when crouch is let go after `SLIDE_MIN_TIME`.
pub const SLIDE_END_SPEED: f32 = 2.8;
pub const SLIDE_MIN_TIME: f32 = 0.3;
/// Time after a slide before the next can start.
pub const SLIDE_COOLDOWN: f32 = 0.35;
/// A jump out of a slide keeps the slide's speed and adds this factor.
pub const SLIDE_JUMP_BOOST: f32 = 1.08;

// ---- Mantle ----

/// The highest ledge top the body can pull itself onto, above its feet, and the lowest.
pub const MANTLE_REACH: f32 = 2.3;
pub const MANTLE_MIN: f32 = 0.4;
/// Seconds a mantle takes.
pub const MANTLE_TIME: f32 = 0.32;

// ---- Events: what happened during the last `step`, as bits of `Player::events` ----

pub const EV_JUMP: u32 = 1;
pub const EV_AIR_JUMP: u32 = 2;
pub const EV_LAND: u32 = 4;
pub const EV_SLIDE_START: u32 = 8;
pub const EV_SLIDE_END: u32 = 16;
pub const EV_MANTLE: u32 = 32;
pub const EV_EXHAUSTED: u32 = 64;
pub const EV_HARD_LAND: u32 = 128;

/// A small gap kept between the body and the faces it touches, so float rounding never counts as overlap.
const EPS: f32 = 1e-4;
/// The longest time step the body takes at once. Longer frames are split so a fall cannot skip a floor.
const MAX_SUBSTEP: f32 = 1.0 / 60.0;
/// How far a body stuck inside blocks is lifted before it gives up, in quarter-block steps.
const UNSTICK_STEPS: u32 = 400;

#[cfg(test)]
const WATER: BlockId = crate::block::Block::Water as BlockId;

/// Jump launch speed that reaches `JUMP_HEIGHT` under `GRAVITY` (v = sqrt(2gh)).
pub fn jump_speed() -> f32 {
    (2.0 * GRAVITY * JUMP_HEIGHT).sqrt()
}

/// Vertical velocity (blocks per second, negative is down) after `h` seconds of gravity alone.
///
/// Rising or still, gravity is a plain pull. Falling, the speed follows dv/dt = g (1 - v² / V²), where V is
/// `MAX_FALL`: the fall keeps speeding up, more slowly as it nears V, and levels off there. The exact solution
/// is v' = V·tanh(atanh(v / V) + g·h / V), so the result never overshoots V and the step size barely matters.
pub fn gravity_step(vy: f32, h: f32) -> f32 {
    if vy >= 0.0 {
        return vy - GRAVITY * h;
    }
    // Clamped just under 1 so atanh stays finite; a fall never reaches V exactly.
    let r = (-vy / MAX_FALL).min(0.999);
    -MAX_FALL * (r.atanh() + GRAVITY * h / MAX_FALL).tanh()
}

/// What the body reads from the world. `World` implements it; tests use their own grid.
pub trait Blocks {
    fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId;
}

impl Blocks for World {
    fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
        self.get_block(x, y, z)
    }
}

/// Air, water and the walk-through plants the game draws as props (`block::is_prop_block`) are passable. Every
/// other block is solid.
pub fn is_solid(b: BlockId) -> bool {
    b != AIR && !crate::block::is_water(b) && !crate::block::is_prop_block(b)
}

/// What the player asks for this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input {
    /// Wanted direction in world space. Walking uses x and z only; flying uses all three. It need not be
    /// unit length: only its direction matters.
    pub wish: [f32; 3],
    /// Held. On ground it jumps, in water it swims up. Holding it does not repeat a jump in the air.
    pub jump: bool,
    /// Held. In water it dives. Walking ignores it.
    pub sneak: bool,
    /// Held. Walks faster, flies faster. Walking fast needs stamina.
    pub sprint: bool,
    /// Held. On ground while sprinting it starts a slide; the slide lasts while it is held.
    pub crouch: bool,
    /// Held. Flying much faster (`FLY_BOOST`).
    pub boost: bool,
    /// Multiplies every ground speed (walk, sprint, slide). 1.0 is normal. Stats and gear feed it.
    pub speed: f32,
    /// Multiplies how high a jump rises (ground and air jumps). 1.0 is normal. Stats and gear feed it.
    pub jump_scale: f32,
    /// On: letting go of every direction on the ground brakes hard (`GROUND_STOP_ACCEL`), so the body stops at once.
    /// Off: the old softer stop (`GROUND_ACCEL`). Air momentum and slides are the same either way.
    pub crisp_stop: bool,
    /// On: firmer control in the air and in water, a swim that answers faster and a shorter hard-landing slow. Off:
    /// the old values (`AIR_ACCEL`, `SWIM_ACCEL`, `HARD_LANDING_TIME`). Jump height, gravity and ground speed are the
    /// same either way.
    pub snappy: bool,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            wish: [0.0; 3],
            jump: false,
            sneak: false,
            sprint: false,
            crouch: false,
            boost: false,
            speed: 1.0,
            jump_scale: 1.0,
            crisp_stop: true,
            snappy: true,
        }
    }
}

/// A mantle in progress: the body is pulled from `from` to `to` over `MANTLE_TIME`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mantle {
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// Seconds since it started.
    pub t: f32,
}

/// The body and its state. `on_ground` and `in_water` are updated by every step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Centre of the bottom face of the body.
    pub feet: [f32; 3],
    /// Velocity in blocks per second.
    pub vel: [f32; 3],
    pub on_ground: bool,
    /// The body is in water (any depth, the source or flowing): it wades and swims. Wading slows the walk and
    /// lets the body sink slowly, as swimming does. It does not mean the eye is under water (see `submerged`).
    pub in_water: bool,
    /// The eye is under the water surface. Only this turns on the underwater view. A body can be in water
    /// (`in_water`) with its eye in the air, as when wading.
    pub submerged: bool,
    /// Height of the water surface over the eye while `submerged`, else over the feet while `in_water`, else 0. The
    /// renderer reads it for the underwater view (fog depth, light on the bed) and for the rings a wading body makes.
    pub water_top: f32,
    /// Fly mode: no gravity. It still collides with blocks unless `noclip` is set.
    pub fly: bool,
    /// Free flight through blocks: while flying, no collision at all. Off by default. The app sets it for a
    /// free-roaming camera; the body then never touches the blocks, so it can sit inside terrain.
    pub noclip: bool,
    /// How much of the flying boost is in effect, eased 0..1.
    pub fly_boost: f32,
    /// Flight momentum, 0..1: builds while a direction is held and adds up to `FLY_MOMENTUM` extra speed.
    pub fly_ramp: f32,
    /// 0 (empty) to 1 (full).
    pub stamina: f32,
    /// The bar ran empty: no sprinting until it refills to `EXHAUST_RECOVER`.
    pub exhausted: bool,
    /// Sprinting this step (held, moving and allowed).
    pub sprinting: bool,
    /// Crouch held on the ground without a slide: a slow, low walk.
    pub crouching: bool,
    /// Sliding, and seconds into the slide.
    pub sliding: bool,
    pub slide_time: f32,
    /// The current mantle, if any.
    pub mantle: Option<Mantle>,
    /// Air jumps used since leaving the ground.
    pub air_jumps: u8,
    /// `EV_*` bits for what happened during the last `step`.
    pub events: u32,
    /// Downward speed of the last landing, in blocks per second.
    pub land_speed: f32,
    // Timers and the jump key's last state.
    coyote: f32,
    buffer: f32,
    since_spend: f32,
    slide_cool: f32,
    land_slow: f32,
    jump_was: bool,
    crouch_was: bool,
}

impl Player {
    pub fn new(feet: [f32; 3]) -> Self {
        Self {
            feet,
            vel: [0.0; 3],
            on_ground: false,
            in_water: false,
            submerged: false,
            water_top: 0.0,
            fly: false,
            noclip: false,
            fly_boost: 0.0,
            fly_ramp: 0.0,
            stamina: 1.0,
            exhausted: false,
            sprinting: false,
            crouching: false,
            sliding: false,
            slide_time: 0.0,
            mantle: None,
            air_jumps: 0,
            events: 0,
            land_speed: 0.0,
            coyote: 0.0,
            buffer: 0.0,
            since_spend: 0.0,
            slide_cool: 0.0,
            land_slow: 0.0,
            jump_was: false,
            crouch_was: false,
        }
    }

    /// Ground speed in blocks per second (the horizontal part of the velocity).
    pub fn ground_speed(&self) -> f32 {
        (self.vel[0] * self.vel[0] + self.vel[2] * self.vel[2]).sqrt()
    }

    /// Mantle progress from 0 to 1, or None when not mantling.
    pub fn mantle_progress(&self) -> Option<f32> {
        self.mantle.map(|m| (m.t / MANTLE_TIME).min(1.0))
    }

    /// Where the camera sits: the eye height above the feet, at the centre of the body.
    pub fn eye(&self) -> [f32; 3] {
        [self.feet[0], self.feet[1] + EYE_HEIGHT, self.feet[2]]
    }

    /// Switch between walking and flying. Velocity is cleared, so the switch never carries momentum.
    pub fn toggle_fly(&mut self) {
        self.fly = !self.fly;
        self.vel = [0.0; 3];
        self.on_ground = false;
        self.sliding = false;
        self.mantle = None;
    }

    /// Advance the body by `dt` seconds. Long steps are split into pieces of at most `MAX_SUBSTEP`.
    /// `events` holds what happened during this call.
    pub fn step(&mut self, world: &mut impl Blocks, input: Input, dt: f32) {
        self.events = 0;
        free_soft_cells(world, self.feet);
        let mut left = dt.max(0.0);
        while left > 0.0 {
            let h = left.min(MAX_SUBSTEP);
            left -= h;
            if self.fly {
                self.fly_step(world, input, h);
            } else {
                self.walk_step(world, input, h);
            }
        }
        self.submerged = eye_submerged(world, self.eye());
        self.water_top = if self.submerged {
            water_top(world, self.eye())
        } else if self.in_water {
            water_top(world, self.feet)
        } else {
            0.0
        };
    }

    fn fly_step(&mut self, world: &mut impl Blocks, input: Input, h: f32) {
        let w = input.wish;
        let len = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
        // The boost (Tab) eases in and out, so the speed-up is a surge rather than a jump.
        let k = 1.0 - (-(if input.boost { 3.0 } else { 6.0 }) * h).exp();
        self.fly_boost += ((if input.boost { 1.0 } else { 0.0 }) - self.fly_boost) * k;
        let speed = if input.sprint {
            FLY_SPRINT_SPEED
        } else {
            FLY_SPEED
        } * (1.0 + (FLY_BOOST - 1.0) * self.fly_boost);
        // Momentum: holding a direction builds speed over a couple of seconds; letting go drains it.
        self.fly_ramp = if len > 1e-6 {
            (self.fly_ramp + h / 2.5).min(1.0)
        } else {
            (self.fly_ramp - h * 1.5).max(0.0)
        };
        let speed = speed * (1.0 + FLY_MOMENTUM * self.fly_ramp);
        let target = if len > 1e-6 {
            w.map(|c| c / len * speed)
        } else {
            [0.0; 3]
        };
        // The velocity eases toward the target: quick to pick up, slower to coast to a stop.
        let rate = if len > 1e-6 { 5.0 } else { 2.5 };
        let e = 1.0 - (-rate * h).exp();
        for (v, t) in self.vel.iter_mut().zip(target) {
            *v += (t - *v) * e;
        }
        if self.noclip {
            for (f, v) in self.feet.iter_mut().zip(self.vel) {
                *f += v * h;
            }
        } else {
            // Flying still collides: the body slides along blocks instead of passing into them.
            self.unstick(world);
            let d = self.vel.map(|v| v * h);
            let hit = self.slide(world, d);
            for (v, &blocked) in self.vel.iter_mut().zip(hit.iter()) {
                if blocked {
                    *v = 0.0;
                }
            }
        }
        self.on_ground = false;
        self.in_water = false;
    }

    fn walk_step(&mut self, world: &mut impl Blocks, input: Input, h: f32) {
        self.unstick(world);
        if self.mantle.is_some() {
            self.mantle_step(h);
            return;
        }
        let water = touches(world, self.feet, true);
        self.in_water = water;
        let climb = !water && touches_climb(world, self.feet);
        let was_grounded = self.on_ground && !water;
        let pressed = input.jump && !self.jump_was;
        self.jump_was = input.jump;
        let crouch_pressed = input.crouch && !self.crouch_was;
        self.crouch_was = input.crouch;
        let mult = input.speed.max(0.0);

        // Timers.
        self.slide_cool = (self.slide_cool - h).max(0.0);
        self.land_slow = (self.land_slow - h).max(0.0);
        self.buffer = if pressed {
            JUMP_BUFFER
        } else {
            (self.buffer - h).max(0.0)
        };
        if was_grounded {
            self.coyote = COYOTE_TIME;
            self.air_jumps = 0;
        } else {
            self.coyote = (self.coyote - h).max(0.0);
        }

        // Horizontal wish, and sprinting with its stamina.
        let w = input.wish;
        let len = (w[0] * w[0] + w[2] * w[2]).sqrt();
        let dir = if len > 1e-6 {
            Some((w[0] / len, w[2] / len))
        } else {
            None
        };
        self.sprinting =
            input.sprint && dir.is_some() && !self.exhausted && !water && !self.sliding;
        let mut spent = false;
        if self.sprinting && was_grounded {
            self.stamina = (self.stamina - SPRINT_DRAIN * h).max(0.0);
            spent = true;
            if self.stamina <= 0.0 {
                self.exhausted = true;
                self.sprinting = false;
                self.events |= EV_EXHAUSTED;
            }
        }

        // Slide: crouch while running fast on the ground.
        let speed_now = self.ground_speed();
        if !self.sliding
            && crouch_pressed
            && was_grounded
            && self.slide_cool <= 0.0
            && self.sprinting
            && speed_now > SLIDE_START * SPRINT_SPEED * mult
        {
            self.sliding = true;
            self.slide_time = 0.0;
            let boost = (speed_now * SLIDE_BOOST).min(SLIDE_MAX * SPRINT_SPEED * mult);
            self.vel[0] *= boost / speed_now;
            self.vel[2] *= boost / speed_now;
            self.stamina = (self.stamina - SLIDE_COST).max(0.0);
            spent = true;
            self.events |= EV_SLIDE_START;
        }
        if spent {
            self.since_spend = 0.0;
        } else {
            self.since_spend += h;
            if self.since_spend >= REGEN_DELAY {
                self.stamina = (self.stamina + STAMINA_REGEN * h).min(1.0);
            }
        }
        if self.exhausted && self.stamina >= EXHAUST_RECOVER {
            self.exhausted = false;
        }

        self.crouching = input.crouch && !self.sliding && was_grounded;
        if self.crouching {
            self.sprinting = false;
        }
        let prev = self.vel;
        if self.sliding {
            self.slide_time += h;
            // Friction along the slide; the wish steers it a little.
            let s = self.ground_speed();
            let ns = (s - SLIDE_FRICTION * h).max(0.0);
            if s > 1e-6 {
                let (mut vx, mut vz) = (self.vel[0] / s, self.vel[2] / s);
                if let Some((dx, dz)) = dir {
                    vx += dx * 1.5 * h;
                    vz += dz * 1.5 * h;
                    let l = (vx * vx + vz * vz).sqrt().max(1e-6);
                    vx /= l;
                    vz /= l;
                }
                self.vel[0] = vx * ns;
                self.vel[2] = vz * ns;
            }
            let released = !input.crouch && self.slide_time >= SLIDE_MIN_TIME;
            if ns < SLIDE_END_SPEED || released || water || !was_grounded && self.coyote <= 0.0 {
                self.end_slide();
            }
        } else {
            // Build toward the wanted velocity. Slower to change speed in the air and in water.
            let (tx, tz) = match dir {
                Some((dx, dz)) => {
                    let mut speed = if self.sprinting {
                        SPRINT_SPEED
                    } else {
                        WALK_SPEED
                    } * mult;
                    if water {
                        speed *= WATER_SPEED_FACTOR;
                    }
                    if self.land_slow > 0.0 {
                        speed *= if input.snappy {
                            SNAPPY_HARD_LANDING_SPEED
                        } else {
                            0.5
                        };
                    }
                    if self.crouching {
                        speed = WALK_SPEED * mult * CROUCH_FACTOR;
                    }
                    (dx * speed, dz * speed)
                }
                None => (0.0, 0.0),
            };
            let accel = (if was_grounded {
                if dir.is_none() && input.crisp_stop {
                    GROUND_STOP_ACCEL
                } else {
                    GROUND_ACCEL
                }
            } else if !input.snappy {
                AIR_ACCEL
            } else if water {
                SNAPPY_WATER_ACCEL
            } else if dir.is_none() {
                SNAPPY_AIR_COAST
            } else {
                SNAPPY_AIR_ACCEL
            }) * h;
            self.vel[0] = approach(self.vel[0], tx, accel);
            self.vel[2] = approach(self.vel[2], tz, accel);
        }

        // Vertical: swim in water, jump from ground (or just after leaving it), jump again in the air, or fall.
        // The move uses the average of the velocity before and after the step. That is exact for steady
        // acceleration, so a jump rises its full JUMP_HEIGHT instead of falling short by a step's worth.
        let mut prev_y = prev[1];
        let ground_jump =
            self.coyote > 0.0 && (pressed || self.buffer > 0.0 || input.jump && was_grounded);
        if climb {
            // On a ladder the body holds still unless a key moves it: jump climbs, crouch descends. No jump is
            // started from the ladder; the jump key is the climb.
            self.vel[1] = if input.jump {
                CLIMB_SPEED
            } else if input.crouch {
                -CLIMB_SPEED
            } else {
                0.0
            };
            self.buffer = 0.0;
            self.coyote = 0.0;
        } else if water {
            let target = if input.jump {
                SWIM_UP
            } else if input.sneak {
                -SWIM_DIVE
            } else {
                -SWIM_SINK
            };
            let swim_accel = if input.snappy {
                SNAPPY_SWIM_ACCEL
            } else {
                SWIM_ACCEL
            };
            self.vel[1] = approach(self.vel[1], target, swim_accel * h);
        } else if ground_jump {
            // The jump starts at full speed at the beginning of this step.
            prev_y = jump_speed() * input.jump_scale.max(0.1).sqrt();
            self.vel[1] = prev_y - GRAVITY * h;
            self.on_ground = false;
            self.coyote = 0.0;
            self.buffer = 0.0;
            self.events |= EV_JUMP;
            if self.sliding {
                self.vel[0] *= SLIDE_JUMP_BOOST;
                self.vel[2] *= SLIDE_JUMP_BOOST;
                self.end_slide();
            }
        } else if pressed && !was_grounded && self.air_jumps < AIR_JUMPS {
            // The air jump: a fresh launch, and the wish turns the body toward where it now points.
            self.air_jumps += 1;
            prev_y = (2.0 * GRAVITY * AIR_JUMP_HEIGHT).sqrt() * input.jump_scale.max(0.1).sqrt();
            self.vel[1] = prev_y - GRAVITY * h;
            self.buffer = 0.0;
            if let Some((dx, dz)) = dir {
                let s = self.ground_speed().max(WALK_SPEED * mult);
                self.vel[0] = dx * s;
                self.vel[2] = dz * s;
            }
            self.events |= EV_AIR_JUMP;
        } else {
            self.vel[1] = gravity_step(self.vel[1], h);
        }
        let before = [prev[0], prev_y, prev[2]];
        let d = [0, 1, 2].map(|i| 0.5 * (before[i] + self.vel[i]) * h);
        let start = self.feet;
        let fall = -self.vel[1];
        let hit = self.slide(world, d);
        let normal = self.feet;

        // Held jump into a wall with a ledge in reach: pull up onto it.
        if (hit[0] || hit[2]) && input.jump && !water {
            if let Some((dx, dz)) = dir {
                if let Some(to) = find_ledge(world, self.feet, dx, dz) {
                    self.mantle = Some(Mantle {
                        from: self.feet,
                        to,
                        t: 0.0,
                    });
                    self.vel = [0.0; 3];
                    self.end_slide();
                    self.events |= EV_MANTLE;
                    return;
                }
            }
        }

        // A wall that stops the walk on the ground, or in water, may be a ledge one block up: try again from
        // above it. In water this is how the body climbs out onto a shore. In the air it is not allowed, so a
        // jump into a wall does not pop the body onto a ledge.
        let stepped = if (was_grounded || water) && (hit[0] || hit[2]) {
            step_up(world, start, d, normal)
        } else {
            None
        };
        match stepped {
            Some((feet, landed)) => {
                self.feet = feet;
                self.on_ground = landed;
                if landed {
                    self.vel[1] = 0.0;
                }
            }
            None => {
                self.on_ground = hit[1] && d[1] < 0.0;
                for (v, &blocked) in self.vel.iter_mut().zip(hit.iter()) {
                    if blocked {
                        *v = 0.0;
                    }
                }
            }
        }
        if self.on_ground && !was_grounded && !water {
            self.land_speed = fall.max(0.0);
            self.events |= EV_LAND;
            if fall > HARD_LANDING {
                self.events |= EV_HARD_LAND;
                self.land_slow = if input.snappy {
                    SNAPPY_HARD_LANDING_TIME
                } else {
                    HARD_LANDING_TIME
                };
            }
        }
    }

    fn end_slide(&mut self) {
        if self.sliding {
            self.sliding = false;
            self.slide_cool = SLIDE_COOLDOWN;
            self.events |= EV_SLIDE_END;
        }
    }

    /// One piece of a mantle: up first, then over the edge. Collision is off; `find_ledge` checked the path.
    fn mantle_step(&mut self, h: f32) {
        let Some(mut m) = self.mantle else { return };
        m.t += h;
        let t = (m.t / MANTLE_TIME).min(1.0);
        let up = 1.0 - (1.0 - (t / 0.7).min(1.0)).powi(2);
        let over = ((t - 0.35) / 0.65).clamp(0.0, 1.0);
        let over = over * over * (3.0 - 2.0 * over);
        self.feet = [
            m.from[0] + (m.to[0] - m.from[0]) * over,
            m.from[1] + (m.to[1] - m.from[1]) * up,
            m.from[2] + (m.to[2] - m.from[2]) * over,
        ];
        self.vel = [0.0; 3];
        if t >= 1.0 {
            self.feet = m.to;
            self.mantle = None;
            self.on_ground = true;
            self.air_jumps = 0;
        } else {
            self.mantle = Some(m);
        }
    }

    /// Move one axis at a time: up or down first (gravity), then x, then z. A blocked axis stops there and
    /// the others still slide. Returns which axes were stopped.
    fn slide(&mut self, world: &mut impl Blocks, d: [f32; 3]) -> [bool; 3] {
        let mut hit = [false; 3];
        for axis in [1, 0, 2] {
            let (moved, blocked) = sweep(world, self.feet, axis, d[axis]);
            self.feet[axis] += moved;
            hit[axis] = blocked;
        }
        hit
    }

    /// If the body is inside a solid block (a spawn point set in rock, say), lift it until it is free.
    fn unstick(&mut self, world: &mut impl Blocks) {
        for _ in 0..UNSTICK_STEPS {
            if !touches(world, self.feet, false) {
                break;
            }
            self.feet[1] += 0.25;
        }
    }
}

/// The bounds of the body at `feet`, as (min, max) corners.
fn bounds(feet: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    (
        [feet[0] - HALF_WIDTH, feet[1], feet[2] - HALF_WIDTH],
        [feet[0] + HALF_WIDTH, feet[1] + HEIGHT, feet[2] + HALF_WIDTH],
    )
}

/// Inclusive range of block cells the body overlaps. The edges are shrunk by `EPS`, so a body that
/// touches a face does not count as inside the block beyond it.
fn cells_of(feet: [f32; 3]) -> ([i32; 3], [i32; 3]) {
    cells(feet)
}

fn cells(feet: [f32; 3]) -> ([i32; 3], [i32; 3]) {
    let (lo, hi) = bounds(feet);
    let a = lo.map(|v| (v + EPS).floor() as i32);
    let b = hi.map(|v| (v - EPS).ceil() as i32 - 1);
    (a, b)
}

thread_local! {
    /// Cells holding a soft collider the body was already inside at the start of the step (see
    /// `block::mark_soft_collider`): they do not block until the body is out of them.
    static FREED: std::cell::RefCell<Vec<[i32; 3]>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Works out the cells a door has shut on, for this step.
fn free_soft_cells(world: &mut impl Blocks, feet: [f32; 3]) {
    let mut cells = Vec::new();
    if crate::block::has_soft_colliders() {
        let (a, b) = cells_of(feet);
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    let id = world.block(x, y, z);
                    if crate::block::is_soft_collider(id) {
                        if let Some(bx) = crate::block::collider(id) {
                            let (lo, hi) = bounds(feet);
                            if overlaps(lo, hi, [x, y, z], bx) {
                                cells.push([x, y, z]);
                            }
                        }
                    }
                }
            }
        }
    }
    FREED.with(|f| *f.borrow_mut() = cells);
}

const FULL: [f32; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

/// The box a block fills in its cell: the whole cell when it is solid, its own collider when it has one (a slab, a
/// fence), nothing otherwise. Water and air are nothing.
fn cell_box(b: BlockId) -> Option<[f32; 6]> {
    if let Some(c) = crate::block::collider(b) {
        return Some(c);
    }
    is_solid(b).then_some(FULL)
}

/// The box at cell (x, y, z): its own block's, joined with what spills into it from a tall collider in the cell below
/// (a fence reaches half a block into the cell above, so the body cannot step over it). Everything below the world's
/// floor (y = -512) is solid.
fn box_at(world: &mut impl Blocks, x: i32, y: i32, z: i32) -> Option<[f32; 6]> {
    if y < crate::BUILD_MIN_Y {
        return Some(FULL);
    }
    if crate::block::has_soft_colliders() && FREED.with(|f| f.borrow().contains(&[x, y, z])) {
        return None;
    }
    let own = cell_box(world.block(x, y, z));
    if y <= crate::BUILD_MIN_Y || !crate::block::has_tall_colliders() {
        return own;
    }
    let spill = crate::block::collider(world.block(x, y - 1, z))
        .filter(|c| c[4] > 1.0)
        .map(|c| [c[0], 0.0, c[2], c[3], c[4] - 1.0, c[5]]);
    match (own, spill) {
        (Some(a), Some(b)) => Some([
            a[0].min(b[0]),
            0.0,
            a[2].min(b[2]),
            a[3].max(b[3]),
            a[4].max(b[4]),
            a[5].max(b[5]),
        ]),
        (a, b) => a.or(b),
    }
}

/// Is a cell a whole solid cube? Mantling and ledges only count whole cubes. Everything below the floor is.
/// Every collision box of cell (x, y, z): a shaped block's (a stair's, from its neighbours), else the one `box_at`
/// gives. Boxes are for the cell's own block only; a tall collider's spill comes in through `box_at`.
fn boxes_at(world: &mut impl Blocks, x: i32, y: i32, z: i32) -> crate::block::Boxes {
    if y >= 0 {
        let b = world.block(x, y, z);
        let shaped =
            crate::block::shaped_boxes(b, &mut |dx, dy, dz| world.block(x + dx, y + dy, z + dz));
        if let Some(bx) = shaped {
            return bx;
        }
    }
    let mut out = crate::block::Boxes {
        boxes: [[0.0; 6]; crate::block::MAX_BOXES],
        n: 0,
    };
    if let Some(c) = box_at(world, x, y, z) {
        out.boxes[0] = c;
        out.n = 1;
    }
    out
}

fn solid_at(world: &mut impl Blocks, x: i32, y: i32, z: i32) -> bool {
    box_at(world, x, y, z) == Some(FULL)
}

/// Does the body (`lo`..`hi`) overlap box `b` in cell `c`? Touching faces do not count.
fn overlaps(lo: [f32; 3], hi: [f32; 3], c: [i32; 3], b: [f32; 6]) -> bool {
    (0..3).all(|a| {
        let (bl, bh) = (c[a] as f32 + b[a], c[a] as f32 + b[a + 3]);
        lo[a] < bh - EPS && hi[a] > bl + EPS
    })
}

/// Is the eye under the water surface? True when the eye's cell is water and the eye is below the surface of that
/// cell (`block::water_surface`: a source or a full cell reaches the top, a flow of amount `a` reaches `a / 8`).
fn eye_submerged(world: &mut impl Blocks, eye: [f32; 3]) -> bool {
    let c = [
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    ];
    let b = world.block(c[0], c[1], c[2]);
    crate::block::is_water(b) && eye[1] - (c[1] as f32) < crate::block::water_surface(b)
}

/// The surface of the water column that holds `at`: up from `at`'s cell while the cells are water (at most 64), then
/// the top cell's own surface. 0 when `at`'s cell is not water.
fn water_top(world: &mut impl Blocks, at: [f32; 3]) -> f32 {
    let (x, z) = (at[0].floor() as i32, at[2].floor() as i32);
    let mut y = at[1].floor() as i32;
    let mut b = world.block(x, y, z);
    if !crate::block::is_water(b) {
        return 0.0;
    }
    for _ in 0..64 {
        let up = world.block(x, y + 1, z);
        if !crate::block::is_water(up) {
            break;
        }
        y += 1;
        b = up;
    }
    y as f32 + crate::block::water_surface(b)
}

/// Does the body overlap any cell that is water (`water`), or any solid cell (`!water`)?
fn touches(world: &mut impl Blocks, feet: [f32; 3], water: bool) -> bool {
    let (a, b) = cells(feet);
    let (lo, hi) = bounds(feet);
    for x in a[0]..=b[0] {
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                let hit = if water {
                    crate::block::is_water(world.block(x, y, z))
                } else {
                    boxes_at(world, x, y, z)
                        .list()
                        .iter()
                        .any(|&bx| overlaps(lo, hi, [x, y, z], bx))
                };
                if hit {
                    return true;
                }
            }
        }
    }
    false
}

/// Does the body overlap any cell it climbs in (a ladder, `block::mark_climb_block`)?
fn touches_climb(world: &mut impl Blocks, feet: [f32; 3]) -> bool {
    let (a, b) = cells(feet);
    for x in a[0]..=b[0] {
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                if crate::block::is_climb_block(world.block(x, y, z)) {
                    return true;
                }
            }
        }
    }
    false
}

/// Move the body along one axis by `d` as far as the blocks allow. Returns the distance moved (same sign as
/// `d`) and whether a block stopped it short.
fn sweep(world: &mut impl Blocks, feet: [f32; 3], axis: usize, d: f32) -> (f32, bool) {
    if d == 0.0 {
        return (0.0, false);
    }
    let sign = d.signum();
    let reach = d.abs();
    let (lo, hi) = bounds(feet);
    let (a, b) = cells(feet);
    // The cells the body passes through along this axis: from its leading face to the end of the move.
    // A move too small to change the float (a sub-ulp step at rest, say, at y = 10) still checks the cell it
    // touches. Without the `min`/`max` the range came out empty, so a resting body read as airborne.
    let (from, to) = if sign > 0.0 {
        let from = hi[axis].floor() as i32;
        (from, ((hi[axis] + d).ceil() as i32 - 1).max(from))
    } else {
        let to = lo[axis].ceil() as i32 - 1;
        (((lo[axis] + d).floor() as i32).min(to), to)
    };
    let mut r = [(a[0], b[0]), (a[1], b[1]), (a[2], b[2])];
    r[axis] = (from, to);

    let mut best = reach;
    for x in r[0].0..=r[0].1 {
        for y in r[1].0..=r[1].1 {
            for z in r[2].0..=r[2].1 {
                let boxes = boxes_at(world, x, y, z);
                for &bx in boxes.list() {
                    let c = [x, y, z];
                    // Across the move the box must lie under the body's footprint; along it, the box must be ahead.
                    let mut across = true;
                    for o in 0..3 {
                        if o != axis {
                            let (bl, bh) = (c[o] as f32 + bx[o], c[o] as f32 + bx[o + 3]);
                            across &= lo[o] < bh - EPS && hi[o] > bl + EPS;
                        }
                    }
                    if !across {
                        continue;
                    }
                    let gap = if sign > 0.0 {
                        c[axis] as f32 + bx[axis] - hi[axis]
                    } else {
                        lo[axis] - (c[axis] as f32 + bx[axis + 3])
                    };
                    // A part box that lies wholly behind the leading face does not stop the move.
                    if bx != FULL && gap < -EPS {
                        continue;
                    }
                    best = best.min(gap.max(0.0));
                }
            }
        }
    }
    (sign * best, best < reach)
}

/// Try the same horizontal move from one block higher, then drop back onto whatever is there. Returns the
/// new feet and whether the body landed. Only used when it gets further than `normal`, the move without
/// stepping.
fn step_up(
    world: &mut impl Blocks,
    start: [f32; 3],
    d: [f32; 3],
    normal: [f32; 3],
) -> Option<([f32; 3], bool)> {
    let mut feet = start;
    let (rise, _) = sweep(world, feet, 1, STEP_UP);
    feet[1] += rise;
    for axis in [0, 2] {
        let (moved, _) = sweep(world, feet, axis, d[axis]);
        feet[axis] += moved;
    }
    let (drop, landed) = sweep(world, feet, 1, -rise);
    feet[1] += drop;

    let progress = |f: [f32; 3]| (f[0] - start[0]).powi(2) + (f[2] - start[2]).powi(2);
    if step_log() {
        let ok = progress(feet) > progress(normal) + 1e-9;
        eprintln!(
            "STEP start {start:?} d {d:?} normal {normal:?} lift {rise:.4} feet {feet:?} drop {drop:.4} landed {landed} {}",
            if ok { "ACCEPT" } else { "REFUSE: no horizontal gain" }
        );
    }
    // Any real gain counts. A step's gain is one frame's walk (small when the body starts from rest at a wall), so
    // a gate of `EPS` in squared distance, about a 1 cm move, refused every stair climbed from a standstill.
    (progress(feet) > progress(normal) + 1e-9).then_some((feet, landed))
}

/// Whether step-up attempts are printed (`TERRANE_STEP_LOG=1`): one line per attempt with the lift, the move and the
/// drop, and whether it was taken. For tracing why a stair is not climbed. Read once.
fn step_log() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_STEP_LOG").is_some_and(|v| v == "1"))
}

/// A ledge the body can pull itself onto, moving along (`dx`, `dz`): the feet position on top of it, or None.
/// The top must be between `MANTLE_MIN` and `MANTLE_REACH` above the feet, with room for the body both straight
/// above where it is now and on the ledge.
fn find_ledge(world: &mut impl Blocks, feet: [f32; 3], dx: f32, dz: f32) -> Option<[f32; 3]> {
    let reach = HALF_WIDTH + 0.45;
    let px = feet[0] + dx * reach;
    let pz = feet[2] + dz * reach;
    let (cx, cz) = (px.floor() as i32, pz.floor() as i32);
    let lo = (feet[1] + MANTLE_MIN).ceil() as i32;
    let hi = (feet[1] + MANTLE_REACH).floor() as i32;
    for top in lo..=hi {
        if !solid_at(world, cx, top - 1, cz) || solid_at(world, cx, top, cz) {
            continue;
        }
        let y = top as f32;
        let to = [px, y + EPS, pz];
        let lift = [feet[0], y + EPS, feet[2]];
        if !touches(world, to, false) && !touches(world, lift, false) {
            return Some(to);
        }
        return None;
    }
    None
}

/// Move `v` toward `target` by at most `max_delta`.
fn approach(v: f32, target: f32, max_delta: f32) -> f32 {
    if v < target {
        (v + max_delta).min(target)
    } else {
        (v - max_delta).max(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Block;

    const DT: f32 = 1.0 / 60.0;
    const STONE: BlockId = Block::Stone as BlockId;

    /// A block grid made from a function of the cell position.
    struct Grid<F: Fn(i32, i32, i32) -> BlockId>(F);

    impl<F: Fn(i32, i32, i32) -> BlockId> Blocks for Grid<F> {
        fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
            (self.0)(x, y, z)
        }
    }

    /// Stone floor whose top is at y = 10 (cells with y < 10 are stone), air above.
    fn floor() -> Grid<impl Fn(i32, i32, i32) -> BlockId> {
        Grid(|_, y, _| if y < 10 { STONE } else { AIR })
    }

    fn run(p: &mut Player, w: &mut impl Blocks, input: Input, seconds: f32) {
        for _ in 0..(seconds / DT).round() as usize {
            p.step(w, input, DT);
        }
    }

    fn walk(x: f32, y: f32, z: f32) -> Player {
        Player::new([x, y, z])
    }

    fn forward(x: f32, z: f32) -> Input {
        Input {
            wish: [x, 0.0, z],
            ..Input::default()
        }
    }

    #[test]
    fn boost_makes_flight_much_faster() {
        let mut w = Grid(|_, _, _| AIR);
        let mut a = walk(0.5, 100.0, 0.5);
        a.toggle_fly();
        let mut b = walk(0.5, 100.0, 0.5);
        b.toggle_fly();
        run(&mut a, &mut w, forward(1.0, 0.0), 2.0);
        let boost = Input {
            boost: true,
            ..forward(1.0, 0.0)
        };
        run(&mut b, &mut w, boost, 2.0);
        let (da, db) = (a.feet[0] - 0.5, b.feet[0] - 0.5);
        assert!(db > da * 4.0, "plain {da}, boosted {db}");
    }

    /// Distance (blocks) and time (s) from letting go of the keys until the body is still, on the floor.
    fn stop_from(sprint: bool, crisp: bool) -> (f32, f32) {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        let held = Input {
            wish: [1.0, 0.0, 0.0],
            sprint,
            crisp_stop: crisp,
            ..Input::default()
        };
        run(&mut p, &mut w, held, 1.5);
        let x0 = p.feet[0];
        let free = Input {
            crisp_stop: crisp,
            ..Input::default()
        };
        let mut t = 0.0;
        while p.vel[0].abs() > 0.01 && t < 3.0 {
            p.step(&mut w, free, DT);
            t += DT;
        }
        (p.feet[0] - x0, t)
    }

    /// Prints speed over time for each stop, as CSV (run with --nocapture). Used for the before/after chart.
    #[test]
    fn measure_stops() {
        for (name, sprint, crisp) in [
            ("walk_old", false, false),
            ("walk_new", false, true),
            ("sprint_old", true, false),
            ("sprint_new", true, true),
        ] {
            let mut w = floor();
            let mut p = walk(0.5, 10.0, 0.5);
            let held = Input {
                wish: [1.0, 0.0, 0.0],
                sprint,
                crisp_stop: crisp,
                ..Input::default()
            };
            run(&mut p, &mut w, held, 1.5);
            let x0 = p.feet[0];
            let free = Input {
                crisp_stop: crisp,
                ..Input::default()
            };
            for i in 0..30 {
                println!(
                    "TRACE,{name},{:.4},{:.3},{:.3}",
                    i as f32 * DT,
                    p.feet[0] - x0,
                    p.vel[0]
                );
                p.step(&mut w, free, DT);
            }
        }
        // Slide and air, for the verdict.
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        let held = Input {
            wish: [1.0, 0.0, 0.0],
            sprint: true,
            ..Input::default()
        };
        run(&mut p, &mut w, held, 1.5);
        let x0 = p.feet[0];
        let slide = Input {
            crouch: true,
            ..held
        };
        p.step(&mut w, slide, DT);
        let mut t = 0.0;
        while p.sliding && t < 5.0 {
            p.step(
                &mut w,
                Input {
                    crouch: true,
                    ..Input::default()
                },
                DT,
            );
            t += DT;
        }
        println!(
            "SLIDE {:.2} blocks, {t:.2} s (then ground stop)",
            p.feet[0] - x0
        );
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, held, 1.5);
        p.step(&mut w, Input { jump: true, ..held }, DT);
        let x0 = p.feet[0];
        let mut t = 0.0;
        while !p.on_ground && t < 3.0 {
            p.step(&mut w, Input::default(), DT);
            t += DT;
        }
        println!(
            "AIR sprint-jump, keys released: {:.2} blocks, {t:.2} s airborne",
            p.feet[0] - x0
        );
    }

    #[test]
    fn measure_stops_summary() {
        for crisp in [false, true] {
            for sprint in [false, true] {
                let (d, t) = stop_from(sprint, crisp);
                println!("STOP crisp={crisp} sprint={sprint}: {d:.2} blocks, {t:.3} s");
            }
        }
    }

    #[test]
    fn a_crisp_stop_is_nearly_instant_on_the_ground() {
        let (d, t) = stop_from(true, true);
        assert!(d < 0.35 && t < 0.12, "sprint stop {d} blocks {t} s");
        let (d, t) = stop_from(false, true);
        assert!(d < 0.2 && t < 0.1, "walk stop {d} blocks {t} s");
        let (old, _) = stop_from(true, false);
        assert!(old > 0.5, "the old stop is the longer one: {old}");
    }

    /// Seconds from a standing jump to landing, and the peak height.
    fn jump_arc(snappy: bool) -> (f32, f32) {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        let inp = Input {
            snappy,
            ..Input::default()
        };
        run(&mut p, &mut w, inp, 0.2);
        let y0 = p.feet[1];
        p.step(&mut w, Input { jump: true, ..inp }, DT);
        let (mut t, mut peak) = (DT, 0.0f32);
        while !p.on_ground && t < 3.0 {
            p.step(&mut w, inp, DT);
            peak = peak.max(p.feet[1] - y0);
            t += DT;
        }
        (t, peak)
    }

    /// Seconds in the air from a jump until the sideways speed reaches 90% of a walk after the wish turns 90 degrees.
    fn air_turn(snappy: bool) -> f32 {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        let go = Input {
            wish: [1.0, 0.0, 0.0],
            snappy,
            ..Input::default()
        };
        run(&mut p, &mut w, go, 1.0);
        p.step(&mut w, Input { jump: true, ..go }, DT);
        let side = Input {
            wish: [0.0, 0.0, 1.0],
            snappy,
            ..Input::default()
        };
        let mut t = 0.0;
        while p.vel[2] < 0.9 * WALK_SPEED && !p.on_ground && t < 1.0 {
            p.step(&mut w, side, DT);
            t += DT;
        }
        t
    }

    /// Seconds to reach 90% of the swim-up speed from a sink, in deep water.
    fn swim_up_time(snappy: bool) -> f32 {
        let mut w = Grid(|_, _, _| WATER);
        let mut p = walk(0.5, 10.0, 0.5);
        let sink = Input {
            snappy,
            ..Input::default()
        };
        run(&mut p, &mut w, sink, 1.0);
        let up = Input {
            jump: true,
            snappy,
            ..sink
        };
        let mut t = 0.0;
        while p.vel[1] < 0.9 * SWIM_UP && t < 2.0 {
            p.step(&mut w, up, DT);
            t += DT;
        }
        t
    }

    /// Prints the feel numbers for the old and the snappy values (run with --nocapture).
    #[test]
    fn measure_feel() {
        for snappy in [false, true] {
            let (t, peak) = jump_arc(snappy);
            println!(
                "FEEL snappy={snappy}: jump peak {peak:.2} blocks, air time {t:.2} s, air turn {:.2} s, swim up {:.2} s",
                air_turn(snappy),
                swim_up_time(snappy)
            );
        }
    }

    #[test]
    fn the_snappy_feel_turns_and_swims_faster_with_the_same_jump() {
        let (t0, h0) = jump_arc(false);
        let (t1, h1) = jump_arc(true);
        assert!(
            (t0 - t1).abs() < 0.02 && (h0 - h1).abs() < 0.01,
            "jump {t0} {h0} vs {t1} {h1}"
        );
        assert!(air_turn(true) < air_turn(false) * 0.6);
        assert!(swim_up_time(true) < swim_up_time(false) * 0.6);
    }

    #[test]
    fn a_crisp_stop_keeps_air_momentum() {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        let held = Input {
            wish: [1.0, 0.0, 0.0],
            sprint: true,
            ..Input::default()
        };
        run(&mut p, &mut w, held, 1.0);
        p.step(&mut w, Input { jump: true, ..held }, DT);
        run(&mut p, &mut w, Input::default(), 0.2);
        assert!(!p.on_ground && p.vel[0] > 3.0, "air vx {}", p.vel[0]);
    }

    #[test]
    fn flight_builds_momentum_and_coasts_to_a_stop() {
        let mut w = Grid(|_, _, _| AIR);
        let mut p = walk(0.5, 100.0, 0.5);
        p.toggle_fly();
        run(&mut p, &mut w, forward(1.0, 0.0), 0.5);
        let early = p.vel[0];
        run(&mut p, &mut w, forward(1.0, 0.0), 3.0);
        let late = p.vel[0];
        assert!(late > early * 1.3, "early {early}, late {late}");
        // Let go: it keeps moving a moment, then stops.
        run(&mut p, &mut w, Input::default(), 0.1);
        assert!(p.vel[0] > late * 0.5, "coast {}", p.vel[0]);
        run(&mut p, &mut w, Input::default(), 4.0);
        assert!(p.vel[0].abs() < 0.05, "still {}", p.vel[0]);
    }

    #[test]
    fn top_speed_flight_is_level_and_steady_over_hills() {
        // Hills up to y = 60; fly level at y = 100 with sprint, boost and full momentum, on a ragged frame time,
        // across many chunks. Height must not drift or wobble, and forward progress must never stall or reverse.
        let mut w = Grid(|x, y, z| {
            let h = 40 + ((x as f32 * 0.05).sin() * 10.0 + (z as f32 * 0.07).cos() * 10.0) as i32;
            if y < h {
                STONE
            } else {
                AIR
            }
        });
        let mut p = walk(0.5, 100.0, 0.5);
        p.toggle_fly();
        let input = Input {
            wish: [1.0, 0.0, 0.3],
            sprint: true,
            boost: true,
            ..Input::default()
        };
        let mut last_x = p.feet[0];
        for i in 0..1200 {
            let dt = [1.0 / 30.0, 1.0 / 144.0, 1.0 / 60.0, 0.1][i % 4];
            p.step(&mut w, input, dt);
            assert!(
                (p.feet[1] - 100.0).abs() < 1e-4,
                "height {} at {i}",
                p.feet[1]
            );
            assert!(p.feet[0] > last_x, "stalled at {i}");
            last_x = p.feet[0];
        }
        assert!(p.feet[0] > 10_000.0, "only reached {}", p.feet[0]);
    }

    #[test]
    fn a_ladder_holds_the_body_and_climbs_on_jump() {
        // A ladder column at x = 0, z = 0, from the floor up to y = 40. Mark its id as a climb block.
        const LADDER_ID: BlockId = 9_001;
        // A ladder is a walk-through prop, as the game marks its model states (`model::register`).
        crate::block::mark_prop_block(LADDER_ID);
        crate::block::mark_climb_block(LADDER_ID);
        let mut w = Grid(|x, y, z| {
            if (x, z) == (0, 0) && (10..40).contains(&y) {
                LADDER_ID
            } else if y < 10 {
                STONE
            } else {
                AIR
            }
        });
        // Standing in the ladder column, falling: no gravity while on the ladder, so the body holds its height.
        let mut p = walk(0.5, 14.0, 0.5);
        run(&mut p, &mut w, Input::default(), 1.0);
        assert!((p.feet[1] - 14.0).abs() < 1e-3, "held at {}", p.feet[1]);
        // Holding jump climbs at CLIMB_SPEED.
        let up = Input {
            jump: true,
            ..Input::default()
        };
        run(&mut p, &mut w, up, 1.0);
        assert!(
            (p.feet[1] - (14.0 + CLIMB_SPEED)).abs() < 0.05,
            "climbed to {}",
            p.feet[1]
        );
        // Crouch descends.
        let down = Input {
            crouch: true,
            ..Input::default()
        };
        run(&mut p, &mut w, down, 1.0);
        assert!((p.feet[1] - 14.0).abs() < 0.05, "down to {}", p.feet[1]);
    }

    #[test]
    fn falls_and_lands_on_the_floor() {
        let mut w = floor();
        let mut p = walk(0.5, 20.0, 0.5);
        run(&mut p, &mut w, Input::default(), 3.0);
        assert!((p.feet[1] - 10.0).abs() < 1e-3, "feet at {}", p.feet[1]);
        assert!(p.on_ground);
        assert_eq!(p.vel[1], 0.0);
    }

    #[test]
    fn never_falls_below_the_world_floor() {
        // No blocks at all: the body still stops at the bottom of the build range (y = -512).
        let mut w = Grid(|_, _, _| AIR);
        let mut p = walk(0.5, -500.0, 0.5);
        run(&mut p, &mut w, Input::default(), 4.0);
        let floor = crate::BUILD_MIN_Y as f32;
        assert!((p.feet[1] - floor).abs() < 1e-3, "feet at {}", p.feet[1]);
        assert!(p.on_ground);
    }

    #[test]
    fn walking_stops_at_a_wall_face() {
        // Wall of stone at x = 5, standing on the floor.
        let mut w = Grid(|x, y, _| {
            if y < 10 || (x >= 5 && y < 13) {
                STONE
            } else {
                AIR
            }
        });
        let mut p = walk(2.5, 10.0, 0.5);
        run(&mut p, &mut w, forward(1.0, 0.0), 3.0);
        let face = p.feet[0] + HALF_WIDTH;
        assert!(
            face <= 5.0 + 1e-3,
            "body went through the wall: edge at {face}"
        );
        assert!(
            face > 4.99,
            "body stopped short of the wall: edge at {face}"
        );
        assert!((p.feet[1] - 10.0).abs() < 1e-3);
    }

    #[test]
    fn slides_along_a_wall() {
        // Wall at x = 5. Walking diagonally into it keeps the z progress.
        let mut w = Grid(|x, y, _| {
            if y < 10 || (x >= 5 && y < 13) {
                STONE
            } else {
                AIR
            }
        });
        let mut p = walk(2.5, 10.0, 0.5);
        run(&mut p, &mut w, forward(1.0, 1.0), 2.0);
        assert!(p.feet[0] + HALF_WIDTH <= 5.0 + 1e-3);
        assert!(
            p.feet[2] > 3.0,
            "did not slide along the wall: z = {}",
            p.feet[2]
        );
    }

    #[test]
    fn steps_up_a_one_block_ledge() {
        // Floor at 10 for x < 5, a block higher (floor at 11) from x = 5 on.
        let mut w = Grid(|x, y, _| {
            if y < 10 || (x >= 5 && y < 11) {
                STONE
            } else {
                AIR
            }
        });
        let mut p = walk(4.5, 10.0, 0.5);
        run(&mut p, &mut w, forward(1.0, 0.0), 2.0);
        assert!((p.feet[1] - 11.0).abs() < 1e-3, "feet at {}", p.feet[1]);
        assert!(
            p.feet[0] - HALF_WIDTH > 5.0,
            "did not get onto the ledge: x = {}",
            p.feet[0]
        );
        assert!(p.on_ground);
    }

    #[test]
    fn does_not_step_up_a_two_block_wall() {
        let mut w = Grid(|x, y, _| {
            if y < 10 || (x >= 5 && y < 12) {
                STONE
            } else {
                AIR
            }
        });
        let mut p = walk(4.5, 10.0, 0.5);
        run(&mut p, &mut w, forward(1.0, 0.0), 2.0);
        assert!(
            (p.feet[1] - 10.0).abs() < 1e-3,
            "climbed a wall: feet at {}",
            p.feet[1]
        );
        assert!(p.feet[0] + HALF_WIDTH <= 5.0 + 1e-3);
    }

    #[test]
    fn jump_reaches_about_a_block_and_a_quarter() {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, Input::default(), 0.5);
        assert!(p.on_ground);
        // Press jump for one step only. Holding it would hop again on every landing.
        let jump = Input {
            jump: true,
            ..Input::default()
        };
        p.step(&mut w, jump, DT);
        let mut top = p.feet[1];
        for _ in 0..120 {
            p.step(&mut w, Input::default(), DT);
            top = top.max(p.feet[1]);
        }
        let rise = top - 10.0;
        assert!((rise - JUMP_HEIGHT).abs() < 0.05, "jump rose {rise}");
        assert!(
            (p.feet[1] - 10.0).abs() < 1e-3,
            "did not land back: feet at {}",
            p.feet[1]
        );
    }

    #[test]
    fn a_ceiling_stops_the_jump() {
        // Stone ceiling at y = 12: the head (1.8 above the feet) can reach at most feet = 10.2.
        let mut w = Grid(|_, y, _| if y < 10 || y == 12 { STONE } else { AIR });
        let mut p = walk(0.5, 10.0, 0.5);
        let jump = Input {
            jump: true,
            ..Input::default()
        };
        let mut top = p.feet[1];
        for _ in 0..30 {
            p.step(&mut w, jump, DT);
            top = top.max(p.feet[1]);
        }
        assert!(
            top <= 12.0 - HEIGHT + 1e-3,
            "went through the ceiling: feet at {top}"
        );
    }

    #[test]
    fn water_sinks_slowly_and_swims_up_when_jump_is_held() {
        // Floor at 10, water from 10 up to 20 everywhere.
        let mut w = Grid(|_, y, _| {
            if y < 10 {
                STONE
            } else if y <= 20 {
                WATER
            } else {
                AIR
            }
        });
        let mut p = walk(0.5, 14.0, 0.5);
        p.step(&mut w, Input::default(), DT);
        assert!(p.in_water);
        run(&mut p, &mut w, Input::default(), 1.0);
        let sank = 14.0 - p.feet[1];
        assert!(sank > 0.5 && sank < 1.2, "sank {sank} blocks in a second");
        assert!(p.in_water);

        let up = Input {
            jump: true,
            ..Input::default()
        };
        let before = p.feet[1];
        run(&mut p, &mut w, up, 1.0);
        let rose = p.feet[1] - before;
        assert!(
            rose > 1.5,
            "swimming up gave only {rose} blocks in a second"
        );
    }

    #[test]
    fn leaving_the_water_brings_gravity_back() {
        // Water only up to y = 11, air above. A body above it falls and is not in water.
        let mut w = Grid(|_, y, _| {
            if y < 10 {
                STONE
            } else if y <= 11 {
                WATER
            } else {
                AIR
            }
        });
        let mut p = walk(0.5, 13.0, 0.5);
        run(&mut p, &mut w, Input::default(), 0.1);
        assert!(!p.in_water);
        assert!(p.vel[1] < 0.0, "not falling out of the air");
    }

    #[test]
    fn fly_mode_with_noclip_ignores_gravity_and_blocks() {
        let mut w = Grid(|_, _, _| STONE);
        let mut p = walk(0.5, 20.0, 0.5);
        p.toggle_fly();
        p.noclip = true;
        let up = Input {
            wish: [0.0, 1.0, 0.0],
            ..Input::default()
        };
        run(&mut p, &mut w, up, 1.0);
        // Speed eases in and builds with momentum, so a second covers roughly one to 1.4 seconds' cruise.
        let rose = p.feet[1] - 20.0;
        assert!(
            rose > FLY_SPEED * 0.6 && rose < FLY_SPEED * 1.6,
            "rose {rose}"
        );
        p.toggle_fly();
        assert!(!p.fly);
        assert_eq!(p.vel, [0.0; 3]);
    }

    #[test]
    fn a_body_stuck_in_rock_is_lifted_out() {
        // Feet inside stone at y = 5, which is the top of a solid block column.
        let mut w = Grid(|_, y, _| if y < 7 { STONE } else { AIR });
        let mut p = walk(0.5, 5.0, 0.5);
        p.step(&mut w, Input::default(), DT);
        assert!(
            p.feet[1] >= 7.0 - 1e-3,
            "still inside rock: feet at {}",
            p.feet[1]
        );
    }

    #[test]
    fn the_same_inputs_give_the_same_result() {
        let mut a = floor();
        let mut b = floor();
        let mut pa = walk(0.5, 20.0, 0.5);
        let mut pb = walk(0.5, 20.0, 0.5);
        let input = forward(0.6, 0.8);
        run(&mut pa, &mut a, input, 2.0);
        run(&mut pb, &mut b, input, 2.0);
        assert_eq!(pa, pb);
    }

    #[test]
    fn a_long_frame_does_not_fall_through_a_floor() {
        // A 1.5 s frame is split into substeps. The fall from 30 takes about 1.1 s, so it lands inside
        // that frame, and it must stop on the floor rather than go through it.
        let mut w = floor();
        let mut p = walk(0.5, 30.0, 0.5);
        p.step(&mut w, Input::default(), 1.5);
        assert!(
            (p.feet[1] - 10.0).abs() < 1e-3,
            "fell through: feet at {}",
            p.feet[1]
        );
    }

    #[test]
    fn eye_sits_above_the_feet() {
        let p = walk(1.0, 10.0, 2.0);
        assert_eq!(p.eye(), [1.0, 10.0 + EYE_HEIGHT, 2.0]);
    }

    #[test]
    fn walks_out_of_the_water_up_onto_a_shore_one_block_high() {
        // Sea floor at y = 9 (top 10). Water in cells y = 10 for x < 5. Shore land at x >= 5 with its top at 11,
        // so the water surface is at 11 too and the shore is flush with it. The body starts in the water.
        let mut w = Grid(|x, y, _| {
            if y <= 9 || (x >= 5 && y <= 10) {
                STONE
            } else if y == 10 {
                WATER
            } else {
                AIR
            }
        });
        let mut p = walk(3.5, 10.0, 0.5);
        run(&mut p, &mut w, forward(1.0, 0.0), 3.0);
        assert!(
            p.feet[0] - HALF_WIDTH > 5.0,
            "stuck at the water's edge: x = {}",
            p.feet[0]
        );
        assert!(
            (p.feet[1] - 11.0).abs() < 1e-3,
            "not on the shore: feet at {}",
            p.feet[1]
        );
        assert!(!p.in_water);
    }

    #[test]
    fn a_thin_floor_stops_a_fall_from_a_long_drop() {
        // One block of floor (y = 9 only), nothing under it. From 60 blocks up the body lands at about 45
        // blocks per second. It must still stop on the top face, not pass through.
        let mut w = Grid(|_, y, _| if y == 9 { STONE } else { AIR });
        let mut p = walk(0.5, 60.0, 0.5);
        run(&mut p, &mut w, Input::default(), 3.0);
        assert!(
            (p.feet[1] - 10.0).abs() < 1e-3,
            "fell through the thin floor: feet at {}",
            p.feet[1]
        );
        assert!(p.on_ground);
    }

    #[test]
    fn gravity_step_matches_plain_gravity_when_rising_or_still() {
        // Rising and still bodies feel the same pull as before: a plain subtraction per step.
        for vy in [0.0_f32, 4.0, 9.0] {
            let got = gravity_step(vy, DT);
            assert!(
                (got - (vy - GRAVITY * DT)).abs() < 1e-6,
                "vy {vy}: got {got}"
            );
        }
    }

    #[test]
    fn falling_speed_levels_off_below_max_fall_without_a_hard_cap() {
        // Speed up from rest over a long fall. It must never pass MAX_FALL, must keep rising, and the speed
        // gained each step must shrink smoothly as it nears the cap. A hard cap would instead jump from a
        // steady gain straight to zero gain.
        let mut v = 0.0_f32;
        let mut last_gain = f32::MAX;
        for _ in 0..(12.0 / DT) as usize {
            let next = -gravity_step(-v, DT);
            let gain = next - v;
            assert!(next <= MAX_FALL, "passed the cap: {next}");
            assert!(gain >= 0.0, "fall slowed down: {gain}");
            assert!(
                gain <= last_gain + 1e-4,
                "gain grew again at speed {next}: {gain} after {last_gain}"
            );
            last_gain = gain;
            v = next;
        }
        assert!(
            v > 0.99 * MAX_FALL,
            "did not level off near {MAX_FALL}: {v}"
        );
        // Gain just before the cap is small but not zero, so the fall is still speeding up there.
        assert!(gravity_step(-0.95 * MAX_FALL, DT) < -0.95 * MAX_FALL);
    }

    #[test]
    fn standing_still_stays_grounded_over_any_frame_length() {
        // Frames are split into 1/60 s steps with a short remainder. A remainder far smaller than one float step
        // at y = 10 used to leave the body airborne while it stood on the floor, which the character showed as
        // its falling pose. It must stay grounded at every frame length.
        let mut w = floor();
        let mut p = walk(0.5, 12.0, 0.5);
        run(&mut p, &mut w, Input::default(), 2.0);
        assert!(p.on_ground);
        for frame in [0.1, DT + 1e-7, 0.123_456, 1e-6, 1e-9] {
            for _ in 0..50 {
                p.step(&mut w, Input::default(), frame);
                assert!(p.on_ground, "lost the ground at frame {frame}");
                assert!(
                    (p.feet[1] - 10.0).abs() < 1e-4,
                    "sank or rose at frame {frame}: {}",
                    p.feet[1]
                );
            }
        }
    }

    #[test]
    fn a_fast_fall_lands_exactly_on_the_surface() {
        // Thin floor (stone at y = 9, top at 10), dropped from 240 blocks: the body reaches about 59 blocks
        // per second before it lands. It must stop exactly on the top face at any sub-block offset and at
        // both a fixed step and a long frame, never inside the floor or above it.
        for frame in [DT, 0.1] {
            for offset in [0.0_f32, 0.13, 0.5, 0.97] {
                let mut w = Grid(|_, y, _| if y == 9 { STONE } else { AIR });
                let mut p = walk(0.5, 240.0 + offset, 0.5);
                let mut top_speed = 0.0_f32;
                let mut frames = 0;
                while !p.on_ground && frames < (30.0 / frame) as usize {
                    p.step(&mut w, Input::default(), frame);
                    top_speed = top_speed.max(-p.vel[1]);
                    frames += 1;
                }
                let ctx = format!("frame {frame}, offset {offset}");
                assert!(p.on_ground, "never landed ({ctx}): feet at {}", p.feet[1]);
                assert!(
                    (p.feet[1] - 10.0).abs() < 1e-4,
                    "not on the surface ({ctx}): feet at {}",
                    p.feet[1]
                );
                assert_eq!(p.vel[1], 0.0, "still moving down on landing ({ctx})");
                assert!(
                    top_speed > 0.9 * MAX_FALL,
                    "never got close to full speed ({ctx}): {top_speed}"
                );
            }
        }
    }

    #[test]
    fn a_body_over_an_edge_stays_up_until_it_is_clear_of_the_block() {
        // Platform top at 10 for x < 5, nothing past it.
        let mut w = Grid(|x, y, _| if y < 10 && x < 5 { STONE } else { AIR });
        // Centre at 4.8: the body's left part still covers block x = 4, so it holds.
        let mut on_edge = walk(4.8, 10.0, 0.5);
        run(&mut on_edge, &mut w, Input::default(), 0.5);
        assert!(
            (on_edge.feet[1] - 10.0).abs() < 1e-3,
            "fell off while still over the block"
        );
        assert!(on_edge.on_ground);
        // Centre at 5.4: the body's left face is at 5.1, past the block, so it falls.
        let mut past = walk(5.4, 10.0, 0.5);
        run(&mut past, &mut w, Input::default(), 0.5);
        assert!(
            past.feet[1] < 9.5,
            "stood on nothing: feet at {}",
            past.feet[1]
        );
    }

    #[test]
    fn a_wall_on_a_chunk_border_stops_the_body_on_both_sides() {
        // Real World, chunks are 32 blocks wide, so x = 32 is a chunk border. Build a floor and a wall there,
        // high up (y = 249) where the generated terrain is out of the way.
        let mut world = crate::world::World::new(7, 256 << 20, None);
        for x in 20..=44 {
            for z in -2..=2 {
                world.set_block(x, 249, z, STONE);
                for y in 250..=254 {
                    world.set_block(x, y, z, AIR);
                }
            }
        }
        for y in 250..=251 {
            world.set_block(32, y, 0, STONE);
            world.set_block(32, y, -1, STONE);
        }
        let mut p = walk(30.5, 250.0, -0.5);
        run(&mut p, &mut world, forward(1.0, 0.0), 2.0);
        assert!(
            p.feet[0] + HALF_WIDTH <= 32.0 + 1e-3,
            "went through the chunk-border wall: x = {}",
            p.feet[0]
        );
        assert!(
            p.feet[0] + HALF_WIDTH > 31.9,
            "stopped short: x = {}",
            p.feet[0]
        );
        assert!((p.feet[1] - 250.0).abs() < 1e-3);
    }

    fn held(jump: bool, x: f32) -> Input {
        Input {
            wish: [x, 0.0, 0.0],
            jump,
            ..Input::default()
        }
    }

    #[test]
    fn a_second_press_in_the_air_jumps_again_once() {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, Input::default(), 0.3);
        p.step(&mut w, held(true, 0.0), DT);
        assert!(p.events & EV_JUMP != 0);
        run(&mut p, &mut w, Input::default(), 0.25);
        let mut top = p.feet[1];
        p.step(&mut w, held(true, 0.0), DT);
        assert!(p.events & EV_AIR_JUMP != 0, "no air jump");
        // A third press does nothing until the body lands.
        p.step(&mut w, Input::default(), DT);
        p.step(&mut w, held(true, 0.0), DT);
        assert!(p.events & EV_AIR_JUMP == 0);
        for _ in 0..120 {
            p.step(&mut w, Input::default(), DT);
            top = top.max(p.feet[1]);
        }
        assert!(
            top - 10.0 > JUMP_HEIGHT + 0.5,
            "double jump peaked at {}",
            top - 10.0
        );
        assert!(p.on_ground && p.events & EV_LAND == 0 || p.on_ground);
    }

    #[test]
    fn sprinting_drains_stamina_until_exhausted_then_it_refills() {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, Input::default(), 0.2);
        let sprint = Input {
            wish: [1.0, 0.0, 0.0],
            sprint: true,
            ..Input::default()
        };
        run(&mut p, &mut w, sprint, 1.0);
        assert!(p.stamina < 0.9 && p.stamina > 0.7, "stamina {}", p.stamina);
        assert!((p.ground_speed() - SPRINT_SPEED).abs() < 0.1);
        run(&mut p, &mut w, sprint, 6.0);
        assert!(p.exhausted);
        assert!(
            (p.ground_speed() - WALK_SPEED).abs() < 0.1,
            "still sprinting while exhausted"
        );
        run(&mut p, &mut w, Input::default(), 4.0);
        assert!(!p.exhausted && p.stamina > 0.9);
    }

    #[test]
    fn the_speed_multiplier_scales_walking() {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        let fast = Input {
            wish: [1.0, 0.0, 0.0],
            speed: 1.5,
            ..Input::default()
        };
        run(&mut p, &mut w, fast, 1.0);
        assert!((p.ground_speed() - WALK_SPEED * 1.5).abs() < 0.1);
    }

    #[test]
    fn crouching_at_a_run_slides_faster_then_slows_to_a_stop() {
        let mut w = floor();
        let mut p = walk(0.5, 10.0, 0.5);
        let sprint = Input {
            wish: [1.0, 0.0, 0.0],
            sprint: true,
            ..Input::default()
        };
        run(&mut p, &mut w, sprint, 0.6);
        let slide = Input {
            crouch: true,
            ..sprint
        };
        p.step(&mut w, slide, DT);
        assert!(p.sliding && p.events & EV_SLIDE_START != 0);
        assert!(p.ground_speed() > SPRINT_SPEED * 1.2);
        run(&mut p, &mut w, slide, 2.0);
        assert!(!p.sliding, "the slide never ended");
        // A walk does not: crouching at walking speed only crouches.
        let mut q = walk(0.5, 10.0, 0.5);
        run(&mut q, &mut w, forward(1.0, 0.0), 0.6);
        q.step(
            &mut w,
            Input {
                crouch: true,
                ..forward(1.0, 0.0)
            },
            DT,
        );
        assert!(!q.sliding && q.crouching);
        // Standing still, crouch is a slow low walk instead.
        let mut r = walk(0.5, 10.0, 0.5);
        run(&mut r, &mut w, Input::default(), 0.3);
        let crouch = Input {
            crouch: true,
            ..Input::default()
        };
        r.step(&mut w, crouch, DT);
        assert!(!r.sliding && r.crouching);
        let creep = Input {
            crouch: true,
            ..forward(1.0, 0.0)
        };
        run(&mut r, &mut w, creep, 1.0);
        assert!((r.ground_speed() - WALK_SPEED * CROUCH_FACTOR).abs() < 0.1);
    }

    #[test]
    fn holding_jump_into_a_two_block_wall_mantles_onto_it() {
        // Floor top at 10; a wall from x = 2 whose top is at 12.
        let mut w = Grid(|x, y, _| {
            if y < 10 || (x >= 2 && y < 12) {
                STONE
            } else {
                AIR
            }
        });
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, Input::default(), 0.2);
        let mut mantled = false;
        for _ in 0..120 {
            p.step(&mut w, held(true, 1.0), DT);
            mantled |= p.events & EV_MANTLE != 0;
        }
        assert!(mantled, "no mantle");
        assert!(
            p.feet[1] >= 12.0 - 1e-3 && p.feet[0] > 2.0,
            "feet at {:?}",
            p.feet
        );
        // Without jump held the same walk stops at the wall.
        let mut q = walk(0.5, 10.0, 0.5);
        run(&mut q, &mut w, forward(1.0, 0.0), 2.0);
        assert!(q.feet[1] < 10.5 && q.feet[0] < 2.0);
    }

    #[test]
    fn a_wall_too_tall_is_not_mantled() {
        let mut w = Grid(|x, y, _| {
            if y < 10 || (x >= 2 && y < 14) {
                STONE
            } else {
                AIR
            }
        });
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, held(true, 1.0), 2.0);
        assert!(p.feet[0] < 2.0);
    }

    #[test]
    fn a_jump_just_after_walking_off_an_edge_still_works() {
        // Floor top at 10 for x < 1, nothing beyond (the world floor at 0).
        let mut w = Grid(|x, y, _| if y < 10 && x < 1 { STONE } else { AIR });
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, Input::default(), 0.2);
        let mut left_at = None;
        for i in 0..60 {
            p.step(&mut w, forward(1.0, 0.0), DT);
            if !p.on_ground {
                left_at = Some(i);
                break;
            }
        }
        assert!(left_at.is_some());
        p.step(&mut w, forward(1.0, 0.0), DT);
        p.step(&mut w, held(true, 1.0), DT);
        assert!(p.events & EV_JUMP != 0, "coyote jump refused");
    }

    #[test]
    fn flying_collides_with_blocks() {
        // A ceiling whose underside is at y = 15 over a floor at 10.
        let mut w = Grid(|_, y, _| if !(10..15).contains(&y) { STONE } else { AIR });
        let mut p = walk(0.5, 10.0, 0.5);
        p.toggle_fly();
        let up = Input {
            wish: [0.0, 1.0, 0.0],
            ..Input::default()
        };
        run(&mut p, &mut w, up, 1.0);
        assert!(
            p.feet[1] + HEIGHT <= 15.0 + 1e-3,
            "head in the ceiling: feet {}",
            p.feet[1]
        );
    }

    #[test]
    fn wading_is_not_submersion_but_the_eye_under_the_surface_is() {
        use crate::block::{flow_block, Block};
        // Floor at y <= 9 (top 10). A flow of amount 4 (surface 10.5) in the cell y = 10 under the body, and the
        // eye at height 10.2 (in the cell y = 10, below its surface 10.5): submerged.
        let water = flow_block(4).unwrap();
        let grid = |eye_water: BlockId| {
            move |x: i32, y: i32, _z: i32| {
                if y < 0 || y <= 9 {
                    Block::Stone as BlockId
                } else if y == 10 && x == 0 {
                    water
                } else if y == 11 && x == 0 {
                    eye_water
                } else {
                    AIR
                }
            }
        };
        // Wading: feet at y = 10.0 in the flow, the eye at 11.62 in air (cell y = 11 is air).
        let mut p = Player::new([0.5, 10.0, 0.5]);
        p.step(&mut Grid(grid(AIR)), Input::default(), 0.01);
        assert!(p.in_water);
        assert!(!p.submerged, "eye in air must not be submerged");
        assert_eq!(
            p.water_top, 10.5,
            "a wading body reads the flow's surface over its feet"
        );
        // Deep: a source fills the eye's cell, eye at 11.62 is below its top at 12.
        let mut q = Player::new([0.5, 10.0, 0.5]);
        q.step(
            &mut Grid(grid(Block::Water as BlockId)),
            Input::default(),
            0.01,
        );
        assert!(q.submerged);
        assert_eq!(
            q.water_top, 12.0,
            "the eye reads the surface of the source cell above it"
        );
    }
    // Block ids for the collision-box tests. The marks are global, so these ids are the ones nothing else uses.
    const SLAB_LOW: BlockId = 250;
    const SLAB_HIGH: BlockId = 251;
    const FENCE: BlockId = 252;

    fn mark_shapes() {
        crate::block::mark_slab_block(SLAB_LOW, STONE, crate::block::SlabHalf::Bottom);
        crate::block::mark_slab_block(SLAB_HIGH, STONE, crate::block::SlabHalf::Top);
        crate::block::mark_prop_block(FENCE);
        crate::block::mark_collider(FENCE, [0.2, 0.0, 0.2, 0.8, 1.5, 0.8]);
    }

    const SOFT_DOOR: BlockId = 253;

    #[test]
    fn a_soft_collider_blocks_a_body_outside_but_lets_one_inside_walk_out() {
        crate::block::mark_collider(SOFT_DOOR, [0.0, 0.0, 0.0, 1.0, 1.0, 0.25]);
        crate::block::mark_soft_collider(SOFT_DOOR);
        let mut w = Grid(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 10 => STONE,
            (0, 10..=11, 0) => SOFT_DOOR,
            _ => AIR,
        });
        // Outside, walking into it: stopped.
        let mut p = walk(0.5, 10.0, -1.0);
        run(&mut p, &mut w, forward(0.0, 1.0), 1.5);
        assert!(p.feet[2] < 0.0, "stopped at the door, z {}", p.feet[2]);
        // Inside it when it shut: walks straight out the far side, and it is solid again behind them.
        let mut q = walk(0.5, 10.0, 0.1);
        run(&mut q, &mut w, forward(0.0, 1.0), 1.5);
        assert!(q.feet[2] > 1.0, "walked out, z {}", q.feet[2]);
        run(&mut q, &mut w, forward(0.0, -1.0), 1.5);
        assert!(q.feet[2] > 0.25, "blocked coming back, z {}", q.feet[2]);
    }

    #[test]
    fn a_body_lands_on_the_top_of_a_bottom_slab_half_a_block_up() {
        mark_shapes();
        let mut w = Grid(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 10 => STONE,
            (0, 10, 0) => SLAB_LOW,
            _ => AIR,
        });
        let mut p = walk(0.5, 14.0, 0.5);
        run(&mut p, &mut w, Input::default(), 2.0);
        assert!((p.feet[1] - 10.5).abs() < 1e-3, "feet at {}", p.feet[1]);
        assert!(p.on_ground);
    }

    #[test]
    fn a_top_slab_leaves_a_half_block_gap_under_it_and_stops_the_head() {
        mark_shapes();
        let mut w = Grid(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 10 => STONE,
            (0, 10, 0) => SLAB_HIGH,
            _ => AIR,
        });
        // Falling onto it lands on its top, a whole block up.
        let mut p = walk(0.5, 14.0, 0.5);
        run(&mut p, &mut w, Input::default(), 2.0);
        assert!((p.feet[1] - 11.0).abs() < 1e-3, "feet at {}", p.feet[1]);
        // Standing beside it, the body fits under a slab two cells up (feet 10, head 11.8, slab from 12.5 up).
        let mut w2 = Grid(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 10 => STONE,
            (0, 12, 0) => SLAB_HIGH,
            _ => AIR,
        });
        let mut p2 = walk(0.5, 10.0, 0.5);
        run(&mut p2, &mut w2, Input::default(), 0.5);
        assert!((p2.feet[1] - 10.0).abs() < 1e-3);
    }

    #[test]
    fn walking_up_a_row_of_slabs_steps_up_half_a_block_each_way() {
        mark_shapes();
        // A path of bottom slabs along +x from x = 3, on the stone floor.
        let mut w = Grid(|x, y, _| match (x, y) {
            (_, y) if y < 10 => STONE,
            (x, 10) if x >= 3 => SLAB_LOW,
            _ => AIR,
        });
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, forward(1.0, 0.0), 2.0);
        assert!(p.feet[0] > 4.0, "x {}", p.feet[0]);
        assert!((p.feet[1] - 10.5).abs() < 1e-3, "feet at {}", p.feet[1]);
        // And back down off the end of the path.
        run(&mut p, &mut w, forward(-1.0, 0.0), 2.0);
        assert!((p.feet[1] - 10.0).abs() < 1e-3, "feet at {}", p.feet[1]);
    }

    #[test]
    fn a_fence_stops_the_body_and_cannot_be_jumped() {
        mark_shapes();
        let mut w = Grid(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 10 => STONE,
            (3, 10, 0) => FENCE,
            _ => AIR,
        });
        let mut p = walk(0.5, 10.0, 0.5);
        run(&mut p, &mut w, forward(1.0, 0.0), 2.0);
        // The fence box starts at x = 3.2; the body is 0.3 either side of its centre.
        assert!(
            p.feet[0] < 3.2 - HALF_WIDTH + 1e-3,
            "walked into the fence: x {}",
            p.feet[0]
        );
        // Jumping while walking at it does not clear it (the box is 1.5 tall, the jump 1.25).
        let jump = Input {
            wish: [1.0, 0.0, 0.0],
            jump: true,
            ..Input::default()
        };
        run(&mut p, &mut w, jump, 1.5);
        assert!(
            p.feet[0] < 3.2 - HALF_WIDTH + 1e-3,
            "jumped the fence: x {}",
            p.feet[0]
        );
    }

    #[test]
    fn two_fences_side_by_side_leave_no_gap_for_the_body() {
        mark_shapes();
        let mut w = Grid(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 10 => STONE,
            (3, 10, 0) | (3, 10, 1) => FENCE,
            _ => AIR,
        });
        let mut p = walk(0.5, 10.0, 1.0);
        run(&mut p, &mut w, forward(1.0, 0.0), 2.0);
        assert!(
            p.feet[0] < 3.0,
            "slipped between the posts: x {}",
            p.feet[0]
        );
    }

    #[test]
    fn the_body_walks_past_a_fence_one_cell_over() {
        mark_shapes();
        let mut w = Grid(|x, y, z| match (x, y, z) {
            (_, y, _) if y < 10 => STONE,
            (3, 10, 0) => FENCE,
            _ => AIR,
        });
        let mut p = walk(0.5, 10.0, 2.5);
        run(&mut p, &mut w, forward(1.0, 0.0), 2.0);
        assert!(p.feet[0] > 6.0, "x {}", p.feet[0]);
    }
}
