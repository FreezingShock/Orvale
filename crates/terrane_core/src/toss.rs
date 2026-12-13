//! A thrown item's flight: gravity, air drag, collision with solid blocks, bounces and ground friction.
//!
//! Pure and deterministic. The body is a small box, `HALF` wide and `HEIGHT` tall, whose feet are `pos`. It moves in
//! fixed ticks of `TICK` seconds, so the same throw ends in the same place at any frame rate: the caller says how long
//! it has been flying and `Toss::run` takes the whole ticks that fit. No dependencies, so it runs in `cargo test`.
//!
//! Each axis is moved on its own and undone if the box would sit inside a solid cell (a wall stops the sideways
//! speed, a floor or ceiling stops the vertical). A fall that lands bounces once or twice at half the speed, then
//! friction slides it to a stop.

/// Length of one simulation tick, in seconds. Matches the 20 ticks a second that item physics is usually tuned to.
pub const TICK: f32 = 1.0 / 20.0;
/// Downward acceleration, in blocks per second squared.
pub const GRAVITY: f32 = 16.0;
/// Air drag: the share of each velocity kept per tick, in all three axes.
pub const AIR_DRAG: f32 = 0.98;
/// Sideways share of the speed kept per tick while the body rests on something.
pub const GROUND_DRAG: f32 = 0.6;
/// Share of the vertical speed kept on a bounce.
pub const BOUNCE: f32 = 0.5;
/// A landing slower than this (blocks per second) stops instead of bouncing.
pub const BOUNCE_MIN: f32 = 2.0;
/// Most bounces a fall may have before it stops.
pub const MAX_BOUNCES: u8 = 2;
/// Share of the sideways speed kept when the body is stopped by a wall.
pub const WALL_KEEP: f32 = 0.3;
/// Half the width of the box, in blocks.
pub const HALF: f32 = 0.125;
/// The height of the box, in blocks.
pub const HEIGHT: f32 = 0.25;
/// Sideways speed below which a body that rests on the ground is at rest, in blocks per second.
const REST_SPEED: f32 = 0.05;
/// Most ticks one call to `run` takes. Past this (a very long frame or a pause) the rest is skipped, so one slow
/// frame cannot stall the app.
const MAX_TICKS: u32 = 200;

/// A thrown body in flight. `pos` is its feet; `vel` is in blocks per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toss {
    pub pos: [f32; 3],
    /// Where the body was one tick before `pos`, so a frame between ticks can show a blend of the two.
    pub prev: [f32; 3],
    pub vel: [f32; 3],
    /// Seconds of flight simulated so far (a whole number of ticks).
    pub clock: f32,
    /// True while the body rests on a solid block below it.
    pub landed: bool,
    /// Bounces so far.
    pub bounces: u8,
    /// True once the body has come to rest. It is then only a resting item.
    pub done: bool,
}

impl Toss {
    /// Starts a throw from `origin` with `vel`. None when the box already sits inside a solid cell there, so the
    /// caller can place the item somewhere else.
    pub fn launch(
        origin: [f32; 3],
        vel: [f32; 3],
        solid: impl Fn(i32, i32, i32) -> bool,
    ) -> Option<Toss> {
        if overlaps(origin, &solid) {
            return None;
        }
        Some(Toss {
            pos: origin,
            prev: origin,
            vel,
            clock: 0.0,
            landed: false,
            bounces: 0,
            done: false,
        })
    }

    /// Simulates the flight up to `elapsed` seconds after the throw, in whole ticks. Returns how many ticks ran.
    pub fn run(&mut self, elapsed: f32, solid: impl Fn(i32, i32, i32) -> bool) -> u32 {
        let mut ran = 0;
        while !self.done && self.clock + TICK <= elapsed && ran < MAX_TICKS {
            self.prev = self.pos;
            self.tick(&solid);
            self.clock += TICK;
            ran += 1;
        }
        ran
    }

    /// Where the body is drawn at `elapsed` seconds after the throw: between the last two ticks, by how far `elapsed`
    /// has got into the next one. The simulation steps at `TICK`, so drawing the raw position would step 20 times a
    /// second; blending keeps the motion smooth at any frame rate. Once at rest it is simply `pos`.
    pub fn shown(&self, elapsed: f32) -> [f32; 3] {
        if self.done {
            return self.pos;
        }
        let t = ((elapsed - self.clock) / TICK).clamp(0.0, 1.0);
        [0, 1, 2].map(|i| self.prev[i] + (self.pos[i] - self.prev[i]) * t)
    }

    /// One tick: gravity and drag, then each axis moved and checked against the blocks.
    fn tick(&mut self, solid: &impl Fn(i32, i32, i32) -> bool) {
        self.vel[1] -= GRAVITY * TICK;
        for v in &mut self.vel {
            *v *= AIR_DRAG;
        }
        if self.landed {
            self.vel[0] *= GROUND_DRAG;
            self.vel[2] *= GROUND_DRAG;
        }

        // Sideways: a wall that would be entered stops that axis and keeps a little of the speed.
        for axis in [0usize, 2] {
            let step = self.vel[axis] * TICK;
            if step == 0.0 {
                continue;
            }
            self.pos[axis] += step;
            if overlaps(self.pos, solid) {
                self.pos[axis] -= step;
                self.vel[axis] = -self.vel[axis] * WALL_KEEP;
            }
        }

        // Vertical: moving into a solid cell below lands the body on its top; into one above, it hits a ceiling.
        let before = self.pos[1];
        self.pos[1] += self.vel[1] * TICK;
        if overlaps(self.pos, solid) {
            if self.vel[1] < 0.0 {
                // The solid cell holds the new feet, so its top is the ground.
                self.pos[1] = self.pos[1].floor() + 1.0;
                self.pos[1] = self.pos[1].min(before);
                if -self.vel[1] >= BOUNCE_MIN && self.bounces < MAX_BOUNCES {
                    self.vel[1] = -self.vel[1] * BOUNCE;
                    self.bounces += 1;
                    self.landed = false;
                } else {
                    self.vel[1] = 0.0;
                    self.landed = true;
                }
            } else {
                self.pos[1] = before;
                self.vel[1] = 0.0;
            }
        } else {
            self.landed = false;
        }

        if self.landed
            && self.vel[0] * self.vel[0] + self.vel[2] * self.vel[2] < REST_SPEED * REST_SPEED
        {
            self.vel[0] = 0.0;
            self.vel[2] = 0.0;
            self.done = true;
        }
    }
}

/// Does the box with feet at `pos` overlap a solid cell? Anything below y = 0 counts as solid (the world floor).
fn overlaps(pos: [f32; 3], solid: &impl Fn(i32, i32, i32) -> bool) -> bool {
    let eps = 1e-4;
    let (x0, x1) = (pos[0] - HALF, pos[0] + HALF - eps);
    let (z0, z1) = (pos[2] - HALF, pos[2] + HALF - eps);
    let (y0, y1) = (pos[1], pos[1] + HEIGHT - eps);
    if y0 < 0.0 {
        return true;
    }
    for x in x0.floor() as i32..=x1.floor() as i32 {
        for y in y0.floor() as i32..=y1.floor() as i32 {
            for z in z0.floor() as i32..=z1.floor() as i32 {
                if solid(x, y, z) {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor of solid cells at y = 4 (top at 5) across a 20 by 20 area, and nothing else.
    fn floor_at_five(x: i32, y: i32, z: i32) -> bool {
        y <= 4 && (0..20).contains(&x) && (0..20).contains(&z)
    }

    fn fly(t: &mut Toss, seconds: f32, solid: impl Fn(i32, i32, i32) -> bool + Copy) {
        t.run(seconds, solid);
    }

    #[test]
    fn a_throw_arcs_up_then_comes_down_on_the_floor() {
        let mut t = Toss::launch([10.0, 7.0, 10.0], [4.0, 3.0, 0.0], floor_at_five).unwrap();
        let mut peak = t.pos[1];
        let mut time = 0.0;
        while !t.done && time < 10.0 {
            time += TICK;
            fly(&mut t, time, floor_at_five);
            peak = peak.max(t.pos[1]);
        }
        assert!(t.done, "it comes to rest");
        assert!(peak > 7.2, "it rises above the throw point: {peak}");
        assert!(
            (t.pos[1] - 5.0).abs() < 1e-4,
            "it rests on the top of the floor: {}",
            t.pos[1]
        );
        assert!(t.pos[0] > 10.5, "it travels forward: {}", t.pos[0]);
    }

    #[test]
    fn it_bounces_and_then_stops_within_about_two_seconds() {
        let mut t = Toss::launch([10.0, 9.0, 10.0], [0.0, 0.0, 0.0], floor_at_five).unwrap();
        fly(&mut t, 2.0, floor_at_five);
        assert!(t.done, "a drop from 4 blocks settles within 2 s");
        assert!(t.bounces >= 1, "it bounces at least once");
        assert!(t.bounces <= MAX_BOUNCES);
    }

    #[test]
    fn a_wall_stops_the_sideways_speed() {
        // Solid column at x = 14 from the floor up to y = 12.
        let wall = |x: i32, y: i32, z: i32| {
            floor_at_five(x, y, z) || (x == 14 && (5..12).contains(&y) && (0..20).contains(&z))
        };
        let mut t = Toss::launch([10.0, 5.5, 10.0], [8.0, 0.0, 0.0], wall).unwrap();
        fly(&mut t, 1.5, wall);
        assert!(
            t.pos[0] + HALF <= 14.0 + 1e-3,
            "it never enters the wall: {}",
            t.pos[0]
        );
        assert!(t.pos[0] > 13.0, "it reaches the wall: {}", t.pos[0]);
    }

    #[test]
    fn the_same_throw_gives_the_same_place_at_any_frame_rate() {
        let run_with_frames = |frame: f32| {
            let mut t = Toss::launch([10.0, 7.0, 10.0], [4.0, 3.0, 1.0], floor_at_five).unwrap();
            let mut time = 0.0;
            while !t.done && time < 6.0 {
                time += frame;
                t.run(time, floor_at_five);
            }
            t
        };
        let fast = run_with_frames(1.0 / 144.0);
        let slow = run_with_frames(1.0 / 30.0);
        assert_eq!(fast.pos, slow.pos);
        assert_eq!(fast.bounces, slow.bounces);
        assert_eq!(fast.clock, slow.clock);
    }

    #[test]
    fn the_drawn_position_blends_between_ticks() {
        let mut t = Toss::launch([10.0, 7.0, 10.0], [4.0, 0.0, 0.0], floor_at_five).unwrap();
        t.run(TICK, floor_at_five);
        assert_eq!(t.clock, TICK);
        // Half way into the next tick the drawn x is half way between the last two ticks.
        let half = t.shown(TICK * 1.5);
        let mid = (t.prev[0] + t.pos[0]) * 0.5;
        assert!((half[0] - mid).abs() < 1e-5, "{} vs {}", half[0], mid);
        // Right at a tick it is the tick before (the standard one-tick lag of a fixed step), and one tick on it is `pos`.
        assert_eq!(t.shown(TICK)[0], t.prev[0]);
        assert_eq!(t.shown(TICK * 2.0)[0], t.pos[0]);
    }

    #[test]
    fn a_throw_from_inside_a_block_is_refused() {
        let block = |x: i32, y: i32, z: i32| floor_at_five(x, y, z) || (x, y, z) == (10, 5, 10);
        assert!(Toss::launch([10.5, 5.2, 10.5], [0.0, 0.0, 0.0], block).is_none());
        assert!(Toss::launch([10.5, 5.2, 12.5], [0.0, 0.0, 0.0], block).is_some());
    }

    #[test]
    fn friction_brings_a_sliding_body_to_rest() {
        let mut t = Toss::launch([10.0, 5.0, 10.0], [6.0, 0.0, 0.0], floor_at_five).unwrap();
        fly(&mut t, 4.0, floor_at_five);
        assert!(t.done);
        assert!(
            t.pos[0] - 10.0 < 6.0,
            "friction slows it well short of the free flight distance"
        );
    }
}
