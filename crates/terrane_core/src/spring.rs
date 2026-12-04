//! A damped spring: a value that is pulled towards a goal and settles on it, with a little overshoot when the
//! damping is under 1. The HUD uses it for things that should lag and settle rather than jump, such as an item
//! carried by the pointer. Pure arithmetic, no clock: the caller passes the time step.

/// Moves `pos` and `vel` one step towards `goal`. `k` is the stiffness (per second squared), `zeta` the damping
/// ratio (1 is critical, under 1 overshoots), and `dt` the step in seconds. The step is split into pieces of at most
/// 1/240 s, so a long frame stays stable however stiff the spring is.
pub fn step(pos: &mut f32, vel: &mut f32, goal: f32, k: f32, zeta: f32, dt: f32) {
    let steps = ((dt * 240.0).ceil() as u32).max(1);
    let c = 2.0 * zeta * k.sqrt();
    let h = dt / steps as f32;
    for _ in 0..steps {
        let acc = (goal - *pos) * k - *vel * c;
        *vel += acc * h;
        *pos += *vel * h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(k: f32, zeta: f32, seconds: f32) -> (f32, f32, f32) {
        let (mut pos, mut vel, mut peak) = (0.0_f32, 0.0_f32, 0.0_f32);
        let frames = (seconds * 60.0) as u32;
        for _ in 0..frames {
            step(&mut pos, &mut vel, 1.0, k, zeta, 1.0 / 60.0);
            peak = peak.max(pos);
        }
        (pos, vel, peak)
    }

    #[test]
    fn settles_on_the_goal() {
        let (pos, vel, _) = run(170.0, 0.6, 3.0);
        assert!((pos - 1.0).abs() < 1e-3, "pos {pos}");
        assert!(vel.abs() < 1e-2, "vel {vel}");
    }

    #[test]
    fn an_underdamped_spring_overshoots_and_a_critical_one_does_not() {
        let (_, _, under) = run(380.0, 0.5, 2.0);
        assert!(under > 1.0, "peak {under}");
        let (_, _, critical) = run(380.0, 1.0, 2.0);
        assert!(critical <= 1.0 + 1e-3, "peak {critical}");
    }

    #[test]
    fn a_long_frame_does_not_blow_up() {
        let (mut pos, mut vel) = (0.0_f32, 0.0_f32);
        for _ in 0..10 {
            step(&mut pos, &mut vel, 1.0, 520.0, 0.55, 0.5);
        }
        assert!(pos.is_finite() && vel.is_finite());
        assert!(pos.abs() < 100.0);
    }
}
