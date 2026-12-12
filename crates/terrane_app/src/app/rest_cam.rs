//! The camera while the player lies in bed: it pulls out from the player's own view, circles the bed slowly, looking
//! down at the sleeper, and glides back onto the player's view on getting up. It pulls in where a wall or ceiling would
//! come between it and the bed, so a small room keeps the camera inside. The timing (how much circle, how far round)
//! comes from the game's sleep; this file is only the geometry.
use glam::Vec3;
use terrane_core::player::Blocks;

/// How far from the bed's middle the camera circles, in blocks, when nothing is in the way.
pub const RADIUS: f32 = 3.8;
/// How high the camera looks down from, as an angle above level (radians).
pub const ELEVATION: f32 = 0.72;
/// The camera looks at a point this far above the blanket (the sleeper's chest).
const LOOK_UP: f32 = 0.35;
/// The circle never comes closer than this to the bed's middle, even in a cramped room.
const NEAREST: f32 = 0.9;
/// How quickly the distance eases back out once a wall stops pulling it in, per second.
const OUT_RATE: f32 = 1.6;

/// A camera: where the eye is and the unit direction it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub eye: Vec3,
    pub fwd: Vec3,
}

impl View {
    /// `a` at 0, `b` at 1: positions mixed straight, directions mixed and renormalised (no flip for directions
    /// less than half a turn apart, which a pull-out never exceeds).
    pub fn mix(a: View, b: View, k: f32) -> View {
        let k = k.clamp(0.0, 1.0);
        let fwd = a.fwd.lerp(b.fwd, k).try_normalize().unwrap_or(b.fwd);
        View {
            eye: a.eye.lerp(b.eye, k),
            fwd,
        }
    }

    /// The forward, right and up of this view, as the renderer wants them.
    pub fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let right = self.fwd.cross(Vec3::Y).normalize_or_zero();
        (self.fwd, right, right.cross(self.fwd))
    }
}

/// One stay in bed: the view it started from, the angle the circle starts at, and the distance used last frame.
#[derive(Clone, Copy, Debug)]
pub struct RestCam {
    pub from: View,
    start_angle: f32,
    distance: Option<f32>,
}

impl RestCam {
    /// A stay in bed begun from the view `from`, round the bed whose middle is `centre`. The circle starts on the
    /// side the camera already is, so the first move is a pull straight out.
    pub fn new(from: View, centre: Vec3) -> RestCam {
        let d = from.eye - centre;
        RestCam {
            from,
            start_angle: d.z.atan2(d.x),
            distance: None,
        }
    }

    /// The circling camera after `turn` radians round, kept clear of blocks. `dt` eases the distance back out after
    /// a wall passes, so the camera does not snap.
    pub fn orbit(&mut self, blocks: &mut impl Blocks, centre: Vec3, turn: f32, dt: f32) -> View {
        let target = centre + Vec3::Y * LOOK_UP;
        let a = self.start_angle + turn;
        let (se, ce) = ELEVATION.sin_cos();
        let dir = Vec3::new(a.cos() * ce, se, a.sin() * ce);
        let clear =
            terrane_core::camera::clear_distance(blocks, target.to_array(), dir.to_array(), RADIUS)
                .max(NEAREST.min(RADIUS));
        let d = match self.distance {
            // In at once (never through a wall), out gently.
            Some(d) if clear > d => d + (clear - d) * (1.0 - (-OUT_RATE * dt.max(0.0)).exp()),
            _ => clear,
        };
        self.distance = Some(d);
        let eye = target + dir * d;
        View {
            eye,
            fwd: (target - eye).try_normalize().unwrap_or(Vec3::NEG_Y),
        }
    }
}

impl RestCam {
    /// `own` (the player's view) at 0, `circle` at 1, moving round the bed rather than straight across: the angle
    /// round the bed, the distance out and the height are each mixed, so the camera swings out and never passes
    /// through the sleeper on the bed.
    pub fn pull(own: View, centre: Vec3, circle: View, k: f32) -> View {
        use std::f32::consts::{PI, TAU};
        let k = k.clamp(0.0, 1.0);
        if k <= 0.0 {
            return own;
        }
        if k >= 1.0 {
            return circle;
        }
        let target = centre + Vec3::Y * LOOK_UP;
        let polar = |v: Vec3| {
            let d = v - target;
            (d.z.atan2(d.x), d.x.hypot(d.z), d.y)
        };
        let (a0, r0, y0) = polar(own.eye);
        let (a1, r1, y1) = polar(circle.eye);
        let a = a0 + ((a1 - a0 + PI).rem_euclid(TAU) - PI) * k;
        let r = r0 + (r1 - r0) * k;
        let y = y0 + (y1 - y0) * k;
        View {
            eye: target + Vec3::new(a.cos() * r, y, a.sin() * r),
            fwd: View::mix(own, circle, k).fwd,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::block::{BlockId, AIR};

    struct Open;
    impl Blocks for Open {
        fn block(&mut self, _: i32, y: i32, _: i32) -> BlockId {
            if y < 10 {
                1
            } else {
                AIR
            }
        }
    }

    struct Room;
    impl Blocks for Room {
        // A floor at y < 10 and walls two blocks either side of x = 0 and z = 0.
        fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
            if y < 10 || x.abs() >= 2 || z.abs() >= 2 {
                1
            } else {
                AIR
            }
        }
    }

    #[test]
    fn the_circle_starts_behind_the_old_view_and_looks_at_the_bed() {
        let centre = Vec3::new(0.5, 10.5, 0.5);
        let from = View {
            eye: Vec3::new(3.5, 12.0, 0.5),
            fwd: Vec3::NEG_X,
        };
        let mut cam = RestCam::new(from, centre);
        let v = cam.orbit(&mut Open, centre, 0.0, 1.0 / 60.0);
        assert!(v.eye.x > centre.x + 2.0 && (v.eye.z - centre.z).abs() < 1e-3);
        assert!(
            v.fwd.y < 0.0 && v.fwd.x < 0.0,
            "looks down at the bed: {:?}",
            v.fwd
        );
        let later = cam.orbit(&mut Open, centre, 1.0, 1.0 / 60.0);
        assert!((later.eye - centre).length() > 2.5 && later.eye.z > centre.z);
    }

    #[test]
    fn walls_pull_the_camera_in_and_it_eases_back_out() {
        let centre = Vec3::new(0.5, 10.5, 0.5);
        let from = View {
            eye: Vec3::new(1.5, 11.5, 0.5),
            fwd: Vec3::NEG_X,
        };
        let mut cam = RestCam::new(from, centre);
        let near = cam.orbit(&mut Room, centre, 0.0, 1.0 / 60.0);
        assert!(near.eye.x < 2.0, "stays inside the room: {:?}", near.eye);
        let open = cam.orbit(&mut Open, centre, 0.0, 1.0 / 60.0);
        assert!(open.eye.x < 2.2, "eases out, no snap: {:?}", open.eye);
    }

    #[test]
    fn the_pull_swings_round_the_bed_not_through_it() {
        let centre = Vec3::new(0.0, 10.0, 0.0);
        // From one side of the bed to the far side: the straight line would cross the bed's middle.
        let own = View {
            eye: Vec3::new(2.0, 11.0, 0.0),
            fwd: Vec3::NEG_X,
        };
        let circle = View {
            eye: Vec3::new(-2.0, 11.5, 0.2),
            fwd: Vec3::X,
        };
        for i in 0..=10 {
            let v = RestCam::pull(own, centre, circle, i as f32 / 10.0);
            let flat = (v.eye - centre) * Vec3::new(1.0, 0.0, 1.0);
            assert!(
                flat.length() > 1.9,
                "step {i} passes near the bed: {:?}",
                v.eye
            );
        }
        assert_eq!(RestCam::pull(own, centre, circle, 0.0), own);
        assert_eq!(RestCam::pull(own, centre, circle, 1.0), circle);
    }

    #[test]
    fn mixing_ends_on_each_view() {
        let a = View {
            eye: Vec3::ZERO,
            fwd: Vec3::X,
        };
        let b = View {
            eye: Vec3::ONE,
            fwd: Vec3::Z,
        };
        assert_eq!(View::mix(a, b, 0.0), a);
        assert_eq!(View::mix(a, b, 1.0), b);
        assert!((View::mix(a, b, 0.5).fwd.length() - 1.0).abs() < 1e-5);
    }
}
