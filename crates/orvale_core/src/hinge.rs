//! The one place a hinged block becomes a swing: doors, fence gates and trapdoors all turn through here, so a moving leaf
//! is the same voxels, with the same hidden faces, as the one that stands still, and the turn ends on the very cells the
//! static mesh then draws (no seam, no pop when it locks in).
use crate::models::GRID;
use std::collections::HashSet;
use terrane_core::fine::Voxel;
use terrane_core::swing::SwingBox;

/// The boxes of a voxel shape for a swing: one per voxel, each with only the faces no other voxel of the shape covers.
pub fn boxes(voxels: &[Voxel]) -> Vec<SwingBox> {
    let at: HashSet<[i32; 3]> = voxels
        .iter()
        .map(|v| [v.x as i32, v.y as i32, v.z as i32])
        .collect();
    let u = 1.0 / GRID as f32;
    voxels
        .iter()
        .map(|v| {
            let p = [v.x as i32, v.y as i32, v.z as i32];
            let mut faces = 0u8;
            for (f, n) in [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ]
            .iter()
            .enumerate()
            {
                if !at.contains(&[p[0] + n[0], p[1] + n[1], p[2] + n[2]]) {
                    faces |= 1 << f;
                }
            }
            let min = [p[0] as f32 * u, p[1] as f32 * u, p[2] as f32 * u];
            SwingBox {
                min,
                max: [min[0] + u, min[1] + u, min[2] + u],
                rgb: v.rgb,
                faces,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_touching_voxels_hide_the_faces_between_them() {
        let v = |x| Voxel {
            x,
            y: 0,
            z: 0,
            rgb: [1, 2, 3],
        };
        let b = boxes(&[v(0), v(1)]);
        assert_eq!(b[0].faces & 1, 0, "+x of the first is covered");
        assert_eq!(b[1].faces & 2, 0, "-x of the second is covered");
        assert_eq!(b[0].faces & 2, 2);
        assert_eq!(b[1].faces & 1, 1);
    }
}
