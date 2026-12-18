//! Irrigation channels (18 Dec 2026): a dry stone trough with a drain through each lip. Four blocks share one item:
//! the channel along x or along z, dry or wet (`garden_blocks`). A wet channel is one fed by water.
//!
//! Rules:
//! - A *run* is the channels in a straight line along one axis that touch end to end.
//! - A run is wet when water touches any cell of it: beside it, above it, below it, at either end or beside its foot.
//! - So water set against one channel flows into every channel lined up with it, and dries again when the water goes.
//! - Wet and dry channels both water tilled dirt like water does (`farming::hydrated_by`).
//! - Little waterfalls: where a run ends and another run, lower down and lined up with it, starts in the next column
//!   (any drop up to `FALL_MAX`), with nothing in the cells between, a ribbon of water falls from the high end onto the
//!   low start whenever the high run is wet. That fills the low run, and so on down any number of steps.
use terrane_core::block::{is_water, BlockId};

/// Longest run followed in each direction, so a long ditch never stalls the world thread.
pub const RUN_LIMIT: i32 = 48;
/// The most a waterfall may drop, in blocks (any height a player builds; the cap only bounds the scan).
pub const FALL_MAX: i32 = 128;
/// How many falls in a row are followed when asking whether a run is fed.
const CHAIN_MAX: u32 = 8;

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

/// The sixteen ids: the channel along x dry, along x wet, along z dry, along z wet; the fall ribbon flowing toward
/// +x, -x, +z, -z; the same four for the top cell of a fall (as tall as the high channel's water); and the wet channel
/// with a fall running into its first cell, flowing toward +x, -x, +z, -z.
fn ids() -> &'static [BlockId; 16] {
    static IDS: std::sync::OnceLock<[BlockId; 16]> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect(n);
        [
            id("irrigation_channel"),
            id("irrigation_channel_wet"),
            id("irrigation_channel_z"),
            id("irrigation_channel_z_wet"),
            id("irrigation_fall_xp"),
            id("irrigation_fall_xn"),
            id("irrigation_fall_zp"),
            id("irrigation_fall_zn"),
            id("irrigation_fall_xp_top"),
            id("irrigation_fall_xn_top"),
            id("irrigation_fall_zp_top"),
            id("irrigation_fall_zn_top"),
            id("irrigation_channel_fed_xp"),
            id("irrigation_channel_fed_xn"),
            id("irrigation_channel_fed_zp"),
            id("irrigation_channel_fed_zn"),
        ]
    })
}

/// Whether `id` is any channel block (dry, wet or fed by a fall).
pub fn is_channel(id: BlockId) -> bool {
    ids()[..4].contains(&id) || ids()[12..].contains(&id)
}

/// Whether `id` is one of the waterfall ribbons.
pub fn is_fall(id: BlockId) -> bool {
    ids()[4..12].contains(&id)
}

/// Whether the channel `id` runs along z.
fn along_z(id: BlockId) -> bool {
    id == ids()[2] || id == ids()[3] || id == ids()[14] || id == ids()[15]
}

/// The channel block for an axis and wetness.
pub fn block(along_z: bool, wet: bool) -> BlockId {
    ids()[usize::from(along_z) * 2 + usize::from(wet)]
}

/// The waterfall ribbon for an axis and the way the water flows (`positive` = toward +x or +z); `top` is the cell level
/// with the high channel.
fn fall_block(along_z: bool, positive: bool, top: bool) -> BlockId {
    ids()[4 + usize::from(top) * 4 + usize::from(along_z) * 2 + usize::from(!positive)]
}

/// The wet channel with a waterfall running into its first cell.
fn fed_block(along_z: bool, positive: bool) -> BlockId {
    ids()[12 + usize::from(along_z) * 2 + usize::from(!positive)]
}

/// The channel a player looking along `look` places: it runs the way they face.
pub fn for_look(look: [f32; 3]) -> BlockId {
    block(look[2].abs() > look[0].abs(), false)
}

/// Whether block `b` is a channel along the same axis.
fn is_run(b: BlockId, z: bool) -> bool {
    is_channel(b) && along_z(b) == z
}

/// Whether a waterfall may pass through a cell: air or another ribbon.
fn clear(b: BlockId) -> bool {
    b == 0 || is_fall(b)
}

type Get<'a> = &'a mut dyn FnMut([i32; 3]) -> BlockId;

fn step_of(z: bool) -> [i32; 3] {
    if z {
        [0, 0, 1]
    } else {
        [1, 0, 0]
    }
}

fn offset(p: [i32; 3], d: [i32; 3], k: i32) -> [i32; 3] {
    [p[0] + d[0] * k, p[1] + d[1] * k, p[2] + d[2] * k]
}

/// The run through `at` as steps `(lo, hi)` along its axis (`lo <= 0 <= hi`).
fn run_of(get: Get, at: [i32; 3], z: bool) -> (i32, i32) {
    let step = step_of(z);
    let (mut lo, mut hi) = (0, 0);
    while lo > -RUN_LIMIT && is_run(get(offset(at, step, lo - 1)), z) {
        lo -= 1;
    }
    while hi < RUN_LIMIT && is_run(get(offset(at, step, hi + 1)), z) {
        hi += 1;
    }
    (lo, hi)
}

/// The channel that feeds the run end `end` through a fall: water arrives flowing along `flow` (+1 or -1 along the
/// axis), so the higher channel stands one column back, `d` blocks up, with every cell above `end` up to it clear.
/// `end` must be the end of its run on that side. Returns the higher channel's cell and `d`.
fn feeder(get: Get, end: [i32; 3], z: bool, flow: i32, need_end: bool) -> Option<([i32; 3], i32)> {
    let step = step_of(z);
    if need_end && is_run(get(offset(end, step, -flow)), z) {
        return None;
    }
    for d in 1..=FALL_MAX {
        let above = [end[0], end[1] + d, end[2]];
        if !clear(get(above)) {
            return None;
        }
        let src = offset(above, step, -flow);
        if is_run(get(src), z) {
            return Some((src, d));
        }
    }
    None
}

/// Whether the run through `at` is wet: touched by water, or fed by a wet run through a fall.
fn wet_at(get: Get, at: [i32; 3], z: bool, depth: u32) -> bool {
    let step = step_of(z);
    let (lo, hi) = run_of(get, at, z);
    for k in lo..=hi {
        let p = offset(at, step, k);
        for d in TOUCHES {
            if is_water(get(offset(p, d, 1))) {
                return true;
            }
        }
    }
    if depth >= CHAIN_MAX {
        return false;
    }
    for (k, flow) in [(lo, 1), (hi, -1)] {
        if let Some((src, _)) = feeder(get, offset(at, step, k), z, flow, true) {
            if wet_at(get, src, z, depth + 1) {
                return true;
            }
        }
    }
    false
}

/// What the block at `at` should be, or `None` when it is already right or is not a channel or a place a fall can
/// stand. A channel is wet or dry by its run; a clear cell above a run's end is a fall ribbon while the run that feeds
/// it is wet, and air otherwise.
pub fn change(mut get: impl FnMut([i32; 3]) -> BlockId, at: [i32; 3]) -> Option<BlockId> {
    let get: Get = &mut get;
    let cur = get(at);
    if is_channel(cur) {
        let z = along_z(cur);
        // The first cell of a run that a wet fall drops onto shows the fall running into it.
        let step = step_of(z);
        let (lo, hi) = run_of(get, at, z);
        for (k, flow) in [(lo, 1), (hi, -1)] {
            if k == 0 {
                if let Some((src, _)) = feeder(get, at, z, flow, true) {
                    if wet_at(get, src, z, 1) {
                        let want = fed_block(z, flow > 0);
                        return (want != cur).then_some(want);
                    }
                }
            }
        }
        let _ = step;
        let want = block(z, wet_at(get, at, z, 0));
        return (want != cur).then_some(want);
    }
    if !clear(cur) {
        return None;
    }
    // Look down for the channel or water this cell is above, then ask what feeds that spot.
    let mut below = None;
    for m in 1..=FALL_MAX {
        let p = [at[0], at[1] - m, at[2]];
        let b = get(p);
        if clear(b) {
            continue;
        }
        if is_channel(b) || is_water(b) {
            below = Some((p, b));
        }
        break;
    }
    let mut want = 0;
    if let Some((l, b)) = below {
        // A channel is fed along its own axis; water takes a fall from a channel end on any side.
        let axes: &[bool] = if is_channel(b) {
            &[along_z(b)]
        } else {
            &[false, true]
        };
        'found: for &z in axes {
            for flow in [1, -1] {
                if let Some((src, d)) = feeder(get, l, z, flow, is_channel(b)) {
                    if at[1] <= l[1] + d && wet_at(get, src, z, 0) {
                        want = fall_block(z, flow > 0, at[1] == l[1] + d);
                        break 'found;
                    }
                }
            }
        }
    }
    (want != cur).then_some(want)
}

/// The channel's own change, as before the falls (`change` for a channel cell).
pub fn want(get: impl FnMut([i32; 3]) -> BlockId, at: [i32; 3]) -> Option<BlockId> {
    change(get, at)
}

/// Every cell that may change because something changed at or next to the cells `seeds`: the runs through the seeds
/// that are channels, the fall cells at their ends, and the runs those falls land on, down any number of steps. Each
/// returned cell is one whose `change` is `Some`.
pub fn pending(mut get: impl FnMut([i32; 3]) -> BlockId, seeds: &[[i32; 3]]) -> Vec<[i32; 3]> {
    let get: Get = &mut get;
    let mut out: Vec<[i32; 3]> = Vec::new();
    let mut seen: Vec<([i32; 3], bool)> = Vec::new();
    let mut todo: Vec<[i32; 3]> = seeds.to_vec();
    while let Some(s) = todo.pop() {
        let b = get(s);
        if !is_channel(b) {
            continue;
        }
        let z = along_z(b);
        let step = step_of(z);
        let (lo, hi) = run_of(get, s, z);
        let first = offset(s, step, lo);
        if seen.contains(&(first, z)) || seen.len() > 64 {
            continue;
        }
        seen.push((first, z));
        for k in lo..=hi {
            let c = offset(s, step, k);
            if change(&mut *get, c).is_some() {
                out.push(c);
            }
        }
        for (k, flow) in [(lo, 1), (hi, -1)] {
            let end = offset(s, step, k);
            // The ribbon above this end, from the run that feeds it.
            if let Some((_, d)) = feeder(get, end, z, flow, true) {
                for m in 1..=d {
                    let c = [end[0], end[1] + m, end[2]];
                    if change(&mut *get, c).is_some() {
                        out.push(c);
                    }
                }
            }
            // The ribbon this end drops, onto a lower run in the next column outward.
            let col = offset(end, step, -flow);
            let mut m = 0;
            while m <= FALL_MAX && clear(get([col[0], col[1] - m, col[2]])) {
                m += 1;
            }
            let low = [col[0], col[1] - m, col[2]];
            let lands = is_run(get(low), z);
            if m >= 1 && m <= FALL_MAX && (lands || is_water(get(low))) {
                for y in low[1] + 1..=col[1] {
                    let c = [col[0], y, col[2]];
                    if change(&mut *get, c).is_some() {
                        out.push(c);
                    }
                }
                if lands {
                    todo.push(low);
                }
            }
        }
    }
    out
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

    fn drop_world(water_at_top: bool) -> Vec<([i32; 3], BlockId)> {
        // A high run x 0..3 at y 10, a lower run x 4..7 at y 7 (a drop of 3), a lowest run x 8..9 at y 6.
        let dry = block(false, false);
        let mut cells: Vec<([i32; 3], BlockId)> = (0..4).map(|x| ([x, 10, 0], dry)).collect();
        cells.extend((4..8).map(|x| ([x, 7, 0], dry)));
        cells.extend((8..10).map(|x| ([x, 6, 0], dry)));
        if water_at_top {
            cells.push(([-1, 10, 0], Block::Water as BlockId));
        }
        cells
    }

    #[test]
    fn a_wet_run_fills_the_one_below_it_through_a_fall_and_the_next() {
        let g = world(&drop_world(true));
        let wet = block(false, true);
        assert_eq!(change(&g, [5, 7, 0]), Some(wet), "the low run fills");
        assert_eq!(
            change(&g, [9, 6, 0]),
            Some(wet),
            "and the lowest, one step down"
        );
        let ribbon = fall_block(false, true, false);
        for y in 8..=9 {
            assert_eq!(change(&g, [4, y, 0]), Some(ribbon), "ribbon at y {y}");
        }
        assert_eq!(
            change(&g, [4, 10, 0]),
            Some(fall_block(false, true, true)),
            "the top cell is the short one"
        );
        assert_eq!(
            change(&g, [4, 7, 0]),
            Some(fed_block(false, true)),
            "the landing cell shows the fall"
        );
        assert_eq!(change(&g, [4, 11, 0]), None, "none above the high run");
        assert_eq!(
            change(&g, [8, 7, 0]),
            Some(fall_block(false, true, true)),
            "a one-block fall between the low runs"
        );
    }

    #[test]
    fn a_dry_top_run_feeds_nothing_and_a_block_in_the_way_stops_the_fall() {
        let g = world(&drop_world(false));
        assert_eq!(change(&g, [5, 7, 0]), None);
        assert_eq!(change(&g, [4, 9, 0]), None, "no ribbon without water");
        let mut cells = drop_world(true);
        cells.push(([4, 9, 0], Block::Stone as BlockId));
        let g = world(&cells);
        assert_eq!(
            change(&g, [5, 7, 0]),
            None,
            "the low run stays dry when the fall is blocked"
        );
    }

    #[test]
    fn a_fall_can_be_any_height_and_can_land_in_water() {
        let dry = block(false, false);
        let w = Block::Water as BlockId;
        // A wet run 70 blocks up that ends above a water source, and one fed by water at its end.
        let mut cells: Vec<([i32; 3], BlockId)> = (0..3).map(|x| ([x, 80, 0], dry)).collect();
        cells.push(([-1, 80, 0], w));
        cells.push(([3, 10, 0], w));
        let g = world(&cells);
        assert_eq!(
            change(&g, [3, 79, 0]),
            Some(fall_block(false, true, false)),
            "ribbon over the water"
        );
        assert_eq!(
            change(&g, [3, 80, 0]),
            Some(fall_block(false, true, true)),
            "short cell at the top"
        );
        assert_eq!(
            change(&g, [3, 11, 0]),
            Some(fall_block(false, true, false)),
            "ribbon reaches the water"
        );
        assert_eq!(change(&g, [3, 5, 0]), None, "nothing below the water");
    }

    #[test]
    fn pending_follows_water_down_the_steps() {
        let g = world(&drop_world(true));
        let cells = pending(&g, &[[0, 10, 0]]);
        for c in [[0, 10, 0], [5, 7, 0], [9, 6, 0], [4, 9, 0], [8, 7, 0]] {
            assert!(cells.contains(&c), "{c:?} should change: {cells:?}");
        }
    }

    #[test]
    fn looking_along_z_places_the_z_channel() {
        assert_eq!(for_look([0.1, 0.0, -0.9]), block(true, false));
        assert_eq!(for_look([0.9, 0.0, 0.1]), block(false, false));
    }
}
