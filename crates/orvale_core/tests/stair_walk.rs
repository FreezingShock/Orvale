//! Walking up stairs: the body climbs straight, diagonal and inner-corner stairs using the boxes the stair rule gives.
use orvale_core::stairs::{self, Half, Stair};
use terrane_core::block::{Block, BlockId, AIR};
use terrane_core::model::Dir;
use terrane_core::player::{Blocks, Input, Player};

const STONE: BlockId = Block::Stone as BlockId;
const DT: f32 = 1.0 / 60.0;
const FLOOR: i32 = 10;

struct Grid<F: Fn(i32, i32, i32) -> BlockId>(F);
impl<F: Fn(i32, i32, i32) -> BlockId> Blocks for Grid<F> {
    fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
        (self.0)(x, y, z)
    }
}

fn stair(f: Dir, h: Half) -> Stair {
    Stair { facing: f, half: h }
}

/// Walks for `seconds` along `wish` and returns the highest feet height reached.
fn run(p: &mut Player, w: &mut impl Blocks, wish: [f32; 3], seconds: f32) -> f32 {
    let mut top = p.feet[1];
    for _ in 0..(seconds / DT).round() as usize {
        p.step(
            w,
            Input {
                wish,
                ..Input::default()
            },
            DT,
        );
        top = top.max(p.feet[1]);
    }
    top
}

/// A floor of stone below `FLOOR`, plus the given stairs at `FLOOR` and above.
fn world(stairs_at: Vec<([i32; 3], Stair)>) -> impl Blocks {
    Grid(move |x, y, z| {
        for (p, s) in &stairs_at {
            if [x, y, z] == *p {
                return stairs::stair_id(0, *s);
            }
        }
        if y < FLOOR {
            STONE
        } else {
            AIR
        }
    })
}

#[test]
fn walks_up_a_straight_staircase() {
    stairs::register_shapes();
    // Each stair is one cell higher than the one before, all facing west (low side toward the body).
    let mut w = world(vec![
        ([5, 10, 0], stair(Dir::West, Half::Bottom)),
        ([6, 11, 0], stair(Dir::West, Half::Bottom)),
        ([7, 12, 0], stair(Dir::West, Half::Bottom)),
    ]);
    let mut p = Player::new([2.5, 10.0, 0.5]);
    let top = run(&mut p, &mut w, [1.0, 0.0, 0.0], 3.0);
    assert!(
        top >= 13.0 - 1e-3,
        "did not climb the staircase: highest feet {top}"
    );
}

#[test]
fn walks_up_a_straight_staircase_on_a_diagonal() {
    stairs::register_shapes();
    let mut w = world(vec![
        ([5, 10, 0], stair(Dir::West, Half::Bottom)),
        ([6, 11, 0], stair(Dir::West, Half::Bottom)),
    ]);
    let mut p = Player::new([2.5, 10.0, 0.5]);
    let top = run(&mut p, &mut w, [1.0, 0.0, 0.08], 1.0);
    assert!(
        top >= 11.5 - 1e-3,
        "diagonal walk did not climb: highest feet {top}"
    );
}

#[test]
fn walks_up_over_an_inner_corner_stair() {
    stairs::register_shapes();
    // The stair at (5,10,0) has a perpendicular stair in front of it (4,10,0), so it is an inner corner.
    // Its step is on the east half, one block above the floor it stands on.
    let mut w = world(vec![
        ([4, 10, 0], stair(Dir::North, Half::Bottom)),
        ([5, 10, 0], stair(Dir::West, Half::Bottom)),
    ]);
    let mut p = Player::new([2.5, 10.0, 0.5]);
    let top = run(&mut p, &mut w, [1.0, 0.0, 0.0], 2.0);
    assert!(
        top >= 11.0 - 1e-3,
        "inner corner did not climb: highest feet {top}"
    );
}

#[test]
fn every_stair_state_has_its_own_collision_boxes() {
    stairs::register_shapes();
    let mut seen = std::collections::HashSet::new();
    for k in 0..orvale_core::blocks::STAIR_STATES {
        let id = stairs::stair_id(0, stair_from_state(k));
        // Alone in the air: the step is on the back half, so the boxes are the slab plus one step piece.
        let boxes = terrane_core::block::shaped_boxes(id, &mut |_, _, _| AIR)
            .expect("every stair state has a shape rule");
        assert!(boxes.n == 2, "state {k}: {} boxes", boxes.n);
        let list = boxes.list();
        let (slab, step) = (list[0], list[1]);
        assert!(slab[1] == 0.0 && slab[4] == 0.5 || slab[1] == 0.5 && slab[4] == 1.0);
        assert!(
            step[1] != slab[1] && step[4] != slab[4],
            "state {k}: step on the slab's layer"
        );
        seen.insert(format!("{:?}", list));
    }
    assert_eq!(
        seen.len(),
        orvale_core::blocks::STAIR_STATES,
        "two states share one box set"
    );
}

/// The stair of state `k` in `stair_of`'s order (facing pairs, bottom then top).
fn stair_from_state(k: usize) -> Stair {
    let facings = [Dir::South, Dir::North, Dir::East, Dir::West];
    Stair {
        facing: facings[k / 2],
        half: if k.is_multiple_of(2) {
            Half::Bottom
        } else {
            Half::Top
        },
    }
}

/// The stair lab as the game builds it: the cobble platform and `lab_cells`, at `LAB_BASE`.
fn lab_world() -> impl Blocks {
    let mut cells: std::collections::HashMap<[i32; 3], BlockId> = std::collections::HashMap::new();
    let [bx, by, bz] = stairs::LAB_BASE;
    let cobble = orvale_core::blocks::REGISTRY
        .id_of("cobble")
        .expect("cobble");
    for x in -4..=24 {
        for z in -6..=12 {
            cells.insert([bx + x, by, bz + z], cobble);
        }
    }
    for (p, id) in stairs::lab_cells() {
        cells.insert(p, id);
    }
    Grid(move |x, y, z| *cells.get(&[x, y, z]).unwrap_or(&AIR))
}

/// Walks the lab body for `frames` frames with `wish` held, from `start`, and returns the final feet.
fn lab_walk(start: [f32; 3], wish: [f32; 3], frames: usize) -> [f32; 3] {
    stairs::register_shapes();
    let mut w = lab_world();
    let mut p = Player::new(start);
    run(&mut p, &mut w, [0.0, 0.0, 0.0], 0.5);
    p.feet = start;
    for _ in 0..frames {
        p.step(
            &mut w,
            Input {
                wish,
                ..Input::default()
            },
            DT,
        );
    }
    p.feet
}

#[test]
fn lab_straight_walk_up_west_stair() {
    // Rx 5 is cobble with no stair in it. The stair at rx 6 faces west: slab top 181.5, step top 182 on its east half.
    let f = lab_walk([1205.5, 181.0, 1200.5], [1.0, 0.0, 0.0], 20);
    println!("lab straight: feet {f:?}");
    assert!(
        f[1] > 181.9 && f[0] > 1206.2,
        "did not climb the west stair: feet {f:?}"
    );
}

#[test]
fn lab_inner_corner_walk_up() {
    // Rx 13 is cobble. Walk west into the inner corner at rx 10..11, rz 9..10 (the stair at rx 11 is the one in front).
    let f = lab_walk([1213.5, 181.0, 1209.5], [-1.0, 0.0, 0.0], 40);
    println!("lab inner corner: feet {f:?}");
    assert!(
        f[1] > 181.9 && f[0] < 1211.5,
        "did not climb the inner corner: feet {f:?}"
    );
}

#[test]
fn lab_diagonal_walk_up_west_stair() {
    // The script's diagonal: walk east with a little south-west drift (wish z +0.2) into the same west stair.
    let f = lab_walk([1205.5, 181.0, 1200.5], [1.0, 0.0, 0.2], 26);
    println!("lab diagonal: feet {f:?}");
    assert!(
        f[1] > 181.9 && f[0] > 1206.2,
        "did not climb diagonally: feet {f:?}"
    );
}
