//! Camera feel: a trauma-based shake, a smooth field-of-view kick and a smooth head-bob weight. Pure arithmetic, no
//! clock and no window: the caller passes the time step and reads the offsets back.
//!
//! Trauma is a number from 0 to 1 that events add to (a heavy landing, a crit, a slam) and that drains steadily.
//! The shake's size is trauma squared, so a small knock is barely there and a big one is clear, and it fades out
//! smoothly instead of cutting off. The wobble itself is a sum of sines at unrelated rates (no random numbers, so a
//! capture is repeatable).

/// Trauma drained per second: a full 1.0 settles in a little over a second.
pub const TRAUMA_DECAY: f32 = 0.85;
/// The most the view turns at full trauma, in radians: sideways, up and down, and rolled.
pub const MAX_YAW: f32 = 0.030;
pub const MAX_PITCH: f32 = 0.022;
pub const MAX_ROLL: f32 = 0.020;
/// The bow narrows the view by `ZOOM_IN` when fully drawn. Sprint widening is main's `snappy_feel` (`SPRINT_FOV` in player.rs), so
/// this one stays 0 rather than add to it.
pub const SPRINT_KICK: f32 = 0.0;
pub const ZOOM_IN: f32 = 0.09;
/// How fast the view width follows its goal, per second (a bigger number is snappier), and the bob weight's rate.
pub const FOV_RATE: f32 = 7.0;
pub const BOB_RATE: f32 = 6.0;

/// The state of the camera's feel.
#[derive(Clone, Copy, Debug, Default)]
pub struct CamFeel {
    trauma: f32,
    clock: f32,
    fov: f32,
    bob: f32,
}

impl CamFeel {
    pub fn new() -> CamFeel {
        CamFeel::default()
    }

    /// Add `amount` (0 to 1) of trauma. Several hits stack, up to 1.
    pub fn hit(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount.max(0.0)).min(1.0);
    }

    /// Keep the trauma at least at `level` (a capture holds a shake still for a screenshot).
    pub fn hold(&mut self, level: f32) {
        self.trauma = self.trauma.max(level.clamp(0.0, 1.0));
    }

    /// The trauma now, 0 to 1.
    pub fn trauma(&self) -> f32 {
        self.trauma
    }

    /// One step. `sprinting` and `pull` (a bow's draw, 0 to 1) set the view width goal when `fov_effects` is on;
    /// `walking` (0 to 1, how much the legs are going) is the goal of the head-bob weight.
    pub fn step(&mut self, dt: f32, sprinting: bool, pull: f32, walking: f32, fov_effects: bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.clock += dt;
        self.trauma = (self.trauma - TRAUMA_DECAY * dt).max(0.0);
        let goal = if fov_effects {
            SPRINT_KICK * f32::from(u8::from(sprinting)) - ZOOM_IN * pull.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.fov += (goal - self.fov) * (1.0 - (-FOV_RATE * dt).exp());
        self.bob += (walking.clamp(0.0, 1.0) - self.bob) * (1.0 - (-BOB_RATE * dt).exp());
    }

    /// The view width factor to multiply in, near 1.
    pub fn fov_factor(&self) -> f32 {
        1.0 + self.fov
    }

    /// How much of the head-bob to apply, 0 to 1: it eases in as the walk starts and out as it stops.
    pub fn bob_weight(&self) -> f32 {
        self.bob
    }

    /// The shake's turn this frame, in radians: (yaw, pitch, roll), scaled by `strength` (the player's slider).
    pub fn shake(&self, strength: f32) -> (f32, f32, f32) {
        let s = self.trauma * self.trauma * strength.max(0.0);
        if s <= 0.0 {
            return (0.0, 0.0, 0.0);
        }
        let t = self.clock;
        let wave = |a: f32, b: f32| 0.6 * (t * a).sin() + 0.4 * (t * b + 1.7).sin();
        (
            MAX_YAW * s * wave(37.0, 61.0),
            MAX_PITCH * s * wave(43.0, 71.0),
            MAX_ROLL * s * wave(31.0, 53.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trauma_stacks_caps_and_drains() {
        let mut c = CamFeel::new();
        c.hit(0.7);
        c.hit(0.7);
        assert_eq!(c.trauma(), 1.0);
        for _ in 0..120 {
            c.step(1.0 / 60.0, false, 0.0, 0.0, true);
        }
        assert_eq!(c.trauma(), 0.0);
        assert_eq!(c.shake(1.0), (0.0, 0.0, 0.0));
    }

    #[test]
    fn small_knocks_are_much_smaller_than_big_ones() {
        let mut small = CamFeel::new();
        let mut big = CamFeel::new();
        small.hit(0.2);
        big.hit(0.8);
        let m = |c: &CamFeel| c.shake(1.0).0.abs().max(c.shake(1.0).1.abs());
        // Squared: a quarter of the trauma is a sixteenth of the shake.
        assert!(m(&small) < m(&big) * 0.1 || m(&big) == 0.0);
    }

    #[test]
    fn shake_stays_inside_its_bounds_and_scales() {
        let mut c = CamFeel::new();
        c.hit(1.0);
        for _ in 0..200 {
            c.step(0.005, false, 0.0, 0.0, true);
            c.hit(1.0);
            let (y, p, r) = c.shake(1.0);
            assert!(y.abs() <= MAX_YAW && p.abs() <= MAX_PITCH && r.abs() <= MAX_ROLL);
            let (y2, _, _) = c.shake(0.5);
            assert!((y2 - y * 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn fov_kicks_on_sprint_zooms_on_draw_and_is_still_when_off() {
        let mut c = CamFeel::new();
        for _ in 0..120 {
            c.step(1.0 / 60.0, true, 0.0, 1.0, true);
        }
        assert!((c.fov_factor() - (1.0 + SPRINT_KICK)).abs() < 1e-3);
        for _ in 0..120 {
            c.step(1.0 / 60.0, false, 1.0, 1.0, true);
        }
        assert!((c.fov_factor() - (1.0 - ZOOM_IN)).abs() < 1e-3);
        for _ in 0..120 {
            c.step(1.0 / 60.0, true, 1.0, 1.0, false);
        }
        assert!((c.fov_factor() - 1.0).abs() < 1e-3);
    }

    #[test]
    fn the_fov_moves_smoothly() {
        let mut c = CamFeel::new();
        let mut last = c.fov_factor();
        for _ in 0..60 {
            c.step(1.0 / 60.0, true, 0.0, 1.0, true);
            let f = c.fov_factor();
            assert!(f - last < 0.01, "no jump larger than a hundredth a frame");
            last = f;
        }
    }

    #[test]
    fn the_bob_weight_eases_in_and_out() {
        let mut c = CamFeel::new();
        c.step(1.0 / 60.0, false, 0.0, 1.0, true);
        assert!(c.bob_weight() > 0.0 && c.bob_weight() < 0.2);
        for _ in 0..120 {
            c.step(1.0 / 60.0, false, 0.0, 1.0, true);
        }
        assert!(c.bob_weight() > 0.98);
    }
}
