//! One motion system for every open, close, slide and reveal in the menus and the HUD.
//!
//! Everything that moves on screen takes its timing from here: the same durations, the same easings, and the same
//! rules for interrupting a move. The module is pure maths. It has no egui and no clock: a caller passes the frame's
//! `dt` in seconds, so a capture can hold any moment exactly and the tests run without a window.
//!
//! The pieces:
//! - Durations (`FAST`, `BASE`, `SLOW`, `CLOSE`) and the stagger gap (`STAGGER`). Opens use `BASE` or `SLOW`; closes
//!   use `CLOSE`, so a panel never lingers behind the key that shut it.
//! - Easings: `out_cubic` (fast, then settles), `in_cubic` (slow start, for leaving), `out_back` (a small overshoot,
//!   for pops), and `smooth` (an S-curve, for things that move across the screen).
//! - `Tween`: a timeline that can be played forward or back from wherever it is. Reversing never restarts it, so a
//!   press in the middle of an open carries on from there. Its `linear` progress is what the caller eases.
//! - `stagger`: several items coming in one after another inside one progress value.
//! - `spring`: a damped spring step, for the liquid morphs that overshoot a little.

/// Seconds for quick feedback: a hover, a small chip, a tooltip.
pub const FAST: f32 = 0.12;
/// Seconds for a panel or page to open.
pub const BASE: f32 = 0.24;
/// Seconds for a large reveal: a debug panel, a ring that fills.
pub const SLOW: f32 = 0.5;
/// Seconds for a panel to close. Quicker than opening, so the close never trails the key press.
pub const CLOSE: f32 = 0.16;
/// The most one item starts after the one before it, in a stagger, as a share of the whole move.
pub const STAGGER: f32 = 0.03;

/// Fast at first, slowing into place. `t` is clamped to 0 to 1.
pub fn out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Slow at first, then quick. For things that leave.
pub fn in_cubic(t: f32) -> f32 {
    t.clamp(0.0, 1.0).powi(3)
}

/// Out with a small overshoot past 1 before it settles. `t` is clamped to 0 to 1.
pub fn out_back(t: f32) -> f32 {
    const C1: f32 = 1.70158;
    const C3: f32 = C1 + 1.0;
    let x = t.clamp(0.0, 1.0) - 1.0;
    1.0 + C3 * x * x * x + C1 * x * x
}

/// An S-curve: slow, quick through the middle, slow again. For slides across the screen.
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// A move that can be played forward or back from wherever it is.
///
/// `progress` runs from `-lead` (a delay before the move starts) to 1 (fully shown). It moves toward 1 when the
/// tween is going to shown, and toward 0 when going to hidden, and stops at the end it was heading for. Opening
/// takes `open` seconds for a full move and closing takes `close` seconds, so a close can be quicker than an open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    progress: f32,
    /// How far before 0 the move may start: a delay, as a share of the move (0 for none).
    lead: f32,
    open: f32,
    close: f32,
    /// +1 going to shown, -1 going to hidden, 0 at rest.
    dir: f32,
}

impl Default for Tween {
    /// Hidden and at rest, with the usual open and close times.
    fn default() -> Tween {
        Tween::new(BASE, CLOSE)
    }
}

impl Tween {
    /// A tween that is hidden and at rest. `open` and `close` are full-move durations in seconds.
    pub const fn new(open: f32, close: f32) -> Tween {
        Tween {
            progress: 0.0,
            lead: 0.0,
            open,
            close,
            dir: 0.0,
        }
    }

    /// The same tween, with the move held back: it waits `delay` seconds (out of the open time) before it begins.
    pub fn delayed(mut self, delay: f32) -> Tween {
        self.lead = if self.open > 0.0 {
            delay / self.open
        } else {
            0.0
        };
        self.progress = -self.lead;
        self
    }

    /// Head for shown (`true`) or hidden (`false`) from where it is now. Calling it again with the same value does
    /// nothing, so a caller can set the direction every frame.
    pub fn go(&mut self, shown: bool) {
        self.dir = if shown { 1.0 } else { -1.0 };
    }

    /// Put it at rest at `p` (0 to 1), for a capture that holds a moment. It stops moving.
    pub fn pose(&mut self, p: f32) {
        self.progress = p.clamp(0.0, 1.0);
        self.dir = 0.0;
    }

    /// Advance by `dt` seconds. Returns true while it is still moving, so a caller asks for a repaint only then. A
    /// non-finite or negative `dt` is ignored.
    pub fn step(&mut self, dt: f32) -> bool {
        if self.dir == 0.0 {
            return false;
        }
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let span = if self.dir > 0.0 {
            self.open
        } else {
            self.close
        };
        if span <= 0.0 {
            self.progress = if self.dir > 0.0 { 1.0 } else { -self.lead };
        } else {
            self.progress += self.dir * dt / span;
        }
        // Stop at the end it was heading for, and only that end: a step that does not move never ends a move.
        if self.dir > 0.0 && self.progress >= 1.0 {
            self.progress = 1.0;
            self.dir = 0.0;
        } else if self.dir < 0.0 && self.progress <= -self.lead {
            self.progress = -self.lead;
            self.dir = 0.0;
        }
        self.dir != 0.0
    }

    /// The raw progress, held between 0 and 1. A delay reads as 0 until it has passed.
    pub fn linear(&self) -> f32 {
        self.progress.clamp(0.0, 1.0)
    }

    /// The progress through an easing curve, held between 0 and 1.
    pub fn eased(&self, curve: fn(f32) -> f32) -> f32 {
        curve(self.linear())
    }

    /// True while the move is running.
    pub fn moving(&self) -> bool {
        self.dir != 0.0
    }

    /// True when it is at rest fully shown.
    pub fn shown(&self) -> bool {
        self.dir == 0.0 && self.progress >= 1.0
    }

    /// True when it is at rest hidden, or still waiting on its delay.
    pub fn hidden(&self) -> bool {
        self.dir == 0.0 && self.progress <= 0.0
    }
}

/// How far item `index` of `count` has come in, from 0 to 1, as the whole move `p` (0 to 1) runs. Items start one
/// after another, `STAGGER` apart at most, and the last item lands exactly as the move finishes: every item is in at
/// `p` = 1 and none is in at 0. Each item eases out on its own span.
pub fn stagger(index: usize, count: usize, p: f32) -> f32 {
    if count <= 1 {
        return out_cubic(p);
    }
    let step = STAGGER.min(0.5 / (count - 1) as f32);
    let window = 1.0 - step * (count - 1) as f32;
    out_cubic((p - index as f32 * step) / window)
}

/// Advance a damped spring one frame. `value` moves toward `target`, with stiffness `k` (per second squared) and
/// damping `c` (per second). It takes steps of at most 1/30 s, so a long frame cannot make it unstable. Returns the
/// new `(value, velocity)`; the caller stores them.
pub fn spring(value: f32, velocity: f32, target: f32, dt: f32, k: f32, c: f32) -> (f32, f32) {
    const MAX_STEP: f32 = 1.0 / 30.0;
    let (mut v, mut vel) = (value, velocity);
    let mut left = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    while left > 0.0 {
        let h = left.min(MAX_STEP);
        let force = (target - v) * k - c * vel;
        vel += force * h;
        v += vel * h;
        left -= h;
    }
    (v, vel)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(t: &mut Tween, secs: f32) {
        let mut left = secs;
        while left > 0.0 {
            let h = left.min(1.0 / 60.0);
            t.step(h);
            left -= h;
        }
    }

    #[test]
    fn the_easings_start_at_0_and_end_at_1() {
        for f in [out_cubic, in_cubic, smooth, out_back] {
            assert!(f(0.0).abs() < 1e-6);
            assert!((f(1.0) - 1.0).abs() < 1e-6);
            assert!(
                (f(-3.0)).abs() < 1e-6 && (f(7.0) - 1.0).abs() < 1e-6,
                "clamped"
            );
        }
    }

    #[test]
    fn out_back_overshoots_and_the_others_do_not() {
        let peak = (0..=100)
            .map(|i| out_back(i as f32 / 100.0))
            .fold(0.0_f32, f32::max);
        assert!(peak > 1.0, "out_back should overshoot");
        for i in 0..=100 {
            let t = i as f32 / 100.0;
            assert!(out_cubic(t) <= 1.0 && smooth(t) <= 1.0 && in_cubic(t) <= 1.0);
        }
    }

    #[test]
    fn a_tween_opens_in_its_open_time_and_stops_at_rest() {
        let mut t = Tween::new(BASE, CLOSE);
        t.go(true);
        run(&mut t, BASE * 0.5);
        assert!((t.linear() - 0.5).abs() < 0.02);
        assert!(t.moving());
        run(&mut t, BASE);
        assert!(t.shown());
        assert!(!t.moving(), "a settled tween must stop asking for frames");
    }

    #[test]
    fn a_close_uses_its_own_quicker_time() {
        let mut t = Tween::new(BASE, CLOSE);
        t.pose(1.0);
        t.go(false);
        run(&mut t, CLOSE);
        assert!(t.hidden(), "closes in CLOSE seconds, not BASE");
    }

    #[test]
    fn reversing_carries_on_from_where_it_is() {
        let mut t = Tween::new(BASE, BASE);
        t.go(true);
        run(&mut t, BASE * 0.5);
        let mid = t.linear();
        t.go(false);
        // The first step back must not jump: it is one small step from where it was, not a restart.
        t.step(1.0 / 120.0);
        assert!((t.linear() - mid).abs() < 0.04, "reversal restarted");
        assert!(t.linear() < mid, "it should be heading back");
        run(&mut t, BASE);
        assert!(t.hidden());
    }

    #[test]
    fn a_delay_holds_the_move_back() {
        let mut t = Tween::new(BASE, BASE).delayed(0.12);
        t.go(true);
        run(&mut t, 0.1);
        assert_eq!(t.linear(), 0.0, "still waiting on its delay");
        run(&mut t, BASE + 0.12);
        assert!(t.shown());
    }

    #[test]
    fn a_bad_clock_reading_is_ignored() {
        let mut t = Tween::new(BASE, BASE);
        t.go(true);
        t.step(f32::NAN);
        t.step(-1.0);
        t.step(f32::INFINITY);
        assert_eq!(t.linear(), 0.0);
        assert!(t.moving());
    }

    #[test]
    fn a_pose_holds_a_capture_still() {
        let mut t = Tween::new(BASE, BASE);
        t.pose(0.4);
        assert!(!t.moving());
        assert!((t.linear() - 0.4).abs() < 1e-6);
        assert!(!t.step(1.0));
    }

    #[test]
    fn stagger_lands_every_item_at_the_end_and_none_at_the_start() {
        for count in [2, 5, 12, 40] {
            for i in 0..count {
                assert!(
                    stagger(i, count, 0.0).abs() < 1e-6,
                    "item {i} of {count} early"
                );
                assert!(
                    (stagger(i, count, 1.0) - 1.0).abs() < 1e-6,
                    "item {i} of {count} late"
                );
            }
        }
    }

    #[test]
    fn stagger_items_come_in_one_after_another() {
        let p = 0.5;
        let mut last = f32::MAX;
        for i in 0..10 {
            let v = stagger(i, 10, p);
            assert!(v <= last + 1e-6, "item {i} ahead of the one before it");
            last = v;
        }
    }

    #[test]
    fn a_spring_settles_on_its_target_without_running_away() {
        let (mut v, mut vel) = (0.0, 0.0);
        for _ in 0..600 {
            (v, vel) = spring(v, vel, 1.0, 1.0 / 60.0, 170.0, 22.0);
            assert!(v.is_finite() && v < 1.5);
        }
        assert!((v - 1.0).abs() < 1e-3 && vel.abs() < 1e-3);
    }

    #[test]
    fn a_long_frame_is_split_so_the_spring_stays_stable() {
        let (v, _) = spring(0.0, 0.0, 1.0, 5.0, 170.0, 22.0);
        assert!(v.is_finite() && (v - 1.0).abs() < 0.2);
    }
}
