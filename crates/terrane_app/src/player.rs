//! The player's eye: where it is and which way it looks, plus the unit vectors the move keys and the
//! renderer use. Anything that moves the player (walking physics, swimming, falling, knockback) changes
//! `pos` here; `App::update_player` calls `step` once per frame with the wished-for direction.
use glam::Vec3;

/// Blocks per second with no modifier.
pub const WALK_SPEED: f32 = 34.0;
/// Blocks per second with Shift held.
pub const SPRINT_SPEED: f32 = 220.0;
/// Radians of turn per mouse count at a sensitivity of 1.0 (see `Settings::mouse_sensitivity`).
const LOOK_PER_COUNT: f32 = 0.0022;
/// Pitch limit in radians, just short of straight up and down.
const PITCH_LIMIT: f32 = 1.5;

/// The eye's position, yaw (around the Y axis) and pitch (up and down), in blocks and radians.
pub struct Player {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

impl Player {
    /// A player at `pos` looking along `yaw` and `pitch`.
    pub fn new(pos: Vec3, yaw: f32, pitch: f32) -> Player {
        Player { pos, yaw, pitch }
    }

    /// The unit direction the eye looks in.
    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }

    /// Forward, right and up as unit vectors. Right is level with the ground; up is perpendicular to both.
    pub fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let fwd = self.forward();
        let right = fwd.cross(Vec3::Y).normalize();
        let up = right.cross(fwd);
        (fwd, right, up)
    }

    /// Turn by one mouse motion (`dx`, `dy` in counts). `sensitivity` is the settings' multiplier.
    pub fn look(&mut self, dx: f64, dy: f64, sensitivity: f32) {
        let look = LOOK_PER_COUNT * sensitivity;
        self.yaw += dx as f32 * look;
        self.pitch = (self.pitch - dy as f32 * look).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }
}
