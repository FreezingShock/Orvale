//! Glass panes: one block id, drawn as a thin glass sheet that joins its neighbours the way fences do.
//!
//! A pane is a post (a two-voxel-square centre strip, the full height of the cell) plus an arm toward each side that
//! joins it: a pane or a whole solid cube to the east, west, south or north. Every strip and arm has a top row and a
//! bottom row, and those rows are the frame. A row is drawn in frame colour only where no pane stands above (for the
//! top row) or below (for the bottom row); where a pane does stand, the row is glass. So a stack of panes reads as one
//! sheet with no seam at the cell edges, and the frame appears only at the top and bottom of the stack.
//!
//! Everything here is in the prop layer on the 16 grid (`models::GRID`), like the fence posts and rails
//! (`carpentry`), and reuses its neighbour rule for solid cubes (`carpentry::is_joinable_cube`). The block does not
//! block the body: panes are see-through and walkable, as a pane is in a frame you can step through the gap of.
//! The glass colour is the glass block's art base, so the pane is opaque in this pass; true transparency is not done.
use crate::blocks;
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::{BlockId, GLASS};
use terrane_core::{
    fine::{Prop, Voxel},
    model::{Attach, StateDef},
};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The segments of a pane, in `NAMES` order: the post (the centre strip), then the arms east, west, south and north.
const SEGMENTS: usize = 5;
const POST: usize = 0;
/// Each segment's pieces: the body (glass, between the rows), then the top row and the bottom row, each in frame
/// colour and in glass colour (the glass one draws where a pane stands beside it above or below).
const BODY: usize = 0;
const TOP_FRAME: usize = 1;
const TOP_GLASS: usize = 2;
const BOTTOM_FRAME: usize = 3;
const BOTTOM_GLASS: usize = 4;
const PIECES: usize = 5;

/// Where each arm points, with its segment number: east, west, south, north.
const ARMS: [([i32; 2], usize); 4] = [([1, 0], 1), ([-1, 0], 2), ([0, 1], 3), ([0, -1], 4)];

macro_rules! segment_names {
    ($s:literal) => {
        [
            concat!("glass_pane_", $s, "_body"),
            concat!("glass_pane_", $s, "_top_frame"),
            concat!("glass_pane_", $s, "_top_glass"),
            concat!("glass_pane_", $s, "_bottom_frame"),
            concat!("glass_pane_", $s, "_bottom_glass"),
        ]
    };
}

/// The sprite names, `[segment][piece]`.
pub const NAMES: [[&str; PIECES]; SEGMENTS] = [
    segment_names!("post"),
    segment_names!("arm_e"),
    segment_names!("arm_w"),
    segment_names!("arm_s"),
    segment_names!("arm_n"),
];

/// The thin box of each segment on the 16 grid: x0, x1, z0, z1 (the post is 2 voxels square, the arms run from its
/// sides to the cell edge).
const BOUNDS: [[i32; 4]; SEGMENTS] = [
    [7, 9, 7, 9],
    [9, 16, 7, 9],
    [0, 7, 7, 9],
    [7, 9, 9, 16],
    [7, 9, 0, 7],
];

/// The frame colour: a dark slate blue, never black (the Orvale look).
const FRAME: Rgb = [52, 58, 86];

/// The aim box (the post, a little wider) and the walkable body: panes do not stop the body.
const PANE_AIM: [f32; 6] = [0.4, 0.0, 0.4, 0.6, 1.0, 0.6];

fn pane_id() -> Option<BlockId> {
    static ID: OnceLock<Option<BlockId>> = OnceLock::new();
    *ID.get_or_init(|| blocks::REGISTRY.id_of(blocks::PANE))
}

/// Whether a block id is a glass pane.
#[inline]
pub fn is_pane(id: BlockId) -> bool {
    pane_id() == Some(id)
}

/// The model group of the pane for `terrane_core::model::register`: one state, a prop, joined to its neighbours.
pub fn groups() -> Vec<Vec<StateDef>> {
    let Some(id) = pane_id() else {
        return Vec::new();
    };
    vec![vec![StateDef {
        id,
        attach: Attach::Floor,
        bounds: PANE_AIM,
        collide: None,
        free: true,
        prop: true,
        joins: true,
        base_override: None,
    }]]
}

/// Whether a neighbour joins an arm: a pane or a whole solid cube (the same cubes a fence joins).
fn joins(id: BlockId) -> bool {
    is_pane(id) || crate::carpentry::is_joinable_cube(id)
}

/// The pieces a pane at a cell draws, as `(segment, piece)` pairs. `near(dx, dy, dz)` gives the block at an offset.
pub fn pieces(near: &dyn Fn(i32, i32, i32) -> BlockId) -> Vec<(usize, usize)> {
    let above = is_pane(near(0, 1, 0));
    let below = is_pane(near(0, -1, 0));
    let mut out = Vec::new();
    push_segment(&mut out, POST, above, below);
    for &([dx, dz], segment) in ARMS.iter() {
        if joins(near(dx, 0, dz)) {
            push_segment(&mut out, segment, above, below);
        }
    }
    out
}

/// A segment's body and its two rows: a frame row where no pane stands beside it, a glass row where one does.
fn push_segment(out: &mut Vec<(usize, usize)>, segment: usize, above: bool, below: bool) {
    out.push((segment, BODY));
    out.push((segment, if above { TOP_GLASS } else { TOP_FRAME }));
    out.push((segment, if below { BOTTOM_GLASS } else { BOTTOM_FRAME }));
}

/// The sprite ids of every piece, `[segment][piece]`, looked up once from the sprite table.
fn ids() -> &'static [[Option<u32>; PIECES]; SEGMENTS] {
    static IDS: OnceLock<[[Option<u32>; PIECES]; SEGMENTS]> = OnceLock::new();
    IDS.get_or_init(|| {
        let index = crate::ground::sprites();
        let mut out = [[None; PIECES]; SEGMENTS];
        for (s, row) in NAMES.iter().enumerate() {
            for (p, name) in row.iter().enumerate() {
                out[s][p] = index.get(name, None, 1);
            }
        }
        out
    })
}

/// The props of a placed pane, pushed to `out`: the centre strip and each joined arm, with their rows. A pane is
/// drawn only from the block id `is_pane` knows.
pub fn props(
    block: BlockId,
    x: i32,
    y: i32,
    z: i32,
    near: &dyn Fn(i32, i32, i32) -> BlockId,
    out: &mut Vec<Prop>,
) {
    if !is_pane(block) {
        return;
    }
    for (segment, piece) in pieces(near) {
        if let Some(id) = ids()[segment][piece] {
            out.push(Prop::at(x, y, z, id));
        }
    }
}

/// The voxels of one piece of a segment. Body is the glass between the rows; each row is one voxel high at the top
/// (y 15) or the bottom (y 0), in frame or glass colour.
pub fn piece_voxels(segment: usize, piece: usize) -> Vec<Voxel> {
    let glass = glass_colour();
    let [x0, x1, z0, z1] = BOUNDS[segment];
    let (y0, y1, colour) = match piece {
        BODY => (1, G - 1, glass),
        TOP_FRAME => (G - 1, G, FRAME),
        TOP_GLASS => (G - 1, G, glass),
        BOTTOM_FRAME => (0, 1, FRAME),
        BOTTOM_GLASS => (0, 1, glass),
        _ => return Vec::new(),
    };
    let mut v = Vec::new();
    for x in x0..x1 {
        for y in y0..y1 {
            for z in z0..z1 {
                vox(&mut v, x, y, z, colour);
            }
        }
    }
    v
}

/// Every pane sprite, for the sprite table (`sprites::all`), in `NAMES` order.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    let mut out = Vec::new();
    for (s, row) in NAMES.iter().enumerate() {
        for (p, name) in row.iter().enumerate() {
            out.push((*name, piece_voxels(s, p)));
        }
    }
    out
}

/// The pane as an item shows it: the post with an arm either side, frame rows top and bottom.
pub fn item_voxels() -> Vec<Voxel> {
    let mut v = Vec::new();
    for (s, p) in [
        (POST, BODY),
        (POST, TOP_FRAME),
        (POST, BOTTOM_FRAME),
        (1, BODY),
        (1, TOP_FRAME),
        (1, BOTTOM_FRAME),
        (2, BODY),
        (2, TOP_FRAME),
        (2, BOTTOM_FRAME),
    ] {
        v.extend(piece_voxels(s, p));
    }
    v
}

/// The glass colour: the glass block's art base.
fn glass_colour() -> Rgb {
    crate::block_art::art(GLASS).base
}

fn vox(out: &mut Vec<Voxel>, x: i32, y: i32, z: i32, rgb: Rgb) {
    if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
        out.push(Voxel {
            x: x as u8,
            y: y as u8,
            z: z as u8,
            rgb,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: i32, _: i32, _: i32) -> BlockId {
        0
    }

    fn pane() -> BlockId {
        pane_id().expect("pane block")
    }

    fn has(v: &[(usize, usize)], segment: usize, piece: usize) -> bool {
        v.contains(&(segment, piece))
    }

    #[test]
    fn a_lone_pane_is_a_post_with_frame_rows_and_no_arms() {
        let v = pieces(&none);
        assert!(has(&v, POST, TOP_FRAME) && has(&v, POST, BOTTOM_FRAME));
        assert!(v.iter().all(|&(s, _)| s == POST));
    }

    #[test]
    fn a_pane_or_cube_beside_it_draws_an_arm_and_air_does_not() {
        let stone = crate::blocks::REGISTRY.id_of("stone").expect("stone");
        let east = |dx: i32, _: i32, dz: i32| if (dx, dz) == (1, 0) { pane() } else { 0 };
        assert!(pieces(&east).iter().any(|&(s, _)| s == 1));
        let cube = |dx: i32, _: i32, dz: i32| if (dx, dz) == (-1, 0) { stone } else { 0 };
        assert!(pieces(&cube).iter().any(|&(s, _)| s == 2));
        assert!(!pieces(&none).iter().any(|&(s, _)| s != POST));
    }

    #[test]
    fn stacked_panes_join_with_no_frame_between_them() {
        // A pane with a pane above: its top row is glass, not frame, in every segment it draws.
        let above = |_: i32, dy: i32, _: i32| if dy == 1 { pane() } else { 0 };
        let v = pieces(&above);
        assert!(has(&v, POST, TOP_GLASS) && !has(&v, POST, TOP_FRAME));
        assert!(has(&v, POST, BOTTOM_FRAME));
        // Likewise the pane below: its bottom row is glass.
        let below = |_: i32, dy: i32, _: i32| if dy == -1 { pane() } else { 0 };
        let w = pieces(&below);
        assert!(has(&w, POST, BOTTOM_GLASS) && !has(&w, POST, BOTTOM_FRAME));
        assert!(has(&w, POST, TOP_FRAME));
    }

    #[test]
    fn a_stack_of_three_has_frame_only_at_its_two_ends() {
        // Middle pane: glass rows both ways. Its rows match its neighbours' rows, so the join is flush.
        let both = |_: i32, dy: i32, _: i32| if dy != 0 { pane() } else { 0 };
        let v = pieces(&both);
        assert!(!has(&v, POST, TOP_FRAME) && !has(&v, POST, BOTTOM_FRAME));
        assert!(has(&v, POST, TOP_GLASS) && has(&v, POST, BOTTOM_GLASS));
    }

    #[test]
    fn every_pane_sprite_fits_the_grid_and_is_not_empty() {
        for (name, voxels) in sprites() {
            assert!(!voxels.is_empty(), "{name} has voxels");
            assert!(
                voxels
                    .iter()
                    .all(|v| (v.x as i32) < G && (v.y as i32) < G && (v.z as i32) < G),
                "{name} fits the grid"
            );
        }
    }

    #[test]
    fn a_pane_cell_draws_at_most_fifteen_pieces_against_nines_for_a_fence() {
        // All sixteen arm combinations, with and without a pane above and below: the most a cell draws.
        let mut most = 0;
        for mask in 0..16u8 {
            for (up, down) in [(false, false), (true, true)] {
                let near = move |dx: i32, dy: i32, dz: i32| {
                    let arm = |bit: u8, d: (i32, i32)| (dx, dz) == d && mask & bit != 0;
                    if dy == 1 && up || dy == -1 && down {
                        return pane();
                    }
                    if dy != 0 {
                        return 0;
                    }
                    if arm(1, (1, 0)) || arm(2, (-1, 0)) || arm(4, (0, 1)) || arm(8, (0, -1)) {
                        pane()
                    } else {
                        0
                    }
                };
                most = most.max(pieces(&near).len());
            }
        }
        assert_eq!(most, 15, "post plus four arms, three pieces each");
    }

    #[test]
    fn the_pane_block_and_its_group_exist() {
        assert!(pane_id().is_some());
        assert_eq!(groups().len(), 1);
    }
}
