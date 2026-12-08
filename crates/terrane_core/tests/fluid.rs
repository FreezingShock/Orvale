//! Flowing water: settles to one state from the sources and the edits, drains when its supply goes, and the
//! result does not depend on how many cells a tick may check.
use terrane_core::block::BlockId;
use std::collections::HashMap;
use terrane_core::block::{flow_amount, Block, AIR};
use terrane_core::fluid::{Cells, Fluid};

const STONE: BlockId = Block::Stone as BlockId;
const WATER: BlockId = Block::Water as BlockId;

#[derive(Default, Clone)]
struct Grid(HashMap<[i32; 3], BlockId>);

impl Cells for Grid {
    fn block(&mut self, p: [i32; 3]) -> BlockId {
        self.0.get(&p).copied().unwrap_or(AIR)
    }
    fn put(&mut self, p: [i32; 3], b: BlockId) {
        if b == AIR {
            self.0.remove(&p);
        } else {
            self.0.insert(p, b);
        }
    }
}

/// A stone floor at y <= 5 over x and z in -12..=12, with a source at (0, 8, 0) in the air above it.
fn floor_and_source() -> Grid {
    let mut g = Grid::default();
    for x in -12..=12 {
        for z in -12..=12 {
            for y in 0..=5 {
                g.put([x, y, z], STONE);
            }
        }
    }
    g.put([0, 8, 0], WATER);
    g
}

fn amount(g: &mut Grid, p: [i32; 3]) -> Option<u8> {
    flow_amount(g.block(p))
}

#[test]
fn a_source_pours_down_then_spreads_along_the_floor() {
    let mut g = floor_and_source();
    let mut f = Fluid::new();
    f.touch([0, 8, 0]);
    f.settle(&mut g);
    assert_eq!(f.pending(), 0);
    // Water with air under it pours straight down, as in Minecraft: the source feeds no sheet in the air beside it,
    // and the column under it is full down to the floor.
    assert_eq!(g.block([1, 8, 0]), AIR);
    assert_eq!(amount(&mut g, [0, 7, 0]), Some(8));
    assert_eq!(amount(&mut g, [0, 6, 0]), Some(8));
    // The landed column spreads one amount less per block along the floor, and stops after seven.
    assert_eq!(amount(&mut g, [1, 6, 0]), Some(7));
    assert_eq!(amount(&mut g, [7, 6, 0]), Some(1));
    assert_eq!(g.block([8, 6, 0]), AIR);
    // Spread water does not climb back up: nothing stands over the floor sheet beside the column.
    assert_eq!(g.block([1, 7, 0]), AIR);
    // The source itself never changes.
    assert_eq!(g.block([0, 8, 0]), WATER);
}

#[test]
fn removing_the_supply_drains_everything_it_fed() {
    let mut g = floor_and_source();
    let mut f = Fluid::new();
    f.touch([0, 8, 0]);
    f.settle(&mut g);
    // Take the source away (the only way to lose water is to remove what fed it), then re-check it.
    g.put([0, 8, 0], AIR);
    f.touch([0, 8, 0]);
    f.settle(&mut g);
    let water_left =
        g.0.values()
            .filter(|&&b| terrane_core::block::is_water(b))
            .count();
    assert_eq!(
        water_left, 0,
        "water with no source must drain, not keep itself alive"
    );
}

#[test]
fn a_wall_stops_the_spread() {
    let mut g = floor_and_source();
    // A wall of stone at x = 3 from the floor to y = 10.
    for y in 6..=10 {
        for z in -12..=12 {
            g.put([3, y, z], STONE);
        }
    }
    let mut f = Fluid::new();
    f.touch([0, 8, 0]);
    f.settle(&mut g);
    assert!(amount(&mut g, [2, 6, 0]).is_some());
    assert_eq!(g.block([4, 6, 0]), AIR, "water must not pass the wall");
}

#[test]
fn the_result_does_not_depend_on_the_tick_budget() {
    let run = |budget: usize| {
        let mut g = floor_and_source();
        let mut f = Fluid::new();
        f.touch([0, 8, 0]);
        f.touch([2, 6, 1]);
        while f.pending() > 0 {
            f.tick(&mut g, budget);
        }
        let mut cells: Vec<_> = g.0.into_iter().collect();
        cells.sort();
        cells
    };
    assert_eq!(run(1), run(4096));
    assert_eq!(run(7), run(100_000));
}

#[test]
fn a_tick_stops_at_its_budget_and_keeps_the_rest_pending() {
    let mut g = floor_and_source();
    let mut f = Fluid::new();
    f.touch([0, 8, 0]);
    let done = f.tick(&mut g, 5);
    assert_eq!(done, 5);
    assert!(f.pending() > 0);
}
