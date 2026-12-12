//! A small figure that floats beside the player and follows them: where it should be (`anchor`), how it gets there
//! without stutter (`Follow::step`), and its bob. The game decides what the figure is and draws it; this file is only
//! the motion, so it holds no game names.
//!
//! Smoothing is exponential damping, `1 - exp(-rate * dt)` of the gap closed each frame, so the motion is the same at
//! 30 fps and at 240 fps. The gap is also held under `max_lag`, so a fast flight cannot leave the figure far behind.
//! A jump bigger than `snap` (a teleport, a seed switch, a respawn) or a long frame gap places the figure at once
//! instead of sliding it across the world.

use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// How the figure sits beside the player and how it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    /// Blocks to the side of the eye: positive is right, negative left.
    pub side: f32,
    /// Blocks behind the eye along the horizontal view direction.
    pub back: f32,
    /// Blocks above the eye (negative is below).
    pub up: f32,
    /// Damping rate of the position, per second. Higher catches up faster.
    pub rate: f32,
    /// Damping rate of the facing, per second.
    pub turn_rate: f32,
    /// The figure is never further than this from its anchor.
    pub max_lag: f32,
    /// A jump of the anchor bigger than this places the figure at once.
    pub snap: f32,
    /// Height of the bob in blocks (0 holds it still).
    pub bob: f32,
}

impl Default for Spec {
    fn default() -> Self {
        Spec {
            side: 0.85,
            back: 0.55,
            up: -0.35,
            rate: 7.0,
            turn_rate: 6.0,
            max_lag: 2.5,
            snap: 10.0,
            bob: 0.07,
        }
    }
}

/// A frame gap longer than this (a stall, a load, a window brought back) places the figure rather than sliding it.
const LONG_GAP: f32 = 0.5;

/// Where the figure wants to be: beside and a little behind the eye, turned with the horizontal view direction only,
/// so looking up or down does not swing it.
pub fn anchor(eye: Vec3, fwd: Vec3, spec: &Spec) -> Vec3 {
    let f = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::Z);
    let right = Vec3::new(-f.z, 0.0, f.x);
    eye + right * spec.side - f * spec.back + Vec3::Y * spec.up
}

/// The figure's motion state.
#[derive(Clone, Copy, Debug, Default)]
pub struct Follow {
    /// Where it is, without the bob. None until it is first placed.
    pos: Option<Vec3>,
    /// The anchor last frame, to tell a jump from a walk.
    last: Vec3,
    /// Its facing about the vertical axis: 0 faces +z.
    yaw: f32,
    /// When it was last stepped, to tell a gap in drawing from a frame.
    was: f32,
}

impl Follow {
    /// Forgets the place, so the next step places the figure at its anchor.
    pub fn reset(&mut self) {
        self.pos = None;
    }

    /// Moves the figure one frame toward `target` (from `anchor`) and turns it toward `face` (a horizontal
    /// direction). `now` is a clock in seconds; the frame's length is the time since the last step. Returns where to draw it, with the bob, and its facing.
    pub fn step(&mut self, target: Vec3, face: Vec3, now: f32, spec: &Spec) -> (Vec3, f32) {
        let goal_yaw = face.x.atan2(face.z);
        let dt = now - self.was;
        self.was = now;
        let jumped = target.distance(self.last) > spec.snap;
        self.last = target;
        let pos = match self.pos {
            Some(p) if !jumped && (0.0..=LONG_GAP).contains(&dt) => {
                let k = 1.0 - (-spec.rate * dt).exp();
                let mut p = p + (target - p) * k;
                let off = p - target;
                if off.length() > spec.max_lag {
                    p = target + off.normalize() * spec.max_lag;
                }
                let k = 1.0 - (-spec.turn_rate * dt).exp();
                self.yaw += wrap(goal_yaw - self.yaw) * k;
                p
            }
            _ => {
                self.yaw = goal_yaw;
                target
            }
        };
        self.pos = Some(pos);
        (pos + Vec3::Y * bob(now, spec.bob), self.yaw)
    }
}

/// The bob at `now`: a slow sine, `height` blocks either way.
pub fn bob(now: f32, height: f32) -> f32 {
    height * (now * 2.1).sin()
}

/// An angle brought into -PI..PI, so a turn goes the short way round.
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    fn still() -> Spec {
        Spec {
            bob: 0.0,
            ..Spec::default()
        }
    }

    /// The same walk at 30 and at 240 frames a second ends in the same place.
    #[test]
    fn damping_does_not_depend_on_frame_rate() {
        let spec = still();
        let run = |fps: f32| {
            let mut f = Follow::default();
            let dt = 1.0 / fps;
            let mut t = 0.0;
            f.step(Vec3::ZERO, Vec3::Z, t, &spec);
            let mut out = Vec3::ZERO;
            while t < 1.0 {
                t += dt;
                out = f.step(Vec3::new(1.0, 0.0, 0.0), Vec3::Z, t, &spec).0;
            }
            out
        };
        assert!(run(30.0).distance(run(240.0)) < 0.01);
    }

    #[test]
    fn a_teleport_snaps_and_a_step_slides() {
        let spec = still();
        let mut f = Follow::default();
        f.step(Vec3::ZERO, Vec3::Z, 0.0, &spec);
        let (p, _) = f.step(Vec3::new(0.3, 0.0, 0.0), Vec3::Z, 0.016, &spec);
        assert!(p.x > 0.0 && p.x < 0.3, "a small step slides: {p}");
        let far = Vec3::new(500.0, 80.0, -300.0);
        let (p, _) = f.step(far, Vec3::Z, 0.032, &spec);
        assert_eq!(p, far, "a teleport places it at once");
    }

    #[test]
    fn a_fast_flight_never_leaves_it_far_behind() {
        let spec = still();
        let mut f = Follow::default();
        let mut t = 0.0;
        for i in 0..200 {
            t += 0.016;
            // 60 blocks a second: about a block a frame, under the snap.
            let target = Vec3::new(i as f32, 0.0, 0.0);
            let (p, _) = f.step(target, Vec3::Z, t, &spec);
            assert!(p.distance(target) <= spec.max_lag + 1e-4);
        }
    }

    #[test]
    fn a_gap_in_drawing_places_it_again() {
        let spec = still();
        let mut f = Follow::default();
        f.step(Vec3::ZERO, Vec3::Z, 0.0, &spec);
        let (p, _) = f.step(Vec3::new(3.0, 0.0, 0.0), Vec3::Z, 5.0, &spec);
        assert_eq!(p, Vec3::new(3.0, 0.0, 0.0));
    }

    #[test]
    fn it_turns_the_short_way() {
        assert!((wrap(1.9 * PI) + 0.1 * PI).abs() < 1e-4);
    }

    #[test]
    fn the_anchor_sits_right_and_behind() {
        let spec = still();
        let a = anchor(Vec3::ZERO, Vec3::Z, &spec);
        // Looking along +z, right is -x in a right-handed frame with y up.
        assert!(a.x < 0.0 && a.z < 0.0 && a.y < 0.0, "{a}");
    }
}
