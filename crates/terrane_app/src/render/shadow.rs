//! The sun's shadow map: the light's snapped box, its matrix, and which chunks can cast into it.
//! The depth pass itself is in `draw.rs`; `frame.rs` asks for the matrix each frame.
use glam::{Mat4, Vec3};
use terrane_core::{ChunkPos, CS};

pub(crate) const SHADOW_SIZE: u32 = 4096; // shadow map resolution
pub(crate) const SHADOW_REACH: f32 = 300.0; // blocks from the camera that receive shadows
/// Size of one shadow texel in blocks (600 / 4096 = 0.146 now). The shadow box is snapped to whole texels.
pub(crate) const SHADOW_TEXEL: f32 = 2.0 * SHADOW_REACH / SHADOW_SIZE as f32;
/// The shadow box moves in steps of this many texels, so the map is redrawn rarely while walking.
pub(crate) const SHADOW_STEP: i32 = 16;
/// Blocks the shadow depth range reaches either side of the box centre, along the sun.
pub(crate) const SHADOW_DEPTH: f32 = 700.0;
/// A fixed sun for the shadow tests (the game takes the light from the clock, see app/sky.rs).
#[cfg(test)]
pub(crate) const SUN: [f32; 3] = [0.74, 0.34, 0.42];

/// The light's view and projection for the shadow map, and the integer key of its snapped box.
///
/// The sun fixes one frame of axes. The camera is put in that frame and rounded to a whole number
/// of `SHADOW_STEP` texels, and the box is centred on that point. Texel edges are then the same
/// lines in the world for every frame, so shadows do not shimmer as the camera moves. The key
/// changes only when the box moves, and the map is redrawn only then.
pub(crate) fn shadow_matrix(cam: Vec3, sun: Vec3) -> (Mat4, [i32; 3]) {
    let frame = glam::camera::rh::view::look_at_mat4(Vec3::ZERO, -sun, Vec3::Y);
    let step = SHADOW_TEXEL * SHADOW_STEP as f32;
    let k = (frame.transform_point3(cam) / step).round();
    let s = k * step;
    let view = Mat4::from_translation(Vec3::new(-s.x, -s.y, -s.z - SHADOW_DEPTH)) * frame;
    let proj = glam::camera::rh::proj::directx::orthographic(
        -SHADOW_REACH,
        SHADOW_REACH,
        -SHADOW_REACH,
        SHADOW_REACH,
        1.0,
        2.0 * SHADOW_DEPTH,
    );
    (proj * view, [k.x as i32, k.y as i32, k.z as i32])
}

/// Whether a chunk's box lies inside the light's clip volume, so it can cast into the shadow map.
pub(crate) fn chunk_in_light(light: &Mat4, pos: &ChunkPos) -> bool {
    let (ox, oy, oz) = pos.origin();
    let lo = Vec3::new(ox as f32, oy as f32, oz as f32);
    let hi = lo + Vec3::splat((CS as i32 * pos.cell()) as f32);
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for i in 0..8u32 {
        let c = Vec3::new(
            if i & 1 == 0 { lo.x } else { hi.x },
            if i & 2 == 0 { lo.y } else { hi.y },
            if i & 4 == 0 { lo.z } else { hi.z },
        );
        let p = light.project_point3(c);
        min = min.min(p);
        max = max.max(p);
    }
    max.x >= -1.0 && min.x <= 1.0 && max.y >= -1.0 && min.y <= 1.0 && max.z >= 0.0 && min.z <= 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a world point lands on the shadow map, in texels.
    fn texel(m: Mat4, p: Vec3) -> (f32, f32) {
        let c = m.project_point3(p);
        let n = SHADOW_SIZE as f32;
        ((c.x + 1.0) * 0.5 * n, (1.0 - c.y) * 0.5 * n)
    }

    #[test]
    fn shadow_texels_stay_on_the_same_world_lines() {
        // Two camera positions in different boxes: every world point must move by whole steps
        // of the texel grid, so the map is the same picture shifted, never resampled.
        let sun = Vec3::from_array(SUN).normalize();
        let (ma, ka) = shadow_matrix(Vec3::new(100.3, 60.0, -40.7), sun);
        let (mb, kb) = shadow_matrix(Vec3::new(131.9, 58.2, -17.2), sun);
        assert_ne!(ka, kb);
        for p in [
            Vec3::new(3.7, 12.1, -8.4),
            Vec3::new(-240.2, 40.0, 95.5),
            Vec3::new(510.0, 2.5, 33.3),
        ] {
            let (ax, ay) = texel(ma, p);
            let (bx, by) = texel(mb, p);
            for d in [ax - bx, ay - by] {
                let whole = (d / SHADOW_STEP as f32).round() * SHADOW_STEP as f32;
                assert!((d - whole).abs() < 0.01, "shift {d} is not whole steps");
            }
        }
    }

    #[test]
    fn shadow_matrix_is_unchanged_for_small_moves() {
        let sun = Vec3::from_array(SUN).normalize();
        let c = Vec3::new(100.3, 60.0, -40.7);
        let (m1, k1) = shadow_matrix(c, sun);
        let (m2, k2) = shadow_matrix(c + Vec3::splat(0.001), sun);
        assert_eq!(k1, k2);
        assert_eq!(m1.to_cols_array(), m2.to_cols_array());
    }

    #[test]
    fn chunks_outside_the_sun_box_are_culled() {
        let sun = Vec3::from_array(SUN).normalize();
        let (light, _) = shadow_matrix(Vec3::new(16.0, 30.0, 16.0), sun);
        assert!(chunk_in_light(&light, &ChunkPos::new(0, 0, 0, 0)));
        assert!(!chunk_in_light(&light, &ChunkPos::new(0, 300, 0, 300)));
        assert!(!chunk_in_light(&light, &ChunkPos::new(1, 100, 0, 100)));
    }
}
