//! A third-person camera: it orbits a point above the body, sits a little over one shoulder, and pulls in when
//! a block would come between it and the body. It also carries the camera's feel: a wider view at speed, and a
//! shake on hard landings. Pure math over `player::Blocks`, so it is testable without a window.

use crate::player::{is_solid, Blocks};

/// Distance from the pivot, in blocks, standing and at full speed.
pub const DISTANCE: f32 = 4.0;
pub const DISTANCE_FAST: f32 = 4.0;
/// How far right of the pivot the camera sits. Minecraft keeps the camera on the centre line, so 0.
pub const SHOULDER: f32 = 0.0;
/// The camera keeps this far from any block, in blocks.
const CLEARANCE: f32 = 0.22;
/// How quickly the camera eases back out after a block stopped pulling it in, per second.
const OUT_RATE: f32 = 5.0;

/// The camera rig's state between frames.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    /// The distance used last frame.
    pub distance: f32,
    /// The pivot's height, eased so a step up or a landing does not jolt the view.
    pivot_y: Option<f32>,
    shake: f32,
    time: f32,
    /// View-width factor, eased: 1 at rest, more at speed.
    pub fov: f32,
}

impl Default for Orbit {
    fn default() -> Self {
        Orbit {
            distance: DISTANCE,
            pivot_y: None,
            shake: 0.0,
            time: 0.0,
            fov: 1.0,
        }
    }
}

/// This frame's camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub eye: [f32; 3],
    /// Multiply the field of view by this.
    pub fov: f32,
}

/// What the camera follows this frame.
#[derive(Clone, Copy, Debug)]
pub struct Follow {
    /// The point to orbit, usually just above the head.
    pub pivot: [f32; 3],
    /// The look direction (unit) and its right (unit, level).
    pub fwd: [f32; 3],
    pub right: [f32; 3],
    /// 0 at rest, 1 at full sprint (more while sliding).
    pub speed: f32,
    /// Ease the pivot's height (smooths stepping up a block on foot). Off while flying: there the body moves
    /// smoothly already, and easing a fast climb or dive only adds a lag that shakes with the frame time.
    pub smooth_y: bool,
}

impl Orbit {
    /// Shake the camera, `amount` 0..1.
    pub fn kick(&mut self, amount: f32) {
        self.shake = self.shake.max(amount.clamp(0.0, 1.0));
    }

    /// Forget the eased pivot height, after a teleport.
    pub fn reset(&mut self) {
        self.pivot_y = None;
    }

    pub fn update(&mut self, blocks: &mut impl Blocks, f: Follow, dt: f32) -> View {
        let dt = dt.clamp(0.0, 0.1);
        self.time += dt;
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();
        let py = match self.pivot_y {
            Some(y) if f.smooth_y && (f.pivot[1] - y).abs() < 3.0 => {
                y + (f.pivot[1] - y) * ease(18.0)
            }
            _ => f.pivot[1],
        };
        self.pivot_y = Some(py);
        let pivot = [f.pivot[0], py, f.pivot[2]];
        let s = f.speed.clamp(0.0, 1.5);
        self.fov += (1.0 + 0.1 * s - self.fov) * ease(6.0);

        // The wanted spot: back along the view, out over the shoulder.
        let want = DISTANCE + (DISTANCE_FAST - DISTANCE) * s.min(1.0);
        let side = clear_distance(blocks, pivot, f.right, SHOULDER);
        let base = [
            pivot[0] + f.right[0] * side,
            pivot[1],
            pivot[2] + f.right[2] * side,
        ];
        let back = [-f.fwd[0], -f.fwd[1], -f.fwd[2]];
        let room = clear_distance(blocks, base, back, want);
        self.distance = if room < self.distance {
            room
        } else {
            self.distance + (room.min(want) - self.distance) * ease(OUT_RATE)
        };
        let mut eye = [0, 1, 2].map(|i| base[i] + back[i] * self.distance);

        // Shake: a quick fading wobble.
        if self.shake > 0.001 {
            let t = self.time * 38.0;
            let a = self.shake * self.shake * 0.18;
            eye[0] += a * t.sin();
            eye[1] += a * (t * 1.3 + 1.0).sin();
            eye[2] += a * (t * 0.7 + 2.0).cos();
            self.shake *= (-7.0 * dt).exp();
        }
        View { eye, fov: self.fov }
    }
}

/// How far from `from` along unit `dir` the camera can go, up to `max`, keeping `CLEARANCE` from blocks.
pub fn clear_distance(blocks: &mut impl Blocks, from: [f32; 3], dir: [f32; 3], max: f32) -> f32 {
    let step = 0.05;
    let mut d = 0.0;
    while d < max {
        let next = (d + step).min(max);
        let p = [0, 1, 2].map(|i| from[i] + dir[i] * next);
        if near_solid(blocks, p) {
            return (d - CLEARANCE * 0.5).max(0.0);
        }
        d = next;
    }
    max
}

/// Is any block within `CLEARANCE` of `p` (checked at the corners of a small box)?
fn near_solid(blocks: &mut impl Blocks, p: [f32; 3]) -> bool {
    for dx in [-CLEARANCE, CLEARANCE] {
        for dy in [-CLEARANCE, CLEARANCE] {
            for dz in [-CLEARANCE, CLEARANCE] {
                let c = [p[0] + dx, p[1] + dy, p[2] + dz].map(|v| v.floor() as i32);
                if c[1] < 0 || is_solid(blocks.block(c[0], c[1], c[2])) {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{Block, BlockId, AIR};

    struct Grid<F: Fn(i32, i32, i32) -> BlockId>(F);
    impl<F: Fn(i32, i32, i32) -> BlockId> Blocks for Grid<F> {
        fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
            (self.0)(x, y, z)
        }
    }
    const STONE: BlockId = Block::Stone as BlockId;

    fn follow() -> Follow {
        Follow {
            pivot: [0.5, 12.0, 0.5],
            fwd: [1.0, 0.0, 0.0],
            right: [0.0, 0.0, 1.0],
            speed: 0.0,
            smooth_y: true,
        }
    }

    #[test]
    fn fast_flight_climb_keeps_the_eye_locked_to_the_body() {
        // Climbing at hundreds of blocks per second with a ragged frame time: the eye must rise exactly with the
        // pivot every frame (no lag that shakes with the frame time, no snapping between eased and not).
        let mut w = Grid(|_, _, _| AIR);
        let mut o = Orbit::default();
        let mut y = 100.0f32;
        let mut prev_gap = None;
        for i in 0..600 {
            let dt = if i % 3 == 0 { 1.0 / 30.0 } else { 1.0 / 144.0 };
            y += 400.0 * dt;
            let v = o.update(
                &mut w,
                Follow {
                    pivot: [0.5, y, 0.5],
                    smooth_y: false,
                    ..follow()
                },
                dt,
            );
            let gap = v.eye[1] - y;
            if let Some(p) = prev_gap {
                let d: f32 = gap - p;
                assert!(d.abs() < 1e-3, "eye jumped by {d} at frame {i}");
            }
            prev_gap = Some(gap);
        }
    }

    #[test]
    fn in_the_open_the_camera_sits_behind_and_over_the_shoulder() {
        let mut w = Grid(|_, y, _| if y < 10 { STONE } else { AIR });
        let mut o = Orbit::default();
        let v = o.update(&mut w, follow(), 1.0 / 60.0);
        assert!((v.eye[0] - (0.5 - DISTANCE)).abs() < 0.01);
        assert!((v.eye[2] - (0.5 + SHOULDER)).abs() < 0.01);
    }

    #[test]
    fn a_wall_behind_pulls_the_camera_in() {
        // A wall at x <= -2.
        let mut w = Grid(|x, y, _| if y < 10 || x <= -2 { STONE } else { AIR });
        let mut o = Orbit::default();
        let v = o.update(&mut w, follow(), 1.0 / 60.0);
        assert!(
            v.eye[0] > -1.0 - 1e-3,
            "camera inside the wall at {:?}",
            v.eye
        );
        assert!(v.eye[0] < 0.5);
    }

    #[test]
    fn speed_widens_the_view() {
        let mut w = Grid(|_, y, _| if y < 10 { STONE } else { AIR });
        let mut o = Orbit::default();
        let mut v = o.update(&mut w, follow(), 1.0 / 60.0);
        for _ in 0..120 {
            v = o.update(
                &mut w,
                Follow {
                    speed: 1.0,
                    ..follow()
                },
                1.0 / 60.0,
            );
        }
        assert!(v.fov > 1.08);
    }
}
