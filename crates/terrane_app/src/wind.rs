//! Wind and touch: what the plant and leaf shaders need to move grass, flowers and leaf cards. The work is all in the
//! vertex shaders (`fine.wgsl` for plants, `shader.wgsl` for leaf cards); this file only packs a few numbers a frame.
//!
//! * **Wind**: a direction, a strength and a clock. Gusts are travelling bands along the direction, so a field is
//!   swept by a wave you can watch cross it. Strength is the input the weather drives: call [`Wind::set_strength`]
//!   (0 still, 0.5 a breeze, 1 a gale). It eases, so a front arriving builds up and a calm settles. Nothing else
//!   here knows about weather.
//! * **Touch**: up to [`PUSHERS`] bodies (the player first, then the nearest creatures) bend the plants round their
//!   feet. A plant leans away and ducks a little, and springs back as the body moves on, with no state: it is a
//!   pure function of where the bodies are this frame.
//! * **Shake**: a hit on a tree rattles the leaf cards round the hit for about a second, and sheds a few leaves as
//!   particles (`terrane_core::particles`, their own small pool).
//!
//! `TERRANE_WIND=off` turns all three off (plants keep the old fixed sway). `TERRANE_TOUCH=off` turns off the
//! bending and shaking only. Capture runs hold the clock still so a shot repeats.

use terrane_core::particles::{hash, Burst, Curve, Place, Pool, Shape};

/// Bodies that bend plants at once: the player and the nearest few creatures.
pub const PUSHERS: usize = 4;
/// A body bends plants within this many blocks of its feet.
pub const PUSH_RADIUS: f32 = 1.25;
/// How long a rattle lasts, in seconds.
const SHAKE_SECONDS: f32 = 1.1;
/// The wind a new world starts with: a light breeze.
pub const CALM: f32 = 0.35;
/// The leaf pool's size.
const CAP: usize = 160;

/// A few leaves shaken loose: flat green-brown flecks that fall slowly and sway as they drop.
const SHED: Burst = Burst {
    count: 7,
    shape: Shape::Disc { radius: 1.1 },
    speed: [0.2, 0.9],
    push: [0.0, 0.5, 0.0],
    jitter: 0.5,
    life: [1.1, 1.9],
    size: [0.05, 0.085],
    colors: &[],
    fade: None,
    gravity: 2.2,
    drag: 2.6,
    glow: false,
    streak: 0.0,
    stretch: 0.0,
    curve: Curve::Shrink,
    opacity: 1.0,
    delay: [0.0, 0.0],
};

/// The numbers the shaders read, ready to copy into `Globals`.
pub struct Packed {
    /// Wind direction x and z (a unit vector), strength, and the wind's own clock in seconds.
    pub wind: [f32; 4],
    /// Four bending bodies (feet xyz, radius; radius 0 is an empty slot), then the shake (xyz, strength 0 to 1).
    pub touch: [[f32; 4]; PUSHERS + 1],
}

pub struct Wind {
    /// Strength the weather asked for, and the eased strength the shaders get.
    target: f32,
    strength: f32,
    /// Direction the wind blows toward, radians. It wanders a little so gusts do not always cross the same way.
    heading: f32,
    clock: f32,
    on: bool,
    touch: bool,
    shake_at: [f32; 3],
    shake: f32,
    /// Leaves shaken loose by a hit.
    pub leaves: Pool,
}

impl Default for Wind {
    fn default() -> Self {
        Self::new()
    }
}

impl Wind {
    pub fn new() -> Self {
        let off = std::env::var("TERRANE_WIND").as_deref() == Ok("off");
        Self {
            target: CALM,
            strength: CALM,
            heading: 0.6,
            clock: 0.0,
            on: !off,
            touch: !off && std::env::var("TERRANE_TOUCH").as_deref() != Ok("off"),
            shake_at: [0.0; 3],
            shake: 0.0,
            leaves: Pool::with_cap(CAP),
        }
    }

    /// The weather's input: how hard the wind blows, 0 (still) to 1.5 (a storm). It is eased toward in `step`.
    pub fn set_strength(&mut self, s: f32) {
        self.target = s.clamp(0.0, 1.5);
    }

    /// The direction the wind blows toward, as radians round the up axis. The weather may set it with a front.
    pub fn set_heading(&mut self, radians: f32) {
        self.heading = radians;
    }

    /// The strength the shaders see now (after easing).
    pub fn strength(&self) -> f32 {
        self.strength
    }

    /// Holds the clock still and the strength fixed, for capture runs (`+wind=<strength>` presets, TERRANE_WIND_T).
    pub fn freeze(&mut self, strength: f32, clock: f32) {
        self.target = strength;
        self.strength = strength;
        self.clock = clock;
    }

    /// A tree was hit at `at` (a leaf cell, or the leaves above the log): rattle the cards round it and drop a few
    /// leaves tinted `rgb`. `power` is 0 to 1: a swing of the axe is more than a tap of the hand.
    pub fn rattle(&mut self, at: [f32; 3], rgb: [u8; 3], power: f32) {
        if !self.touch {
            return;
        }
        // No canopy shake (Nate, 18 Dec): breaking a leaf used to rattle every card within 7 blocks, which read as the
        // whole tree shaking and cost a burst of work on a block break. Only a few shed leaves fall now.
        let n = (SHED.count as f32 * (0.4 + 0.6 * power)).round() as u16;
        let place = Place::yaw(
            [at[0], at[1] - 0.3, at[2]],
            hash(self.leaves.spin, 3, 11) * 6.283,
        );
        SHED.emit_count(&mut self.leaves, &place, n, Some(rgb));
    }

    /// One frame. `running` is false while paused or in a capture, which holds the clock.
    pub fn step(&mut self, dt: f32, running: bool) {
        let k = 1.0 - (-dt / 2.5).exp();
        self.strength += (self.target - self.strength) * k;
        if running {
            self.clock = (self.clock + dt) % 10_000.0;
        }
        if running {
            self.shake = (self.shake - dt / SHAKE_SECONDS).max(0.0);
            self.leaves.step(dt);
        }
    }

    /// The numbers for this frame: `bodies` are feet positions, the player first, then creatures nearest first.
    pub fn pack(&self, bodies: &[[f32; 3]]) -> Packed {
        if !self.on {
            return Packed {
                wind: [0.0; 4],
                touch: [[0.0; 4]; PUSHERS + 1],
            };
        }
        let mut touch = [[0.0f32; 4]; PUSHERS + 1];
        if self.touch {
            for (slot, b) in touch.iter_mut().zip(bodies.iter().take(PUSHERS)) {
                *slot = [b[0], b[1], b[2], PUSH_RADIUS];
            }
            if self.shake > 0.0 {
                // Eased out, so the rattle dies down rather than stopping.
                let s = self.shake * self.shake * (3.0 - 2.0 * self.shake);
                touch[PUSHERS] = [self.shake_at[0], self.shake_at[1], self.shake_at[2], s];
            }
        }
        Packed {
            wind: [
                self.heading.cos(),
                self.heading.sin(),
                self.strength,
                self.clock,
            ],
            touch,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strength_eases_toward_the_weather() {
        let mut w = Wind::new();
        w.set_strength(1.0);
        for _ in 0..600 {
            w.step(1.0 / 60.0, true);
        }
        assert!((w.strength() - 1.0).abs() < 0.02);
    }

    #[test]
    fn a_rattle_sheds_leaves_and_fades() {
        let mut w = Wind::new();
        w.touch = true;
        w.rattle([0.0, 60.0, 0.0], [60, 120, 40], 1.0);
        assert!(!w.leaves.is_empty());
        assert_eq!(w.pack(&[]).touch[PUSHERS][3], 0.0);
        for _ in 0..120 {
            w.step(1.0 / 60.0, true);
        }
        assert_eq!(w.pack(&[]).touch[PUSHERS][3], 0.0);
        assert!(w.leaves.is_empty());
    }

    #[test]
    fn bodies_fill_slots_and_extra_bodies_are_dropped() {
        let mut w = Wind::new();
        w.touch = true;
        let bodies = [[1.0, 2.0, 3.0]; 7];
        let p = w.pack(&bodies);
        assert_eq!(p.touch[0], [1.0, 2.0, 3.0, PUSH_RADIUS]);
        assert_eq!(p.touch[PUSHERS - 1][3], PUSH_RADIUS);
        assert_eq!(p.touch[PUSHERS][3], 0.0);
    }
}
