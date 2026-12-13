//! Local steering shared by every kind: no pathfinding, one step of look-ahead (`entity::probe`), and a line of sight
//! through the blocks.

use super::{Creature, World};
use terrane_core::entity::{probe, Ahead};

/// `dir`, turned away from a wall, a drop deeper than `max_drop` or water one step ahead: tries a small turn each
/// way, then wider ones, then gives up (zero).
pub(super) fn clear_way(
    c: &Creature,
    w: &mut impl World,
    dir: [f32; 2],
    max_drop: i32,
) -> [f32; 2] {
    let reach = c.body.half + 0.45;
    let feet = c.body.feet;
    let mut ok = |d: [f32; 2]| matches!(probe(w, feet, d, reach, max_drop), Ahead::Floor(_));
    if ok(dir) {
        return dir;
    }
    let side = if c.id.is_multiple_of(2) { 1.0 } else { -1.0 };
    for a in [0.8, -0.8, 1.6, -1.6, 2.6, -2.6] {
        let d = rotate(dir, a * side);
        if ok(d) {
            return d;
        }
    }
    [0.0, 0.0]
}

/// `d` turned by `a` radians (positive turns +x toward +z).
pub(super) fn rotate(d: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}

/// `d` scaled to length `speed` (zero stays zero).
pub(super) fn scale(d: [f32; 2], speed: f32) -> [f32; 2] {
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len < 1e-4 {
        return [0.0, 0.0];
    }
    [d[0] / len * speed, d[1] / len * speed]
}

/// Whether the straight line from `a` to `b` crosses no solid block (sampled every quarter block). Leaves count as
/// solid, so a crown hides the player.
pub(super) fn sees(w: &mut impl World, a: [f32; 3], b: [f32; 3]) -> bool {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let n = (len / 0.25).ceil() as i32;
    for i in 1..n {
        let t = i as f32 / n as f32;
        let p = [a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t];
        if w.solid(
            p[0].floor() as i32,
            p[1].floor() as i32,
            p[2].floor() as i32,
        ) {
            return false;
        }
    }
    true
}
