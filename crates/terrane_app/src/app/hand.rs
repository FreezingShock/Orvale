//! The first-person hand: the dwarf's right arm, seen from the eye. It is the same arm the third-person figure wears
//! (same sleeve and skin colours, fine voxels), posed here on its own: a walk bob, an idle sway, and a swing when a
//! block is broken or placed. `character.rs` drives it; `actor.rs` puts its triangles in their own pass.
//!
//! The narrow view. The hand is built as if seen through a narrower lens than the game's (`HAND_FOV_DEG`), which
//! reads flatter and does not stretch at the screen edge. It is not a second projection matrix. Its points are
//! remapped into the game's own projection so they land exactly where the narrow lens puts them (see `matrix`), and
//! its pass clears the depth first, so it never clips into a wall.
//!
//! Held items: the hotbar (#118) will put an item in the hand. The hook is `build`, which will take the item's model
//! and place it at the palm. Nothing is drawn there yet.

use glam::{Mat4, Vec3, Vec4};
use std::f32::consts::PI;
use terrane_core::anim::ARM_R;

use crate::actor::{Frame, Model};

/// The vertical field of view the hand is drawn in, in degrees. The game's own view is wider (about 70).
pub(crate) const HAND_FOV_DEG: f32 = 55.0;
/// Seconds for one swing, from its first move back to rest.
const SWING_SECONDS: f32 = 0.34;
/// Where the shoulder sits, in blocks from the eye: right, up, and forward, in the hand's own narrow view.
const SHOULDER: Vec3 = Vec3::new(0.38, -0.46, 1.05);
/// Walking speed (blocks a second) at which the bob is at full size.
const WALK_FULL: f32 = 5.0;

/// The hand's state: how far into its swing it is, its walk amount, and the clock for the idle sway.
pub(crate) struct Hand {
    /// Seconds into the current swing. At `SWING_SECONDS` or more the hand is at rest.
    swing: f32,
    /// How much walking the bob shows, 0 standing still to 1 at a run, eased.
    walk: f32,
    /// A clock for the idle sway, in seconds.
    time: f32,
}

impl Hand {
    pub(crate) fn new() -> Hand {
        Hand {
            swing: SWING_SECONDS,
            walk: 0.0,
            time: 0.0,
        }
    }

    /// Start one swing: a block was broken or placed.
    pub(crate) fn strike(&mut self) {
        self.swing = 0.0;
    }

    /// Put the hand part way through a swing (0 start, 1 rest). Capture presets pin a swing with this, so the
    /// frame shows the same stroke every time.
    pub(crate) fn pin(&mut self, t: f32) {
        self.swing = t.clamp(0.0, 1.0) * SWING_SECONDS;
    }

    /// Advance one frame. `digging` keeps the hand swinging while a block is being broken. `speed` is the body's
    /// ground speed in blocks a second.
    pub(crate) fn update(&mut self, dt: f32, digging: bool, speed: f32) {
        self.time += dt;
        self.swing = (self.swing + dt).min(SWING_SECONDS);
        if digging && self.swing >= SWING_SECONDS {
            self.swing = 0.0;
        }
        let target = (speed / WALK_FULL).clamp(0.0, 1.0);
        self.walk += (target - self.walk) * (1.0 - (-dt * 8.0).exp());
    }

    /// Add the hand's triangles to `frame`. `phase` is the stride phase (radians) from the figure's animator, and
    /// `basis` is the camera's forward, right and up, as `Player::view_basis` gives them. `tan_main` is the tangent of
    /// the game's half field of view, so the hand matches its projection.
    pub(crate) fn build(
        &self,
        frame: &mut Frame,
        model: &Model,
        phase: f32,
        eye: Vec3,
        basis: (Vec3, Vec3, Vec3),
        tan_main: f32,
    ) {
        frame.view_part(
            model,
            ARM_R,
            self.matrix(model, phase, eye, basis, tan_main),
        );
    }

    /// The hand's matrix: model units in, world blocks out. It is the hand's own narrow view (`local`), scaled in x
    /// and y by `k = tan_main / tan_hand`, then turned into the camera's axes at the eye. For a point in the hand's
    /// space at depth z, the game's projection then gives the same screen position as the narrow lens would, since
    /// `x_ndc = k x / (z tan_main) = x / (z tan_hand)`. The depth stays z, so the hand sorts correctly within itself.
    pub(crate) fn matrix(
        &self,
        model: &Model,
        phase: f32,
        eye: Vec3,
        basis: (Vec3, Vec3, Vec3),
        tan_main: f32,
    ) -> Mat4 {
        let (fwd, right, up) = basis;
        let tan_hand = (HAND_FOV_DEG.to_radians() / 2.0).tan();
        let k = tan_main / tan_hand;
        let camera = Mat4::from_cols(
            right.extend(0.0),
            up.extend(0.0),
            fwd.extend(0.0),
            eye.extend(1.0),
        );
        camera * Mat4::from_scale(Vec3::new(k, k, 1.0)) * self.local(model, phase)
    }

    /// The hand in its own narrow view: x right, y up, z forward, in blocks, with the shoulder at `SHOULDER`.
    fn local(&self, model: &Model, phase: f32) -> Mat4 {
        let t = (self.swing / SWING_SECONDS).clamp(0.0, 1.0);
        let arc = (t * PI).sin();
        let w = self.walk;
        // Idle: a slow sway, smaller while walking. The bob follows the stride: a side step and a dip each half-stride.
        let sway = Vec3::new(
            (self.time * 0.9).sin() * 0.006,
            (self.time * 1.4).sin() * 0.004,
            0.0,
        ) * (1.0 - 0.5 * w);
        let bob = Vec3::new(
            phase.sin() * 0.012 * w,
            (2.0 * phase).cos() * -0.008 * w,
            0.0,
        );
        // The swing turns the arm about the shoulder: it drops and comes back, with a little sideways turn.
        let roll = (self.time * 0.9).sin() * 0.03 * (1.0 - w);
        let turn = Mat4::from_rotation_x(arc * 0.45)
            * Mat4::from_rotation_y(-arc * 0.3)
            * Mat4::from_rotation_z(roll);
        // The model's shoulder pivot goes to the origin, is scaled to blocks and turned by `hold`, then the turn
        // and the shoulder's place apply.
        let pivot = model.pivot(ARM_R);
        Mat4::from_translation(SHOULDER + sway + bob)
            * turn
            * hold()
            * Mat4::from_scale(Vec3::splat(model.unit()))
            * Mat4::from_translation(-pivot)
    }
}

/// Turns the arm's model axes into the hand's view axes. The model's down-the-arm runs from the shoulder toward the
/// fist, which points forward and a little up and inward. The model's forward sits toward the eye, so the knuckles
/// face the viewer. The basis is built with a sign flip so it has the same handedness as the camera's, keeping the
/// arm from coming out mirrored.
fn hold() -> Mat4 {
    let reach = Vec3::new(-0.55, 0.35, 0.75).normalize();
    let y = -reach;
    let z = (Vec3::NEG_Z - y * Vec3::NEG_Z.dot(y)).normalize();
    let x = z.cross(y);
    Mat4::from_cols(
        x.extend(0.0),
        y.extend(0.0),
        z.extend(0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale::character::{dwarf, Kind};

    fn model() -> Model {
        Model::new(&dwarf(Kind::Delver), &[])
    }

    /// The camera for a player standing at the origin, facing -z: right is +x and up is +y.
    fn camera() -> (Vec3, (Vec3, Vec3, Vec3)) {
        let fwd = Vec3::NEG_Z;
        let right = fwd.cross(Vec3::Y).normalize();
        let up = right.cross(fwd);
        (Vec3::ZERO, (fwd, right, up))
    }

    fn to_ndc(vp: Mat4, p: Vec3) -> (f32, f32, f32) {
        let c = vp * p.extend(1.0);
        (c.x / c.w, c.y / c.w, c.w)
    }

    #[test]
    fn the_fist_sits_low_and_to_the_right_of_centre() {
        let m = model();
        let (eye, basis) = camera();
        let tan_main = (70f32.to_radians() / 2.0).tan();
        let hand = Hand::new();
        let mat = hand.matrix(&m, 0.0, eye, basis, tan_main);
        let vp = Mat4::perspective_rh(70f32.to_radians(), 16.0 / 9.0, 0.1, 9000.0)
            * Mat4::look_to_rh(eye, basis.0, Vec3::Y);
        // The fist is the arm's lowest voxels, a little below the pivot's height in model units.
        let fist = mat.transform_point3(Vec3::new(-5.5, 4.0, 0.5));
        let (x, y, w) = to_ndc(vp, fist);
        assert!(w > 0.1, "fist behind the eye: {w}");
        assert!(x > 0.05 && x < 0.9, "fist not right of centre: {x}");
        assert!(y < -0.1 && y > -0.95, "fist not low on screen: {y}");
    }

    #[test]
    fn the_narrow_view_lands_where_its_own_projection_puts_it() {
        // The remap must give the same screen position as projecting the hand's own view with its own narrow
        // perspective. This is what makes the narrow view real, not just a scale.
        let m = model();
        let (eye, basis) = camera();
        let tan_main = (70f32.to_radians() / 2.0).tan();
        let hand = Hand::new();
        let mat = hand.matrix(&m, 0.4, eye, basis, tan_main);
        let aspect = 16.0 / 9.0;
        let main_vp = Mat4::perspective_rh(70f32.to_radians(), aspect, 0.1, 9000.0)
            * Mat4::look_to_rh(eye, basis.0, Vec3::Y);
        let narrow_vp = Mat4::perspective_rh(HAND_FOV_DEG.to_radians(), aspect, 0.1, 9000.0)
            * Mat4::look_to_rh(eye, basis.0, Vec3::Y);
        let narrow_local = Mat4::from_translation(eye)
            * Mat4::from_cols(
                basis.1.extend(0.0),
                basis.2.extend(0.0),
                basis.0.extend(0.0),
                Vec4::W,
            )
            * hand.local(&m, 0.4);
        for p in [
            Vec3::new(-5.5, 4.0, 0.5),
            Vec3::new(-7.0, 6.0, -1.0),
            Vec3::new(-4.0, 8.0, 1.0),
        ] {
            let a = to_ndc(main_vp, mat.transform_point3(p));
            let b = to_ndc(narrow_vp, narrow_local.transform_point3(p));
            assert!((a.0 - b.0).abs() < 1e-3, "x {} vs {}", a.0, b.0);
            assert!((a.1 - b.1).abs() < 1e-3, "y {} vs {}", a.1, b.1);
        }
    }

    #[test]
    fn the_hand_is_the_right_arm_only() {
        let m = model();
        let (eye, basis) = camera();
        let mut frame = Frame::default();
        Hand::new().build(&mut frame, &m, 0.0, eye, basis, 0.7);
        assert!(!frame.hand.is_empty());
        assert!(frame.world.is_empty() && frame.screen.is_empty());
        // Every triangle comes from the right arm's own colours (sleeve and skin), none from the head or torso.
        let rig = dwarf(Kind::Delver);
        let arm: Vec<[u8; 3]> = rig
            .parts
            .iter()
            .filter(|p| p.joint == ARM_R)
            .flat_map(|p| p.cells.iter().map(|c| c.rgb))
            .collect();
        assert!(frame
            .hand
            .iter()
            .all(|v| arm.contains(&[v.rgba[0], v.rgba[1], v.rgba[2]])));
    }

    #[test]
    fn a_strike_swings_and_then_rests() {
        let mut h = Hand::new();
        assert_eq!(h.swing, SWING_SECONDS, "a new hand starts at rest");
        h.strike();
        h.update(SWING_SECONDS * 0.5, false, 0.0);
        assert!(h.swing < SWING_SECONDS, "the swing should still be going");
        h.update(SWING_SECONDS, false, 0.0);
        assert_eq!(h.swing, SWING_SECONDS, "the swing should end at rest");
    }

    #[test]
    fn digging_keeps_swinging() {
        let mut h = Hand::new();
        h.strike();
        for _ in 0..40 {
            h.update(0.05, true, 0.0);
            assert!(h.swing < SWING_SECONDS, "a dig swing should restart");
        }
    }
}
