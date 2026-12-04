//! The dwarf shown in the Pack. It stands to the right of the panel and turns to the pointer: the head follows
//! it, nodding and turning, and the body turns a little after. Both ease toward the pointer each frame, so the
//! motion is smooth and never snaps. It uses the character thread's model and pose (read only).

use terrane_core::anim::{Pose, HEAD};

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
        let want_twist = -lx * HEAD_TWIST;
        let want_nod = ly * HEAD_NOD;
        let want_body = lx * BODY_TURN;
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
