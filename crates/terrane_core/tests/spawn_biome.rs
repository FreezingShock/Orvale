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
                // A lake bank high over the sea is shore too: its sand keeps the shore's biome (17 Dec 2026).
                if c.top == terrane_core::block::Block::Sand
                    && want != terrane_core::terrain::Biome::Desert
                {
                    continue;
                }
                tested += 1;
                assert_eq!(c.biome, want, "seed {seed} column ({x}, {z})");
            }
        }
        assert!(tested > 200, "seed {seed}: only {tested} columns tested");
    }
}

/// The plaza stands in its biome's own country: round the plaza the climate already gives the spawn biome, so the
/// stamped zone has almost nothing to paint over (no desert circle in a snow range).
#[test]
fn spawn_site_is_natural_ground_for_its_biome() {
    use terrane_core::{plan::spawn_choice, terrain::climate_biome};
    let (mut seeds, mut agree, mut total) = (0, 0usize, 0usize);
    for seed in 0u64..40 {
        let c = spawn_choice(seed);
        assert_eq!(c.biome, spawn_biome(seed));
        let plan = WorldPlan::new(seed);
        assert_eq!((plan.landmarks[0].x, plan.landmarks[0].z), (c.x, c.z));
        assert_eq!(plan.spawn_biome, c.biome);
        let lm_ground = plan.landmarks[0].ground;
        seeds += 1;
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            for r in [30.0f32, 80.0, 120.0] {
                let (x, z) = (c.x as f32 + a.cos() * r, c.z as f32 + a.sin() * r);
                let above = (lm_ground as i32 - terrane_core::SEA).max(0);
                let nat = climate_biome(seed, x, z, above);
                total += 1;
                // A wet meadow hosts a marsh plaza.
                if nat == c.biome
                    || (c.biome == terrane_core::terrain::Biome::Marsh
                        && nat == terrane_core::terrain::Biome::Meadow)
                {
                    agree += 1;
                }
            }
        }
    }
    let share = agree as f32 / total as f32;
    eprintln!("spawn zone natural share {share:.3} over {seeds} seeds");
    assert!(
        share > 0.75,
        "only {share:.2} of the spawn zone is naturally the spawn biome"
    );
}
