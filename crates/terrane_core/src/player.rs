//! The player's body: gravity, jumping, swimming, stepping up one block, and collision with the block grid.
//! Pure math over a block lookup, so it has no window, no GPU and no dependencies.
//!
//! Units: one block is one metre, time is in seconds. The body is an axis-aligned box whose `feet` is the
//! centre of its bottom face. Water is passable and makes the body swim; air is passable; every other block
//! is solid. Everything below y = 0 counts as solid, so the body cannot fall out of the world.
//!
//! Fly mode is the old free camera: no gravity and no collision, kept for debugging.

use crate::block::{Block, AIR};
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
/// Walking speed in blocks per second, and sprinting speed.
pub const WALK_SPEED: f32 = 4.6;
pub const SPRINT_SPEED: f32 = 6.4;
/// How fast the walking speed builds (on ground) and changes (in the air), in blocks per second squared.
pub const GROUND_ACCEL: f32 = 40.0;
pub const AIR_ACCEL: f32 = 8.0;
/// Fastest the body can fall.
pub const MAX_FALL: f32 = 55.0;
/// Walking through water is slower by this factor.
pub const WATER_SPEED_FACTOR: f32 = 0.6;
/// Swimming speeds in blocks per second: up while jump is held, down while sneak is held, and the slow
/// sink when neither is held.
pub const SWIM_UP: f32 = 2.6;
pub const SWIM_DIVE: f32 = 2.6;
pub const SWIM_SINK: f32 = 0.8;
/// How fast the swim speed changes, in blocks per second squared.
pub const SWIM_ACCEL: f32 = 8.0;
/// Fly mode speeds, the same as the old free camera.
pub const FLY_SPEED: f32 = 34.0;
pub const FLY_SPRINT_SPEED: f32 = 220.0;

/// A small gap kept between the body and the faces it touches, so float rounding never counts as overlap.
const EPS: f32 = 1e-4;
/// The longest time step the body takes at once. Longer frames are split so a fall cannot skip a floor.
const MAX_SUBSTEP: f32 = 1.0 / 60.0;
/// How far a body stuck inside blocks is lifted before it gives up, in quarter-block steps.
const UNSTICK_STEPS: u32 = 400;

const WATER: u8 = Block::Water as u8;

/// Jump launch speed that reaches `JUMP_HEIGHT` under `GRAVITY` (v = sqrt(2gh)).
pub fn jump_speed() -> f32 {
    (2.0 * GRAVITY * JUMP_HEIGHT).sqrt()
}

/// What the body reads from the world. `World` implements it; tests use their own grid.
pub trait Blocks {
    fn block(&mut self, x: i32, y: i32, z: i32) -> u8;
}

impl Blocks for World {
    fn block(&mut self, x: i32, y: i32, z: i32) -> u8 {
        self.get_block(x, y, z)
    }
}

/// Air and water are passable. Every other block is solid.
pub fn is_solid(b: u8) -> bool {
    b != AIR && b != WATER
}

/// What the player asks for this step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Wanted direction in world space. Walking uses x and z only; flying uses all three. It need not be
    /// unit length: only its direction matters.
    pub wish: [f32; 3],
    /// Held. On ground it jumps, in water it swims up. Holding it does not repeat a jump in the air.
    pub jump: bool,
    /// Held. In water it dives. Walking ignores it.
    pub sneak: bool,
    /// Held. Walks faster, flies faster.
    pub sprint: bool,
}

/// The body and its state. `on_ground` and `in_water` are updated by every step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Centre of the bottom face of the body.
    pub feet: [f32; 3],
    /// Velocity in blocks per second.
    pub vel: [f32; 3],
    pub on_ground: bool,
    pub in_water: bool,
    /// Fly mode: no gravity and no collision.
    pub fly: bool,
}

impl Player {
    pub fn new(feet: [f32; 3]) -> Self {
        Self {
            feet,
            vel: [0.0; 3],
            on_ground: false,
            in_water: false,
            fly: false,
        }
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
    }

    /// Advance the body by `dt` seconds. Long steps are split into pieces of at most `MAX_SUBSTEP`.
    pub fn step(&mut self, world: &mut impl Blocks, input: Input, dt: f32) {
        let mut left = dt.max(0.0);
        while left > 0.0 {
            let h = left.min(MAX_SUBSTEP);
            left -= h;
            if self.fly {
                self.fly_step(input, h);
            } else {
                self.walk_step(world, input, h);
            }
        }
    }

    fn fly_step(&mut self, input: Input, h: f32) {
        let w = input.wish;
        let len = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
        let speed = if input.sprint {
            FLY_SPRINT_SPEED
        } else {
            FLY_SPEED
        };
        self.vel = if len > 1e-6 {
            w.map(|c| c / len * speed)
        } else {
            [0.0; 3]
        };
        for (f, v) in self.feet.iter_mut().zip(self.vel) {
            *f += v * h;
        }
        self.on_ground = false;
        self.in_water = false;
    }

    fn walk_step(&mut self, world: &mut impl Blocks, input: Input, h: f32) {
        self.unstick(world);
        let water = touches(world, self.feet, true);
        self.in_water = water;
        let was_grounded = self.on_ground && !water;

        // Horizontal: build toward the wanted velocity. Slower to change speed in the air and in water.
        let w = input.wish;
        let len = (w[0] * w[0] + w[2] * w[2]).sqrt();
        let (tx, tz) = if len > 1e-6 {
            let mut speed = if input.sprint {
                SPRINT_SPEED
            } else {
                WALK_SPEED
            };
            if water {
                speed *= WATER_SPEED_FACTOR;
            }
            (w[0] / len * speed, w[2] / len * speed)
        } else {
            (0.0, 0.0)
        };
        // The move uses the average of the velocity before and after the step. That is exact for steady
        // acceleration, so a jump rises its full JUMP_HEIGHT instead of falling short by a step's worth.
        let prev = self.vel;
        let accel = (if was_grounded {
            GROUND_ACCEL
        } else {
            AIR_ACCEL
        }) * h;
        self.vel[0] = approach(self.vel[0], tx, accel);
        self.vel[2] = approach(self.vel[2], tz, accel);

        // Vertical: swim in water, jump from ground, otherwise fall.
        let mut prev_y = prev[1];
        if water {
            let target = if input.jump {
                SWIM_UP
            } else if input.sneak {
                -SWIM_DIVE
            } else {
                -SWIM_SINK
            };
            self.vel[1] = approach(self.vel[1], target, SWIM_ACCEL * h);
        } else if self.on_ground && input.jump {
            // The jump starts at full speed at the beginning of this step.
            prev_y = jump_speed();
            self.vel[1] = prev_y - GRAVITY * h;
            self.on_ground = false;
        } else {
            self.vel[1] = (self.vel[1] - GRAVITY * h).max(-MAX_FALL);
        }
        let before = [prev[0], prev_y, prev[2]];
        let d = [0, 1, 2].map(|i| 0.5 * (before[i] + self.vel[i]) * h);
        let start = self.feet;
        let hit = self.slide(world, d);
        let normal = self.feet;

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
fn cells(feet: [f32; 3]) -> ([i32; 3], [i32; 3]) {
    let (lo, hi) = bounds(feet);
    let a = lo.map(|v| (v + EPS).floor() as i32);
    let b = hi.map(|v| (v - EPS).ceil() as i32 - 1);
    (a, b)
}

/// Is a cell solid? Water and air are not. Everything below the world's floor is.
fn solid_at(world: &mut impl Blocks, x: i32, y: i32, z: i32) -> bool {
    y < 0 || is_solid(world.block(x, y, z))
}

/// Does the body overlap any cell that is water (`water`), or any solid cell (`!water`)?
fn touches(world: &mut impl Blocks, feet: [f32; 3], water: bool) -> bool {
    let (a, b) = cells(feet);
    for x in a[0]..=b[0] {
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                let hit = if water {
                    world.block(x, y, z) == WATER
                } else {
                    solid_at(world, x, y, z)
                };
                if hit {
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
    let (from, to) = if sign > 0.0 {
        (hi[axis].floor() as i32, (hi[axis] + d).ceil() as i32 - 1)
    } else {
        ((lo[axis] + d).floor() as i32, lo[axis].ceil() as i32 - 1)
    };
    let mut r = [(a[0], b[0]), (a[1], b[1]), (a[2], b[2])];
    r[axis] = (from, to);

    let mut best = reach;
    for x in r[0].0..=r[0].1 {
        for y in r[1].0..=r[1].1 {
            for z in r[2].0..=r[2].1 {
                if !solid_at(world, x, y, z) {
                    continue;
                }
                let face = [x, y, z][axis] as f32;
                let gap = if sign > 0.0 {
                    face - hi[axis]
                } else {
                    lo[axis] - (face + 1.0)
                };
                best = best.min(gap.max(0.0));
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
    (progress(feet) > progress(normal) + EPS).then_some((feet, landed))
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

    const DT: f32 = 1.0 / 60.0;
    const STONE: u8 = Block::Stone as u8;

    /// A block grid made from a function of the cell position.
    struct Grid<F: Fn(i32, i32, i32) -> u8>(F);

    impl<F: Fn(i32, i32, i32) -> u8> Blocks for Grid<F> {
        fn block(&mut self, x: i32, y: i32, z: i32) -> u8 {
            (self.0)(x, y, z)
        }
    }

    /// Stone floor whose top is at y = 10 (cells with y < 10 are stone), air above.
    fn floor() -> Grid<impl Fn(i32, i32, i32) -> u8> {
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
        // No blocks at all: the body still stops at y = 0.
        let mut w = Grid(|_, _, _| AIR);
        let mut p = walk(0.5, 5.0, 0.5);
        run(&mut p, &mut w, Input::default(), 4.0);
        assert!(p.feet[1].abs() < 1e-3, "feet at {}", p.feet[1]);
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
    fn fly_mode_ignores_gravity_and_blocks() {
        let mut w = Grid(|_, _, _| STONE);
        let mut p = walk(0.5, 20.0, 0.5);
        p.toggle_fly();
        let up = Input {
            wish: [0.0, 1.0, 0.0],
            ..Input::default()
        };
        run(&mut p, &mut w, up, 1.0);
        assert!(
            (p.feet[1] - (20.0 + FLY_SPEED)).abs() < 0.5,
            "feet at {}",
            p.feet[1]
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
    fn a_thin_floor_stops_a_fall_at_full_speed() {
        // One block of floor (y = 9 only), nothing under it. From 60 blocks up the body reaches MAX_FALL
        // (about 0.9 blocks per substep). It must still stop on the top face, not pass through.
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
}
