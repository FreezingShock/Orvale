//! Plays hinged shapes turning (see `terrane_core::swing`): a shape swings about its hinge in the actor frame while the
//! mesh leaves its cells out, so the turn is smooth and a second use mid-turn reverses it from where it is.
use crate::actor::Frame;
use crate::icon_bake::Bx;
use glam::{Mat4, Vec3};
use terrane_core::swing::{ease, secs, Swing};

/// How long a shape stays drawn at rest after its turn, so the fresh mesh is in before it goes.
const LINGER: f32 = 0.2;

struct Active {
    swing: Swing,
    boxes: Vec<Bx>,
    faces: Vec<u8>,
    /// The turn runs from `from` to `to` (radians), starting at `start` seconds.
    from: f32,
    to: f32,
    start: f32,
}

impl Active {
    /// The angle at `now`, with the windup and settle of `ease`.
    fn angle(&self, now: f32) -> f32 {
        let k = ease((now - self.start) / secs());
        self.from + (self.to - self.from) * k
    }
}

#[derive(Default)]
pub(super) struct Swings {
    active: Vec<Active>,
}

impl Swings {
    /// Starts a turn at `now`. A turn of a cell already turning picks up from the angle it has reached and goes back to
    /// the other rest pose (0, or the first turn's full angle), however many times it has been turned about.
    pub(super) fn start(&mut self, swing: Swing, now: f32) {
        if let Some(i) = self.active.iter().position(|a| {
            a.swing.cell == swing.cell
                && a.swing.pivot == swing.pivot
                && (now - a.start) < secs() + LINGER
        }) {
            let old = self.active.remove(i);
            let at = old.angle(now);
            let back = if old.to == 0.0 { old.swing.angle } else { 0.0 };
            self.active.push(Active {
                from: at,
                to: back,
                start: now,
                ..old
            });
            return;
        }
        let boxes = swing
            .boxes
            .iter()
            .map(|b| Bx {
                min: b.min,
                max: b.max,
                rgb: b.rgb,
                glow: false,
            })
            .collect();
        let faces = swing.boxes.iter().map(|b| b.faces).collect();
        self.active.push(Active {
            to: swing.angle,
            swing,
            boxes,
            faces,
            from: 0.0,
            start: now,
        });
    }

    /// The newest turn of a shape in `cell`: when it started, and whether it is still on its way round at `now`. A
    /// finished one is known only while it lingers.
    pub(super) fn latest(&self, cell: [i32; 3], now: f32) -> Option<(f32, bool)> {
        self.active
            .iter()
            .rev()
            .find(|a| a.swing.cell == cell)
            .map(|a| (a.start, now - a.start < secs()))
    }

    /// Draws every turning shape for this frame and drops the ones that are done.
    pub(super) fn draw(&mut self, frame: &mut Frame, now: f32) {
        self.active.retain(|a| now - a.start < secs() + LINGER);
        for a in &self.active {
            let c = a.swing.cell;
            let pivot = Vec3::from_array(a.swing.pivot);
            let axis = Vec3::from_array(a.swing.axis);
            let m =
                Mat4::from_translation(Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) + pivot)
                    * Mat4::from_axis_angle(axis, a.angle(now))
                    * Mat4::from_translation(-pivot);
            // Each half is lit at its own cell's centre, as the prop layer does at rest.
            let origin = Vec3::new(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5);
            let row = |b: &Bx| b.min[1].floor().max(0.0) as usize;
            frame.boxes_prop(
                m,
                &a.boxes,
                &a.faces,
                &|b: &Bx| origin + Vec3::Y * (b.min[1].floor()),
                &|b: &Bx| a.swing.sides.get(row(b)).copied().unwrap_or(0),
                &|b: &Bx| a.swing.light.get(row(b)).copied(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_turned_back_and_forth_mid_swing_ends_at_a_rest_pose() {
        let door = Swing::about_y([0; 3], [0.5, 0.5], 1.5, Vec::new());
        let mut s = Swings::default();
        let step = secs() / 3.0;
        for (i, rest) in [1.5, 0.0, 1.5, 0.0, 1.5].into_iter().enumerate() {
            s.start(door.clone(), i as f32 * step);
            assert_eq!(s.active.len(), 1);
            assert_eq!(s.active[0].to, rest, "turn {i}");
        }
    }
}
