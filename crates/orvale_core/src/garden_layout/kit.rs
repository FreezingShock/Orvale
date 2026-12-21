//! Small shared pieces for the Garden's hand-built houses (docs/world/BUILDING.md section 4): a weathered stone foot,
//! flower boxes. Pure functions of the offset, so every machine builds the same house.
use super::Cell;

/// A stable hash of a cell in 0..100 (weathering and variation).
pub(super) fn mix(x: i32, y: i32, z: i32) -> i32 {
    (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(83_492_791) ^ z.wrapping_mul(19_349_663))
        .rem_euclid(100)
}

/// One block of a stone foot: mostly stone brick, with mossy and cobble patches so the plinth is never one flat grey.
pub(super) fn foot(dx: i32, dy: i32, dz: i32) -> &'static str {
    match mix(dx, dy, dz) {
        0..=54 => "stone_brick",
        55..=79 => "mossy_stone_brick",
        _ => "cobble",
    }
}

/// A window sill: a full plank block (`dy` of the box) with a potted plant on top (`dy + 1`). `seed` picks the pot.
pub(super) fn flower_box(dy: i32, box_dy: i32, seed: i32) -> Option<Cell> {
    if dy == box_dy {
        return Some(Cell::Block("plank"));
    }
    if dy == box_dy + 1 {
        return Some(Cell::Block(match seed.rem_euclid(3) {
            0 => "potted_poppy",
            1 => "potted_buttercup",
            _ => "potted_cornflower",
        }));
    }
    None
}

/// The second course of a stone foot: mostly cobble, with mossy cobble and brick through it.
pub(super) fn course(dx: i32, dy: i32, dz: i32) -> &'static str {
    match mix(dx, dy, dz) {
        0..=59 => "cobble",
        60..=84 => "mossy_cobble",
        _ => "stone_brick",
    }
}
