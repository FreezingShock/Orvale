//! The dwarf shown in the Pack. It stands to the right of the panel and turns to the pointer: the head follows
//! it, nodding and turning, and the body turns a little after. Both ease toward the pointer each frame, so the
//! motion is smooth and never snaps. It uses the character thread's model and pose (read only).

use egui::{pos2, Pos2, Rect};
use glam::Vec3;
use terrane_core::anim::{Pose, HEAD};

/// How tall the dwarf is, in blocks, used to size it in the cutout. A player stands about this tall.
pub const FIGURE_BLOCKS: f32 = 1.8;
/// The dwarf's height as a share of the cutout's height. The rest is the margin above its head and below its feet.
const FIGURE_SHARE: f32 = 0.62;
/// Where the head's middle sits, as a share of the dwarf's height from its feet.
const HEAD_HEIGHT: f32 = 0.86;

/// Where the dwarf's feet stand so that it sits in the cutout `cut` of the `screen` (both in egui points), as seen
/// from the eye. `fwd`, `right` and `up` are the camera's unit axes, and `tan_y` is the tangent of half the vertical
/// field of view. The dwarf is placed at that depth in the air: it is drawn after the world, so nothing needs to be
/// under it.
pub fn stage(
    eye: Vec3,
    fwd: Vec3,
    right: Vec3,
    up: Vec3,
    tan_y: f32,
    cut: Rect,
    screen: Rect,
) -> Vec3 {
    let (nx, ny, depth) = stage_ndc(tan_y, cut, screen);
    at_ndc(eye, fwd, right, up, tan_y, screen, (nx, ny), depth)
}

/// The world point at normalised device position `ndc` (x and y each from -1 to 1, y up), `depth` blocks in front of
/// the eye along `fwd`. The screen's aspect ratio sets the width of the view, as the projection does.
#[allow(clippy::too_many_arguments)]
fn at_ndc(
    eye: Vec3,
    fwd: Vec3,
    right: Vec3,
    up: Vec3,
    tan_y: f32,
    screen: Rect,
    ndc: (f32, f32),
    depth: f32,
) -> Vec3 {
    let tan_x = tan_y * screen.width() / screen.height();
    eye + fwd * depth + right * (ndc.0 * tan_x * depth) + up * (ndc.1 * tan_y * depth)
}

/// Where the dwarf's head is: a little under the top of the figure, from its feet at `feet`.
pub fn head_of(feet: Vec3) -> Vec3 {
    feet + Vec3::Y * FIGURE_BLOCKS * HEAD_HEIGHT
}

/// The world point the pointer `at` (egui points) picks, at the same depth as the head, so the head and the point
/// are the same distance from the eye. Pointer and screen are both in points, so this holds at any scale.
pub fn point_at(
    eye: Vec3,
    fwd: Vec3,
    right: Vec3,
    up: Vec3,
    tan_y: f32,
    screen: Rect,
    at: Pos2,
    depth: f32,
) -> Vec3 {
    let nx = (at.x - screen.min.x) / screen.width() * 2.0 - 1.0;
    let ny = 1.0 - (at.y - screen.min.y) / screen.height() * 2.0;
    at_ndc(eye, fwd, right, up, tan_y, screen, (nx, ny), depth)
}

/// The depth the dwarf stands at, and the feet's position on screen as normalised device coordinates (x and y each
/// from -1 to 1, y up). The feet sit a little above the cutout's bottom edge, and the dwarf fills its height.
fn stage_ndc(tan_y: f32, cut: Rect, screen: Rect) -> (f32, f32, f32) {
    let share = FIGURE_SHARE * cut.height() / screen.height();
    let depth = FIGURE_BLOCKS / (2.0 * tan_y * share);
    let feet: Pos2 = pos2(
        cut.center().x,
        cut.max.y - (1.0 - FIGURE_SHARE) * 0.5 * cut.height(),
    );
    let nx = (feet.x - screen.min.x) / screen.width() * 2.0 - 1.0;
    let ny = 1.0 - (feet.y - screen.min.y) / screen.height() * 2.0;
    (nx, ny, depth)
}

/// How fast the head catches up with the pointer, per second (exponential ease).
const HEAD_RATE: f32 = 9.0;
/// How fast the body turns toward the pointer, per second.
const BODY_RATE: f32 = 3.5;
/// Most the head turns on its own, sideways (twist) and up or down (nod), in radians.
const HEAD_TWIST: f32 = 0.9;
const HEAD_NOD: f32 = 0.5;
/// Most the body turns toward the pointer, in radians. The head turns the rest, up to `HEAD_TWIST`.
const BODY_TURN: f32 = 0.45;
/// Within this many blocks of the head, the dwarf does not turn at all, and between this and twice it the turn fades
/// in. A pointer that sits on the head has no real direction, and `atan2` of a near-zero offset swings wildly.
const DEAD_ZONE: f32 = 0.3;

/// Where the dwarf should look, as the joint angles the pose takes. Zero is straight at the viewer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aim {
    /// The body's turn, added to the figure's facing.
    pub body: f32,
    /// The head's sideways twist (a joint angle: see `aim`).
    pub twist: f32,
    /// The head's nod: negative tips the face up.
    pub nod: f32,
}

/// Wraps an angle into (-pi, pi].
fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// The joint angles that turn the dwarf's head to look at `target`, from its head at `head`. `base` is the facing
/// that looks at the viewer (see `Frame::hud_draw`): the figure looks along (cos facing, 0, sin facing), and the
/// head's twist is taken away from the body's facing, because the head's frame sits inside the body's
/// (see `actor.rs`, `joints`). A target at the head itself gives no turn, and nothing here divides by zero.
pub fn aim(head: Vec3, target: Vec3, base: f32) -> Aim {
    let d = target - head;
    let horiz = Vec3::new(d.x, 0.0, d.z);
    // Fades from nothing at `DEAD_ZONE` blocks away to full strength at twice that, so a pointer on the head holds still.
    let ramp = |len: f32| ((len - DEAD_ZONE) / DEAD_ZONE).clamp(0.0, 1.0);
    let yaw = if horiz.length_squared() < 1e-10 {
        0.0
    } else {
        wrap(horiz.z.atan2(horiz.x) - base) * ramp(horiz.length())
    };
    let body = yaw.clamp(-BODY_TURN, BODY_TURN);
    let twist = -(yaw - body).clamp(-HEAD_TWIST, HEAD_TWIST);
    let pitch = if d.length_squared() < 1e-10 {
        0.0
    } else {
        d.y.atan2(horiz.length()) * ramp(d.length())
    };
    Aim {
        body,
        twist,
        nod: (-pitch).clamp(-HEAD_NOD, HEAD_NOD),
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Preview {
    /// Head twist and nod as drawn, eased toward the aim.
    twist: f32,
    nod: f32,
    /// Body turn from facing the viewer, as drawn.
    body: f32,
    /// Seconds of the last update, so the ease uses the real step.
    last: f32,
}

impl Preview {
    /// Eases toward `aim` and returns the pose for this frame. `facing` is the figure's facing toward the viewer.
    pub fn step(&mut self, aim: Aim, facing: f32, now: f32) -> Pose {
        let dt = (now - self.last).clamp(0.0, 0.1);
        self.last = now;
        let ease = |a: f32, b: f32, rate: f32| a + (b - a) * (1.0 - (-rate * dt).exp());
        self.twist = ease(self.twist, aim.twist, HEAD_RATE);
        self.nod = ease(self.nod, aim.nod, HEAD_RATE);
        self.body = ease(self.body, aim.body, BODY_RATE);

        let mut pose = Pose {
            facing: facing + self.body,
            ..Pose::default()
        };
        pose.joints[HEAD].twist = self.twist;
        pose.joints[HEAD].swing = self.nod;
        pose
    }
}

#[cfg(test)]
mod stage_tests {
    use super::*;
    use egui::{pos2, vec2};

    /// Projects a world point with the camera at the origin looking down -Z, and returns its NDC.
    fn project(p: Vec3, tan_y: f32, aspect: f32) -> (f32, f32) {
        let depth = -p.z;
        (p.x / (depth * tan_y * aspect), p.y / (depth * tan_y))
    }

    #[test]
    fn the_dwarf_lands_inside_its_cutout_at_the_right_size() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0));
        let cut = Rect::from_min_size(pos2(500.0, 120.0), vec2(170.0, 226.0));
        let tan_y = 0.7;
        let feet = stage(
            Vec3::ZERO,
            Vec3::NEG_Z,
            Vec3::X,
            Vec3::Y,
            tan_y,
            cut,
            screen,
        );
        let aspect = screen.width() / screen.height();
        // Feet and head, as screen points (y down).
        let to_pt = |(x, y): (f32, f32)| {
            pos2(
                (x + 1.0) * 0.5 * screen.width(),
                (1.0 - y) * 0.5 * screen.height(),
            )
        };
        let foot = to_pt(project(feet, tan_y, aspect));
        let head = to_pt(project(feet + Vec3::Y * FIGURE_BLOCKS, tan_y, aspect));
        assert!(
            (foot.x - cut.center().x).abs() < 0.5,
            "centred across: {foot:?}"
        );
        assert!(cut.contains(head), "head inside the cutout: {head:?}");
        assert!(cut.contains(foot), "feet inside the cutout: {foot:?}");
        let fill = (foot.y - head.y) / cut.height();
        assert!(
            (fill - FIGURE_SHARE).abs() < 0.02,
            "the dwarf fills {fill} of the cutout"
        );
    }
}

#[cfg(test)]
mod turn_tests {
    use super::*;
    use egui::vec2;
    use std::f32::consts::FRAC_PI_2;

    /// The figure faces the viewer, which is `base` below: the camera looks down -Z, so the figure's facing is +Z.
    const BASE: f32 = FRAC_PI_2;

    fn head() -> Vec3 {
        Vec3::new(0.0, 1.5, 0.0)
    }

    #[test]
    fn a_pointer_on_the_head_gives_no_turn_and_no_nan() {
        let a = aim(head(), head(), BASE);
        assert_eq!(a, Aim::default());
        assert!(a.body.is_finite() && a.twist.is_finite() && a.nod.is_finite());
    }

    #[test]
    fn a_pointer_to_the_right_turns_the_figure_to_its_right() {
        // The viewer's right is world +x, so the figure turns toward +x: its facing goes from +z toward +x.
        let a = aim(head(), head() + Vec3::X * 3.0, BASE);
        assert!(a.body < 0.0, "body {}", a.body);
        assert!(a.twist > 0.0, "twist {}", a.twist);
        // The body and the head together make the whole turn: the head's twist runs the other way.
        let total = a.body - a.twist;
        assert!(total.abs() <= BODY_TURN + HEAD_TWIST + 1e-5);
    }

    #[test]
    fn a_pointer_a_few_pixels_off_the_head_does_not_turn_it() {
        // Within the dead zone, any direction gives no turn: the offset is too small to mean a direction.
        for off in [
            Vec3::new(0.12, 0.05, -0.1),
            Vec3::new(-0.1, -0.12, 0.05),
            Vec3::new(0.0, 0.0, 0.2),
        ] {
            let a = aim(head(), head() + off, BASE);
            assert!(
                a.body.abs() < 1e-6 && a.twist.abs() < 1e-6,
                "{off:?}: {a:?}"
            );
            assert!(a.nod.abs() < 1e-6, "{off:?}: nod {}", a.nod);
        }
    }

    #[test]
    fn a_pointer_to_the_left_turns_the_other_way() {
        let a = aim(head(), head() - Vec3::X * 3.0, BASE);
        assert!(a.body > 0.0 && a.twist < 0.0, "{a:?}");
    }

    #[test]
    fn a_small_turn_is_all_body_and_a_large_one_adds_the_head() {
        // A target 10 degrees to the right: the body turns it all, and the head does not twist.
        let ten = 10f32.to_radians();
        let small = head() + Vec3::new(ten.sin(), 0.0, ten.cos()).normalize() * 3.0;
        let a = aim(head(), small, BASE);
        assert!(a.twist.abs() < 1e-4, "twist {}", a.twist);
        assert!(a.body.abs() > 0.0);
        // Straight to the right: the body is at its limit and the head takes the rest.
        let b = aim(head(), head() + Vec3::X * 3.0, BASE);
        assert!((b.body + BODY_TURN).abs() < 1e-5, "body {}", b.body);
        assert!(b.twist > 0.0 && b.twist <= HEAD_TWIST + 1e-5);
    }

    #[test]
    fn a_pointer_above_tips_the_face_up_and_below_tips_it_down() {
        let up = aim(head(), head() + Vec3::new(0.0, 3.0, 3.0), BASE);
        let down = aim(head(), head() - Vec3::new(0.0, 3.0, -3.0), BASE);
        assert!(up.nod < 0.0 && up.nod >= -HEAD_NOD - 1e-5, "{}", up.nod);
        assert!(
            down.nod > 0.0 && down.nod <= HEAD_NOD + 1e-5,
            "{}",
            down.nod
        );
    }

    #[test]
    fn the_turn_is_the_same_wherever_the_pointer_is_on_screen() {
        // The screen is 1280 by 720 points, the dwarf's head about a third of the way in. A pointer at the
        // same point picks the same aim, in any screen size, because both are in points.
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0));
        let eye = Vec3::new(0.0, 1.5, 12.0);
        let (fwd, right, up) = (Vec3::NEG_Z, Vec3::X, Vec3::Y);
        let tan_y = 0.7;
        let feet = stage(
            eye,
            fwd,
            right,
            up,
            tan_y,
            Rect::from_min_size(pos2(500.0, 120.0), vec2(170.0, 226.0)),
            screen,
        );
        let head = head_of(feet);
        let depth = (head - eye).dot(fwd);
        for x in [0.02f32, 0.2, 0.5, 0.8, 0.98] {
            for y in [0.02f32, 0.5, 0.98] {
                let at = pos2(x * 1280.0, y * 720.0);
                let target = point_at(eye, fwd, right, up, tan_y, screen, at, depth);
                let a = aim(head, target, BASE);
                assert!(a.body.is_finite() && a.twist.is_finite() && a.nod.is_finite());
                assert!(a.body.abs() <= BODY_TURN + 1e-5);
                assert!(a.twist.abs() <= HEAD_TWIST + 1e-5);
                assert!(a.nod.abs() <= HEAD_NOD + 1e-5);
            }
        }
        // The point on the head's own screen position gives no turn.
        let ndc = {
            let rel = (head - eye).dot(fwd);
            let x = (head - eye).dot(right) / (rel * tan_y * screen.width() / screen.height());
            let y = (head - eye).dot(up) / (rel * tan_y);
            pos2((x + 1.0) * 0.5 * 1280.0, (1.0 - y) * 0.5 * 720.0)
        };
        let target = point_at(eye, fwd, right, up, tan_y, screen, ndc, depth);
        let a = aim(head, target, BASE);
        assert!(a.body.abs() < 1e-3 && a.twist.abs() < 1e-3, "{a:?}");
    }

    #[test]
    fn the_preview_eases_toward_the_aim_and_settles_on_it() {
        let mut p = Preview::default();
        let aim = Aim {
            body: -0.3,
            twist: 0.6,
            nod: 0.2,
        };
        let mut pose = p.step(aim, BASE, 0.0);
        for i in 1..120 {
            pose = p.step(aim, BASE, i as f32 * 0.05);
        }
        assert!((pose.joints[HEAD].twist - 0.6).abs() < 1e-3);
        assert!((pose.facing - (BASE - 0.3)).abs() < 1e-3);
        assert!((pose.joints[HEAD].swing - 0.2).abs() < 1e-3);
    }
}
