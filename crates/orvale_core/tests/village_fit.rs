//! The spawn village must fit the ground it stands on, for every seed. Checked over 60 seeds inside the 80 by 80
//! block window that the spawn view and the village sheet draw: no column of the plaza's area is under water (a
//! river or lake must never run through the village), and no column carries wheat as its top block.
use std::sync::Arc;
use terrane_core::{block::Block as B, gen::Generator, plan::WorldPlan};

#[test]
fn spawn_area_is_dry_and_has_no_wheat_ground_for_sixty_seeds() {
    for seed in 0..60u64 {
        let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
        let g = Generator::new(plan);
        for z in -40..=40i32 {
            for x in -40..=40i32 {
                let c = g.terrain.column(x, z, 0);
                assert!(
                    c.water <= c.height,
                    "seed {seed}: column ({x}, {z}) is under water (height {}, water {})",
                    c.height,
                    c.water
                );
                assert_ne!(
                    c.top,
                    B::Wheat,
                    "seed {seed}: wheat is the ground at ({x}, {z})"
                );
            }
        }
    }
}
