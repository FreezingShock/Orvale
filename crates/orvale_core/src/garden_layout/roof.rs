//! Roof helpers shared by every building (docs/world/BUILDING.md section 3).
//!
//! A pitched roof of stairs reads as a solid slope from inside only when each roof stair has an upside-down stair under
//! it. The underside is the opposite-facing `_top` twin (its tall back under the outer step, its low front toward the
//! ridge), so the ceiling climbs in one smooth diagonal. A same-facing twin makes a sawtooth that climbs the wrong way.
use super::*;

macro_rules! twins {
    ($n:expr, $($m:literal),* $(,)?) => {
        match $n {
            $(
                concat!($m, "_stair_south") => concat!($m, "_stair_north_top"),
                concat!($m, "_stair_north") => concat!($m, "_stair_south_top"),
                concat!($m, "_stair_east") => concat!($m, "_stair_west_top"),
                concat!($m, "_stair_west") => concat!($m, "_stair_east_top"),
            )*
            _ => return None,
        }
    };
}

/// The upside-down, opposite-facing twin of a roof stair, or `None` if `name` is not a stair. Covers every material in
/// `blocks::STAIR_BASES`.
pub(super) fn inverted(name: &str) -> Option<&'static str> {
    Some(twins!(
        name,
        "plank",
        "birch_plank",
        "dark_plank",
        "spruce_plank",
        "maple_plank",
        "acacia_plank",
        "willow_plank",
        "palm_plank",
        "cherry_plank",
        "cobble",
        "stone",
        "tile",
        "thatch",
        "dark_stone",
        "granite",
        "andesite",
        "slate",
        "diorite",
        "calcite",
        "path",
        "gravel",
        "polished_andesite",
        "polished_granite",
        "polished_diorite",
        "stone_brick",
        "sandstone",
        "basalt",
        "smooth_basalt",
        "deepslate",
        "smooth_deepslate",
        "deepslate_tiles",
        "deepslate_bricks",
        "tuff",
        "polished_tuff",
        "tuff_bricks",
        "gravel_bricks",
        "smooth_sandstone",
        "sandstone_tiles",
        "sandstone_bricks",
        "mossy_stone_brick",
        "red_sandstone",
        "smooth_red_sandstone",
        "red_sandstone_tiles",
        "red_sandstone_bricks",
    ))
}

/// Whether the slope goes on below the roof stair `name` standing at (dx, dy + 1, dz): another stair one block down,
/// on the side its low step faces.
fn steps_on(
    base: fn(i32, i32, i32) -> Option<Cell>,
    name: &str,
    dx: i32,
    dy: i32,
    dz: i32,
) -> bool {
    let (x, z) = if name.ends_with("_south") {
        (0, 1)
    } else if name.ends_with("_north") {
        (0, -1)
    } else if name.ends_with("_east") {
        (1, 0)
    } else {
        (-1, 0)
    };
    matches!(base(dx + x, dy, dz + z), Some(Cell::Block(n)) if inverted(n).is_some())
}

/// Wraps a building's cell function: fills the empty cell under every roof stair (from dy 3 up, so loft stairs and
/// steps near the floor stay as built) with its inverted twin, so the roof reads full from inside and below. The drip
/// edge (a stair with no next stair one block down the slope) gets none, so the eaves stay one course thick (Nate, 21 Dec).
pub(super) fn with_undersides(
    base: fn(i32, i32, i32) -> Option<Cell>,
    dx: i32,
    dy: i32,
    dz: i32,
) -> Option<Cell> {
    let here = base(dx, dy, dz);
    if dy >= 3 && matches!(here, None | Some(Cell::Air)) {
        if let Some(Cell::Block(n)) = base(dx, dy + 1, dz) {
            if let Some(t) = inverted(n).filter(|_| steps_on(base, n, dx, dy, dz)) {
                return Some(Cell::Block(t));
            }
        }
    }
    here
}
