use std::sync::Arc;
use terrane_core::{
    block::COLORS,
    foliage::{spot, sprite, tint, variants, Plant, Spot, PLANTS, SUB},
    plan::WorldPlan,
    terrain::{grass_for, Biome, Terrain},
    SEA,
};

fn terrain(seed: u64) -> Terrain {
    Terrain {
        plan: Arc::new(WorldPlan::new(seed)),
    }
}

#[test]
fn every_sprite_fits_its_block_and_is_not_empty() {
    for &plant in &PLANTS {
        for variant in 0..variants(plant) {
            let v = sprite(Spot { plant, variant }, [80, 170, 60]);
            assert!(
                v.len() >= 4,
                "{plant:?} {variant} has only {} voxels",
                v.len()
            );
            for q in &v {
                assert!((q.x as usize) < SUB && (q.y as usize) < SUB && (q.z as usize) < SUB);
            }
        }
    }
}

#[test]
fn sprites_are_fixed_per_variant_and_differ_between_variants() {
    for &plant in &PLANTS {
        let n = variants(plant);
        for variant in 0..n {
            let a = sprite(Spot { plant, variant }, [80, 170, 60]);
            let b = sprite(Spot { plant, variant }, [80, 170, 60]);
            assert_eq!(a, b, "{plant:?} {variant} is not stable");
        }
        for a in 0..n {
            for b in a + 1..n {
                let x = sprite(Spot { plant, variant: a }, [80, 170, 60]);
                let y = sprite(Spot { plant, variant: b }, [80, 170, 60]);
                assert_ne!(x, y, "{plant:?} variants {a} and {b} are identical");
            }
        }
    }
}

#[test]
fn grass_is_taller_than_its_short_cousin_and_flowers_have_a_head() {
    let top = |p: Plant| {
        (0..variants(p))
            .map(|variant| {
                sprite(Spot { plant: p, variant }, [80, 170, 60])
                    .iter()
                    .map(|q| q.y)
                    .max()
                    .unwrap()
            })
            .max()
            .unwrap()
    };
    assert!(
        top(Plant::TallGrass) >= 7,
        "tall grass tops out at {}",
        top(Plant::TallGrass)
    );
    assert!(
        top(Plant::ShortGrass) <= 5,
        "short grass tops out at {}",
        top(Plant::ShortGrass)
    );
    assert!(top(Plant::TallGrass) > top(Plant::ShortGrass));
    assert!(top(Plant::Poppy) > top(Plant::Daisy));
}

#[test]
fn grass_tint_is_the_ground_block_color() {
    for biome in [
        Biome::Meadow,
        Biome::Forest,
        Biome::Autumn,
        Biome::PineForest,
    ] {
        assert_eq!(tint(biome), COLORS[grass_for(biome) as usize]);
    }
}

/// Scan a square of ground and return (column, spot) for every cell.
fn scan(seed: u64, n: i32) -> Vec<(i32, i32, Biome, Option<Spot>, i32, bool)> {
    let t = terrain(seed);
    let plan = t.plan.clone();
    let mut out = Vec::new();
    for z in 0..n {
        for x in 0..n {
            let (x, z) = (x * 3 - n * 3 / 2, z * 3 - n * 3 / 2);
            let c = t.column(x, z, 0);
            let s = spot(seed, &plan, x, z, &c);
            out.push((x, z, c.biome, s, c.height, c.top == grass_for(c.biome)));
        }
    }
    out
}

#[test]
fn plants_only_grow_on_the_grass_of_a_biome_that_suits_them() {
    let rows = scan(7, 200);
    let placed: Vec<_> = rows.iter().filter(|r| r.3.is_some()).collect();
    assert!(
        placed.len() > 100,
        "only {} plants in the scan",
        placed.len()
    );
    for r in &placed {
        let s = r.3.unwrap();
        assert!(
            r.4 > SEA + 1,
            "plant under the waterline at {},{}",
            r.0,
            r.1
        );
        assert!(r.5, "plant on non-grass top at {},{}", r.0, r.1);
        match s.plant {
            Plant::Daisy | Plant::Poppy => assert_eq!(r.2, Biome::Meadow),
            Plant::Fern => assert!(
                matches!(r.2, Biome::Forest | Biome::Autumn | Biome::PineForest),
                "fern in {:?}",
                r.2
            ),
            // Grass plants: the four green biomes, plus the new highland heath, marsh reeds and steppe grass.
            _ => assert!(matches!(
                r.2,
                Biome::Meadow
                    | Biome::Forest
                    | Biome::Autumn
                    | Biome::PineForest
                    | Biome::Highland
                    | Biome::Marsh
                    | Biome::Steppe
            )),
        }
    }
}

#[test]
fn every_variant_is_picked_somewhere() {
    let rows = scan(7, 300);
    for &plant in &PLANTS {
        let here: Vec<u8> = rows
            .iter()
            .filter_map(|r| r.3)
            .filter(|s| s.plant == plant)
            .map(|s| s.variant)
            .collect();
        if here.len() < 60 {
            continue; // too few to judge; the other plants still check the rule
        }
        for variant in 0..variants(plant) {
            assert!(
                here.contains(&variant),
                "{plant:?} variant {variant} never placed in {} spots",
                here.len()
            );
        }
    }
}

#[test]
fn plants_gather_in_patches() {
    let rows = scan(7, 200);
    let occupied = |x: i32, z: i32| {
        rows.iter()
            .find(|r| r.0 == x && r.1 == z)
            .map(|r| r.3.is_some())
            .unwrap_or(false)
    };
    let set: std::collections::HashSet<(i32, i32)> = rows
        .iter()
        .filter(|r| r.3.is_some())
        .map(|r| (r.0, r.1))
        .collect();
    let overall = set.len() as f32 / rows.len() as f32;
    let mut pairs = 0;
    let mut both = 0;
    for &(x, z) in &set {
        for (dx, dz) in [(3, 0), (-3, 0), (0, 3), (0, -3)] {
            pairs += 1;
            if occupied(x + dx, z + dz) {
                both += 1;
            }
        }
    }
    let next = both as f32 / pairs as f32;
    assert!(
        next > 2.0 * overall,
        "neighbour chance {next:.3} is not well above the base rate {overall:.3}: plants are scattered, not clustered"
    );
}

#[test]
fn placement_is_a_pure_function_of_the_cell() {
    let t = terrain(7);
    let plan = t.plan.clone();
    let mut cells = Vec::new();
    for z in -40..40 {
        for x in -40..40 {
            cells.push((x, z));
        }
    }
    let forward: Vec<_> = cells
        .iter()
        .map(|&(x, z)| spot(7, &plan, x, z, &t.column(x, z, 0)))
        .collect();
    let backward: Vec<_> = cells
        .iter()
        .rev()
        .map(|&(x, z)| spot(7, &plan, x, z, &t.column(x, z, 0)))
        .collect();
    let backward: Vec<_> = backward.into_iter().rev().collect();
    assert_eq!(forward, backward);
}
