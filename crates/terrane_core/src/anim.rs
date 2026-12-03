//! Procedural animation for a two-legged figure built from fine-voxel parts. Nothing is keyframed: every pose
//! is worked out each frame from how the body moves (speed, falling, sliding, mantling), so the same code animates
//! any figure that has the seven joints below. Generic engine code: what a figure looks like is the game's data.
//!
//! - `Rig`: the parts of a figure, each a set of fine voxels hung from one joint.
//! - `Motion`: what the body did this frame (read off `player::Player`).
//! - `Animator`: the state carried between frames (stride phase, facing, springs). `update` gives a `Pose`.
//! - `Pose`: an angle per joint plus whole-body offsets. The renderer turns it into matrices.
//!
//! Model space: +y up, +z forward, +x to the figure's left. One unit is one fine voxel (a tenth of a block),
//! and the feet stand on y = 0 at x = z = 0.

use std::f32::consts::{PI, TAU};

/// The joints, as indices into `Pose::joints`. Torso hangs from the hips; head and arms from the torso; legs
/// from the hips.
pub const HIPS: usize = 0;
pub const TORSO: usize = 1;
pub const HEAD: usize = 2;
pub const ARM_L: usize = 3;
pub const ARM_R: usize = 4;
pub const LEG_L: usize = 5;
pub const LEG_R: usize = 6;
pub const JOINTS: usize = 7;

/// The joint each joint hangs from. The hips hang from the body's root.
pub const PARENT: [Option<usize>; JOINTS] = [
    None,
    Some(HIPS),
    Some(TORSO),
    Some(TORSO),
    Some(TORSO),
    Some(HIPS),
    Some(HIPS),
];

/// One fine voxel of a part, in model units relative to the figure's feet (not to the joint).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub p: [i16; 3],
    pub rgb: [u8; 3],
}

/// A part: its voxels and the joint it turns around.
#[derive(Clone, Debug, Default)]
pub struct Part {
    pub joint: usize,
    pub cells: Vec<Cell>,
}

/// A figure: its parts, where each joint's pivot sits (model units), and the eye height used by the camera.
#[derive(Clone, Debug)]
pub struct Rig {
    pub parts: Vec<Part>,
    pub pivots: [[f32; 3]; JOINTS],
    /// Blocks per model unit (0.1 for tenth-block voxels).
    pub scale: f32,
}

impl Rig {
    /// Height of the tallest voxel above the feet, in blocks.
    pub fn height(&self) -> f32 {
        let top = self
            .parts
            .iter()
            .flat_map(|p| p.cells.iter())
            .map(|c| c.p[1] + 1)
            .max()
            .unwrap_or(0);
        top as f32 * self.scale
    }
}

/// A joint's turn, in radians. `swing` turns forward (a leg or arm reaching ahead is positive), `spread` turns
/// out to the side (away from the body's middle for both left and right), `twist` turns around the vertical.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Joint {
    pub swing: f32,
    pub spread: f32,
    pub twist: f32,
}

/// One frame's pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub joints: [Joint; JOINTS],
    /// The way the figure faces, as a yaw: it looks along (cos facing, 0, sin facing).
    pub facing: f32,
    /// Whole-body offsets: lift up (blocks), lean forward (radians, around the feet), bank to the left (radians),
    /// and a forward roll for flips (radians, around the middle of the body).
    pub lift: f32,
    pub lean: f32,
    pub bank: f32,
    pub roll: f32,
    /// Vertical stretch: below 1 squashes (landing), above 1 stretches (take-off). Width scales the other way.
    pub squash: f32,
    /// A foot touched the ground this frame (for footstep dust and sounds).
    pub footstep: bool,
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            joints: [Joint::default(); JOINTS],
            facing: 0.0,
            lift: 0.0,
            lean: 0.0,
            bank: 0.0,
            roll: 0.0,
            squash: 1.0,
            footstep: false,
        }
    }
}

/// What the body did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// Velocity in blocks per second.
    pub vel: [f32; 3],
    pub on_ground: bool,
    pub in_water: bool,
    pub sprinting: bool,
    pub sliding: bool,
    /// Mantle progress 0..1 while pulling up onto a ledge.
    pub mantle: Option<f32>,
    /// An air jump started this frame.
    pub air_jump: bool,
    /// The body took off from the ground this frame.
    pub jump: bool,
    /// The body landed this frame, at this downward speed (blocks per second).
    pub landed: Option<f32>,
    /// The way the player wants to face when standing still (the camera's yaw), used only when not moving.
    pub look_yaw: f32,
    /// The speed a full run means, for scaling the gait (blocks per second).
    pub run_speed: f32,
}

/// Length of one step in blocks at a walk, and at a run.
const STRIDE_WALK: f32 = 0.85;
const STRIDE_RUN: f32 = 1.35;
/// How fast the figure turns to face where it moves, radians per second at most.
const TURN_RATE: f32 = 13.0;
/// Seconds an air-jump flip takes.
const FLIP_TIME: f32 = 0.42;

/// A damped spring toward `target`. Returns the new value; `v` is its velocity.
fn spring(x: f32, v: &mut f32, target: f32, stiffness: f32, damping: f32, dt: f32) -> f32 {
    let a = stiffness * (target - x) - damping * *v;
    *v += a * dt;
    x + *v * dt
}

/// Move `a` toward `b` by the exponential smoothing rate `rate` per second.
fn ease(a: f32, b: f32, rate: f32, dt: f32) -> f32 {
    a + (b - a) * (1.0 - (-rate * dt).exp())
}

/// The shortest signed angle from `a` to `b`.
fn angle_to(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}

/// State carried between frames.
#[derive(Clone, Copy, Debug, Default)]
pub struct Animator {
    /// Stride phase in radians: one full turn is two steps.
    pub phase: f32,
    pub facing: f32,
    time: f32,
    turn_vel: f32,
    gait: f32,
    air: f32,
    slide: f32,
    swim: f32,
    lean: f32,
    bank: f32,
    squash: f32,
    squash_v: f32,
    flip: f32,
    flipping: bool,
}

impl Animator {
    pub fn new(facing: f32) -> Self {
        Animator {
            facing,
            squash: 1.0,
            ..Default::default()
        }
    }

    /// Advance by `dt` seconds and give this frame's pose.
    pub fn update(&mut self, m: &Motion, dt: f32) -> Pose {
        let dt = dt.clamp(0.0, 0.1);
        self.time += dt;
        let speed = (m.vel[0] * m.vel[0] + m.vel[2] * m.vel[2]).sqrt();
        let run = m.run_speed.max(0.1);

        // Facing: toward the move, or the camera's way when standing still.
        let want = if speed > 0.4 {
            m.vel[2].atan2(m.vel[0])
        } else if m.mantle.is_some() {
            self.facing
        } else {
            m.look_yaw
        };
        let rate = if speed > 0.4 { TURN_RATE } else { 6.0 };
        let diff = angle_to(self.facing, want);
        let turn = diff.clamp(-rate * dt, rate * dt);
        self.facing += turn;
        self.turn_vel = ease(
            self.turn_vel,
            if dt > 0.0 { turn / dt } else { 0.0 },
            10.0,
            dt,
        );

        // Blends: how much of each movement shows, eased so changes never pop.
        let grounded = m.on_ground && !m.in_water;
        self.gait = ease(
            self.gait,
            if grounded {
                (speed / run).min(1.4)
            } else {
                0.0
            },
            10.0,
            dt,
        );
        self.air = ease(
            self.air,
            if !m.on_ground && !m.in_water && m.mantle.is_none() {
                1.0
            } else {
                0.0
            },
            14.0,
            dt,
        );
        self.slide = ease(self.slide, if m.sliding { 1.0 } else { 0.0 }, 16.0, dt);
        self.swim = ease(self.swim, if m.in_water { 1.0 } else { 0.0 }, 5.0, dt);

        // Stride: the phase advances with distance, so feet do not skate whatever the speed.
        let stride = STRIDE_WALK + (STRIDE_RUN - STRIDE_WALK) * (speed / run).clamp(0.0, 1.0);
        let before = self.phase;
        if grounded && !m.sliding {
            self.phase += speed * dt / stride * PI;
        }
        let footstep = speed > 0.5 && (before / PI).floor() != (self.phase / PI).floor();

        // Squash and stretch: a landing squashes by how hard it was; a take-off stretches.
        if let Some(fall) = m.landed {
            self.squash_v -= (fall * 0.22).min(5.0);
        }
        if m.jump || m.air_jump {
            self.squash_v += 1.6;
        }
        self.squash =
            spring(self.squash, &mut self.squash_v, 1.0, 180.0, 11.0, dt).clamp(0.6, 1.35);

        // Air jump: a forward flip.
        if m.air_jump {
            self.flipping = true;
            self.flip = 0.0;
        }
        let mut roll = 0.0;
        if self.flipping {
            self.flip += dt / FLIP_TIME;
            if self.flip >= 1.0 || m.on_ground {
                self.flipping = false;
            } else {
                let t = self.flip;
                roll = TAU * (t * t * (3.0 - 2.0 * t));
            }
        }

        // Lean into speed and acceleration, bank into turns.
        let lean_target = 0.05 * self.gait
            + if m.sprinting { 0.12 } else { 0.0 }
            + self.swim * 1.1 * (speed / 2.0).min(1.0);
        self.lean = ease(self.lean, lean_target, 8.0, dt);
        let bank_target = (-self.turn_vel * speed * 0.02).clamp(-0.35, 0.35);
        self.bank = ease(self.bank, bank_target, 8.0, dt);

        let mut j = [Joint::default(); JOINTS];
        let s = self.phase.sin();
        let c = self.phase.cos();
        let g = self.gait.min(1.0);
        let runny = ((self.gait - 0.6) / 0.6).clamp(0.0, 1.0);

        // Idle: breathing and a slight sway.
        let breathe = (self.time * 2.2).sin();
        j[TORSO].swing = 0.02 * breathe * (1.0 - g);
        j[HEAD].swing = -0.03 * breathe * (1.0 - g);
        j[ARM_L].spread = 0.06 + 0.02 * breathe * (1.0 - g);
        j[ARM_R].spread = 0.06 + 0.02 * breathe * (1.0 - g);

        // Walk and run: legs swing opposite, arms opposite the legs, knees lift more at a run.
        let leg = (0.55 + 0.4 * runny) * g;
        j[LEG_L].swing += s * leg;
        j[LEG_R].swing -= s * leg;
        j[ARM_L].swing -= s * leg * 0.85;
        j[ARM_R].swing += s * leg * 0.85;
        j[ARM_L].spread += 0.08 * runny;
        j[ARM_R].spread += 0.08 * runny;
        j[TORSO].twist += s * 0.12 * g;
        j[HEAD].twist -= s * 0.1 * g;
        let bob = c.abs() * 0.07 * g;
        let mut lift = bob - 0.035 * g;

        // In the air: legs tucked, arms out and up by how fast the body rises or falls.
        let vy = m.vel[1];
        let rising = (vy / 8.0).clamp(-1.0, 1.0);
        let a = self.air;
        j[LEG_L].swing = mix(j[LEG_L].swing, 0.75, a);
        j[LEG_R].swing = mix(j[LEG_R].swing, -0.35, a);
        j[ARM_L].swing = mix(j[ARM_L].swing, -0.5 + 1.4 * rising, a);
        j[ARM_R].swing = mix(j[ARM_R].swing, 0.4 + 1.2 * rising, a);
        j[ARM_L].spread = mix(j[ARM_L].spread, 0.6 - 0.3 * rising, a);
        j[ARM_R].spread = mix(j[ARM_R].spread, 0.6 - 0.3 * rising, a);
        j[HEAD].swing = mix(j[HEAD].swing, -0.15 * rising, a);

        // Slide: leaning back on one leg, the other out in front, one arm trailing for balance.
        let sl = self.slide;
        j[LEG_L].swing = mix(j[LEG_L].swing, 1.35, sl);
        j[LEG_R].swing = mix(j[LEG_R].swing, 0.35, sl);
        j[ARM_L].swing = mix(j[ARM_L].swing, -0.9, sl);
        j[ARM_R].swing = mix(j[ARM_R].swing, 0.8, sl);
        j[ARM_L].spread = mix(j[ARM_L].spread, 0.9, sl);
        j[HEAD].swing = mix(j[HEAD].swing, 0.35, sl);
        let mut lean = mix(self.lean, -0.85, sl);
        lift = mix(lift, -0.12, sl);

        // Swim: a flutter kick and slow breast strokes.
        let w = self.swim;
        let kick = (self.time * 9.0).sin();
        let stroke = (self.time * 3.0).sin();
        j[LEG_L].swing = mix(j[LEG_L].swing, 0.35 * kick, w);
        j[LEG_R].swing = mix(j[LEG_R].swing, -0.35 * kick, w);
        j[ARM_L].swing = mix(j[ARM_L].swing, 1.6 + 0.6 * stroke, w);
        j[ARM_R].swing = mix(j[ARM_R].swing, 1.6 + 0.6 * stroke, w);
        j[ARM_L].spread = mix(j[ARM_L].spread, 0.5 + 0.5 * stroke, w);
        j[ARM_R].spread = mix(j[ARM_R].spread, 0.5 + 0.5 * stroke, w);
        j[HEAD].swing = mix(j[HEAD].swing, -0.8, w * (speed / 2.0).min(1.0));

        // Mantle: both arms reach up and over, then push down; the legs scramble.
        if let Some(t) = m.mantle {
            let reach = 1.0 - ((t - 0.15) / 0.6).clamp(0.0, 1.0);
            j[ARM_L].swing = 2.9 * reach + 0.3;
            j[ARM_R].swing = 2.9 * reach + 0.3;
            j[ARM_L].spread = 0.15;
            j[ARM_R].spread = 0.15;
            j[LEG_L].swing = 0.9 * (1.0 - t) + 0.3 * (t * 20.0).sin();
            j[LEG_R].swing = 0.2 * (1.0 - t) - 0.3 * (t * 20.0).sin();
            lean = 0.45 * (1.0 - (2.0 * t - 1.0).abs()) + 0.1;
        }

        Pose {
            joints: j,
            facing: self.facing,
            lift,
            lean,
            bank: self.bank,
            roll,
            squash: self.squash,
            footstep,
        }
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moving(vx: f32) -> Motion {
        Motion {
            vel: [vx, 0.0, 0.0],
            on_ground: true,
            run_speed: 7.0,
            ..Motion::default()
        }
    }

    #[test]
    fn walking_swings_the_legs_opposite_and_steps() {
        let mut a = Animator::new(0.0);
        let mut steps = 0;
        let mut widest: f32 = 0.0;
        for _ in 0..120 {
            let p = a.update(&moving(4.6), 1.0 / 60.0);
            steps += p.footstep as u32;
            assert!((p.joints[LEG_L].swing + p.joints[LEG_R].swing).abs() < 1e-4);
            widest = widest.max(p.joints[LEG_L].swing.abs());
        }
        // Two seconds at 4.6 blocks per second, a step every ~1 block: several footsteps.
        assert!(steps >= 6, "{steps} steps");
        assert!(widest > 0.3);
    }

    #[test]
    fn the_figure_turns_toward_where_it_moves() {
        let mut a = Animator::new(0.0);
        let m = Motion {
            vel: [0.0, 0.0, 5.0],
            ..moving(0.0)
        };
        for _ in 0..60 {
            a.update(&m, 1.0 / 60.0);
        }
        assert!((a.facing - PI / 2.0).abs() < 0.01, "facing {}", a.facing);
    }

    #[test]
    fn a_hard_landing_squashes_then_recovers() {
        let mut a = Animator::new(0.0);
        let m = Motion {
            landed: Some(20.0),
            ..moving(0.0)
        };
        let mut low: f32 = 1.0;
        let mut p = a.update(&m, 1.0 / 60.0);
        for _ in 0..90 {
            p = a.update(&moving(0.0), 1.0 / 60.0);
            low = low.min(p.squash);
        }
        assert!(low < 0.85, "no squash: {low}");
        assert!(
            (p.squash - 1.0).abs() < 0.02,
            "did not recover: {}",
            p.squash
        );
    }

    #[test]
    fn an_air_jump_flips_once() {
        let mut a = Animator::new(0.0);
        let air = Motion {
            on_ground: false,
            ..moving(3.0)
        };
        a.update(
            &Motion {
                air_jump: true,
                ..air
            },
            1.0 / 60.0,
        );
        let mut most: f32 = 0.0;
        for _ in 0..40 {
            most = most.max(a.update(&air, 1.0 / 60.0).roll);
        }
        assert!(most > PI, "flip reached {most}");
        assert_eq!(a.update(&air, 1.0 / 60.0).roll, 0.0);
    }
}
