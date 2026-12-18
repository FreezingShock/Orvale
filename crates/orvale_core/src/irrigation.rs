//! Irrigation channels (18 Dec 2026): a dry stone trough with a drain through each lip. Four blocks share one item:
//! the channel along x or along z, dry or wet (`garden_blocks`). A wet channel is one fed by water.
//!
//! Rules:
//! - A *run* is the channels in a straight line along one axis that touch end to end.
//! - A run is wet when water touches any cell of it: beside it, above it, below it, at either end or beside its foot.
//! - So water set against one channel flows into every channel lined up with it, and dries again when the water goes.
//! - Wet and dry channels both water tilled dirt like water does (`farming::hydrated_by`).
use terrane_core::block::{is_water, BlockId};

/// Longest run followed in each direction, so a long ditch never stalls the world thread.
pub const RUN_LIMIT: i32 = 48;

/// The cells that touch a channel cell: its six sides, and the four cells beside its foot, where a lake or river that
/// is level with the channel's base meets the drains.
pub const TOUCHES: [[i32; 3]; 10] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
    [1, -1, 0],
    [-1, -1, 0],
    [0, -1, 1],
    [0, -1, -1],
];

/// The four ids: along x dry, along x wet, along z dry, along z wet.
fn ids() -> &'static [BlockId; 4] {
    static IDS: std::sync::OnceLock<[BlockId; 4]> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect(n);
        [
            id("irrigation_channel"),
            id("irrigation_channel_wet"),
            id("irrigation_channel_z"),
            id("irrigation_channel_z_wet"),
        ]
    })
}

/// Whether `id` is any of the four channel blocks.
pub fn is_channel(id: BlockId) -> bool {
    ids().contains(&id)
}

/// Whether the channel `id` runs along z.
fn along_z(id: BlockId) -> bool {
    id == ids()[2] || id == ids()[3]
}

/// The channel block for an axis and wetness.
pub fn block(along_z: bool, wet: bool) -> BlockId {
    ids()[usize::from(along_z) * 2 + usize::from(wet)]
}

/// The channel a player looking along `look` places: it runs the way they face.
pub fn for_look(look: [f32; 3]) -> BlockId {
    block(look[2].abs() > look[0].abs(), false)
}

/// Whether block `b` is a channel along the same axis.
fn is_run(b: BlockId, z: bool) -> bool {
    is_channel(b) && along_z(b) == z
}

/// What the channel at `at` should be, or `None` when `at` is not a channel or is already right. `get` reads a block.
pub fn want(mut get: impl FnMut([i32; 3]) -> BlockId, at: [i32; 3]) -> Option<BlockId> {
    let id = get(at);
    if !is_channel(id) {
        return None;
    }
    let z = along_z(id);
    let step = if z { [0, 0, 1] } else { [1, 0, 0] };
    let at_k = |k: i32| [at[0] + step[0] * k, at[1], at[2] + step[2] * k];
    let (mut lo, mut hi) = (0, 0);
    while lo > -RUN_LIMIT && is_run(get(at_k(lo - 1)), z) {
        lo -= 1;
    }
    while hi < RUN_LIMIT && is_run(get(at_k(hi + 1)), z) {
        hi += 1;
    }
    // Water touching any cell of the run (its six sides, which include the cell past each end).
    let mut wet = false;
    'run: for k in lo..=hi {
        let p = at_k(k);
        for d in TOUCHES {
            if is_water(get([p[0] + d[0], p[1] + d[1], p[2] + d[2]])) {
                wet = true;
                break 'run;
            }
        }
    }
    let want = block(z, wet);
    (want != id).then_some(want)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use terrane_core::block::Block;

    fn world(cells: &[([i32; 3], BlockId)]) -> impl Fn([i32; 3]) -> BlockId {
        let m: HashMap<[i32; 3], BlockId> = cells.iter().copied().collect();
        move |p| m.get(&p).copied().unwrap_or(0)
    }

    #[test]
    fn water_at_one_end_wets_the_whole_run_and_only_that_run() {
        let w = Block::Water as BlockId;
        let dry = block(false, false);
        let mut cells: Vec<([i32; 3], BlockId)> = (0..5).map(|x| ([x, 10, 0], dry)).collect();
        cells.push(([-1, 10, 0], w));
        cells.push(([7, 10, 0], dry)); // a gap at x = 5, 6: a separate run
        let g = world(&cells);
        for x in 0..5 {
            assert_eq!(want(&g, [x, 10, 0]), Some(block(false, true)), "x {x}");
        }
        assert_eq!(want(&g, [7, 10, 0]), None, "the far run stays dry");
    }

    #[test]
    fn a_wet_run_dries_when_the_water_goes() {
        let wet = block(false, true);
        let cells: Vec<_> = (0..3).map(|x| ([x, 10, 0], wet)).collect();
        assert_eq!(want(world(&cells), [1, 10, 0]), Some(block(false, false)));
    }

    #[test]
    fn a_turned_channel_does_not_join_a_run() {
        let w = Block::Water as BlockId;
        let cells = [
            ([0, 10, 0], block(false, false)),
            ([1, 10, 0], block(true, false)),
            ([2, 10, 0], w),
        ];
        let g = world(&cells);
        assert_eq!(want(&g, [0, 10, 0]), None, "a z channel breaks the x run");
        assert_eq!(
            want(&g, [1, 10, 0]),
            Some(block(true, true)),
            "water beside it wets it"
        );
    }

    #[test]
    fn looking_along_z_places_the_z_channel() {
        assert_eq!(for_look([0.1, 0.0, -0.9]), block(true, false));
        assert_eq!(for_look([0.9, 0.0, 0.1]), block(false, false));
    }
}
