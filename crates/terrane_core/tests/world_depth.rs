//! The world reaches from y = -512 to 511. Natural terrain fills down to -64 and is empty below; above the natural
//! top it is air. Nothing below -64 is made, so deep chunks cost nothing.
use std::sync::Arc;
use terrane_core::block::Block;
use terrane_core::gen::Generator;
use terrane_core::plan::WorldPlan;
use terrane_core::{ChunkPos, NATURAL_FLOOR_Y};

fn gen() -> Generator {
    Generator::new(Arc::new(WorldPlan::new(7)))
}

#[test]
fn terrain_fills_down_to_the_natural_floor_and_no_further() {
    let g = gen();
    // The chunk row just above the floor (y -64..-33) is stone under dry land.
    let mut stone = 0;
    for x in -4..4 {
        let c = g.generate(ChunkPos::new(0, x, -2, 3));
        stone += c
            .to_dense()
            .iter()
            .filter(|&&b| b == Block::Stone as u16)
            .count();
    }
    assert!(stone > 0, "no stone in the row above the floor");
    // Every row under it is empty, down to the bottom of the build range.
    for cy in -16..-2 {
        for x in -2..2 {
            let c = g.generate(ChunkPos::new(0, x, cy, 3));
            assert!(
                c.bits == 0 && c.palette == vec![Block::Air as u16],
                "cy {cy} not empty"
            );
        }
    }
    assert_eq!(NATURAL_FLOOR_Y, -64);
}

#[test]
fn nothing_is_made_above_the_build_ceiling_or_below_the_floor() {
    let g = gen();
    assert!(g.outside(ChunkPos::new(0, 0, 16, 0)));
    assert!(g.outside(ChunkPos::new(0, 0, -17, 0)));
    assert!(!g.outside(ChunkPos::new(0, 0, 15, 0)));
    assert!(!g.outside(ChunkPos::new(0, 0, -16, 0)));
    // A coarse chunk reaching past -512 still counts when any of it is inside.
    assert!(!g.outside(ChunkPos::new(3, 0, -1, 0)));
}
