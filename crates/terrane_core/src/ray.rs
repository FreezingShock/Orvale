//! Picking: the first solid block a ray meets. The walk visits the voxel grid one cell at a time (Amanatides and
//! Woo, "A Fast Voxel Traversal Algorithm", 1987), so no block is skipped. Air and water are not targets: the ray
//! passes through them, so a player can break a block under the water and place a block into it.
use crate::block::BlockId;
use crate::{
    block::{is_water, AIR},
    model,
    world::World,
    BUILD_MIN_Y, BUILD_TOP_Y,
};

/// Longest ray the walk takes, in blocks. Keeps a ray that runs parallel to the ground from walking forever.
pub const MAX_RAY: f64 = 256.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// World position of the block that was hit.
    pub block: [i32; 3],
    /// Its block id.
    pub id: BlockId,
    /// The outward direction of the face the ray entered through: a unit step on one axis. Zero when the ray
    /// started inside the block, because then no face was entered.
    pub normal: [i32; 3],
    /// Distance from the origin to the face, in blocks.
    pub distance: f32,
}

impl Hit {
    /// The empty cell in front of the hit face: where a block placed on that face goes. None when the ray
    /// started inside a block.
    pub fn cell_in_front(&self) -> Option<[i32; 3]> {
        if self.normal == [0; 3] {
            return None;
        }
        Some([
            self.block[0] + self.normal[0],
            self.block[1] + self.normal[1],
            self.block[2] + self.normal[2],
        ])
    }
}

/// Where the ray meets a model block's box (see `model`) inside its cell, as a distance and a face normal, or `None`
/// when it passes through the cell's empty part. The ray is `o + d * t` in world coordinates.
fn model_hit(
    info: &model::Info,
    cell: [i32; 3],
    o: [f64; 3],
    d: [f64; 3],
    joined: [bool; 4],
) -> Option<(f64, [i32; 3])> {
    let local = [0, 1, 2].map(|a| o[a] - cell[a] as f64);
    let mut best = model::ray_box(local, d, info.bounds);
    // A joining model (a fence) can also be aimed at along its arms: a thin box from the post to the cell's edge.
    if info.joins {
        for (n, arm) in ARMS.iter().enumerate() {
            if !joined[n] {
                continue;
            }
            if let Some(hit) = model::ray_box(local, d, *arm) {
                if best.is_none_or(|b| hit.0 < b.0) {
                    best = Some(hit);
                }
            }
        }
    }
    best
}

/// The aim boxes of the four arms of a joining model, east, west, south, north (`(dx, dz)` of (1,0), (-1,0), (0,1),
/// (0,-1)): from the post's edge to the cell's edge, at the height the rails run.
const ARMS: [[f32; 6]; 4] = [
    [0.7, 0.3, 0.4, 1.0, 0.95, 0.6],
    [0.0, 0.3, 0.4, 0.3, 0.95, 0.6],
    [0.4, 0.3, 0.7, 0.6, 0.95, 1.0],
    [0.4, 0.3, 0.0, 0.6, 0.95, 0.3],
];

/// Which of the four sides of a joining model hold what it joins: the same model group or a whole solid block.
fn joined_sides(world: &mut World, info: &model::Info, v: [i32; 3]) -> [bool; 4] {
    if !info.joins {
        return [false; 4];
    }
    let mut out = [false; 4];
    for (n, (dx, dz)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
        if v[1] < 0 {
            continue;
        }
        let b = world.get_block(v[0] + dx, v[1], v[2] + dz);
        out[n] = match model::info(b) {
            Some(i) => i.joins,
            None => {
                solid(b)
                    && crate::player::is_solid(b)
                    && !crate::block::is_leaf(b)
                    && crate::block::slab_info(b).is_none()
            }
        };
    }
    out
}

/// Targets: anything but air and water.
fn solid(b: BlockId) -> bool {
    b != AIR && !is_water(b)
}

/// The first solid block along the ray from `origin` in direction `dir`, no further than `max_dist` blocks.
/// `dir` need not be normalized. Returns None for a zero or non-finite direction, when nothing solid is in reach,
/// or when the ray runs below the bottom of the world. Above the top of the world the cells count as air.
pub fn cast(world: &mut World, origin: [f32; 3], dir: [f32; 3], max_dist: f32) -> Option<Hit> {
    let o = origin.map(f64::from);
    if !o.iter().all(|v| v.is_finite()) {
        return None;
    }
    let raw = dir.map(f64::from);
    let len = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
    if !(len.is_finite() && len > 0.0) {
        return None;
    }
    let d = raw.map(|v| v / len);
    let max = if max_dist.is_finite() {
        f64::from(max_dist).clamp(0.0, MAX_RAY)
    } else {
        MAX_RAY
    };
    let top = BUILD_TOP_Y;

    // Block at a cell, or None below the world. Above the world the cells are air.
    let at = |w: &mut World, v: [i32; 3]| -> Option<BlockId> {
        if v[1] < BUILD_MIN_Y {
            None
        } else if v[1] >= top {
            Some(AIR)
        } else {
            Some(w.get_block(v[0], v[1], v[2]))
        }
    };

    let mut v = o.map(|c| c.floor() as i32);
    let start = at(world, v)?;
    if solid(start) {
        // A model block is only hit where its box is: the eye in the cell's empty part starts a normal walk.
        match model::info(start) {
            None if crate::block::aim_box(start).is_some() => {
                let local = [0, 1, 2].map(|a| o[a] - v[a] as f64);
                let bx = crate::block::aim_box(start).unwrap();
                if let Some((t, normal)) = model::ray_box(local, d, bx) {
                    if t <= max {
                        return Some(Hit {
                            block: v,
                            id: start,
                            normal,
                            distance: t as f32,
                        });
                    }
                }
            }
            None => {
                return Some(Hit {
                    block: v,
                    id: start,
                    normal: [0; 3],
                    distance: 0.0,
                });
            }
            Some(info) => {
                if let Some((t, normal)) = model_hit(&info, v, o, d, joined_sides(world, &info, v))
                {
                    if t <= max {
                        return Some(Hit {
                            block: v,
                            id: start,
                            normal,
                            distance: t as f32,
                        });
                    }
                }
            }
        }
    }

    // Distance along the ray to the next cell boundary on each axis (t_max), and between boundaries (t_delta).
    let mut step = [0i32; 3];
    let mut t_max = [f64::INFINITY; 3];
    let mut t_delta = [f64::INFINITY; 3];
    for a in 0..3 {
        if d[a] > 0.0 {
            step[a] = 1;
            t_max[a] = (v[a] as f64 + 1.0 - o[a]) / d[a];
            t_delta[a] = 1.0 / d[a];
        } else if d[a] < 0.0 {
            step[a] = -1;
            t_max[a] = (o[a] - v[a] as f64) / -d[a];
            t_delta[a] = -1.0 / d[a];
        }
    }

    loop {
        // Cross the nearest cell boundary.
        let a = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
            0
        } else if t_max[1] <= t_max[2] {
            1
        } else {
            2
        };
        let t = t_max[a];
        if t > max {
            return None;
        }
        v[a] += step[a];
        t_max[a] += t_delta[a];
        let mut normal = [0i32; 3];
        normal[a] = -step[a];
        let b = at(world, v)?;
        if solid(b) {
            if let Some(info) = model::info(b) {
                // Only the model's box is a target; a ray through the rest of the cell goes on.
                if let Some((t, n)) = model_hit(&info, v, o, d, joined_sides(world, &info, v)) {
                    if t <= max {
                        return Some(Hit {
                            block: v,
                            id: b,
                            normal: n,
                            distance: t as f32,
                        });
                    }
                }
                continue;
            }
            // A block with an aim box (a young crop) is only a target where that box is.
            if let Some(bx) = crate::block::aim_box(b) {
                let local = [0, 1, 2].map(|a| o[a] - v[a] as f64);
                if let Some((t, n)) = model::ray_box(local, d, bx) {
                    if t <= max {
                        return Some(Hit {
                            block: v,
                            id: b,
                            normal: n,
                            distance: t as f32,
                        });
                    }
                }
                continue;
            }
            return Some(Hit {
                block: v,
                id: b,
                normal,
                distance: t as f32,
            });
        }
    }
}
