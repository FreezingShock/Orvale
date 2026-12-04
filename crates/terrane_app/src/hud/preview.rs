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
    let tan_x = tan_y * screen.width() / screen.height();
    eye + fwd * depth + right * (nx * tan_x * depth) + up * (ny * tan_y * depth)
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
/// Most the head turns sideways (twist) and nods (swing), in radians.
const HEAD_TWIST: f32 = 0.9;
const HEAD_NOD: f32 = 0.5;
/// Most the body turns toward the pointer, in radians.
const BODY_TURN: f32 = 0.45;

#[derive(Clone, Copy, Debug, Default)]
pub struct Preview {
    /// Head twist and nod as drawn, eased toward the pointer.
    twist: f32,
    nod: f32,
    /// Body turn from facing the viewer, as drawn.
    body: f32,
    /// Seconds of the last update, so the ease uses the real step.
    last: f32,
}

impl Preview {
    /// Eases toward the pointer at `look` (each axis -1 to 1, the screen's centre at 0), or toward straight
    /// ahead when the pointer is off the window. Returns the pose for this frame.
    pub fn step(&mut self, look: Option<[f32; 2]>, facing: f32, now: f32) -> Pose {
        let dt = (now - self.last).clamp(0.0, 0.1);
        self.last = now;
        let [lx, ly] = look.unwrap_or([0.0, 0.0]);
        let (lx, ly) = (lx.clamp(-1.0, 1.0), ly.clamp(-1.0, 1.0));
        // Screen y grows downward: a pointer above centre (ly < 0) tips the face up, a negative nod.
        let want_twist = lx * HEAD_TWIST;
        let want_nod = ly * HEAD_NOD;
        let want_body = -lx * BODY_TURN;
        let ease = |a: f32, b: f32, rate: f32| a + (b - a) * (1.0 - (-rate * dt).exp());
        self.twist = ease(self.twist, want_twist, HEAD_RATE);
        self.nod = ease(self.nod, want_nod, HEAD_RATE);
        self.body = ease(self.body, want_body, BODY_RATE);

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

    #[test]
    fn the_dwarf_turns_its_head_and_body_toward_the_pointer() {
        // The figure faces the viewer (facing 0). A pointer on the right turns the head with a positive twist and
        // the body with a negative turn; the body turns the figure's own right way, which the viewer sees as its left.
        let mut p = Preview::default();
        let mut pose = p.step(Some([1.0, 0.0]), 0.0, 0.0);
        for i in 1..60 {
            pose = p.step(Some([1.0, 0.0]), 0.0, i as f32 * 0.05);
        }
        assert!(
            pose.joints[HEAD].twist > 0.5,
            "head twist {}",
            pose.joints[HEAD].twist
        );
        assert!(pose.facing < -0.2, "body facing {}", pose.facing);
    }
}
