//! No wheat stands on a path. A broken wheat block drops wheat, so one sitting on a road reads as breaking the road
//! and getting wheat. The check scans the spawn village's columns on a few seeds and fails on any wheat above a path.
use orvale_core::village::{block, surface};
use terrane_core::block::Block as B;

#[test]
fn no_wheat_stands_on_a_path() {
    let mut found = Vec::new();
    for seed in [1u64, 2, 7, 2026] {
        for dx in -40..=40 {
            for dz in -40..=40 {
                if surface(dx, dz, seed) != Some(B::Path) {
                    continue;
                }
                for dy in 1..=3 {
                    if block(dx, dy, dz, seed) == Some(B::Wheat) {
                        found.push((seed, dx, dy, dz));
                    }
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "wheat over a path at (seed, dx, dy, dz): {found:?}"
    );
}
