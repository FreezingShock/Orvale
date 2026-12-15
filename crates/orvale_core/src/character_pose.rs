//! The poses of the character screen: a breathing, looking-about stance, and one idle of each race's own (`race::Idle`).
//! Each is a pure function of time, so a capture at a fixed time is the same on every run. The figure holds its race's
//! first kit item in the right hand; the right arm carries it forward, and the idle moves on top of that.

use crate::character::Kind;
use crate::race::{self, Idle};
use terrane_core::anim::{Pose, ARM_L, ARM_R, FORE_L, FORE_R, HEAD, HIPS, LEG_L, LEG_R, TORSO};

/// A smooth rise from 0 to 1 over `a..b`, and 0 outside it before `a`, 1 after `b`.
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A pulse: up over `a..b`, held, down over `c..d`.
fn pulse(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    ramp(t, a, b) - ramp(t, c, d)
}

/// The race's idle pose at time `t` seconds, facing `facing` (a yaw), at `size` (1 = as built).
pub fn idle(kind: Kind, t: f32, facing: f32, size: f32) -> Pose {
    let mut p = Pose {
        facing,
        size,
        ..Pose::default()
    };
    // Breathing, a slow look about, and a little sway of the free arm.
    let breath = (t * 1.7).sin();
    p.joints[TORSO].swing = 0.015 * breath;
    p.joints[HEAD].twist = 0.16 * (t * 0.5).sin();
    p.joints[HEAD].swing = 0.03 * (t * 0.9).sin();
    p.joints[ARM_L].swing = 0.04 * (t * 1.7 + 1.0).sin();
    p.joints[ARM_L].spread = 0.05;
    p.joints[LEG_L].spread = 0.04;
    p.joints[LEG_R].spread = 0.04;
    // The carry: the right arm up and forward for the item in the fist.
    p.joints[ARM_R].swing = 0.55;
    p.joints[FORE_R].swing = 0.45;
    match race::of(kind).idle {
        Idle::PickaxeTap => {
            // Every 3.4 s: the lamp arm lifts, then the pick comes up and taps the floor twice.
            let c = t.rem_euclid(3.4);
            let lamp = pulse(c, 0.1, 0.7, 2.6, 3.2);
            p.joints[ARM_L].swing = 0.9 * lamp;
            p.joints[FORE_L].swing = 0.5 * lamp;
            let tap = |a: f32| pulse(c, a, a + 0.18, a + 0.22, a + 0.4);
            let up = pulse(c, 0.8, 1.2, 2.3, 2.6);
            let hit = tap(1.3) + tap(1.7);
            p.joints[ARM_R].swing = 0.55 + 0.7 * up - 0.5 * hit;
            p.joints[FORE_R].swing = 0.45 + 0.3 * up;
            p.joints[TORSO].swing += 0.08 * hit;
        }
        Idle::HammerStrike => {
            // Every 1.7 s: the hammer arm rises, comes down hard, and the body follows it.
            let c = t.rem_euclid(1.7);
            let up = ramp(c, 0.0, 0.7) - ramp(c, 0.7, 0.8);
            let down = ramp(c, 0.7, 0.8) - ramp(c, 1.0, 1.5);
            p.joints[ARM_R].swing = 0.55 + 0.9 * up - 0.45 * down;
            p.joints[FORE_R].swing = 0.45 + 0.4 * up;
            p.joints[TORSO].swing += 0.16 * down - 0.05 * up;
            p.joints[ARM_L].swing = 0.5;
            p.joints[FORE_L].swing = 0.4;
            p.joints[HIPS].swing = 0.02 * down;
        }
        Idle::BladeCheck => {
            // Every 5.5 s: the blade is drawn a hand's width, let fall, and the Warden scans to both sides.
            let c = t.rem_euclid(5.5);
            let draw = pulse(c, 0.4, 1.1, 1.7, 2.1);
            p.joints[ARM_R].swing = 0.55 + 0.45 * draw;
            p.joints[FORE_R].swing = 0.45 + 0.7 * draw;
            p.joints[HEAD].twist =
                0.5 * (ramp(c, 2.6, 3.4) - ramp(c, 3.4, 4.0) * 2.0 + ramp(c, 4.0, 4.8));
            p.joints[TORSO].swing += 0.04 * draw;
        }
        Idle::SeedSift => {
            // The left hand cups seed in front of the chest and turns it over; the head tilts to look.
            p.joints[ARM_L].swing = 0.8;
            p.joints[ARM_L].spread = 0.18;
            p.joints[FORE_L].swing = 0.9 + 0.12 * (t * 2.4).sin();
            p.joints[HEAD].swing = 0.14 + 0.04 * (t * 1.1).sin();
            p.joints[HEAD].twist = 0.1 * (t * 0.4).sin();
            p.joints[ARM_R].swing = 0.25;
            p.joints[FORE_R].swing = 0.2;
        }
        Idle::LineCast => {
            // Every 6.5 s: a cast out and forward, a long wait with the rod held out, then a short reel in.
            let c = t.rem_euclid(6.5);
            let cast = pulse(c, 0.3, 0.6, 0.6, 0.9);
            let out = ramp(c, 0.7, 1.1) - ramp(c, 5.6, 6.3);
            p.joints[ARM_R].swing = 0.55 + 0.75 * cast + 0.25 * out;
            p.joints[FORE_R].swing = 0.45 - 0.2 * cast + 0.1 * out;
            let reel = pulse(c, 4.6, 4.8, 5.4, 5.6) * (c * 14.0).sin();
            p.joints[FORE_L].swing = 0.6 + 0.3 * reel;
            p.joints[ARM_L].swing = 0.5;
            p.joints[HEAD].swing = 0.05 * out;
        }
    }
    p
}

/// The item key each race holds on the character screen: the first piece of its kit.
pub fn held_key(kind: Kind) -> &'static str {
    race::of(kind).gear[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_idle_moves_and_stays_finite() {
        for k in Kind::ALL {
            let mut seen = Vec::new();
            for i in 0..400 {
                let p = idle(k, i as f32 * 0.05, 0.0, 1.0);
                for j in p.joints {
                    assert!(j.swing.is_finite() && j.twist.is_finite() && j.spread.is_finite());
                    assert!(j.swing.abs() < 2.4, "{k:?} swings too far");
                }
                seen.push(p.joints.iter().map(|j| j.swing + j.twist).sum::<f32>());
            }
            let (lo, hi) = seen
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
            assert!(hi - lo > 0.2, "{k:?} idle does not move");
        }
    }

    #[test]
    fn the_same_time_gives_the_same_pose() {
        assert_eq!(
            idle(Kind::Warden, 3.3, 1.0, 1.0),
            idle(Kind::Warden, 3.3, 1.0, 1.0)
        );
    }

    #[test]
    fn every_held_item_exists() {
        for k in Kind::ALL {
            let key = held_key(k);
            assert!(
                crate::gameplay::data::item(key).is_some()
                    || crate::gameplay::inventory::find_giveable(key).is_some(),
                "{key}"
            );
        }
    }
}
