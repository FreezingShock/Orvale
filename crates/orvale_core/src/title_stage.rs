//! Title-screen stages: the cinematic camera path behind the title for each place the title can stand in.
//!
//! The title needs a loaded world, and the only worlds that are always the same are the fixed ones: the plaza at the
//! spawn (whatever seed is open) and each dimension (its seed is fixed). A stage is a looping camera path over one of
//! those. The plaza keeps its slow orbit (`stage_for(None)` is `None`: the app's own turn); a dimension gets a path
//! of its own, so "Back to Title" from the Garden shows the Garden from good angles, not the plaza's cairn view.
//! Adding a dimension's stage is one entry in `STAGES`. Heights are above the ground at the key's own (x, z), so a
//! path follows the land instead of the numbers going stale when the map changes.

/// One key of a path: where the eye is and what it looks at (x, z), each with a height above the ground there.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub eye: [f32; 2],
    pub eye_up: f32,
    pub look: [f32; 2],
    pub look_up: f32,
}

/// A looping camera path over one dimension.
#[derive(Debug)]
pub struct Stage {
    /// The dimension this stage shows (`DimensionSpec::id`).
    pub dimension: u32,
    /// Seconds for one whole loop.
    pub loop_secs: f32,
    /// At least four keys; the path is a closed smooth curve through them.
    pub keys: &'static [Key],
}

const fn key(eye: [f32; 2], eye_up: f32, look: [f32; 2], look_up: f32) -> Key {
    Key {
        eye,
        eye_up,
        look,
        look_up,
    }
}

/// The Garden: a slow lap round the island at about 130 blocks out, rising and sinking, always looking in toward the
/// middle (the barn and the big trees) and drifting a little to the fields and the water on the way.
const GARDEN: &[Key] = &[
    key([0.0, 170.0], 8.5, [0.0, 20.0], 6.0),
    key([115.0, 120.0], 26.5, [10.0, 0.0], 8.0),
    key([160.0, -20.0], 14.5, [0.0, 0.0], 10.0),
    key([105.0, -125.0], 38.5, [-10.0, 5.0], 8.0),
    key([-30.0, -166.0], 31.0, [0.0, 0.0], 12.0),
    key([-146.0, -86.0], 36.0, [10.0, -10.0], 8.0),
    key([-160.0, 40.0], 12.5, [0.0, 0.0], 10.0),
    key([-90.0, 130.0], 28.5, [0.0, 10.0], 8.0),
];

/// Every stage, by dimension id.
pub const STAGES: &[Stage] = &[Stage {
    dimension: 1,
    loop_secs: 150.0,
    keys: GARDEN,
}];

/// The stage for the place the title stands in: a dimension's id, or `None` for the main world (the plaza orbit).
pub fn stage_for(dimension: Option<u32>) -> Option<&'static Stage> {
    let id = dimension?;
    STAGES.iter().find(|s| s.dimension == id)
}

/// The ground height at an (x, z) of a dimension, for stage heights. The Garden's is its layout's top layer.
pub fn ground(dimension: u32, x: i32, z: i32) -> f32 {
    match dimension {
        1 => crate::garden_layout::column(x, z).map_or(crate::garden_layout::GROUND_Y, |c| c.top)
            as f32,
        _ => 64.0,
    }
}

/// The top of the leaves that can reach an (x, z) of a dimension, for a camera to stay above.
fn canopy(dimension: u32, x: i32, z: i32) -> Option<f32> {
    match dimension {
        1 => crate::garden_layout::canopy_top(x, z).map(|y| y as f32),
        _ => None,
    }
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Catmull-Rom through p1..p2 at `t` (0..1), for a closed loop's neighbours p0 and p3.
fn spline(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let (t2, t3) = (t * t, t * t * t);
    0.5 * (2.0 * p1
        + (p2 - p0) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3)
}

/// The steepest the stage camera looks down, in radians (about 2.9 degrees).
const MAX_DOWN: f32 = 0.05;

/// Samples per second of the height table.
const TABLE_HZ: f32 = 4.0;
static TABLES: [std::sync::OnceLock<Vec<f32>>; STAGES.len()] =
    [const { std::sync::OnceLock::new() }; STAGES.len()];

/// The xz of the path and the height it needs on its own: `up` over the ground, never under the leaves of a tree near it.
fn raw_height(stage: &Stage, secs: f32) -> ([f32; 2], f32, [f32; 3]) {
    let n = stage.keys.len();
    let u = (secs / stage.loop_secs).rem_euclid(1.0) * n as f32;
    let i = (u.floor() as usize).min(n - 1);
    let t = smooth(u - i as f32);
    let k = |d: isize| &stage.keys[(i as isize + d).rem_euclid(n as isize) as usize];
    let comp = |f: &dyn Fn(&Key) -> f32| spline(f(k(-1)), f(k(0)), f(k(1)), f(k(2)), t);
    let (ex, ez) = (comp(&|k| k.eye[0]), comp(&|k| k.eye[1]));
    let (lx, lz) = (comp(&|k| k.look[0]), comp(&|k| k.look[1]));
    let (eu, lu) = (comp(&|k| k.eye_up), comp(&|k| k.look_up));
    let g = |x: f32, z: f32| ground(stage.dimension, x as i32, z as i32);
    // A path never dips into the land: the eye stays at least 6 blocks over the ground under it.
    let want = g(ex, ez) + eu.max(6.0);
    // ...nor inside a canopy: it clears the leaves above any tree near it by 4 blocks.
    let want =
        canopy(stage.dimension, ex as i32, ez as i32).map_or(want, |top| want.max(top + 4.0));
    ([ex, ez], want, [lx, g(lx, lz) + lu, lz])
}

/// The path's heights over one loop with the canopy clearance spread along the path: the need is widened 16 s each
/// way (the eye rises before the leaves) and then averaged over 20 s, so the camera glides over a crown, never pops.
fn height_table(stage: &Stage) -> Vec<f32> {
    let n = (stage.loop_secs * TABLE_HZ) as usize;
    let raw: Vec<f32> = (0..n)
        .map(|i| raw_height(stage, i as f32 / TABLE_HZ).1)
        .collect();
    let wrap = |i: isize| raw[i.rem_euclid(n as isize) as usize];
    let reach = (16.0 * TABLE_HZ) as isize;
    let widened: Vec<f32> = (0..n as isize)
        .map(|i| {
            (-reach..=reach)
                .map(|d| wrap(i + d))
                .fold(f32::MIN, f32::max)
        })
        .collect();
    let wide = |i: isize| widened[i.rem_euclid(n as isize) as usize];
    let blur = (10.0 * TABLE_HZ) as isize;
    (0..n as isize)
        .map(|i| (-blur..=blur).map(|d| wide(i + d)).sum::<f32>() / (2 * blur + 1) as f32)
        .collect()
}

/// The eye and the point looked at, `secs` into the stage. The loop wraps, and each leg eases at both ends so the
/// camera glides instead of stepping from key to key.
pub fn sample(stage: &Stage, secs: f32) -> ([f32; 3], [f32; 3]) {
    let (xz, _, look) = raw_height(stage, secs);
    let si = STAGES
        .iter()
        .position(|s| std::ptr::eq(s, stage))
        .unwrap_or(0);
    let table = TABLES[si].get_or_init(|| height_table(stage));
    let f = (secs / stage.loop_secs).rem_euclid(1.0) * table.len() as f32;
    let (i, w) = (f.floor() as usize % table.len(), f.fract());
    let smooth_y = table[i] * (1.0 - w) + table[(i + 1) % table.len()] * w;
    // The view never looks far down: the pitch is capped at `MAX_DOWN` so the horizon and sky stay in the frame.
    let d = ((look[0] - xz[0]).powi(2) + (look[2] - xz[1]).powi(2)).sqrt();
    let look_y = look[1].max(smooth_y - d * MAX_DOWN.tan());
    ([xz[0], smooth_y, xz[1]], [look[0], look_y, look[2]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garden_has_a_stage_and_the_main_world_keeps_its_orbit() {
        assert!(stage_for(Some(1)).is_some());
        assert!(stage_for(None).is_none());
        assert!(stage_for(Some(99)).is_none());
    }

    #[test]
    fn the_path_loops_and_stays_above_ground() {
        let s = stage_for(Some(1)).unwrap();
        let (a, _) = sample(s, 0.0);
        let (b, _) = sample(s, s.loop_secs);
        assert!((a[0] - b[0]).abs() < 1e-3 && (a[2] - b[2]).abs() < 1e-3);
        for i in 0..200 {
            let (eye, look) = sample(s, i as f32 * s.loop_secs / 200.0);
            let under = ground(1, eye[0] as i32, eye[2] as i32);
            assert!(eye[1] >= under + 6.0 - 1e-3, "eye under ground at step {i}");
            if let Some(top) = canopy(1, eye[0] as i32, eye[2] as i32) {
                assert!(eye[1] >= top + 4.0 - 1e-3, "eye in a canopy at step {i}");
            }
            assert!(look.iter().all(|v| v.is_finite()));
            let d = ((look[0] - eye[0]).powi(2) + (look[2] - eye[2]).powi(2)).sqrt();
            assert!(
                ((eye[1] - look[1]) / d).atan() <= MAX_DOWN + 1e-3,
                "looks too far down at step {i}"
            );
        }
    }

    #[test]
    fn the_path_is_smooth() {
        let s = stage_for(Some(1)).unwrap();
        let step = s.loop_secs / 2000.0;
        let mut last = sample(s, 0.0).0;
        for i in 1..2000 {
            let p = sample(s, i as f32 * step).0;
            let d = ((p[0] - last[0]).powi(2) + (p[2] - last[2]).powi(2)).sqrt();
            assert!(d < 3.0, "jump of {d} blocks at step {i}");
            assert!(
                (p[1] - last[1]).abs() < 4.0,
                "height pop {} at step {i}",
                p[1] - last[1]
            );
            last = p;
        }
    }
}
