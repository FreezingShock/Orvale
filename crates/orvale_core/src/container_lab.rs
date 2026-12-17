//! The container lab (`TERRANE_CONTAINER_LAB=1`): a stone platform far from spawn with a furnace out and a furnace lit
//! side by side, a row of chests, and a wall behind, for captures of the block art, the glow at night and the chest.
//! Nothing here is gameplay: cells and camera views only.
use terrane_core::block::BlockId;

/// Where the lab stands: x, y, z of its middle front.
pub const LAB_BASE: [i32; 3] = [512, 180, 2048];

/// Every cell the lab sets: the platform, the back wall, then the blocks.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    use crate::blocks::REGISTRY;
    let id = |n: &str| REGISTRY.id_of(n).expect(n);
    let (stone, cobble) = (id("cobble"), id("stone"));
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -8..=8 {
        for z in -10..=4 {
            out.push((at(x, 0, z), if (x + z) % 2 == 0 { stone } else { cobble }));
        }
    }
    for x in -8..=8 {
        for y in 1..=5 {
            out.push((at(x, y, -10), cobble));
        }
    }
    // The furnaces, out and lit, with a gap between.
    out.push((at(-2, 1, -6), id("furnace")));
    out.push((at(0, 1, -6), id("furnace_lit")));
    out.push((at(2, 1, -6), id("furnace")));
    // A glow stone for scale: the furnace's light should read next to it.
    out.push((at(5, 1, -6), id("glow_stone")));
    // The chests: closed, then with the lid up.
    out.push((at(-5, 1, -3), id("chest")));
    out.push((at(-3, 1, -3), id("chest_open")));
    out.push((at(3, 1, -3), id("chest_w")));
    // The furnace turned each way (15 Dec): west, north and east, then one lit facing west.
    out.push((at(-6, 1, -6), id("furnace_w")));
    out.push((at(-4, 1, -6), id("furnace_n")));
    out.push((at(4, 1, -6), id("furnace_e")));
    out.push((at(6, 1, -6), id("furnace_lit_w")));
    // The barrels: one shut, one open facing west.
    out.push((at(6, 1, -3), id("barrel")));
    out.push((at(7, 1, -3), id("barrel_open_w")));
    // A ladder on the back wall, four blocks tall (its wall is the cobble at z = -10).
    for y in 1..=4 {
        out.push((at(6, y, -9), id("ladder")));
    }
    // The ore and ingot storage blocks, all fourteen in one row at the front, in `blocks::STORAGE` order.
    for (i, (name, _)) in crate::blocks::STORAGE.iter().enumerate() {
        out.push((at(-7 + i as i32, 1, 3), id(name)));
    }
    // The cooking stations (15 Dec): each facing the camera (south), then turned west and east, in a row at z = 1.
    for (i, name) in ["blast_furnace", "smoker", "cutting_board"]
        .iter()
        .enumerate()
    {
        let x = -4 + i as i32 * 2;
        out.push((at(x, 1, 0), id(name)));
    }
    out.push((at(3, 1, 0), id("blast_furnace_w")));
    out.push((at(5, 1, 0), id("smoker_e")));
    out.push((at(7, 1, 0), id("cutting_board_n")));
    // The chains (16 Dec), east of the platform: its floor and back wall continue, then chains hang from a beam,
    // run east from a pillar and run north from the back wall, each with lanterns hung flush underneath.
    for x in 9..=17 {
        for z in -10..=4 {
            out.push((at(x, 0, z), if (x + z) % 2 == 0 { stone } else { cobble }));
        }
        for y in 1..=5 {
            out.push((at(x, y, -10), cobble));
        }
    }
    // Upright: a beam at y 5; one, two and three chains down with a lantern under each run.
    for x in 10..=12 {
        out.push((at(x, 5, -3), cobble));
        let links = 13 - x; // x 10: 3, x 11: 2, x 12: 1
        for k in 0..links {
            out.push((at(x, 4 - k, -3), id("chain")));
        }
        out.push((at(x, 4 - links, -3), id("lantern_hanging")));
    }
    // East-west: a pillar at x 14 and chains running east from its top, lanterns under each.
    for y in 1..=5 {
        out.push((at(14, y, -6), cobble));
    }
    for x in 15..=17 {
        out.push((at(x, 5, -6), id("chain_wall_w")));
        out.push((at(x, 4, -6), id("lantern_hanging")));
    }
    // North-south: chains running out from the back wall (the block at z -10), lanterns under each.
    for z in -9..=-7 {
        out.push((at(13, 4, z), id("chain_wall_n")));
        out.push((at(13, 3, z), id("lantern_hanging")));
    }
    // One standing chain on the platform with a lantern on its top, for the other state.
    out.push((at(16, 1, 0), id("chain_floor")));
    out.push((at(16, 2, 0), id("chain_floor")));
    out.push((at(16, 3, 0), id("lantern")));
    // The iron bars (17 Dec), west of the platform: its floor and back wall continue. A straight run three high, an L
    // and a T, a run into the back wall, and one lone block. Lanterns too, standing and hung from the bars' wall.
    let bars = id(crate::iron_bars::NAME);
    for x in -20..=-9 {
        for z in -10..=4 {
            out.push((at(x, 0, z), if (x + z) % 2 == 0 { stone } else { cobble }));
        }
        for y in 1..=5 {
            out.push((at(x, y, -10), cobble));
        }
    }
    // The straight run: six wide, three high, along x at z -4, free at both ends.
    for x in -18..=-13 {
        for y in 1..=3 {
            out.push((at(x, y, -4), bars));
        }
    }
    // An L (east then south) and a T, two high, at z 0.
    for y in 1..=2 {
        for (x, z) in [(-19, 0), (-18, 0), (-17, 0), (-17, 1), (-17, 2)] {
            out.push((at(x, y, z), bars));
        }
        for (x, z) in [(-14, 0), (-13, 0), (-12, 0), (-13, 1), (-13, 2)] {
            out.push((at(x, y, z), bars));
        }
    }
    // A run north into the back wall, joined to the cobble, two high.
    for z in -9..=-7 {
        for y in 1..=2 {
            out.push((at(-11, y, z), bars));
        }
    }
    // A lone block, one rod.
    out.push((at(-10, 1, 2), bars));
    // A standing lantern on the floor and one on the run's top, beside the bars.
    out.push((at(-15, 1, -2), id("lantern")));
    out.push((at(-10, 1, -2), id("lantern")));
    out
}

/// Capture views of the lab: (name, eye, yaw, pitch), looking from the platform's front.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        // The three furnaces, close, level with their mouths.
        look("container_lab_furnaces", [0.5, 2.6, -2.2], [0.5, 1.7, -5.5]),
        // One furnace lit, closer, from above its flue.
        look("container_lab_flue", [0.5, 3.6, -3.8], [0.5, 1.8, -5.5]),
        // The whole row, from the front.
        look("container_lab_row", [0.5, 3.0, 1.5], [0.5, 1.6, -4.5]),
        // The chests.
        look("container_lab_chests", [-2.0, 2.6, -0.2], [-3.5, 1.6, -2.5]),
        // The furnaces turned: their fronts face the camera, the mouths shut and lit.
        look(
            "container_lab_furnace_faces",
            [-2.5, 2.4, 1.5],
            [0.0, 1.6, -6.0],
        ),
        // The barrels, one open.
        look("container_lab_barrels", [4.0, 2.4, 1.0], [6.5, 1.4, -3.0]),
        // The ladder on the back wall.
        look("container_lab_ladder", [3.0, 2.6, -4.0], [6.0, 2.4, -9.0]),
        // The chains: upright runs, the east-west run, the north-south run, and all three together.
        look(
            "container_lab_chains_up",
            [11.0, 3.0, 1.5],
            [11.0, 3.0, -3.0],
        ),
        look(
            "container_lab_chains_east",
            [14.5, 4.2, -2.5],
            [16.0, 4.6, -6.0],
        ),
        look(
            "container_lab_chains_north",
            [11.9, 3.7, -4.6],
            [13.3, 3.4, -8.5],
        ),
        look("container_lab_chains", [13.5, 4.8, 3.5], [13.5, 3.2, -6.0]),
        // Close views of the turned links and the lanterns on Nate's Blockbench models.
        look(
            "container_lab_chain_close",
            [11.5, 3.6, -1.2],
            [11.0, 3.2, -3.0],
        ),
        look(
            "container_lab_chain_hook",
            [16.3, 4.4, -3.6],
            [16.5, 4.2, -6.0],
        ),
        // The iron bars: the straight run, close, then the L and T, the wall run and the whole yard.
        look(
            "container_lab_bars_run",
            [-15.5, 2.4, -0.8],
            [-15.5, 2.0, -4.0],
        ),
        look(
            "container_lab_bars_close",
            [-16.2, 2.2, -2.4],
            [-16.5, 2.0, -4.0],
        ),
        look(
            "container_lab_bars_corners",
            [-15.5, 3.8, 5.0],
            [-15.5, 1.2, 0.5],
        ),
        look(
            "container_lab_bars_wall",
            [-9.0, 2.6, -4.5],
            [-11.0, 1.6, -8.5],
        ),
        look("container_lab_bars", [-14.5, 5.5, 6.5], [-14.5, 1.0, -3.0]),
        // The cooking stations from the front, then from above and the side.
        look("container_lab_stations", [0.5, 4.4, 2.8], [0.5, 1.0, 0.0]),
        look(
            "container_lab_stations_side",
            [9.5, 3.6, 2.5],
            [3.5, 1.0, 0.0],
        ),
        // The fourteen storage blocks in a row.
        look("container_lab_storage", [-0.5, 2.6, 7.0], [-0.5, 1.0, 3.0]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lab_block_exists_and_nothing_is_set_twice() {
        let cells = lab_cells();
        let mut seen = std::collections::HashSet::new();
        for (cell, id) in &cells {
            assert!(*id != 0);
            assert!(seen.insert(*cell), "{cell:?} set twice");
        }
        assert!(cells.len() > 100);
    }
}
