//! Glass panes: one block id, a thin see-through sheet that joins its neighbours the way fences do.
//!
//! A pane is a post (a two-voxel-square strip, the full height of its cell) plus one arm toward each side that joins
//! it: a pane or a whole solid cube to the east, west, south or north. The shape comes from the neighbours, through
//! the engine's shape rule (`terrane_core::block::set_shape_rule`), so one set of boxes does two jobs: the mesher cuts
//! the faces from them (drawn as translucent glass, `Mesh::shaped_glass`), and the body collides with them. So the
//! collider follows the arms.
//!
//! Stacks join with no seam: every box runs the full height of the cell, so the faces at the top and bottom of a pane
//! meet the same faces of the pane above or below. The mesher drops a translucent face that a same-block neighbour has
//! exactly on the shared plane, so a stack shows one sheet and no frame between panes.
//!
//! Stained glass (13 Dec 2026): sixteen more panes, one per wool colour (`blocks::STAINED_PANES`), and sixteen glass cubes
//! (`blocks::STAINED_GLASS`). They are the same block as the plain ones in every rule, so a pane of any colour joins
//! a pane of any other, and any glass cube; only the colour of its faces comes from the block.
//!
//! The pane is marked as a prop block (the mesher treats it as air) and as shaped and translucent. It has no prop of
//! its own: the prop layer draws nothing for it.
use crate::blocks;
use crate::carpentry;
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::{
    is_glass, mark_glass, mark_prop_block, mark_shaped, mark_translucent, BlockId, Boxes, MAX_BOXES,
};
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The post: the centre of the cell, 2/16 square, full height.
const POST: [f32; 6] = [0.4375, 0.0, 0.4375, 0.5625, 1.0, 0.5625];
/// Each arm, with the neighbour direction it points at: east, west, south, north. Each runs from the post to the cell
/// edge, full height.
const ARMS: [([i32; 2], [f32; 6]); 4] = [
    ([1, 0], [0.5625, 0.0, 0.4375, 1.0, 1.0, 0.5625]),
    ([-1, 0], [0.0, 0.0, 0.4375, 0.4375, 1.0, 0.5625]),
    ([0, 1], [0.4375, 0.0, 0.5625, 0.5625, 1.0, 1.0]),
    ([0, -1], [0.4375, 0.0, 0.0, 0.5625, 1.0, 0.4375]),
];

/// The plain glass pane block's id, if the table has it.
fn pane_id() -> Option<BlockId> {
    static ID: OnceLock<Option<BlockId>> = OnceLock::new();
    *ID.get_or_init(|| blocks::REGISTRY.id_of(blocks::PANE))
}

/// The ids of every pane: the plain one and the sixteen stained ones.
fn pane_ids() -> Vec<BlockId> {
    std::iter::once(blocks::PANE)
        .chain(blocks::STAINED_PANES)
        .filter_map(|n| blocks::REGISTRY.id_of(n))
        .collect()
}

/// A bit per block id that is a pane, built once.
fn pane_table() -> &'static [bool] {
    static T: OnceLock<Vec<bool>> = OnceLock::new();
    T.get_or_init(|| {
        let ids = pane_ids();
        let mut t = vec![false; ids.iter().copied().max().map_or(0, |m| m as usize + 1)];
        for id in ids {
            t[id as usize] = true;
        }
        t
    })
}

/// Whether a block id is a glass pane, plain or stained.
#[inline]
pub fn is_pane(id: BlockId) -> bool {
    pane_table().get(id as usize).copied().unwrap_or(false)
}

/// The id of the glass cube of wool colour `c` (index into `WOOL_DEFS`), or the plain glass for `None`.
pub fn stained_glass_id(c: usize) -> Option<BlockId> {
    blocks::REGISTRY.id_of(blocks::STAINED_GLASS[c])
}

/// Whether a neighbour joins an arm: a pane, a glass cube, or a whole solid cube (the same cubes a fence joins).
fn joins(id: BlockId) -> bool {
    is_pane(id) || is_glass(id) || carpentry::is_joinable_cube(id)
}

/// The boxes of a pane from its neighbours: the post, and an arm toward each joined side.
fn pane_boxes(near: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> Boxes {
    let mut out = Boxes {
        boxes: [[0.0; 6]; MAX_BOXES],
        n: 0,
    };
    out.boxes[0] = POST;
    out.n = 1;
    for (dir, arm) in ARMS.iter() {
        if joins(near(dir[0], 0, dir[1])) {
            out.boxes[out.n] = *arm;
            out.n += 1;
        }
    }
    out
}

/// The shape rule for panes (`terrane_core::block::set_shape_rule`): the boxes of a pane, or `None` for other blocks.
fn pane_rule(b: BlockId, near: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> Option<Boxes> {
    if !is_pane(b) {
        return None;
    }
    Some(pane_boxes(near))
}

/// Tells the engine about the panes: each is a shaped, translucent prop block, and its shape rule. Called with the
/// models (`models::register`), after the stairs.
pub fn register_shapes() {
    for id in pane_ids() {
        mark_shaped(id);
        mark_prop_block(id);
        mark_translucent(id);
    }
    for n in blocks::STAINED_GLASS {
        if let Some(id) = blocks::REGISTRY.id_of(n) {
            mark_glass(id);
        }
    }
    terrane_core::block::set_shape_rule(pane_rule);
}

/// The pane lab (`TERRANE_PANE_LAB`): a floating platform with a stone floor and wall, a three-high stack, a row and
/// a pane against the wall, for captures and scripted placement. It is built into a world that never saves.
pub const LAB_BASE: [i32; 3] = [1100, 180, 1024];

/// The blocks of the pane lab, by world cell.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let stone = id("stone");
    let pane = pane_id().expect("pane block");
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    // Floor: stone cubes, x -4..=4 and z -2..=4, one layer below the panes.
    for x in -4..=4 {
        for z in -2..=4 {
            out.push((at(x, 0, z), stone));
        }
    }
    // A wall of stone at x -4, to show a pane joining a solid cube.
    for y in 1..=3 {
        for z in -2..=4 {
            out.push((at(-4, y, z), stone));
        }
    }
    // The three-high stack, a row of three going east, and one pane against the wall.
    for y in 1..=3 {
        out.push((at(0, y, 0), pane));
    }
    for x in 2..=4 {
        out.push((at(x, 1, 0), pane));
    }
    out.push((at(-3, 2, 0), pane));
    // Stained glass at z 6: panes on y 1 to 2, and above them glass cubes on y 3 to 4, one colour a column,
    // so the sheet and the cube can be compared.
    for c in 0..blocks::STAINED_GLASS.len() {
        let x = c as i32 - 8;
        for z in 5..=7 {
            out.push((at(x, 0, z), stone));
        }
        if let (Some(g), Some(p)) = (
            stained_glass_id(c),
            blocks::REGISTRY.id_of(blocks::STAINED_PANES[c]),
        ) {
            out.push((at(x, 3, 6), g));
            out.push((at(x, 4, 6), g));
            out.push((at(x, 1, 6), p));
            out.push((at(x, 2, 6), p));
        }
    }
    out
}

/// The views of the pane lab: name, eye, yaw and pitch, the same form as the other labs (`carpentry::lab_views`).
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE.map(|v| v as f32);
    vec![
        // Looking east at the stack and the row: the stack's three panes show whether they meet with no seam.
        ("pane_stack", [bx - 2.0, by + 2.5, bz + 0.5], 0.0, -0.1),
        // Looking north at the row from its end.
        (
            "pane_row",
            [bx + 2.5, by + 2.5, bz + 5.0],
            -std::f32::consts::FRAC_PI_2,
            -0.1,
        ),
        // Looking south at the stained cubes and panes: sixteen colours in a row.
        (
            "stained_row",
            [bx - 0.5, by + 2.5, bz - 1.5],
            std::f32::consts::FRAC_PI_2,
            0.05,
        ),
        // Close and slanted at the panes of the colour row, to see the panes join and take their colours.
        ("stained_close", [bx + 3.0, by + 2.6, bz + 3.2], 2.0, -0.15),
        // Looking at the pane against the stone wall.
        (
            "pane_wall",
            [bx - 0.5, by + 2.5, bz - 3.5],
            std::f32::consts::FRAC_PI_2,
            -0.1,
        ),
    ]
}

/// The pane `id` as an item shows it: the post with an arm either side, in its glass colour, on the 16 grid.
pub fn item_voxels(id: BlockId) -> Vec<Voxel> {
    let rgb = crate::block_art::art(id).base;
    let mut v = Vec::new();
    for bx in [POST, ARMS[0].1, ARMS[1].1] {
        let lo = |c: f32| (c * G as f32).round() as i32;
        for x in lo(bx[0])..lo(bx[3]) {
            for y in lo(bx[1])..lo(bx[4]) {
                for z in lo(bx[2])..lo(bx[5]) {
                    if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
                        v.push(Voxel {
                            x: x as u8,
                            y: y as u8,
                            z: z as u8,
                            rgb,
                        });
                    }
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each pane is cut from its stained cube, so the cube needs a recipe of its own (21 Dec 2026: none had one).
    #[test]
    fn every_stained_glass_is_dyed_from_glass() {
        use crate::gameplay::recipe;
        for c in &crate::dyes::COLOURS {
            let key = format!("{}_glass", c.name);
            let r = recipe::by_key(&key).unwrap_or_else(|| panic!("no recipe makes {key}"));
            assert_eq!(r.ingredients, [("glass", 8), (c.dye, 1)]);
        }
    }

    fn pane() -> BlockId {
        pane_id().expect("pane block")
    }

    fn boxes_with(neighbour: BlockId, dirs: &[(i32, i32, i32)]) -> Vec<[f32; 6]> {
        let mut near = |dx: i32, dy: i32, dz: i32| {
            if dirs.contains(&(dx, dy, dz)) {
                neighbour
            } else {
                0
            }
        };
        let b = pane_boxes(&mut near);
        b.list().to_vec()
    }

    #[test]
    fn a_lone_pane_is_just_its_post() {
        assert_eq!(boxes_with(0, &[]), vec![POST]);
    }

    #[test]
    fn a_joined_side_adds_its_arm_and_air_adds_nothing() {
        let east = boxes_with(pane(), &[(1, 0, 0)]);
        assert_eq!(east, vec![POST, ARMS[0].1]);
        let stone = blocks::REGISTRY.id_of("stone").expect("stone");
        let west = boxes_with(stone, &[(-1, 0, 0)]);
        assert_eq!(west, vec![POST, ARMS[1].1]);
    }

    #[test]
    fn every_box_runs_the_full_height_so_stacks_meet_on_one_plane() {
        for arm in ARMS.iter().map(|a| a.1).chain([POST]) {
            assert_eq!((arm[1], arm[4]), (0.0, 1.0), "{arm:?}");
        }
    }

    #[test]
    fn all_four_arms_fit_under_the_box_limit() {
        let all = boxes_with(pane(), &[(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)]);
        assert_eq!(all.len(), 5);
        assert!(all.len() <= MAX_BOXES);
    }

    #[test]
    fn the_item_icon_has_voxels_on_the_grid() {
        let v = item_voxels(pane());
        assert!(!v.is_empty());
        assert!(v
            .iter()
            .all(|x| (x.x as i32) < G && (x.y as i32) < G && (x.z as i32) < G));
    }

    #[test]
    fn a_stack_of_three_panes_meets_with_no_seam_between_them() {
        register_shapes();
        let id = pane();
        let p = terrane_core::mesh::P;
        let mut padded = vec![0 as BlockId; p * p * p];
        for y in 4..=6 {
            padded[terrane_core::mesh::pidx(16, y, 16)] = id;
        }
        let m = terrane_core::mesh::mesh_padded(&padded);
        // Each pane has four sides to the air. Only the top of the top pane and the bottom of the bottom pane are
        // exposed: the faces between the three panes are the same face on both sides, so both are dropped.
        assert_eq!(m.shaped_glass.len(), 3 * 4 + 2);
    }

    #[test]
    fn registration_marks_the_block_for_the_mesher() {
        register_shapes();
        let id = pane();
        assert!(terrane_core::block::is_translucent(id));
        assert!(terrane_core::block::is_prop_block(id));
    }

    fn stained(c: usize) -> BlockId {
        stained_glass_id(c).expect("stained glass")
    }

    fn stained_pane(c: usize) -> BlockId {
        blocks::REGISTRY
            .id_of(blocks::STAINED_PANES[c])
            .expect("stained pane")
    }

    #[test]
    fn every_stained_pane_is_a_pane_and_every_stained_cube_is_glass() {
        register_shapes();
        for c in 0..blocks::STAINED_GLASS.len() {
            assert!(is_pane(stained_pane(c)), "{c}");
            assert!(!is_pane(stained(c)), "{c}");
            assert!(is_glass(stained(c)), "{c}");
            assert!(terrane_core::block::is_translucent(stained_pane(c)), "{c}");
            assert!(terrane_core::block::is_prop_block(stained_pane(c)), "{c}");
        }
        assert!(!is_glass(blocks::REGISTRY.id_of("stone").expect("stone")));
    }

    #[test]
    fn panes_of_any_colour_join_each_other_and_glass_cubes() {
        register_shapes();
        let red_pane = stained_pane(5);
        let east = boxes_with(stained_pane(12), &[(1, 0, 0)]);
        assert_eq!(east, vec![POST, ARMS[0].1]);
        let west = boxes_with(stained(3), &[(-1, 0, 0)]);
        assert_eq!(west, vec![POST, ARMS[1].1]);
        assert!(is_pane(red_pane));
    }

    #[test]
    fn a_stained_pane_item_takes_its_colour() {
        let red = item_voxels(stained_pane(5));
        let blue = item_voxels(stained_pane(12));
        assert!(!red.is_empty());
        assert_ne!(red[0].rgb, blue[0].rgb);
        assert_eq!(red[0].rgb, blocks::WOOL_DEFS[5].color);
    }

    #[test]
    fn two_stained_cubes_side_by_side_hide_the_faces_between_them() {
        register_shapes();
        let p = terrane_core::mesh::P;
        let mut padded = vec![0 as BlockId; p * p * p];
        padded[terrane_core::mesh::pidx(16, 5, 16)] = stained(5);
        padded[terrane_core::mesh::pidx(17, 5, 16)] = stained(12);
        let m = terrane_core::mesh::mesh_padded(&padded);
        // Five faces each, and the two that meet are dropped; the colours never merge into one quad.
        assert_eq!(m.glass.len(), 10);
        let blocks_seen: std::collections::BTreeSet<_> = m
            .glass
            .iter()
            .map(|q| ((q >> 32) & 0xffff) as BlockId)
            .collect();
        assert_eq!(blocks_seen.len(), 2);
    }

    #[test]
    fn a_row_of_panes_has_no_faces_inside_the_joints() {
        register_shapes();
        let id = pane();
        let p = terrane_core::mesh::P;
        let mut padded = vec![0 as BlockId; p * p * p];
        for x in 14..=18 {
            padded[terrane_core::mesh::pidx(x, 5, 16)] = id;
        }
        let m = terrane_core::mesh::mesh_padded(&padded);
        // Each cell: post plus an arm either side (ends of the row have one arm). Joints between post and arm,
        // and between neighbouring cells, are dropped: top, bottom, front and back of each box remain, plus the
        // two end caps of the whole row.
        let ends = m.shaped_glass.iter().filter(|f| f.face / 2 == 0).count();
        assert_eq!(ends, 2, "only the row's two end caps face along x");
    }

    #[test]
    fn panes_of_two_colours_meet_with_no_faces_between_them() {
        register_shapes();
        let (red, blue) = (stained_pane(5), stained_pane(12));
        let p = terrane_core::mesh::P;
        let mut padded = vec![0 as BlockId; p * p * p];
        padded[terrane_core::mesh::pidx(16, 5, 16)] = red;
        padded[terrane_core::mesh::pidx(17, 5, 16)] = blue;
        let m = terrane_core::mesh::mesh_padded(&padded);
        // Faces looking along x: only the two outer ends of the pair remain.
        let along_x = m.shaped_glass.iter().filter(|f| f.face / 2 == 0).count();
        assert_eq!(along_x, 2);
    }
}
