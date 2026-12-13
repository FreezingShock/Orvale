//! The spawn village must fit the ground it stands on, for every seed. Checked over 60 seeds inside the 80 by 80
//! block window that the spawn view and the village sheet draw, centred on the plaza (the origin on most seeds): no column of the plaza's area is under water (a
//! river or lake must never run through the village), and no column carries wheat as its top block.
use std::sync::Arc;
use terrane_core::{block::Block as B, gen::Generator, plan::WorldPlan};

#[test]
fn spawn_area_is_dry_and_has_no_wheat_ground_for_sixty_seeds() {
    for seed in 0..60u64 {
        let plan = Arc::new(WorldPlan::with_spawn(seed, &orvale_core::village::SPAWN));
        let (px, pz) = (plan.landmarks[0].x, plan.landmarks[0].z);
        let g = Generator::new(plan);
        for z in -40..=40i32 {
            for x in -40..=40i32 {
                let c = g.terrain.column(x + px, z + pz, 0);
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

/// On a snow spawn the village's road verge is snow, not green trodden grass. Every other biome keeps the plain
/// verge, so their village is unchanged.
#[test]
fn snow_spawn_verge_is_snow_and_other_biomes_keep_grass() {
    use orvale_core::village::{surface, SPAWN};
    use terrane_core::{content::SpawnContent, terrain::Biome};
    let mut verges = 0;
    for seed in 0..40u64 {
        for dz in -40..=40i32 {
            for dx in -40..=40i32 {
                let plain = surface(dx, dz, seed);
                let snow = SPAWN.surface_in(Biome::Snow, dx, dz, seed);
                let meadow = SPAWN.surface_in(Biome::Meadow, dx, dz, seed);
                assert_eq!(
                    meadow, plain,
                    "seed {seed}: meadow must keep the plain village"
                );
                if plain == Some(B::WornGrass) {
                    verges += 1;
                    assert_eq!(
                        snow,
                        Some(B::Snow),
                        "seed {seed}: snow verge at ({dx}, {dz})"
                    );
                } else {
                    assert_eq!(snow, plain, "seed {seed}: snow changes only the verge");
                }
            }
        }
    }
    assert!(
        verges > 40 * 10,
        "the villages should have verges: {verges}"
    );
}
