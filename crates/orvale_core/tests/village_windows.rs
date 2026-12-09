//! The spawn village's windows: every house has glass in its front windows, and the lit ones are lit by lanterns on their walls.
use orvale_core::village;
use terrane_core::block::Block;

#[test]
fn village_has_glass_windows_and_lanterns() {
    let seed = 7;
    let (mut glass, mut lantern) = (0usize, 0usize);
    for dx in -40..40 {
        for dz in -40..40 {
            for dy in 0..10 {
                if village::block(dx, dy, dz, seed) == Some(Block::Glass) {
                    glass += 1;
                }
                if village::state_block(dx, dy, dz, 7).is_some() {
                    lantern += 1;
                }
            }
        }
    }
    assert!(glass > 0, "no glass windows in the spawn village");
    assert!(lantern > 0, "the lit houses lost their lanterns");
}

#[test]
fn village_windows_are_the_same_every_time() {
    let count = |seed| {
        let mut n = 0usize;
        for dx in -20..20 {
            for dz in -20..20 {
                for dy in 0..10 {
                    if village::block(dx, dy, dz, seed) == Some(Block::Glass) {
                        n += 1;
                    }
                }
            }
        }
        n
    };
    assert_eq!(count(7), count(7));
}
