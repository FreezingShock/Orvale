//! The spawn plaza's biome is picked by the seed and covers the plaza and the ground round it.
use std::{collections::HashSet, sync::Arc};
use terrane_core::{
    gen::Generator,
    plan::WorldPlan,
    salt::SPAWN_BIOME,
    terrain::{spawn_biome, SPAWN_ZONE},
};

#[test]
fn spawn_biome_is_a_fixed_function_of_the_seed() {
    for seed in 0u64..200 {
        assert_eq!(spawn_biome(seed), spawn_biome(seed), "seed {seed}");
    }
    let picks: HashSet<String> = (0u64..200)
        .map(|s| format!("{:?}", spawn_biome(s)))
        .collect();
    assert!(
        picks.len() >= 6,
        "200 seeds give only {} spawn biomes",
        picks.len()
    );
    assert!(!picks.contains("Ocean") && !picks.contains("Beach"));
    assert_ne!(SPAWN_BIOME, 0, "the spawn biome salt must be set");
}

#[test]
fn spawn_biome_covers_the_plaza_and_its_surroundings() {
    for seed in [7u64, 2026, 1, 2] {
        let want = spawn_biome(seed);
        let plan = WorldPlan::new(seed);
        let lm = &plan.landmarks[0];
        let reach = lm.radius * lm.kind.blend_flat() + SPAWN_ZONE;
        let g = Generator::new(Arc::new(WorldPlan::new(seed)));
        let mut tested = 0;
        // Sample round the plaza's centre, which is the origin on most seeds and a mainland site on others.
        for dz in (-120i32..=120).step_by(4) {
            for dx in (-120i32..=120).step_by(4) {
                let (x, z) = (lm.x + dx, lm.z + dz);
                if lm.rim_distance(x as f32, z as f32) > reach {
                    continue;
                }
                let c = g.terrain.column(x, z, 0);
                // Shore and sea keep their own biome by design.
                if c.height <= terrane_core::SEA + 2 {
                    continue;
                }
                tested += 1;
                assert_eq!(c.biome, want, "seed {seed} column ({x}, {z})");
            }
        }
        assert!(tested > 200, "seed {seed}: only {tested} columns tested");
    }
}
