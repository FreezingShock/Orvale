//! Stairs: the shape rules and the geometry of a stair cell, with no block ids in it. A stair is a full half-cell
//! slab plus a step (a quarter, a half or three quarters of the cell's footprint) on the other half. The engine
//! never sees these rules: the game turns a cell's (facing, half, neighbours) into a shape here, then into voxels
//! (drawing) and boxes (collision).
//!
//! Conventions. `facing` is the direction of the LOW front: a stair placed facing the player has its low step toward
//! the player, and its high back on the `-facing` side. The `half` is `Bottom` (the full slab sits on the bottom
//! layer, the step rises on the top layer) or `Top` (upside down: the full slab hangs in the top layer, the step is on
//! the bottom layer). The step footprint is the back half of the cell, or a quarter of it (an outer corner), or the
//! back half plus one side quarter (an inner corner). "Left" and "right" are `facing` turned 90 degrees, with
//! `left = (dz, -dx)`.
//!
//! Shape rules follow Minecraft's (`getStairsShape`): a perpendicular stair in front makes an inner corner, one behind
//! makes an outer corner, and a stair of the same facing and half on the far side of the neighbour breaks the rule.
//! Coordinates are in sixteenths of a cell (`GRID`), the same 16 grid the fine-voxel props use.
use terrane_core::{fine::Voxel, model::Dir};

pub const GRID: i32 = 16;
const H: i32 = GRID / 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Half {
    Bottom,
    Top,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Straight,
    InnerLeft,
    InnerRight,
    OuterLeft,
    OuterRight,
}

/// A stair cell's own state, as the neighbours see it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stair {
    pub facing: Dir,
    pub half: Half,
}

/// The side of `d` to the left, as a step in x and z.
pub fn left_of(d: Dir) -> [i32; 2] {
    let [dx, dz] = d.step();
    [dz, -dx]
}

fn add(a: [i32; 2], b: [i32; 2]) -> [i32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn perpendicular(a: Dir, b: Dir) -> bool {
    let [ax, az] = a.step();
    let [bx, bz] = b.step();
    ax * bx + az * bz == 0
}

/// Works out a stair's shape from its neighbours. `stair_at(dx, dz)` gives the stair at that offset in the same layer
/// (same y), or `None` when it is not a stair. Only stairs of the same half count.
pub fn shape_of(me: Stair, stair_at: &dyn Fn(i32, i32) -> Option<Stair>) -> Shape {
    let fo = me.facing.step();
    let same = |s: &Option<Stair>| s.is_some_and(|s| s.half == me.half);
    // In front: a perpendicular stair makes an inner corner, unless a same-facing stair stands beside us on the
    // far side of it (then it is a straight run).
    let front = stair_at(fo[0], fo[1]);
    if same(&front) {
        let f1 = front.unwrap().facing;
        if perpendicular(me.facing, f1) {
            let back_of_front = {
                let o = f1.opposite().step();
                stair_at(o[0], o[1])
            };
            let blocked = back_of_front.is_some_and(|s| s.half == me.half && s.facing == me.facing);
            if !blocked {
                return if f1 == turn_left(me.facing) {
                    Shape::InnerLeft
                } else {
                    Shape::InnerRight
                };
            }
        }
    }
    // Behind: a perpendicular stair makes an outer corner.
    let back = stair_at(-fo[0], -fo[1]);
    if same(&back) {
        let f2 = back.unwrap().facing;
        if perpendicular(me.facing, f2) {
            let beyond = {
                let o = f2.step();
                stair_at(o[0], o[1])
            };
            let blocked = beyond.is_some_and(|s| s.half == me.half && s.facing == me.facing);
            if !blocked {
                return if f2 == turn_left(me.facing) {
                    Shape::OuterLeft
                } else {
                    Shape::OuterRight
                };
            }
        }
    }
    Shape::Straight
}

/// The direction 90 degrees to the left of `d`, as a `Dir`.
fn turn_left(d: Dir) -> Dir {
    Dir::ALL
        .into_iter()
        .find(|&x| x.step() == left_of(d))
        .expect("every left turn is a Dir")
}

/// Whether the point (`x`, `z`) in sixteenths of the cell is on the back half (the high side).
fn back_half(facing: Dir, x: i32, z: i32) -> bool {
    let b = facing.opposite().step();
    // Voxel centres, doubled so they are whole numbers: (2x + 1) - GRID is 0 never, so both halves are equal.
    (2 * x + 1 - GRID) * b[0] + (2 * z + 1 - GRID) * b[1] > 0
}

fn side_half(facing: Dir, left: bool, x: i32, z: i32) -> bool {
    let l = left_of(facing);
    let s = if left { l } else { [-l[0], -l[1]] };
    (2 * x + 1 - GRID) * s[0] + (2 * z + 1 - GRID) * s[1] > 0
}

/// Whether the step (the part that is not the full slab) covers the footprint point (`x`, `z`).
fn step_covers(facing: Dir, shape: Shape, x: i32, z: i32) -> bool {
    match shape {
        Shape::Straight => back_half(facing, x, z),
        Shape::OuterLeft => back_half(facing, x, z) && side_half(facing, true, x, z),
        Shape::OuterRight => back_half(facing, x, z) && side_half(facing, false, x, z),
        Shape::InnerLeft => back_half(facing, x, z) || side_half(facing, true, x, z),
        Shape::InnerRight => back_half(facing, x, z) || side_half(facing, false, x, z),
    }
}

/// Whether a voxel of the 16 grid (`x`, `y`, `z`) is solid for this stair.
pub fn solid(me: Stair, shape: Shape, x: i32, y: i32, z: i32) -> bool {
    let full_layer = match me.half {
        Half::Bottom => y < H,
        Half::Top => y >= H,
    };
    full_layer || step_covers(me.facing, shape, x, z)
}

/// Whether a voxel is in the step (the layer that is not full), not the full slab.
fn on_step_layer(me: Stair, y: i32) -> bool {
    match me.half {
        Half::Bottom => y >= H,
        Half::Top => y < H,
    }
}

/// The sprite's voxels: the solid cells of the grid, coloured by what each face is. The tread (the top of the step
/// and the top of a bottom stair's full slab) is `top`, the riser (the face of the step) is `front`, and the rest is
/// `base`. A tread is a voxel with air above it.
pub fn voxels(me: Stair, shape: Shape, base: [u8; 3], top: [u8; 3], front: [u8; 3]) -> Vec<Voxel> {
    let mut out = Vec::new();
    for y in 0..GRID {
        for z in 0..GRID {
            for x in 0..GRID {
                if !solid(me, shape, x, y, z) {
                    continue;
                }
                let above = y + 1 < GRID && solid(me, shape, x, y + 1, z);
                let rgb = if !above {
                    top
                } else if on_step_layer(me, y) && !step_covers_back_face(me, shape, x, z) {
                    front
                } else {
                    base
                };
                out.push(Voxel {
                    x: x as u8,
                    y: y as u8,
                    z: z as u8,
                    rgb,
                });
            }
        }
    }
    out
}

/// Whether the cell in front of this step voxel is open, so the voxel is a riser (its face toward the low side).
fn step_covers_back_face(me: Stair, shape: Shape, x: i32, z: i32) -> bool {
    let f = me.facing.step();
    let (nx, nz) = (x + f[0], z + f[1]);
    if !(0..GRID).contains(&nx) || !(0..GRID).contains(&nz) {
        return false;
    }
    step_covers(me.facing, shape, nx, nz)
}

/// The boxes a stair collides with, in block units (`[min x, min y, min z, max x, max y, max z]`): the full slab and
/// the step's pieces (one or two). A straight stair is two boxes, an outer corner two, an inner corner three.
pub fn boxes(me: Stair, shape: Shape) -> Vec<[f32; 6]> {
    let (slab_y, step_y) = match me.half {
        Half::Bottom => ((0.0, 0.5), (0.5, 1.0)),
        Half::Top => ((0.5, 1.0), (0.0, 0.5)),
    };
    let mut out = vec![[0.0, slab_y.0, 0.0, 1.0, slab_y.1, 1.0]];
    let back = quadrant(me.facing.opposite(), None);
    let side = |left: bool| quadrant(facing_side(me.facing, left), None);
    let pieces: Vec<[f32; 4]> = match shape {
        Shape::Straight => vec![back],
        Shape::OuterLeft => vec![quadrant_both(back, side(true))],
        Shape::OuterRight => vec![quadrant_both(back, side(false))],
        Shape::InnerLeft => vec![back, side(true)],
        Shape::InnerRight => vec![back, side(false)],
    };
    for [x0, z0, x1, z1] in pieces {
        out.push([x0, step_y.0, z0, x1, step_y.1, z1]);
    }
    out
}

fn facing_side(facing: Dir, left: bool) -> Dir {
    let l = left_of(facing);
    let s = if left { l } else { [-l[0], -l[1]] };
    Dir::ALL
        .into_iter()
        .find(|&x| x.step() == s)
        .expect("a side is a Dir")
}

/// The half of the cell on side `d`, as `[min x, min z, max x, max z]` in block units.
fn quadrant(d: Dir, _unused: Option<()>) -> [f32; 4] {
    match d {
        Dir::East => [0.5, 0.0, 1.0, 1.0],
        Dir::West => [0.0, 0.0, 0.5, 1.0],
        Dir::South => [0.0, 0.5, 1.0, 1.0],
        Dir::North => [0.0, 0.0, 1.0, 0.5],
    }
}

/// The overlap of two half-cell rectangles: a quarter of the cell.
fn quadrant_both(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

/// The stair a click places, from the clicked face and where on it the click landed. Clicking the underside of a
/// block (or the lower half of a side face) gives an upside-down stair; facing is toward the player, so the low step
/// is on their side. `look` is the player's horizontal look direction.
pub fn place_from(normal: [i32; 3], hit_y_frac: f32, look: Dir) -> Stair {
    let half = if normal[1] < 0 || (normal[1] == 0 && hit_y_frac > 0.5) {
        Half::Top
    } else {
        Half::Bottom
    };
    Stair {
        facing: look.opposite(),
        half,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: i32, _: i32) -> Option<Stair> {
        None
    }

    fn count(me: Stair, shape: Shape) -> usize {
        (0..GRID)
            .flat_map(|y| (0..GRID).flat_map(move |z| (0..GRID).map(move |x| (x, y, z))))
            .filter(|&(x, y, z)| solid(me, shape, x, y, z))
            .count()
    }

    #[test]
    fn a_lone_stair_is_straight_and_has_three_quarters_of_a_cell() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        assert_eq!(shape_of(me, &none), Shape::Straight);
        // Full bottom layer (16*16*8) plus the back half of the top layer (16*8*8).
        assert_eq!(count(me, Shape::Straight), 2048 + 1024);
    }

    #[test]
    fn corners_have_the_counts_of_their_footprints() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        assert_eq!(count(me, Shape::OuterLeft), 2048 + 512);
        assert_eq!(count(me, Shape::InnerRight), 2048 + 1536);
    }

    #[test]
    fn a_perpendicular_stair_in_front_makes_an_inner_corner() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        // In front of us (south) is a stair facing east: the inner corner turns toward east.
        let s = |dx: i32, dz: i32| {
            if (dx, dz) == (0, 1) {
                Some(Stair {
                    facing: Dir::East,
                    half: Half::Bottom,
                })
            } else {
                None
            }
        };
        let shape = shape_of(me, &s);
        assert!(matches!(shape, Shape::InnerLeft | Shape::InnerRight));
    }

    #[test]
    fn a_perpendicular_stair_behind_makes_an_outer_corner() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        let s = |dx: i32, dz: i32| {
            if (dx, dz) == (0, -1) {
                Some(Stair {
                    facing: Dir::East,
                    half: Half::Bottom,
                })
            } else {
                None
            }
        };
        assert!(matches!(
            shape_of(me, &s),
            Shape::OuterLeft | Shape::OuterRight
        ));
    }

    #[test]
    fn a_stair_of_the_other_half_does_not_join() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        let s = |dx: i32, dz: i32| {
            if (dx, dz) == (0, -1) {
                Some(Stair {
                    facing: Dir::East,
                    half: Half::Top,
                })
            } else {
                None
            }
        };
        assert_eq!(shape_of(me, &s), Shape::Straight);
    }

    #[test]
    fn an_upside_down_stair_is_the_mirror_of_the_upright_one() {
        for shape in [Shape::Straight, Shape::InnerLeft, Shape::OuterRight] {
            let up = Stair {
                facing: Dir::West,
                half: Half::Bottom,
            };
            let down = Stair {
                facing: Dir::West,
                half: Half::Top,
            };
            for y in 0..GRID {
                for z in 0..GRID {
                    for x in 0..GRID {
                        assert_eq!(
                            solid(up, shape, x, y, z),
                            solid(down, shape, x, GRID - 1 - y, z),
                            "{shape:?} at {x},{y},{z}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_step_is_on_the_back_side_only() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        // High side is north (-z). A voxel at the north edge, top layer, is solid; at the south edge it is not.
        assert!(solid(me, Shape::Straight, 8, 12, 2));
        assert!(!solid(me, Shape::Straight, 8, 12, 14));
    }

    #[test]
    fn boxes_match_the_voxels_in_volume() {
        for shape in [
            Shape::Straight,
            Shape::OuterLeft,
            Shape::OuterRight,
            Shape::InnerLeft,
            Shape::InnerRight,
        ] {
            for half in [Half::Bottom, Half::Top] {
                let me = Stair {
                    facing: Dir::North,
                    half,
                };
                let vol: f32 = boxes(me, shape)
                    .iter()
                    .map(|b| (b[3] - b[0]) * (b[4] - b[1]) * (b[5] - b[2]))
                    .sum();
                // Boxes overlap at the inner corner, so the check allows that overlap.
                let vox = count(me, shape) as f32 / 4096.0;
                assert!(
                    (vol - vox).abs() < 0.26,
                    "{shape:?} {half:?}: boxes {vol} voxels {vox}"
                );
            }
        }
    }

    #[test]
    fn placing_on_the_underside_or_the_top_half_of_a_side_upside_down() {
        assert_eq!(place_from([0, -1, 0], 0.0, Dir::East).half, Half::Top);
        assert_eq!(place_from([0, 1, 0], 0.0, Dir::East).half, Half::Bottom);
        assert_eq!(place_from([1, 0, 0], 0.8, Dir::East).half, Half::Top);
        assert_eq!(place_from([1, 0, 0], 0.2, Dir::East).half, Half::Bottom);
        // Facing is toward the player: looking east, the low step is on the west side.
        assert_eq!(place_from([0, 1, 0], 0.0, Dir::East).facing, Dir::West);
    }
}
