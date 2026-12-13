//! Procedural animation for a two-legged figure built from fine-voxel parts. Nothing is keyframed: every pose
//! is worked out each frame from how the body moves (speed, falling, sliding, mantling), so the same code animates
//! any figure that has the joints below. Generic engine code: what a figure looks like is the game's data.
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
/// Elbows, knees and eyelids: the forearm hangs from its arm, the shin from its leg, the lids from the head.
pub const FORE_L: usize = 7;
pub const FORE_R: usize = 8;
pub const SHIN_L: usize = 9;
pub const SHIN_R: usize = 10;
pub const LIDS: usize = 11;
/// A tail hanging from the hips, and two ears hanging from the head (animals; a figure without them leaves them idle).
pub const TAIL: usize = 12;
pub const EAR_L: usize = 13;
pub const EAR_R: usize = 14;
pub const JOINTS: usize = 15;

/// The joint each joint hangs from. The hips hang from the body's root.
pub const PARENT: [Option<usize>; JOINTS] = [
    None,
    Some(HIPS),
    Some(TORSO),
    Some(TORSO),
    Some(TORSO),
    Some(HIPS),
    Some(HIPS),
    Some(ARM_L),
    Some(ARM_R),
    Some(LEG_L),
    Some(LEG_R),
    Some(HEAD),
    Some(HIPS),
    Some(HEAD),
    Some(HEAD),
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

    /// The same figure at half the resolution, for drawing far away: every 2 x 2 x 2 block of voxels becomes one
    /// voxel twice the size, in the colour most of them have (ties go to the lowest colour, so it is stable).
    /// Pivots and the scale follow, so the coarse figure stands in the same place and poses the same way, with
    /// about a quarter of the faces.
    pub fn coarse(&self) -> Rig {
        let parts = self
            .parts
            .iter()
            .map(|p| {
                let mut groups: Vec<([i16; 3], Vec<[u8; 3]>)> = Vec::new();
                for c in &p.cells {
                    let key = c.p.map(|v| v.div_euclid(2));
                    match groups.iter_mut().find(|g| g.0 == key) {
                        Some(g) => g.1.push(c.rgb),
                        None => groups.push((key, vec![c.rgb])),
                    }
                }
                let cells = groups
                    .into_iter()
                    .map(|(key, mut cols)| {
                        cols.sort_unstable();
                        let mut best = (0, cols[0]);
                        let mut i = 0;
                        while i < cols.len() {
                            let n = cols[i..].iter().take_while(|&&c| c == cols[i]).count();
                            if n > best.0 {
                                best = (n, cols[i]);
                            }
                            i += n;
                        }
                        Cell {
                            p: key,
                            rgb: best.1,
                        }
                    })
                    .collect();
                Part {
                    joint: p.joint,
                    cells,
                }
            })
            .collect();
        Rig {
            parts,
            pivots: self.pivots.map(|v| v.map(|x| x * 0.5)),
            scale: self.scale * 2.0,
        }
    }
}

/// A joint's turn, in radians. `swing` turns forward (a leg or arm reaching ahead is positive), `spread` turns
/// out to the side (away from the body's middle for both left and right), `twist` turns around the vertical.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Joint {
    pub swing: f32,
    pub spread: f32,
    pub twist: f32,
    /// Lift the part along its own up axis, in model units (a leg drawing its foot up as it steps through).
    pub raise: f32,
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
    /// Whole-figure size (1 = as built); a thing that grows from a smaller size (an arrow leaving a bow).
    pub size: f32,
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
            size: 1.0,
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
    /// Crouch-walking: low and hunched.
    pub crouching: bool,
    /// Flying: hovering when slow, stretched out like a dive when fast.
    pub flying: bool,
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
    /// Hip to sole in blocks; 0 means the default. The leg swing is worked out from it so a planted foot keeps
    /// pace with the ground instead of sliding.
    pub leg: f32,
    /// The right arm started a swing this frame (a block was broken or placed, or an attack began).
    pub strike: bool,
    /// The right arm keeps swinging while this holds (mining a block); the swings run back to back.
    pub working: bool,
    /// The body was hit this frame: it flinches, leaning back with its head snapped up.
    pub hurt: bool,
    /// Blocks from the feet down to the ground while in the air (None when not known). A fall about to land braces.
    pub ground_gap: Option<f32>,
    /// A keyed move playing on top of the pose (a sword stroke, a slam, a tool's swing): see `moves`. Rest adds
    /// nothing. While one plays the game leaves `strike` off, so the two never stack.
    pub beat: crate::moves::Beat,
}

/// Seconds one arm swing takes: wind up, strike, recover.
const STRIKE_TIME: f32 = 0.36;

/// Length of one step in blocks at a walk, and at a run.
const STRIDE_WALK: f32 = 0.62;
const STRIDE_RUN: f32 = 0.8;
/// Hip to sole, in blocks, for a figure that does not give its own (`Motion::leg`).
const LEG_DEFAULT: f32 = 0.4;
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
    fly: f32,
    lean: f32,
    bank: f32,
    squash: f32,
    squash_v: f32,
    flip: f32,
    flipping: bool,
    roll: f32,
    prev_speed: f32,
    accel: f32,
    mantle_w: f32,
    mantle_t: f32,
    crouch: f32,
    /// Swing progress 0..1 while `striking`.
    act: f32,
    striking: bool,
    /// Flinch offset and its velocity (a spring that a hit kicks).
    flinch: f32,
    flinch_v: f32,
    /// How braced the body is for a landing, eased.
    brace: f32,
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
            if !m.on_ground && !m.in_water && !m.flying && m.mantle.is_none() {
                1.0
            } else {
                0.0
            },
            14.0,
            dt,
        );
        self.slide = ease(self.slide, if m.sliding { 1.0 } else { 0.0 }, 16.0, dt);
        self.swim = ease(self.swim, if m.in_water { 1.0 } else { 0.0 }, 5.0, dt);
        self.fly = ease(self.fly, if m.flying { 1.0 } else { 0.0 }, 6.0, dt);

        // Stride: the phase advances with distance, so planted feet keep pace with the ground. The swing angle
        // comes from the stride and the leg length (a foot travels 2 * leg * sin(swing) per step).
        let leg_len = if m.leg > 0.0 { m.leg } else { LEG_DEFAULT };
        let k = (speed / run).clamp(0.0, 1.0);
        let stride = STRIDE_WALK + (STRIDE_RUN - STRIDE_WALK) * k;
        let before = self.phase;
        if grounded && !m.sliding {
            self.phase += speed * dt / stride * PI;
        }
        let footstep = speed > 0.5 && (before / PI).floor() != (self.phase / PI).floor();

        // Acceleration, eased: lean forward when speeding up, back when stopping.
        let a_now = if dt > 0.0 {
            (speed - self.prev_speed) / dt
        } else {
            0.0
        };
        self.prev_speed = speed;
        self.accel = ease(self.accel, a_now.clamp(-40.0, 40.0), 8.0, dt);

        // Squash and stretch: a landing squashes by how hard it was; a take-off stretches.
        if let Some(fall) = m.landed {
            self.squash_v -= (fall * 0.22).min(5.0);
        }
        if m.jump || m.air_jump {
            self.squash_v += 1.6;
        }
        self.squash =
            spring(self.squash, &mut self.squash_v, 1.0, 180.0, 11.0, dt).clamp(0.6, 1.35);

        // Swing: a hit of the arm starts it; mining keeps it going back to back.
        if m.strike && (!self.striking || self.act > 0.55) {
            self.striking = true;
            self.act = 0.0;
        }
        if self.striking {
            self.act += dt / STRIKE_TIME;
            if self.act >= 1.0 {
                if m.working {
                    self.act -= 1.0;
                } else {
                    self.striking = false;
                    self.act = 0.0;
                }
            }
        }
        let (arm_act, twist_act, dip_act, fore_act) = if self.striking {
            strike_curve(self.act)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
        // Landing anticipation: falling, with the ground about a tenth of a second away, the legs reach down
        // straight and the arms drop out, ready to take the weight.
        let soon = match m.ground_gap {
            Some(gap) if !m.on_ground && !m.in_water && !m.flying && m.vel[1] < -4.0 => {
                (gap / -m.vel[1] < 0.14) as u8 as f32
            }
            _ => 0.0,
        };
        self.brace = ease(self.brace, soon, 20.0, dt);

        // Flinch: a hit kicks a spring, which throws the body back and settles with a small overshoot.
        if m.hurt {
            self.flinch_v -= 11.0;
            self.squash_v -= 1.2;
        }
        self.flinch = spring(self.flinch, &mut self.flinch_v, 0.0, 150.0, 9.0, dt).clamp(-1.0, 1.0);

        // Air jump: a forward flip. Landing early does not snap it: the roll eases on to the next full turn.
        if m.air_jump {
            self.flipping = true;
            self.flip = 0.0;
            self.roll = self.roll.rem_euclid(TAU);
            if self.roll > PI {
                self.roll -= TAU;
            }
        }
        if self.flipping {
            self.flip += dt / FLIP_TIME;
            if self.flip >= 1.0 || m.on_ground {
                self.flipping = false;
            } else {
                let t = self.flip;
                // Quick out of the take-off, slow into the end (ease-in-out, weighted late).
                let e = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
                self.roll = TAU * e;
            }
        }
        if !self.flipping {
            // Past a third of a turn, finish the flip forward; otherwise settle back.
            let rest = (self.roll / TAU + 0.2).round() * TAU;
            self.roll = ease(self.roll, rest, 12.0, dt);
            if (self.roll - rest).abs() < 1e-3 {
                self.roll = 0.0;
            }
        }

        // Lean into speed and acceleration, bank into turns.
        let lean_target = 0.04 * self.gait
            + if m.sprinting { 0.1 } else { 0.0 }
            + (self.accel * 0.012).clamp(-0.22, 0.22) * (1.0 - self.air) * (1.0 - self.fly)
            + self.swim * 1.1 * (speed / 2.0).min(1.0);
        self.lean = ease(self.lean, lean_target, 7.0, dt);
        let bank_target = (-self.turn_vel * speed * 0.02).clamp(-0.35, 0.35);
        self.bank = ease(self.bank, bank_target, 7.0, dt);

        let mut j = [Joint::default(); JOINTS];
        let p = self.phase;
        let s = p.sin();
        let c = p.cos();
        // How much of the gait shows: full from a slow walk (1.5 blocks per second) up.
        let g = (self.gait * run / 1.5).min(1.0);
        let runny = ((self.gait - 0.55) / 0.5).clamp(0.0, 1.0);

        // Idle: breathing, a slow weight shift, arms hanging a touch out.
        let breathe = (self.time * 2.2).sin();
        let idle = 1.0 - g;
        j[TORSO].swing = 0.025 * breathe * idle;
        j[HEAD].swing = -0.03 * breathe * idle;
        j[HEAD].twist = 0.08 * (self.time * 0.45).sin() * idle;
        j[ARM_L].spread = 0.07 + 0.025 * breathe * idle;
        j[ARM_R].spread = 0.07 + 0.025 * breathe * idle;
        // Now and then a glance to one side, and a slow shift of weight from foot to foot.
        let glance = (self.time * 0.23).sin() * (self.time * 0.37 + 1.0).sin();
        let glance = glance * glance * glance * 6.0;
        j[HEAD].twist += 0.5 * glance.clamp(-1.0, 1.0) * idle;
        j[TORSO].twist += 0.1 * glance.clamp(-1.0, 1.0) * idle;
        let shift = (self.time * 0.5).sin() * idle;
        j[ARM_L].swing += 0.04 * (self.time * 0.9).sin() * idle;

        // Walk and run. Legs swing opposite; the swing is set by the stride so the planted foot does not slide.
        // A leg drawing forward lifts its foot (it has no knee, so the whole leg rises into the hips).
        // The foot's fore-and-aft position follows a softened triangle wave, so it moves at a steady speed while
        // planted (a sine would race through mid-stance and slide), and turns round smoothly at each end.
        let reach = (stride / (2.0 * leg_len)).clamp(0.0, 0.95) * g;
        let tri = (0.985 * s).asin() / 0.985f32.asin();
        let foot = (tri * reach).asin();
        j[LEG_L].swing += foot;
        j[LEG_R].swing -= foot;
        let amp = reach.asin();
        let raise = (0.9 + 1.2 * runny) * g;
        j[LEG_L].raise = c.max(0.0).powf(1.5) * raise;
        j[LEG_R].raise = (-c).max(0.0).powf(1.5) * raise;
        // Arms counter the legs and trail them slightly, so they follow through rather than tick.
        let lag = p - 0.35;
        let arm = amp * (0.75 + 0.25 * runny);
        j[ARM_L].swing -= lag.sin() * arm;
        j[ARM_R].swing += lag.sin() * arm;
        j[ARM_L].spread += 0.05 * runny + 0.03 * g * (2.0 * lag).cos().max(0.0);
        j[ARM_R].spread += 0.05 * runny + 0.03 * g * (2.0 * lag).cos().max(0.0);
        // At a run the forearm-less arms bend forward a little overall.
        j[ARM_L].swing += 0.25 * runny;
        j[ARM_R].swing += 0.25 * runny;
        let (walk_arm_l, walk_arm_r) = (j[ARM_L].swing, j[ARM_R].swing);
        let (walk_raise_l, walk_raise_r) = (j[LEG_L].raise, j[LEG_R].raise);
        // Hips roll over the standing leg; the shoulders twist against the hips; the head stays level.
        j[HIPS].twist = -s * 0.1 * g;
        j[TORSO].twist = s * 0.16 * g;
        j[HEAD].twist -= s * 0.12 * g;
        let sway = s * 0.04 * g * (1.0 - 0.5 * runny);
        // Bob: lowest when the legs are spread, highest as one passes under the body. Twice per cycle.
        let drop = leg_len * (1.0 - amp.cos()) * 0.6;
        let mut lift = -(s * s) * drop
            + if runny > 0.0 {
                c.abs().powi(4) * 0.05 * runny
            } else {
                0.0
            };
        j[HEAD].swing += -0.5 * self.lean * (1.0 - self.swim) + 0.03 * c.abs() * g;

        // In the air: legs tucked, arms out and up by how fast the body rises or falls.
        let vy = m.vel[1];
        let rising = (vy / 8.0).clamp(-1.0, 1.0);
        let a = self.air;
        j[LEG_L].swing = mix(j[LEG_L].swing, 0.75, a);
        j[LEG_R].swing = mix(j[LEG_R].swing, -0.35, a);
        j[LEG_L].raise = mix(j[LEG_L].raise, 1.2, a);
        j[LEG_R].raise = mix(j[LEG_R].raise, 0.3, a);
        j[ARM_L].swing = mix(j[ARM_L].swing, -0.5 + 1.4 * rising, a);
        j[ARM_R].swing = mix(j[ARM_R].swing, 0.4 + 1.2 * rising, a);
        j[ARM_L].spread = mix(j[ARM_L].spread, 0.6 - 0.3 * rising, a);
        j[ARM_R].spread = mix(j[ARM_R].spread, 0.6 - 0.3 * rising, a);
        j[HEAD].swing = mix(j[HEAD].swing, -0.15 * rising, a);

        // Slide: leaning back on one leg, the other out in front, one arm trailing for balance.
        let sl = self.slide;
        j[LEG_L].swing = mix(j[LEG_L].swing, 1.35, sl);
        j[LEG_R].swing = mix(j[LEG_R].swing, 0.35, sl);
        j[LEG_L].raise = mix(j[LEG_L].raise, 0.0, sl);
        j[LEG_R].raise = mix(j[LEG_R].raise, 0.8, sl);
        j[ARM_L].swing = mix(j[ARM_L].swing, -0.9, sl);
        j[ARM_R].swing = mix(j[ARM_R].swing, 0.8, sl);
        j[ARM_L].spread = mix(j[ARM_L].spread, 0.9, sl);
        j[HEAD].swing = mix(j[HEAD].swing, 0.35, sl);
        j[TORSO].twist = mix(j[TORSO].twist, 0.25, sl);
        // Falling fast, the arms flail wide.
        let fall = ((-vy - 9.0) / 12.0).clamp(0.0, 1.0) * a;
        let flail = (self.time * 17.0).sin();
        j[ARM_L].spread += fall * (0.5 + 0.2 * flail);
        j[ARM_R].spread += fall * (0.5 - 0.2 * flail);
        j[ARM_L].swing += fall * 0.4 * flail;
        j[ARM_R].swing -= fall * 0.4 * flail;
        let mut lean = mix(self.lean, -0.85, sl);
        lift = mix(lift, -0.12, sl);

        // Crouch: hunched forward and low, arms drawn in.
        self.crouch = ease(self.crouch, if m.crouching { 1.0 } else { 0.0 }, 12.0, dt);
        let cr = self.crouch;
        lean = mix(lean, 0.35, cr);
        lift = mix(lift, lift - 0.12, cr);
        j[HEAD].swing = mix(j[HEAD].swing, -0.3, cr);
        j[ARM_L].swing = mix(j[ARM_L].swing, j[ARM_L].swing * 0.5 + 0.4, cr);
        j[ARM_R].swing = mix(j[ARM_R].swing, j[ARM_R].swing * 0.5 + 0.4, cr);
        j[LEG_L].raise = mix(j[LEG_L].raise, j[LEG_L].raise + 0.6, cr);
        j[LEG_R].raise = mix(j[LEG_R].raise, j[LEG_R].raise + 0.6, cr);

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

        // Fly: a slow hover with dangling, paddling legs when still; stretched out flat into a dive as it speeds
        // up, arms swept back along the body. Rising tips the body up, sinking tips it forward.
        let f = self.fly;
        let mut fly_dash = 0.0f32;
        let mut mantle_bend = 0.0f32;
        if f > 1e-3 {
            let v = m.vel;
            let flat = (v[0] * v[0] + v[2] * v[2]).sqrt();
            let dash = (flat / 14.0).clamp(0.0, 1.0);
            let dash = dash * dash * (3.0 - 2.0 * dash);
            fly_dash = dash;
            let hover = 1.0 - dash;
            let bob = (self.time * 2.1).sin();
            let paddle = (self.time * 3.3).sin();
            let climb = (v[1] / 10.0).clamp(-1.0, 1.0);
            j[LEG_L].swing = mix(j[LEG_L].swing, 0.25 * paddle * hover - 0.2 * dash, f);
            j[LEG_R].swing = mix(
                j[LEG_R].swing,
                -0.25 * paddle * hover + 0.15 * hover - 0.1 * dash,
                f,
            );
            j[LEG_L].raise = mix(j[LEG_L].raise, 0.25 * hover, f);
            j[LEG_R].raise = mix(j[LEG_R].raise, 0.1 * hover, f);
            j[ARM_L].swing = mix(j[ARM_L].swing, 0.25 * hover + 0.08 * bob - 0.6 * dash, f);
            j[ARM_R].swing = mix(j[ARM_R].swing, 0.25 * hover - 0.08 * bob - 0.6 * dash, f);
            j[ARM_L].spread = mix(j[ARM_L].spread, 0.45 * hover + 0.12 * dash, f);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.45 * hover + 0.12 * dash, f);
            j[HEAD].swing = mix(j[HEAD].swing, -dash + 0.2 * climb, f);
            j[TORSO].twist = mix(j[TORSO].twist, 0.0, f);
            lean = mix(lean, 0.08 + 1.05 * dash - 0.35 * climb * hover, f);
            lift = mix(lift, 0.05 * bob * hover, f);
        }

        // Mantle: both arms reach up and over, then push down; the legs scramble. Blended in and out, so starting
        // or finishing a mantle never pops.
        if let Some(t) = m.mantle {
            self.mantle_t = t;
        }
        self.mantle_w = ease(
            self.mantle_w,
            if m.mantle.is_some() { 1.0 } else { 0.0 },
            22.0,
            dt,
        );
        let mw = self.mantle_w;
        if mw > 1e-3 {
            let t = self.mantle_t;
            let reach = 1.0 - ((t - 0.15) / 0.6).clamp(0.0, 1.0);
            let reach = reach * reach * (3.0 - 2.0 * reach);
            mantle_bend = 1.0 - reach;
            let scramble = (t * 20.0).sin();
            j[ARM_L].swing = mix(j[ARM_L].swing, 2.9 * reach + 0.3, mw);
            j[ARM_R].swing = mix(j[ARM_R].swing, 2.9 * reach + 0.3, mw);
            j[ARM_L].spread = mix(j[ARM_L].spread, 0.15, mw);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.15, mw);
            j[LEG_L].swing = mix(j[LEG_L].swing, 0.9 * (1.0 - t) + 0.3 * scramble, mw);
            j[LEG_R].swing = mix(j[LEG_R].swing, 0.2 * (1.0 - t) - 0.3 * scramble, mw);
            j[LEG_L].raise = mix(j[LEG_L].raise, 1.2 * (1.0 - t), mw);
            lean = mix(lean, 0.45 * (1.0 - (2.0 * t - 1.0).abs()) + 0.1, mw);
        }

        // Landing brace: after the air pose, so it pulls the legs and arms toward a ready stance.
        let b = self.brace;
        if b > 1e-3 {
            j[LEG_L].swing = mix(j[LEG_L].swing, 0.3, b);
            j[LEG_R].swing = mix(j[LEG_R].swing, 0.05, b);
            j[LEG_L].raise = mix(j[LEG_L].raise, 0.0, b);
            j[LEG_R].raise = mix(j[LEG_R].raise, 0.0, b);
            j[ARM_L].swing = mix(j[ARM_L].swing, -0.25, b);
            j[ARM_R].swing = mix(j[ARM_R].swing, -0.25, b);
            j[ARM_L].spread = mix(j[ARM_L].spread, 0.4, b);
            j[ARM_R].spread = mix(j[ARM_R].spread, 0.4, b);
            lean = mix(lean, 0.12, b);
        }

        // Elbows and knees. At rest an easy bend; a stride bends the knee of the leg being drawn through and the
        // elbow of the arm swinging forward; the other states then pull them to where they belong.
        let mut fore = [
            0.15 + (0.25 + 0.8 * runny) * g + 0.35 * walk_arm_l.max(0.0),
            0.15 + (0.25 + 0.8 * runny) * g + 0.35 * walk_arm_r.max(0.0),
        ];
        let mut shin = [
            -(0.55 * walk_raise_l).min(1.6),
            -(0.55 * walk_raise_r).min(1.6),
        ];
        let (kick_l, kick_r) = (kick, -kick);
        for i in 0..2 {
            let k = if i == 0 { kick_l } else { kick_r };
            fore[i] = mix(fore[i], 0.5, a);
            shin[i] = mix(shin[i], if i == 0 { -0.9 } else { -0.4 }, a);
            fore[i] = mix(fore[i], 0.3, sl);
            shin[i] = mix(shin[i], if i == 0 { -0.1 } else { -1.1 }, sl);
            fore[i] = mix(fore[i], 0.7, cr);
            shin[i] = mix(shin[i], -0.9, cr);
            fore[i] = mix(fore[i], 0.5, w);
            shin[i] = mix(shin[i], -0.3 - 0.3 * k, w);
            fore[i] = mix(fore[i], 0.4, f);
            shin[i] = mix(shin[i], -0.5 * (1.0 - fly_dash), f);
            fore[i] = mix(fore[i], 0.3 + 1.0 * mantle_bend, mw);
            shin[i] = mix(shin[i], -mantle_bend * (i as f32 * 0.4 + 0.6), mw);
            shin[i] = mix(shin[i], 0.0, b);
            fore[i] = mix(fore[i], 0.15, b);
        }
        j[FORE_L].swing = fore[0];
        j[FORE_R].swing = fore[1];
        j[SHIN_L].swing = shin[0];
        j[SHIN_R].swing = shin[1];
        // Blinks: a quick shut every few seconds, and a wince on a hit.
        let shut = (self.time % 3.9) < 0.13
            || ((self.time + 1.7) % 7.3) < 0.13
            || self.flinch.abs() > 0.25;
        j[LIDS].raise = if shut { -1.0 } else { 0.0 };

        // The swing and the flinch sit on top of whatever the body is doing, so they work while walking too.
        j[FORE_R].swing += fore_act;
        j[FORE_L].swing += 0.3 * fl_wince(self.flinch);
        j[ARM_R].swing += arm_act;
        j[ARM_L].swing -= 0.25 * arm_act;
        j[TORSO].twist += twist_act;
        j[HEAD].twist -= 0.5 * twist_act;
        lean += 0.12 * dip_act + 0.45 * self.flinch;
        lift -= 0.025 * dip_act;
        j[HEAD].swing += 0.9 * self.flinch;
        let fl = self.flinch.abs();
        j[ARM_L].spread += 0.5 * fl;
        j[ARM_R].spread += 0.5 * fl;
        j[ARM_L].swing += 0.6 * self.flinch;
        j[ARM_R].swing += 0.6 * self.flinch;

        // A keyed move: its offsets add on top, so a slash works while walking and the slide still drives the legs.
        let bt = &m.beat;
        add_joint(&mut j[ARM_R], bt.arm);
        add_joint(&mut j[ARM_L], bt.off);
        add_joint(&mut j[TORSO], bt.torso);
        add_joint(&mut j[HEAD], bt.head);
        j[FORE_R].swing += bt.elbow;
        // A low stance: thighs forward and shins back by twice as much keep the feet under the hips; the body drops
        // by what the bend shortens the legs.
        for (leg, shin) in [(LEG_L, SHIN_L), (LEG_R, SHIN_R)] {
            j[leg].swing += 0.55 * bt.knees;
            j[shin].swing -= 1.1 * bt.knees;
        }
        lean += bt.lean;
        lift += bt.lift - 0.07 * bt.knees;

        Pose {
            joints: j,
            facing: self.facing,
            lift,
            lean,
            bank: self.bank + sway + 0.03 * shift + m.beat.bank,
            roll: self.roll,
            squash: self.squash,
            size: 1.0,
            footstep,
        }
    }
}

/// One arm swing at progress `u` (0..1): the arm's swing, the torso's twist, and a dip of the body. The arm rises
/// slowly (wind-up), snaps down past the mark (strike) and eases home (recover), which gives it weight.
fn strike_curve(u: f32) -> (f32, f32, f32, f32) {
    let sm = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    if u < 0.32 {
        let k = sm(u / 0.32);
        (
            mix(0.0, 1.9, k),
            mix(0.0, -0.28, k),
            mix(0.0, -0.4, k),
            mix(0.0, 1.1, k),
        )
    } else if u < 0.5 {
        let k = sm((u - 0.32) / 0.18);
        (
            mix(1.9, -0.35, k),
            mix(-0.28, 0.32, k),
            mix(-0.4, 1.0, k),
            mix(1.1, -0.1, k),
        )
    } else {
        let k = sm((u - 0.5) / 0.5);
        (
            mix(-0.35, 0.0, k),
            mix(0.32, 0.0, k),
            mix(1.0, 0.0, k),
            mix(-0.1, 0.0, k),
        )
    }
}

fn add_joint(j: &mut Joint, b: Joint) {
    j.swing += b.swing;
    j.spread += b.spread;
    j.twist += b.twist;
    j.raise += b.raise;
}

fn fl_wince(f: f32) -> f32 {
    f.abs()
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    #[test]
    fn coarse_rig_halves_the_grid_and_keeps_the_size() {
        let mut cells = Vec::new();
        for x in 0..4i16 {
            for y in 0..6i16 {
                for z in 0..2i16 {
                    let rgb = if y < 2 { [1, 2, 3] } else { [9, 9, 9] };
                    cells.push(Cell { p: [x, y, z], rgb });
                }
            }
        }
        let rig = Rig {
            parts: vec![Part { joint: HIPS, cells }],
            pivots: [[0.0, 4.0, 0.0]; JOINTS],
            scale: 0.1,
        };
        let c = rig.coarse();
        assert_eq!(c.parts[0].cells.len(), 2 * 3);
        assert!((c.height() - rig.height()).abs() < 1e-6);
        assert_eq!(c.pivots[HIPS], [0.0, 2.0, 0.0]);
        assert!(c.parts[0].cells.iter().any(|c| c.rgb == [1, 2, 3]));
    }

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

    #[test]
    fn the_planted_foot_keeps_pace_with_the_ground() {
        // A foot at the end of a leg of length L moves at L * d(sin swing)/dt relative to the hips. Its fastest
        // backward speed (mid-stance) should match the body's speed, or the foot slides.
        for speed in [4.6f32, 7.0] {
            let mut a = Animator::new(0.0);
            let dt = 1.0 / 240.0;
            let m = moving(speed);
            let mut last = None;
            let mut fastest: f32 = 0.0;
            for i in 0..960 {
                let p = a.update(&m, dt);
                let x = LEG_DEFAULT * p.joints[LEG_L].swing.sin();
                if let Some(l) = last {
                    if i > 480 {
                        fastest = fastest.max((l - x) / dt);
                    }
                }
                last = Some(x);
            }
            let want = speed;
            assert!(
                (fastest - want).abs() / want < 0.25,
                "at {speed}: foot {fastest} vs ground {want}"
            );
        }
    }

    #[test]
    fn a_flip_cut_short_by_landing_eases_upright_without_a_snap() {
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
        for _ in 0..10 {
            a.update(&air, 1.0 / 60.0);
        }
        let mid = a.update(&air, 1.0 / 60.0).roll;
        let after = a.update(&moving(3.0), 1.0 / 60.0).roll;
        assert!(
            (after - mid).abs() < 0.7,
            "roll jumped from {mid} to {after}"
        );
        let mut last = after;
        for _ in 0..60 {
            last = a.update(&moving(3.0), 1.0 / 60.0).roll;
        }
        assert!(last.rem_euclid(TAU).min(TAU - last.rem_euclid(TAU)) < 0.01);
    }

    #[test]
    fn a_strike_raises_the_arm_then_brings_it_down_and_rests() {
        let mut a = Animator::new(0.0);
        let mut top: f32 = 0.0;
        let mut low: f32 = 0.0;
        for i in 0..40 {
            let m = Motion {
                strike: i == 0,
                ..moving(0.0)
            };
            let p = a.update(&m, 1.0 / 60.0);
            top = top.max(p.joints[ARM_R].swing);
            low = low.min(p.joints[ARM_R].swing);
        }
        assert!(top > 1.5, "wind-up {top}");
        assert!(low < 0.0, "follow-through {low}");
        let rest = a.update(&moving(0.0), 1.0 / 60.0).joints[ARM_R].swing;
        assert!(rest.abs() < 0.2, "arm back at rest, {rest}");
    }

    #[test]
    fn working_keeps_swinging_and_stops_when_released() {
        let mut a = Animator::new(0.0);
        let mut ups = 0;
        let mut was_up = false;
        for i in 0..120 {
            let m = Motion {
                strike: i == 0,
                working: true,
                ..moving(0.0)
            };
            let up = a.update(&m, 1.0 / 60.0).joints[ARM_R].swing > 1.5;
            ups += (up && !was_up) as u32;
            was_up = up;
        }
        assert!(ups >= 4, "{ups} swings in two seconds");
        for _ in 0..60 {
            a.update(&moving(0.0), 1.0 / 60.0);
        }
        assert!(a.update(&moving(0.0), 1.0 / 60.0).joints[ARM_R].swing.abs() < 0.2);
    }

    #[test]
    fn a_hit_throws_the_body_back_and_it_settles() {
        let mut a = Animator::new(0.0);
        let mut back: f32 = 0.0;
        for i in 0..90 {
            let m = Motion {
                hurt: i == 0,
                ..moving(0.0)
            };
            let p = a.update(&m, 1.0 / 60.0);
            back = back.min(p.lean);
        }
        assert!(back < -0.1, "lean {back}");
        assert!(a.update(&moving(0.0), 1.0 / 60.0).lean.abs() < 0.05);
    }

    #[test]
    fn knees_and_elbows_bend_in_a_run_and_the_eyes_blink() {
        let mut a = Animator::new(0.0);
        let (mut knee, mut elbow, mut shut) = (0.0f32, 0.0f32, false);
        for _ in 0..600 {
            let p = a.update(&moving(7.0), 1.0 / 60.0);
            knee = knee.min(p.joints[SHIN_L].swing).min(p.joints[SHIN_R].swing);
            elbow = elbow.max(p.joints[FORE_L].swing);
            shut |= p.joints[LIDS].raise < -0.5;
        }
        assert!(knee < -0.5, "knee {knee}");
        assert!(elbow > 0.6, "elbow {elbow}");
        assert!(shut, "no blink in ten seconds");
    }

    #[test]
    fn a_fall_about_to_land_braces_the_legs() {
        let falling = |gap: f32| Motion {
            vel: [0.0, -12.0, 0.0],
            on_ground: false,
            ground_gap: Some(gap),
            run_speed: 7.0,
            ..Motion::default()
        };
        let (mut far, mut near) = (Animator::new(0.0), Animator::new(0.0));
        let (mut pf, mut pn) = (Pose::default(), Pose::default());
        for _ in 0..30 {
            pf = far.update(&falling(8.0), 1.0 / 60.0);
            pn = near.update(&falling(0.5), 1.0 / 60.0);
        }
        assert!(pn.joints[SHIN_L].swing > pf.joints[SHIN_L].swing + 0.5);
        assert!(pn.joints[LEG_L].raise < pf.joints[LEG_L].raise);
    }
}
