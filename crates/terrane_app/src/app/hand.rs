//! The first-person hand: the dwarf's right arm, seen from the eye. It is the same arm the third-person figure wears
//! (same sleeve and skin colours, fine voxels), posed here on its own: a raise when the view switches into first
//! person, a walk bob that softens at a sprint, an idle sway, and a swing when a block is broken or placed.
//! `character.rs` drives it; `actor.rs` puts its triangles in their own pass.
//!
//! The view copy. The hand is drawn from its own copy of the arm (`view_arm`), with a chunkier fist and a view scale
//! (`VIEW_SCALE`). Only this copy changes: the third-person figure reads `orvale::character::dwarf` as before.
//!
//! The narrow view. The hand is built as if seen through a narrower lens than the game's (`HAND_FOV_DEG`), which
//! reads flatter and does not stretch at the screen edge. It is not a second projection matrix. Its points are
//! remapped into the game's own projection so they land exactly where the narrow lens puts them (see `matrix`), and
//! its pass clears the depth first, so it never clips into a wall.
//!
//! Held items: the hotbar (#118) will put an item in the hand. The hook is `build`, which will take the item's model
//! and place it at the palm. Nothing is drawn there yet.

use glam::{Mat4, Vec3, Vec4};
use orvale::character::{dwarf, Kind};
use std::collections::BTreeMap;
use std::f32::consts::PI;
use terrane_core::anim::{Cell, Part, Rig, ARM_R};
use terrane_core::player::SPRINT_SPEED;

use crate::actor::{Frame, Model};

/// The vertical field of view the hand is drawn in, in degrees. The game's own view is wider (about 70).
pub(crate) const HAND_FOV_DEG: f32 = 55.0;
/// Size of the view copy's arm against the third-person arm. Only the first-person hand is scaled.
const VIEW_SCALE: f32 = 1.2;
/// Seconds for one swing, from its first move back to rest.
const SWING_SECONDS: f32 = 0.34;
/// Seconds for the hand to rise into place when the view switches into first person.
const RAISE_SECONDS: f32 = 0.32;
/// Where the shoulder sits, in blocks from the eye: right, up, and forward, in the hand's own narrow view.
const SHOULDER: Vec3 = Vec3::new(0.38, -0.46, 1.05);
/// Walking speed (blocks a second) at which the walk bob is at full size.
const WALK_FULL: f32 = 5.0;
/// How much of the walk bob is left at a full sprint (1 keeps it all).
const SPRINT_CALM: f32 = 0.4;

/// The hand's state: its swing, its raise, how much walking and sprinting it shows, and the idle clock.
pub(crate) struct Hand {
    /// Seconds into the current swing. At `SWING_SECONDS` or more the hand is at rest.
    swing: f32,
    /// How far the hand has risen into place after the switch into first person: 0 just switched, 1 in place.
    raise: f32,
    /// Whether the first-person view was ready last frame, to spot the switch.
    ready: bool,
    /// How much walking the bob shows, 0 standing still to 1 at walking pace, eased.
    walk: f32,
    /// How much sprinting there is, 0 below walking pace to 1 at a full sprint, eased.
    run: f32,
    /// A clock for the idle sway, in seconds.
    time: f32,
    /// The view copy of each dwarf's arm, meshed once.
    arms: Vec<(Kind, Model)>,
}

impl Hand {
    pub(crate) fn new() -> Hand {
        Hand {
            swing: SWING_SECONDS,
            raise: 1.0,
            ready: false,
            walk: 0.0,
            run: 0.0,
            time: 0.0,
            arms: Kind::ALL
                .iter()
                .map(|&k| (k, Model::new(&view_arm(k), &[])))
                .collect(),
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

    /// Put the hand fully up. Captures use this, since they do not run `update`.
    pub(crate) fn settle(&mut self) {
        self.raise = 1.0;
    }

    /// Advance one frame. `digging` keeps the hand swinging while a block is being broken. `speed` is the body's
    /// ground speed in blocks a second. `ready` is true while the view is in first person and has settled into it:
    /// the hand rises from low on the frame that starts.
    pub(crate) fn update(&mut self, dt: f32, digging: bool, speed: f32, ready: bool) {
        self.time += dt;
        self.swing = (self.swing + dt).min(SWING_SECONDS);
        if digging && self.swing >= SWING_SECONDS {
            self.swing = 0.0;
        }
        if ready && !self.ready {
            self.raise = 0.0;
        }
        self.ready = ready;
        if ready {
            self.raise = (self.raise + dt / RAISE_SECONDS).min(1.0);
        }
        let ease = 1.0 - (-dt * 8.0).exp();
        let walk = (speed / WALK_FULL).clamp(0.0, 1.0);
        self.walk += (walk - self.walk) * ease;
        let run = ((speed - WALK_FULL) / (SPRINT_SPEED - WALK_FULL)).clamp(0.0, 1.0);
        self.run += (run - self.run) * ease;
    }

    /// The walk bob's size, 0 to 1: full at walking pace and eased down toward a sprint.
    fn bob_scale(&self) -> f32 {
        self.walk * (1.0 - (1.0 - SPRINT_CALM) * self.run)
    }

    /// The view copy of the arm for `kind`.
    fn arm(&self, kind: Kind) -> &Model {
        &self
            .arms
            .iter()
            .find(|(k, _)| *k == kind)
            .expect("every kind has a view arm")
            .1
    }

    /// Add the hand's triangles to `frame`. `phase` is the stride phase (radians) from the figure's animator, and
    /// `basis` is the camera's forward, right and up, as `Player::view_basis` gives them. `tan_main` is the tangent of
    /// the game's half field of view, so the hand matches its projection.
    pub(crate) fn build(
        &self,
        frame: &mut Frame,
        kind: Kind,
        phase: f32,
        eye: Vec3,
        basis: (Vec3, Vec3, Vec3),
        tan_main: f32,
    ) {
        let model = self.arm(kind);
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
        let w = self.bob_scale();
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
        // The raise: the hand starts low and back, and comes up to its place as `raise` runs from 0 to 1.
        let down = 1.0 - smooth(self.raise);
        let lift = Vec3::new(0.0, -0.22 * down, -0.06 * down);
        // The swing turns the arm about the shoulder: it drops and comes back, with a little sideways turn.
        let roll = (self.time * 0.9).sin() * 0.03 * (1.0 - w);
        let turn = Mat4::from_rotation_x(arc * 0.45 + 0.7 * down)
            * Mat4::from_rotation_y(-arc * 0.3)
            * Mat4::from_rotation_z(roll);
        // The model's shoulder pivot goes to the origin, is scaled to blocks (with the view scale) and turned by
        // `hold`, then the turn and the shoulder's place apply.
        let pivot = model.pivot(ARM_R);
        Mat4::from_translation(SHOULDER + lift + sway + bob)
            * turn
            * hold()
            * Mat4::from_scale(Vec3::splat(model.unit() * VIEW_SCALE))
            * Mat4::from_translation(-pivot)
    }
}

/// Smooth start and end for a 0..1 value.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The arm the first-person hand is drawn with: the dwarf's right arm, with a chunkier fist. The fist is the arm's
/// lowest layer; it is widened by one voxel on each side in x and z, and gains a layer one voxel down. The new voxels
/// take the colour of the nearest voxel in the lowest layer. This is a view copy: `dwarf()` is not changed.
fn view_arm(kind: Kind) -> Rig {
    let base = dwarf(kind);
    let Some(arm) = base.parts.iter().find(|p| p.joint == ARM_R) else {
        return base;
    };
    let mut cells: BTreeMap<[i16; 3], [u8; 3]> = arm.cells.iter().map(|c| (c.p, c.rgb)).collect();
    let low = cells.keys().map(|p| p[1]).min().unwrap_or(0);
    let bottom: Vec<([i16; 3], [u8; 3])> = cells
        .iter()
        .filter(|(p, _)| p[1] == low)
        .map(|(p, c)| (*p, *c))
        .collect();
    if bottom.is_empty() {
        return base;
    }
    let x0 = bottom.iter().map(|(p, _)| p[0]).min().unwrap_or(0);
    let x1 = bottom.iter().map(|(p, _)| p[0]).max().unwrap_or(0);
    let z0 = bottom.iter().map(|(p, _)| p[2]).min().unwrap_or(0);
    let z1 = bottom.iter().map(|(p, _)| p[2]).max().unwrap_or(0);
    for y in [low - 1, low] {
        for x in x0 - 1..=x1 + 1 {
            for z in z0 - 1..=z1 + 1 {
                if cells.contains_key(&[x, y, z]) {
                    continue;
                }
                // The nearest lowest-layer voxel supplies the colour.
                let rgb = bottom
                    .iter()
                    .min_by_key(|(p, _)| (p[0] - x).abs() + (p[2] - z).abs())
                    .map(|(_, c)| *c)
                    .unwrap_or([0, 0, 0]);
                cells.insert([x, y, z], rgb);
            }
        }
    }
    Rig {
        parts: vec![Part {
            joint: ARM_R,
            cells: cells.into_iter().map(|(p, rgb)| Cell { p, rgb }).collect(),
        }],
        pivots: base.pivots,
        scale: base.scale,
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
        let mut hand = Hand::new();
        hand.settle();
        let m = hand.arm(Kind::Delver);
        let (eye, basis) = camera();
        let tan_main = (70f32.to_radians() / 2.0).tan();
        let mat = hand.matrix(m, 0.0, eye, basis, tan_main);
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
        let mut hand = Hand::new();
        hand.settle();
        let m = hand.arm(Kind::Delver);
        let (eye, basis) = camera();
        let tan_main = (70f32.to_radians() / 2.0).tan();
        let mat = hand.matrix(m, 0.4, eye, basis, tan_main);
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
            * hand.local(m, 0.4);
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
        let (eye, basis) = camera();
        let mut frame = Frame::default();
        Hand::new().build(&mut frame, Kind::Delver, 0.0, eye, basis, 0.7);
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
    fn the_view_fist_is_chunkier_and_the_third_person_arm_is_unchanged() {
        let view = view_arm(Kind::Delver);
        let third = dwarf(Kind::Delver);
        let count = |r: &Rig| -> usize {
            r.parts
                .iter()
                .filter(|p| p.joint == ARM_R)
                .map(|p| p.cells.len())
                .sum()
        };
        assert!(
            count(&view) > count(&third),
            "the view fist should have more voxels"
        );
        // The third-person rig is built from the same source as before: its arm is still 3 by 1 by 3 at the fist.
        let fist: Vec<_> = third
            .parts
            .iter()
            .filter(|p| p.joint == ARM_R)
            .flat_map(|p| p.cells.iter())
            .filter(|c| c.p[1] == 4)
            .collect();
        assert_eq!(fist.len(), 9, "the third-person fist changed");
    }

    #[test]
    fn a_strike_swings_and_then_rests() {
        let mut h = Hand::new();
        assert_eq!(h.swing, SWING_SECONDS, "a new hand starts at rest");
        h.strike();
        h.update(SWING_SECONDS * 0.5, false, 0.0, true);
        assert!(h.swing < SWING_SECONDS, "the swing should still be going");
        h.update(SWING_SECONDS, false, 0.0, true);
        assert_eq!(h.swing, SWING_SECONDS, "the swing should end at rest");
    }

    #[test]
    fn digging_keeps_swinging() {
        let mut h = Hand::new();
        h.strike();
        for _ in 0..40 {
            h.update(0.05, true, 0.0, true);
            assert!(h.swing < SWING_SECONDS, "a dig swing should restart");
        }
    }

    #[test]
    fn the_hand_rises_when_first_person_starts() {
        let mut h = Hand::new();
        assert_eq!(h.raise, 1.0, "a new hand is up");
        // The switch into first person: the hand starts low.
        h.update(0.0, false, 0.0, true);
        assert_eq!(h.raise, 0.0, "the hand should start low on the switch");
        h.update(RAISE_SECONDS * 0.5, false, 0.0, true);
        assert!((h.raise - 0.5).abs() < 1e-4, "halfway up: {}", h.raise);
        h.update(RAISE_SECONDS, false, 0.0, true);
        assert_eq!(h.raise, 1.0, "the hand should be up after the raise");
        // Leaving first person and coming back raises it again.
        h.update(0.1, false, 0.0, false);
        h.update(0.0, false, 0.0, true);
        assert_eq!(h.raise, 0.0);
    }

    #[test]
    fn sprinting_softens_the_bob() {
        let mut walking = Hand::new();
        let mut sprinting = Hand::new();
        for _ in 0..200 {
            walking.update(0.05, false, WALK_FULL, true);
            sprinting.update(0.05, false, SPRINT_SPEED, true);
        }
        assert!(
            sprinting.bob_scale() < walking.bob_scale() * 0.6,
            "sprint {} vs walk {}",
            sprinting.bob_scale(),
            walking.bob_scale()
        );
    }
}
