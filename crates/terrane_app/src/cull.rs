//! View-frustum culling for chunks. A chunk whose box lies wholly outside the view is not drawn.
//! The test is six plane checks per chunk on the CPU, which is far cheaper than the vertices it saves.
use glam::{Mat4, Vec3, Vec4};
use terrane_core::{ChunkPos, CS};

/// The six planes of the view, normals pointing inside. A point is inside when `plane.dot(p) >= 0`.
pub struct Frustum {
    planes: [Vec4; 6],
}

impl Frustum {
    /// Planes from the combined view-projection matrix (Gribb and Hartmann). Depth runs from 0 to 1,
    /// as glam's `perspective_rh` and wgpu both use, so the near plane is row 2 on its own.
    pub fn new(view_proj: Mat4) -> Self {
        let (r0, r1, r2, r3) = (
            view_proj.row(0),
            view_proj.row(1),
            view_proj.row(2),
            view_proj.row(3),
        );
        Self {
            planes: [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2],
        }
    }

    /// The planes as (normal xyz, offset w), for the GPU culler.
    pub fn planes(&self) -> [[f32; 4]; 6] {
        self.planes.map(|p| p.to_array())
    }

    /// True unless the box from `min` to `max` (world blocks) lies wholly outside one plane. A box that
    /// only touches a plane counts as visible, so the test never hides something that could show.
    pub fn contains_box(&self, min: Vec3, max: Vec3) -> bool {
        self.planes.iter().all(|p| {
            let n = p.truncate();
            // The corner of the box furthest along the normal is the one that is inside first.
            let corner = Vec3::new(
                if n.x >= 0.0 { max.x } else { min.x },
                if n.y >= 0.0 { max.y } else { min.y },
                if n.z >= 0.0 { max.z } else { min.z },
            );
            n.dot(corner) + p.w >= 0.0
        })
    }

    /// True when the chunk's box (in blocks, at its own level of detail) may be seen.
    pub fn contains_chunk(&self, pos: &ChunkPos) -> bool {
        let (ox, oy, oz) = pos.origin();
        let size = (CS as i32 * pos.cell()) as f32;
        let min = Vec3::new(ox as f32, oy as f32, oz as f32);
        self.contains_box(min, min + Vec3::splat(size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app's camera: 70 degrees vertical, 16:9, looking down -Z from the origin.
    fn frustum() -> Frustum {
        let proj = glam::camera::rh::proj::directx::perspective(
            70f32.to_radians(),
            16.0 / 9.0,
            0.3,
            9000.0,
        );
        let view = glam::camera::rh::view::look_to_mat4(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        Frustum::new(proj * view)
    }

    #[test]
    fn boxes_ahead_are_seen_and_boxes_behind_are_not() {
        let f = frustum();
        let b = |x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32| {
            f.contains_box(Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z1))
        };
        assert!(b(-1.0, 1.0, -1.0, 1.0, -11.0, -9.0), "straight ahead");
        assert!(!b(-1.0, 1.0, -1.0, 1.0, 9.0, 11.0), "behind the eye");
        assert!(!b(200.0, 210.0, -1.0, 1.0, -11.0, -9.0), "far to the side");
        assert!(!b(-1.0, 1.0, 100.0, 110.0, -11.0, -9.0), "far above");
        assert!(
            !b(-1.0, 1.0, -1.0, 1.0, -9500.0, -9400.0),
            "past the far plane"
        );
        assert!(
            b(6.0, 8.0, -1.0, 1.0, -11.0, -9.0),
            "at the edge of the view"
        );
    }

    #[test]
    fn chunks_use_their_own_size_at_each_level() {
        let f = frustum();
        // Level 0 chunk at (0,0,-1) covers z -32..0 and sits in view.
        assert!(f.contains_chunk(&ChunkPos::new(0, 0, 0, -1)));
        // Level 4 chunk at (0,0,-1) covers z -512..0 at 16 times the size, so its near corner is in view.
        assert!(f.contains_chunk(&ChunkPos::new(4, 0, 0, -1)));
        // A chunk well behind the eye is not.
        assert!(!f.contains_chunk(&ChunkPos::new(0, 0, 0, 3)));
    }
}
