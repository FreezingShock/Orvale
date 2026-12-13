//! How a trail's ground meets the grass: its width along the route, and the soft edge where path turns to grass.
//! Every value is a pure function of (seed, x, z) and the distance to the trail's centre line, so load order
//! cannot change it.

use crate::noise::{fbm, rand, smoothstep};
use crate::salt;

/// Blocks over which a trail's ground fades out past its core. Inside the fade, path, coarse dirt and grass mix.
pub const EDGE_FADE: f32 = 4.0;
/// Blocks past a trail's edge within which steppe and desert coarse-dirt patches are left out, so the grass frames
/// the path instead of a brown patch matching its colour.
pub const CLEAR: f32 = 3.0;
/// Within this many blocks of a trail's centre line the ground is exactly the trail's profile, and only there can a
/// column be path. Past it the ground blends back to the terrain, so a path tile never stands on a blend.
pub const PULL_FULL: f32 = 3.0;
/// The most a trail may raise or lower the carved ground to meet its profile (blocks). Past it the carved ground is a
/// river bed, gully or valley the trail cannot level, so the trail is not on that column.
pub const MAX_RAISE: f32 = 2.6;
/// Over this many more blocks of gap the trail's pull fades out, so the ground eases back to its natural shape.
pub const RAISE_FADE: f32 = 2.0;
/// Within this many blocks of the centre line a column is always path, and only there do half-block rises become
/// slabs and stairs: a narrow stepped strip down the middle of the path, not the whole width. The path's outer
/// columns keep to whole blocks (their floor), a block lower than a slab beside them at most.
pub const STEP_REACH: f32 = 1.25;
/// Farthest from the centre line a trail column can be and still differ from grass. Terrain asks the plan for
/// trail distances up to this value.
pub const EDGE_REACH: f32 = 12.0;

/// What the ground of a column is, given its distance to the trail's centre line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    Grass,
    /// Coarse dirt in the fade: the path breaking up into the grass.
    Coarse,
    Path,
}

/// Half the width of a trail's core at (x, z), in blocks. It keeps the old average (about 1 block near spawn, 2.5
/// blocks far out), and a slow noise field swings it from 60% to 140% of that, so widths vary along the route.
pub fn half_width(seed: u64, x: f32, z: f32) -> f32 {
    let d = (x * x + z * z).sqrt();
    let base = 1.0 + 1.5 * smoothstep(60.0, 130.0, d);
    let swing = 0.6 + 0.8 * fbm(seed ^ salt::TRAIL_WIDTH, x * 0.06, z * 0.06, 2);
    base * swing
}

/// The cover of (x, z) at distance `td` from the centre line (`f32::MAX` when there is no trail near).
/// Inside 45% of the half width it is path. Past the core the path thins out over `EDGE_FADE` blocks: the chance
/// of path falls from certain to none, and coarse dirt takes half of what path leaves. A blend of per-block noise
/// and a 2-block noise field decides each column, so the edge breaks into clumps, not a hard line or speckle.
pub fn cover(seed: u64, x: f32, z: f32, td: f32) -> Cover {
    if td >= EDGE_REACH {
        return Cover::Grass;
    }
    let hw = half_width(seed, x, z);
    let core = hw * 0.45;
    if td < core {
        return Cover::Path;
    }
    let outer = hw + EDGE_FADE;
    if td >= outer {
        return Cover::Grass;
    }
    let t = (td - core) / (outer - core);
    let path_p = (1.0 - t) * (1.0 - t);
    let clump = 0.6 * rand(seed ^ salt::TRAIL_EDGE, x.floor() as i32, z.floor() as i32)
        + 0.4 * fbm(seed ^ salt::TRAIL_EDGE_CLUMP, x * 0.5, z * 0.5, 1);
    if clump < path_p {
        Cover::Path
    } else if clump < path_p + (1.0 - path_p) * 0.5 {
        Cover::Coarse
    } else {
        Cover::Grass
    }
}

/// True within `CLEAR` blocks of the path's edge at distance `td` from the centre line.
pub fn near_path(seed: u64, x: f32, z: f32, td: f32) -> bool {
    td < half_width(seed, x, z) + CLEAR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_zone_stops_three_blocks_past_the_edge() {
        let hw = half_width(7, 300.0, -200.0);
        assert!(near_path(7, 300.0, -200.0, hw));
        assert!(near_path(7, 300.0, -200.0, hw + CLEAR - 0.1));
        assert!(!near_path(7, 300.0, -200.0, hw + CLEAR + 0.1));
    }

    #[test]
    fn core_is_path_and_far_is_grass() {
        for s in 0..50 {
            let (x, z) = (300.0 + s as f32, -200.0);
            assert_eq!(cover(7, x, z, 0.0), Cover::Path);
            assert_eq!(cover(7, x, z, EDGE_REACH), Cover::Grass);
        }
    }

    #[test]
    fn fade_mixes_all_three_covers_and_is_deterministic() {
        let (mut path, mut coarse, mut grass) = (0, 0, 0);
        for i in 0..4000 {
            let (x, z) = ((i % 200) as f32 * 1.3, (i / 200) as f32 * 1.3 + 500.0);
            let hw = half_width(7, x, z);
            let td = hw + 1.0;
            let c = cover(7, x, z, td);
            assert_eq!(c, cover(7, x, z, td));
            match c {
                Cover::Path => path += 1,
                Cover::Coarse => coarse += 1,
                Cover::Grass => grass += 1,
            }
        }
        assert!(
            path > 0 && coarse > 0 && grass > 0,
            "{path} {coarse} {grass}"
        );
    }

    #[test]
    fn width_varies_but_keeps_its_average() {
        let (mut lo, mut hi, mut sum) = (f32::MAX, 0.0f32, 0.0f32);
        for i in 0..1000 {
            let w = half_width(7, (i * 37 % 1000) as f32, 400.0 + i as f32);
            lo = lo.min(w);
            hi = hi.max(w);
            sum += w;
        }
        assert!(hi - lo > 0.5, "width barely varies: {lo}..{hi}");
        let mean = sum / 1000.0;
        assert!((1.5..3.2).contains(&mean), "mean {mean}");
    }
}
