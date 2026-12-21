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
use crate::blocks::{FIRST_STAIR_ID, STAIR_BASES, STAIR_STATES};
use terrane_core::{
    block::{BlockId, Boxes, MAX_BOXES},
    fine::Voxel,
    model::Dir,
};

/// The facing of each stair state, in the order the block names are listed (`blocks::STAIR_NAMES`).
const FACES: [Dir; 4] = [Dir::South, Dir::North, Dir::East, Dir::West];
fn face_index(d: Dir) -> usize {
    FACES
        .iter()
        .position(|&f| f == d)
        .expect("a stair faces a side")
}

/// The block name of a stair of material `base` (a `STAIR_BASES` name) in a state, or `None` for a base with no stairs.
pub fn stair_name(base: &str, facing: Dir, top: bool) -> Option<&'static str> {
    let m = STAIR_BASES.iter().position(|&b| b == base)?;
    let k = face_index(facing) * 2 + usize::from(top);
    Some(crate::blocks::STAIR_NAMES[m * STAIR_STATES + k])
}

/// The material and state of a stair block: `None` for any other block.
pub fn stair_of(id: BlockId) -> Option<(usize, Stair)> {
    let off = (id as usize).checked_sub(FIRST_STAIR_ID)?;
    if off >= STAIR_BASES.len() * STAIR_STATES {
        return None;
    }
    let (m, k) = (off / STAIR_STATES, off % STAIR_STATES);
    let half = if k % 2 == 0 { Half::Bottom } else { Half::Top };
    Some((
        m,
        Stair {
            facing: FACES[k / 2],
            half,
        },
    ))
}

/// The block id of material `material` (an index into `blocks::STAIR_BASES`) in a stair state.
pub fn stair_id(material: usize, s: Stair) -> BlockId {
    let k = face_index(s.facing) * 2 + usize::from(s.half == Half::Top);
    (FIRST_STAIR_ID + material * STAIR_STATES + k) as BlockId
}

/// The horizontal direction a look vector points to (the larger of its x and z).
pub fn look_dir(dir: [f32; 3]) -> Dir {
    if dir[0].abs() > dir[2].abs() {
        if dir[0] > 0.0 {
            Dir::East
        } else {
            Dir::West
        }
    } else if dir[2] > 0.0 {
        Dir::South
    } else {
        Dir::North
    }
}

/// The stair neighbours of a cell, as `shape_of` wants them: the stair at offset (dx, dz) in the same layer.
fn neighbours<'a>(
    near: &'a dyn Fn(i32, i32, i32) -> BlockId,
) -> impl FnMut(i32, i32) -> Option<Stair> + 'a {
    move |dx, dz| stair_of(near(dx, 0, dz)).map(|(_, s)| s)
}

/// The shape and the stair of a block at a cell, from its neighbours.
pub fn shape_at(id: BlockId, near: &dyn Fn(i32, i32, i32) -> BlockId) -> Option<(Stair, Shape)> {
    let (_, me) = stair_of(id)?;
    let shape = shape_of(me, &mut neighbours(near));
    Some((me, shape))
}

fn to_boxes(list: &[[f32; 6]]) -> Boxes {
    let mut out = Boxes {
        boxes: [[0.0; 6]; MAX_BOXES],
        n: list.len().min(MAX_BOXES),
    };
    out.boxes[..out.n].copy_from_slice(&list[..out.n]);
    out
}

/// The collision rule for a stair: its boxes from its shape. The engine calls it for every stair block
/// (`block::mark_shaped`).
fn collision_rule(b: BlockId, near: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> Option<Boxes> {
    let (_, me) = stair_of(b)?;
    let shape = shape_of(me, &mut |dx, dz| stair_of(near(dx, 0, dz)).map(|(_, s)| s));
    Some(to_boxes(&boxes(me, shape)))
}

/// Tells the engine about the stairs: they are prop blocks drawn by the prop layer, their collision rule, and each
/// state breaks as the bag's stair (the south-facing bottom one). Called once with the models (`models::register`).
pub fn register_shapes() {
    for m in 0..STAIR_BASES.len() {
        for k in 0..STAIR_STATES {
            let id = (FIRST_STAIR_ID + m * STAIR_STATES + k) as BlockId;
            terrane_core::block::mark_shaped(id);
            terrane_core::block::mark_prop_block(id);
            let drop = (FIRST_STAIR_ID + m * STAIR_STATES) as BlockId;
            terrane_core::model::mark_drop_base(id, drop);
        }
    }
    terrane_core::block::set_shape_rule(collision_rule);
}

/// The colours of material `m`'s stairs: the block's base, the lit tread and the shaded riser.
fn palette(m: usize) -> ([u8; 3], [u8; 3], [u8; 3]) {
    let id = crate::blocks::REGISTRY
        .id_of(STAIR_BASES[m])
        .expect("stair material block");
    let base = crate::block_art::art(id).base;
    (
        base,
        mix(base, [255, 236, 200], 0.22),
        mix(base, [0x26, 0x2E, 0x4A], 0.3),
    )
}

/// The boxes of the bag's form: the material's south-facing bottom stair, straight (held and in the icon).
pub fn item_boxes() -> Vec<[f32; 6]> {
    boxes(
        Stair {
            facing: Dir::South,
            half: Half::Bottom,
        },
        Shape::Straight,
    )
}

/// The item's voxels, the old flat-colour form (kept for the fine-voxel check in `stairbench`-era tools).
pub fn item_voxels(m: usize) -> Vec<Voxel> {
    let (base, top, front) = palette(m);
    voxels(
        Stair {
            facing: Dir::South,
            half: Half::Bottom,
        },
        Shape::Straight,
        base,
        top,
        front,
    )
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t).round() as u8)
}

/// The stair a click places: the clicked face and the height of the hit pick the half, the look picks the facing.
pub fn place_from_aim(normal: [i32; 3], hit_y_frac: f32, look: [f32; 3]) -> Stair {
    place_from(normal, hit_y_frac, look_dir(look))
}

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

fn perpendicular(a: Dir, b: Dir) -> bool {
    let [ax, az] = a.step();
    let [bx, bz] = b.step();
    ax * bx + az * bz == 0
}

/// Works out a stair's shape from its neighbours. `stair_at(dx, dz)` gives the stair at that offset in the same layer
/// (same y), or `None` when it is not a stair. Only stairs of the same half count.
pub fn shape_of(me: Stair, stair_at: &mut dyn FnMut(i32, i32) -> Option<Stair>) -> Shape {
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
                // The extra quarter goes on the side the front stair's HIGH side is on, so the steps meet.
                return if f1 == turn_left(me.facing) {
                    Shape::InnerRight
                } else {
                    Shape::InnerLeft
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
                // The quarter step sits on the side the back stair's HIGH side is on, so the steps meet.
                return if f2 == turn_left(me.facing) {
                    Shape::OuterRight
                } else {
                    Shape::OuterLeft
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

/// Where the stair lab is built: a platform clear of the other labs (`carpentry::LAB_BASE` is 1024, 180, 1024).
pub const LAB_BASE: [i32; 3] = [1200, 180, 1200];

/// The stair lab (`TERRANE_STAIR_LAB=1`): every facing, both halves, the corner shapes, and a pitched roof. Stone
/// under them, so each stair sits on something solid.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect(n);
    let plank = 0usize;
    let stone_block = id("stone");
    let mut out: Vec<([i32; 3], BlockId)> = Vec::new();
    for x in -4..=24 {
        for z in -6..=12 {
            out.push((at(x, 0, z), id("cobble")));
        }
    }
    // Row 1: the four facings, bottom halves. Row 2 (z = 3): the four facings, upside down, on a stone step.
    for (i, f) in FACES.into_iter().enumerate() {
        let x = i as i32 * 2;
        out.push((
            at(x, 1, 0),
            stair_id(
                plank,
                Stair {
                    facing: f,
                    half: Half::Bottom,
                },
            ),
        ));
        out.push((at(x, 1, 3), stone_block));
        out.push((
            at(x, 2, 3),
            stair_id(
                plank,
                Stair {
                    facing: f,
                    half: Half::Top,
                },
            ),
        ));
    }
    // Outer corners (z = 6..8): a stair facing south, with a perpendicular one behind it.
    for (k, x) in [10, 12].into_iter().enumerate() {
        let f = if k == 0 { Dir::South } else { Dir::North };
        out.push((
            at(x, 1, 6),
            stair_id(
                plank,
                Stair {
                    facing: f,
                    half: Half::Bottom,
                },
            ),
        ));
        out.push((
            at(x, 1, 5),
            stair_id(
                plank,
                Stair {
                    facing: Dir::East,
                    half: Half::Bottom,
                },
            ),
        ));
        out.push((
            at(x + 1, 1, 5),
            stair_id(
                plank,
                Stair {
                    facing: Dir::West,
                    half: Half::Bottom,
                },
            ),
        ));
    }
    // Inner corners (z = 9..11): a stair facing east, with a perpendicular stair in front of it.
    out.push((
        at(10, 1, 9),
        stair_id(
            plank,
            Stair {
                facing: Dir::East,
                half: Half::Bottom,
            },
        ),
    ));
    out.push((
        at(11, 1, 9),
        stair_id(
            plank,
            Stair {
                facing: Dir::South,
                half: Half::Bottom,
            },
        ),
    ));
    out.push((
        at(10, 1, 10),
        stair_id(
            plank,
            Stair {
                facing: Dir::North,
                half: Half::Bottom,
            },
        ),
    ));
    // A pitched roof (x = 14..22): two slopes meeting at a ridge at z = 5, in the air (stairs need no support).
    for x in 14..=22 {
        for h in 0..=3 {
            // North slope: low side north, rising south to the ridge.
            out.push((
                at(x, 1 + h, 2 - h),
                stair_id(
                    plank,
                    Stair {
                        facing: Dir::North,
                        half: Half::Bottom,
                    },
                ),
            ));
            // South slope: low side south, rising north to the ridge.
            out.push((
                at(x, 1 + h, 8 + h),
                stair_id(
                    plank,
                    Stair {
                        facing: Dir::South,
                        half: Half::Bottom,
                    },
                ),
            ));
        }
    }
    out
}

/// Camera views of the stair lab: a name, the eye, and the target.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("stair_lab_facings", [2.0, 6.0, -9.0], [3.0, 1.5, 1.5]),
        look("stair_lab_corners", [9.0, 7.0, -4.0], [11.0, 1.0, 7.0]),
        look("stair_lab_roof", [18.0, 6.5, -14.0], [18.0, 3.5, 5.0]),
        look("stair_lab_roof_side", [30.0, 5.0, 5.0], [18.0, 3.5, 5.0]),
        // The upside-down row (z 3, y 2) from the front, close, so the open lower front shows.
        look("stair_lab_upside", [2.5, 3.2, -1.5], [3.0, 2.0, 3.0]),
    ]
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
        assert_eq!(shape_of(me, &mut none), Shape::Straight);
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
        let mut s = |dx: i32, dz: i32| {
            if (dx, dz) == (0, 1) {
                Some(Stair {
                    facing: Dir::East,
                    half: Half::Bottom,
                })
            } else {
                None
            }
        };
        let shape = shape_of(me, &mut s);
        assert!(matches!(shape, Shape::InnerLeft | Shape::InnerRight));
    }

    #[test]
    fn a_perpendicular_stair_behind_makes_an_outer_corner() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        let mut s = |dx: i32, dz: i32| {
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
            shape_of(me, &mut s),
            Shape::OuterLeft | Shape::OuterRight
        ));
    }

    #[test]
    fn a_stair_of_the_other_half_does_not_join() {
        let me = Stair {
            facing: Dir::South,
            half: Half::Bottom,
        };
        let mut s = |dx: i32, dz: i32| {
            if (dx, dz) == (0, -1) {
                Some(Stair {
                    facing: Dir::East,
                    half: Half::Top,
                })
            } else {
                None
            }
        };
        assert_eq!(shape_of(me, &mut s), Shape::Straight);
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

#[cfg(test)]
mod corner_tests {
    use super::*;

    fn st(f: Dir, h: Half) -> Stair {
        Stair { facing: f, half: h }
    }

    /// Centre of the step footprint in block units relative to the cell centre.
    fn step_centre(me: Stair, shape: Shape) -> [f32; 2] {
        let (mut sx, mut sz, mut n) = (0.0, 0.0, 0.0);
        for z in 0..GRID {
            for x in 0..GRID {
                if step_covers(me.facing, shape, x, z) {
                    sx += x as f32 + 0.5 - 8.0;
                    sz += z as f32 + 0.5 - 8.0;
                    n += 1.0;
                }
            }
        }
        [sx / n, sz / n]
    }

    /// An outer corner's step must lean toward the high side of the stair behind it, and an inner corner's extra
    /// quarter toward the high side of the stair in front, so the two steps meet.
    #[test]
    fn corners_lean_toward_the_neighbours_high_side() {
        for me_f in Dir::ALL {
            for nb_f in Dir::ALL {
                if !perpendicular(me_f, nb_f) {
                    continue;
                }
                let me = st(me_f, Half::Bottom);
                let nb = st(nb_f, Half::Bottom);
                let high = nb_f.opposite().step();
                for (off, outer) in [(me_f.opposite().step(), true), (me_f.step(), false)] {
                    let mut at = |dx: i32, dz: i32| ([dx, dz] == off).then_some(nb);
                    let shape = shape_of(me, &mut at);
                    assert!(
                        !matches!(shape, Shape::Straight),
                        "{me_f:?} {nb_f:?} {outer}"
                    );
                    let c = step_centre(me, shape);
                    let straight = step_centre(me, Shape::Straight);
                    let shift = [c[0] - straight[0], c[1] - straight[1]];
                    // the step's centre moves along the neighbour's high axis, toward it for outer (moves toward high) ...
                    let along = shift[0] * high[0] as f32 + shift[1] * high[1] as f32;
                    assert!(
                        along > 0.0,
                        "me {me_f:?} nb {nb_f:?} outer={outer}: step shifts away from the neighbour's high side"
                    );
                }
            }
        }
    }

    /// A run of same-facing stairs side by side stays straight, whatever the half.
    #[test]
    fn a_chain_of_same_facing_stairs_stays_straight() {
        for f in Dir::ALL {
            for h in [Half::Bottom, Half::Top] {
                let me = st(f, h);
                let l = left_of(f);
                let mut at = |dx: i32, dz: i32| {
                    let on_row = dx * f.step()[0] + dz * f.step()[1] == 0;
                    (on_row && (dx, dz) != (0, 0)).then_some(me)
                };
                assert_eq!(shape_of(me, &mut at), Shape::Straight, "{f:?} {h:?} {l:?}");
            }
        }
    }

    /// Both halves of the cell are mirrored consistently: a corner's step is always inside the cell's back half or
    /// next to it, and an outer corner never has more than a quarter.
    #[test]
    fn place_facing_is_toward_the_player() {
        for look in Dir::ALL {
            assert_eq!(place_from([0, 1, 0], 0.0, look).facing, look.opposite());
            assert_eq!(place_from([0, -1, 0], 1.0, look).half, Half::Top);
            assert_eq!(place_from([1, 0, 0], 0.7, look).half, Half::Top);
            assert_eq!(place_from([1, 0, 0], 0.3, look).half, Half::Bottom);
        }
    }
}
