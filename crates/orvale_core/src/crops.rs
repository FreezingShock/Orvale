//! Crops: a seed planted on tilled dirt grows through stages to wheat (Nathan's farming spec, `docs/plans/farming.md`).
//!
//! This module is the rules only: stages, hydration, growth, fertilizer, the random height of ripe wheat and the
//! harvest. It knows nothing about blocks, the world or the screen, so the same answer comes out for the same
//! position and tick whatever order chunks load in. The world asks these functions and writes the answer.
//!
//! Every random choice is a hash of the position, the tick and a salt, never a shared generator, so the result does
//! not depend on how many other crops were asked first.

/// The growth stages a crop goes through, 0 (just sown) to `RIPE` (wheat, ready to harvest).
pub const RIPE: u8 = 7;

/// A tilled cell with water this close (horizontally, in the same layer or one below) stays hydrated and grows.
pub const WATER_RADIUS: i32 = 4;

/// Fertilizer moves a crop on by between these many stages (inclusive), picked at random.
pub const FERTILIZER_MIN: u8 = 1;
pub const FERTILIZER_MAX: u8 = 3;

/// Ticks a crop needs at each stage before it can advance. The world's tick is in game ticks (20 a second).
pub const TICKS_PER_STAGE: u64 = 20 * 60;

/// Dry tilled dirt with no crop in it turns back to dirt. Each one-second check gives this chance, so a dry cell
/// lasts about a minute on average, and each one's roll is its own (see `world` checks in `terrane_app::worker`).
pub const DRY_REVERT_CHANCE: f32 = 1.0 / 60.0;

/// The world checks its crops once every this many ticks (one second). Each check covers the ticks since the last one,
/// so no crop skips a stage period however often the check runs.
pub const SCAN_TICKS: u64 = 20;

/// The crops a seed can grow into (Nate, 14 Dec 2026: wheat, then barley). Each has eight stage blocks, 0 (just sown) to
/// `RIPE`, a harvested item, the seeds that sow it and the bale nine of the item pack into. The growth, fertilizer and
/// drop rules are the same for both; only the blocks, the items and the models differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Crop {
    Wheat,
    Barley,
    /// A root crop (17 Dec 2026): planted from a carrot, its orange shoulder swells at the soil under broad leaves.
    Carrot,
    /// A root crop (17 Dec 2026): planted from a potato, a leafy vine that flowers, with tubers pushing up round it.
    Potato,
    /// A paddy crop (18 Dec 2026): sown from rice seeds, dense arching hills that bow under golden panicles.
    Rice,
    /// A tall casual crop (18 Dec 2026): sown from corn seeds, one upright stalk with long arching leaves and a husked cob.
    Corn,
    /// A low row crop (18 Dec 2026): sown from onion seeds, tidy hollow quills over a swelling bulb.
    Onion,
}

impl Crop {
    pub const ALL: [Crop; 7] = [
        Crop::Wheat,
        Crop::Barley,
        Crop::Carrot,
        Crop::Potato,
        Crop::Rice,
        Crop::Corn,
        Crop::Onion,
    ];

    /// Whether the crop has its own model file (`root_models`, `rice_models`) and not the cereal stand.
    pub const fn own_model(self) -> bool {
        matches!(
            self,
            Crop::Carrot | Crop::Potato | Crop::Rice | Crop::Corn | Crop::Onion
        )
    }

    /// Whether the crop is a root crop: the harvested item is also what sows it, and there are no seeds.
    pub const fn is_root(self) -> bool {
        matches!(self, Crop::Carrot | Crop::Potato)
    }

    /// The block of each stage, 0 to `RIPE`. The last is the ripe crop.
    pub const fn stage_blocks(self) -> [&'static str; 8] {
        match self {
            Crop::Wheat => [
                "wheat_sprout",
                "wheat_seedling",
                "wheat_shoot",
                "wheat_stalk",
                "wheat_joint",
                "wheat_boot",
                "wheat_flower",
                "wheat_crop",
            ],
            Crop::Barley => [
                "barley_sprout",
                "barley_seedling",
                "barley_shoot",
                "barley_stalk",
                "barley_joint",
                "barley_boot",
                "barley_flower",
                "barley_crop",
            ],
            Crop::Carrot => [
                "carrot_sprout",
                "carrot_seedling",
                "carrot_shoot",
                "carrot_leafy",
                "carrot_bushy",
                "carrot_shoulder",
                "carrot_swelling",
                "carrot_crop",
            ],
            Crop::Potato => [
                "potato_sprout",
                "potato_seedling",
                "potato_shoot",
                "potato_vine",
                "potato_bushy",
                "potato_bud",
                "potato_flower",
                "potato_crop",
            ],
            Crop::Rice => [
                "rice_sprout",
                "rice_seedling",
                "rice_shoot",
                "rice_tillering",
                "rice_hill",
                "rice_heading",
                "rice_milk",
                "rice_crop",
            ],
            Crop::Corn => [
                "corn_sprout",
                "corn_seedling",
                "corn_shoot",
                "corn_knee",
                "corn_tall",
                "corn_tassel",
                "corn_silk",
                "corn_crop",
            ],
            Crop::Onion => [
                "onion_sprout",
                "onion_seedling",
                "onion_shoot",
                "onion_quills",
                "onion_bulbing",
                "onion_swelling",
                "onion_full",
                "onion_crop",
            ],
        }
    }

    /// The item a ripe crop gives (the cut sheaf, never the plant block).
    pub const fn item(self) -> &'static str {
        match self {
            Crop::Wheat => "orvale:wheat",
            Crop::Barley => "orvale:barley",
            Crop::Carrot => CARROT,
            Crop::Potato => POTATO,
            Crop::Rice => RICE,
            Crop::Corn => CORN,
            Crop::Onion => ONION,
        }
    }

    /// The seeds that sow it. A root crop is sown with its own item.
    pub const fn seeds(self) -> &'static str {
        match self {
            Crop::Wheat => "orvale:wheat_seeds",
            Crop::Barley => "orvale:barley_seeds",
            Crop::Carrot => CARROT,
            Crop::Potato => POTATO,
            Crop::Rice => RICE_SEEDS,
            Crop::Corn => CORN_SEEDS,
            Crop::Onion => ONION_SEEDS,
        }
    }

    /// The bale block nine of the item pack into. Root crops have none.
    pub const fn bale(self) -> Option<&'static str> {
        match self {
            Crop::Wheat => Some("hay_bale"),
            Crop::Barley => Some("barley_bale"),
            Crop::Carrot | Crop::Potato | Crop::Rice | Crop::Corn | Crop::Onion => None,
        }
    }

    /// The crop's place in `ALL`.
    pub fn index(self) -> u8 {
        Crop::ALL.iter().position(|&c| c == self).unwrap_or(0) as u8
    }

    /// The crop a seed item sows, or `None` for anything that is not a seed.
    pub fn of_seeds(key: &str) -> Option<Crop> {
        Crop::ALL.into_iter().find(|c| c.seeds() == key)
    }
}

/// The carrot: the harvest of a carrot crop, and what sows one.
pub const CARROT: &str = "orvale:carrot";
/// The potato: the harvest of a potato crop, and what sows one.
pub const POTATO: &str = "orvale:potato";
/// Rice: the harvest of a rice crop.
pub const RICE: &str = "orvale:rice";
/// Rice seeds: what sows a rice crop, and a second drop of the harvest like the cereals' seeds.
pub const RICE_SEEDS: &str = "orvale:rice_seeds";
/// Corn: the harvest of a corn crop.
pub const CORN: &str = "orvale:corn";
/// Corn seeds: what sows a corn crop, and a second drop of the harvest.
pub const CORN_SEEDS: &str = "orvale:corn_seeds";
/// Onion: the harvest of an onion crop.
pub const ONION: &str = "orvale:onion";
/// Onion seeds: what sows an onion crop, and a second drop of the harvest.
pub const ONION_SEEDS: &str = "orvale:onion_seeds";

/// The block name of each wheat stage before ripe, 0 to 6 (sprout to flower). Kept for the callers that only know wheat.
pub const STAGE_BLOCKS: [&str; 7] = {
    let all = Crop::Wheat.stage_blocks();
    [all[0], all[1], all[2], all[3], all[4], all[5], all[6]]
};

/// The block a wheat crop at `stage` is.
pub fn stage_block(stage: u8) -> Option<&'static str> {
    block_of(Crop::Wheat, stage)
}

/// The block a crop at `stage` is, or `None` past `RIPE`.
pub fn block_of(crop: Crop, stage: u8) -> Option<&'static str> {
    crop.stage_blocks().get(usize::from(stage)).copied()
}

/// The crop and stage a block name stands for, or `None` when it is not a crop block.
pub fn crop_of_block(name: &str) -> Option<(Crop, u8)> {
    Crop::ALL.into_iter().find_map(|c| {
        c.stage_blocks()
            .iter()
            .position(|&b| b == name)
            .map(|i| (c, i as u8))
    })
}

/// The stage a block name stands for, or `None` when it is not a crop block.
pub fn stage_of_block(name: &str) -> Option<u8> {
    crop_of_block(name).map(|(_, s)| s)
}

/// Seeds plant only on tilled dirt, dry or wet, by block name.
pub fn can_plant_on(ground: &str) -> bool {
    matches!(
        ground,
        "tilled_dirt" | "wet_tilled_dirt" | "damp_tilled_dirt" | "rich_soil"
    )
}

/// Hash of a position, a tick and a salt: the only source of randomness here. Deterministic and well mixed.
pub fn hash(x: i32, y: i32, z: i32, tick: u64, salt: u64) -> u64 {
    let mut h = salt ^ 0x9E37_79B9_7F4A_7C15;
    for v in [x as i64 as u64, y as i64 as u64, z as i64 as u64, tick] {
        h = h.wrapping_add(v).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 31;
    }
    h ^ (h >> 29)
}

/// A value in `0.0..1.0` from `hash`.
pub fn unit(x: i32, y: i32, z: i32, tick: u64, salt: u64) -> f32 {
    (hash(x, y, z, tick, salt) >> 40) as f32 / (1u64 << 24) as f32
}

/// Whether the tilled cell at `pos` is hydrated: any water within `WATER_RADIUS` horizontally, in its own layer or
/// the one below. `is_water` answers for a block position. Cells are checked in a fixed order, and the first hit
/// returns, so the answer depends on the water alone.
pub fn hydrated(pos: [i32; 3], is_water: impl Fn([i32; 3]) -> bool) -> bool {
    let [x, y, z] = pos;
    for dy in [0, -1] {
        for dx in -WATER_RADIUS..=WATER_RADIUS {
            for dz in -WATER_RADIUS..=WATER_RADIUS {
                if dx == 0 && dz == 0 && dy == 0 {
                    continue;
                }
                if is_water([x + dx, y + dy, z + dz]) {
                    return true;
                }
            }
        }
    }
    false
}

/// The stage of a crop after the ticks `from` (exclusive) to `to` (inclusive). A hydrated crop advances one stage when a
/// stage period ends inside that window; a dry one waits. Each crop's periods start at its own phase, so a field does
/// not step in one frame. The answer depends on the position and the two ticks alone, never on which chunk loaded
/// first. With `SCAN_TICKS` windows a crop moves at most one stage per check.
pub fn grow(stage: u8, pos: [i32; 3], from: u64, to: u64, hydrated: bool) -> u8 {
    grow_with(stage, pos, from, to, hydrated, TICKS_PER_STAGE)
}

/// `grow` with the crop's own stage period in ticks (rich soil shortens it, `garden_rules::ticks_per_stage`). With
/// `TICKS_PER_STAGE` it is exactly `grow`, so the phase and every result of plain soil are unchanged.
pub fn grow_with(
    stage: u8,
    pos: [i32; 3],
    from: u64,
    to: u64,
    hydrated: bool,
    ticks_per_stage: u64,
) -> u8 {
    let ticks_per_stage = ticks_per_stage.max(1);
    if !hydrated || stage >= RIPE || to <= from {
        return stage;
    }
    let phase = hash(pos[0], pos[1], pos[2], 0, 0x51) % ticks_per_stage;
    let period = |t: u64| (t + phase) / ticks_per_stage;
    if period(to) > period(from) {
        stage + 1
    } else {
        stage
    }
}

/// Fertilizer: moves the crop on by 1 to 3 stages at random, capped at `RIPE`. Returns the new stage and how many
/// stages it moved, so the caller can show particles for that many. `nonce` tells two uses of fertilizer apart.
pub fn fertilize(stage: u8, pos: [i32; 3], tick: u64, nonce: u64) -> (u8, u8) {
    if stage >= RIPE {
        return (stage, 0);
    }
    let span = u64::from(FERTILIZER_MAX - FERTILIZER_MIN) + 1;
    let roll = hash(pos[0], pos[1], pos[2], tick ^ nonce, 0xF3) % span;
    let moved = (FERTILIZER_MIN as u64 + roll) as u8;
    let new = stage.saturating_add(moved).min(RIPE);
    (new, new - stage)
}

/// What one break of a crop at each stage gives, before Farming Fortune: `(wheat, wheat chance of one more, seeds,
/// seeds chance of one more)`. Seeds come at every stage, so a trampled sprout is never a total loss; wheat only starts
/// once the stalk has formed and gets surer and fuller as the ear ripens, so a ripe crop always gives more wheat than
/// seeds (2 to 3 against 1 to 2) and cutting early is worse than waiting. Nate, 14 Dec 2026.
pub const STAGE_DROPS: [(u8, f32, u8, f32); 8] = [
    (1, 0.00, 1, 0.00), // 0 sprout: exactly one wheat (a replant takes it back in the Garden)
    (0, 0.00, 1, 0.00), // 1 seedling
    (0, 0.00, 1, 0.20), // 2 shoot
    (0, 0.15, 1, 0.25), // 3 stalk: a one in seven chance of one wheat
    (0, 0.30, 1, 0.30), // 4 joint
    (0, 0.55, 1, 0.40), // 5 boot
    (1, 0.50, 1, 0.50), // 6 flower: one wheat, often two
    (2, 0.50, 1, 0.50), // 7 ripe: two wheat, often three; one seed, often two
];

/// The drops of one break of a crop at `stage`: `(wheat, seeds)` for one set, from the table above. The rolls come from
/// the cell, so the same crop always gives the same answer. Farming Fortune repeats the whole set (`loot::fortune_drops`).
pub fn harvest(stage: u8, pos: [i32; 3]) -> (u8, u8) {
    let (w, wc, s, sc) = STAGE_DROPS[usize::from(stage.min(RIPE))];
    let wr = unit(pos[0], pos[1], pos[2], 0, 0xA1);
    let sr = unit(pos[0], pos[1], pos[2], 0, 0xA2);
    // Below the first sure wheat the chance column is the chance of the only wheat.
    let wheat = if w == 0 {
        u8::from(wr < wc)
    } else {
        w + u8::from(wr < wc)
    };
    (wheat, s + u8::from(sr < sc))
}

/// What one break of a root crop gives, by stage, before Farming Fortune: `(roots, chance of one more, chance of a
/// second more)`. A growing root crop gives back the one root it was sown from, so pulling it early loses nothing but
/// time; a ripe one gives two to four (17 Dec 2026, like the cereals' two to three plus seeds).
pub const ROOT_DROPS: [(u8, f32, f32); 8] = [
    (1, 0.0, 0.0), // 0 sprout
    (1, 0.0, 0.0), // 1 seedling
    (1, 0.0, 0.0), // 2 shoot
    (1, 0.0, 0.0), // 3
    (1, 0.0, 0.0), // 4
    (1, 0.1, 0.0), // 5 the shoulder (or the first tubers) shows
    (1, 0.3, 0.0), // 6
    (2, 0.6, 0.3), // 7 ripe: two, often three, sometimes four
];

/// The drops of one break of `crop` at `stage`: `(item, seeds)` for one set. Cereals use `STAGE_DROPS` (`harvest`);
/// root crops give only their root (`ROOT_DROPS`) and no seeds, since the root is the seed.
pub fn harvest_crop(crop: Crop, stage: u8, pos: [i32; 3]) -> (u8, u8) {
    if !crop.is_root() {
        return harvest(stage, pos);
    }
    let (n, c1, c2) = ROOT_DROPS[usize::from(stage.min(RIPE))];
    let r1 = unit(pos[0], pos[1], pos[2], 0, 0xA3);
    let r2 = unit(pos[0], pos[1], pos[2], 0, 0xA4);
    (n + u8::from(r1 < c1) + u8::from(r2 < c2), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sprout_gives_exactly_one_crop() {
        for crop in Crop::ALL {
            for x in 0..40 {
                assert_eq!(harvest_crop(crop, 0, [x, 60, x * 7]).0, 1, "{crop:?}");
            }
        }
    }

    /// Runs `grow` over the checks from tick 0 to `ticks`, one per `SCAN_TICKS`, the way the world does.
    fn run(pos: [i32; 3], ticks: u64, hydrated: bool) -> u8 {
        let mut s = 0;
        let mut t = 0;
        while t < ticks {
            s = grow(s, pos, t, t + SCAN_TICKS, hydrated);
            t += SCAN_TICKS;
        }
        s
    }

    #[test]
    fn grow_with_the_base_period_is_grow() {
        for t in (0..TICKS_PER_STAGE * 3).step_by(SCAN_TICKS as usize) {
            assert_eq!(
                grow(2, [4, 5, 6], t, t + SCAN_TICKS, true),
                grow_with(2, [4, 5, 6], t, t + SCAN_TICKS, true, TICKS_PER_STAGE)
            );
        }
    }

    #[test]
    fn a_shorter_period_reaches_ripe_sooner() {
        let run = |period: u64| {
            let (mut s, mut t) = (0, 0);
            while s < RIPE && t < TICKS_PER_STAGE * 20 {
                s = grow_with(s, [1, 2, 3], t, t + SCAN_TICKS, true, period);
                t += SCAN_TICKS;
            }
            t
        };
        assert!(run(TICKS_PER_STAGE / 2) < run(TICKS_PER_STAGE));
    }

    #[test]
    fn a_dry_crop_never_grows() {
        assert_eq!(run([1, 2, 3], TICKS_PER_STAGE * 20, false), 0);
    }

    #[test]
    fn a_hydrated_crop_grows_once_per_stage_period_and_stops_at_ripe() {
        assert_eq!(run([1, 2, 3], TICKS_PER_STAGE * 20, true), RIPE);
        // One period in: it has moved on at most one stage, whatever its phase.
        let one = run([1, 2, 3], TICKS_PER_STAGE + SCAN_TICKS, true);
        assert!((1..=2).contains(&one), "{one}");
    }

    #[test]
    fn a_window_without_a_period_end_moves_nothing() {
        // Find a crop whose first period ends at some tick p, then check a window that stops just short of p.
        let pos = [7, 0, 7];
        let phase = hash(pos[0], pos[1], pos[2], 0, 0x51) % TICKS_PER_STAGE;
        let end = TICKS_PER_STAGE - phase;
        assert_eq!(grow(0, pos, 0, end - 1, true), 0);
        assert_eq!(grow(0, pos, 0, end, true), 1);
    }

    #[test]
    fn water_within_four_hydrates_and_five_away_does_not() {
        let water = [6, 10, 3];
        let at = |p: [i32; 3]| p == water;
        assert!(hydrated([2, 10, 3], at), "four blocks east");
        assert!(
            hydrated([2, 11, 3], at),
            "water one layer below the cell counts"
        );
        assert!(!hydrated([1, 10, 3], at), "five blocks east");
        assert!(!hydrated([6, 12, 3], at), "two layers above the water");
    }

    #[test]
    fn fertilizer_moves_one_to_three_and_never_past_ripe() {
        for nonce in 0..200 {
            let (new, moved) = fertilize(0, [5, 5, 5], 1000, nonce);
            assert!((1..=3).contains(&moved), "moved {moved}");
            assert_eq!(new, moved);
        }
        assert_eq!(fertilize(RIPE - 1, [5, 5, 5], 1, 0), (RIPE, 1));
        assert_eq!(fertilize(RIPE, [5, 5, 5], 1, 0), (RIPE, 0));
    }

    #[test]
    fn every_stage_gives_seeds_and_ripe_gives_more_wheat_than_seeds() {
        let (mut wheat, mut seeds) = (0u32, 0u32);
        for x in 0..400 {
            for stage in 0..=RIPE {
                let (w, sd) = harvest(stage, [x, 0, 1]);
                assert!(sd >= 1, "stage {stage} always gives a seed");
                if stage == 0 {
                    assert_eq!(w, 1, "a sprout gives exactly one wheat");
                } else if stage < 3 {
                    assert_eq!(w, 0, "no wheat before the stalk forms");
                }
            }
            let (w, sd) = harvest(RIPE, [x, 0, 1]);
            assert!((2..=3).contains(&w) && (1..=2).contains(&sd));
            wheat += u32::from(w);
            seeds += u32::from(sd);
        }
        assert!(wheat > seeds);
    }

    #[test]
    fn every_stage_has_a_block_and_round_trips() {
        for stage in 0..=RIPE {
            let name = stage_block(stage).expect("a block per stage");
            assert_eq!(stage_of_block(name), Some(stage), "{name}");
        }
        assert_eq!(stage_block(RIPE + 1), None);
        assert_eq!(stage_of_block("dirt"), None);
        for crop in Crop::ALL {
            for stage in 0..=RIPE {
                let name = block_of(crop, stage).unwrap();
                assert_eq!(crop_of_block(name), Some((crop, stage)), "{name}");
            }
            assert_eq!(Crop::of_seeds(crop.seeds()), Some(crop));
        }
        assert_eq!(Crop::of_seeds("orvale:wheat"), None);
        assert_eq!(Crop::of_seeds(CARROT), Some(Crop::Carrot));
        assert_eq!(Crop::of_seeds(POTATO), Some(Crop::Potato));
    }

    #[test]
    fn root_crops_give_back_their_root_and_two_to_four_when_ripe() {
        let mut total = 0u32;
        for crop in [Crop::Carrot, Crop::Potato] {
            assert!(crop.is_root() && crop.bale().is_none());
            for x in 0..400 {
                for stage in 0..RIPE {
                    let (n, seeds) = harvest_crop(crop, stage, [x, 0, 1]);
                    assert_eq!(seeds, 0);
                    assert!((1..=2).contains(&n), "{crop:?} {stage}: {n}");
                }
                let (n, seeds) = harvest_crop(crop, RIPE, [x, 0, 1]);
                assert!((2..=4).contains(&n) && seeds == 0, "{n}");
                total += u32::from(n);
            }
        }
        // Two plus 0.6 plus 0.3 on average: about 2.9 a crop.
        assert!((2000..2600).contains(&total), "{total}");
        assert_eq!(
            harvest_crop(Crop::Wheat, 7, [3, 0, 3]),
            harvest(7, [3, 0, 3])
        );
    }

    #[test]
    fn seeds_plant_on_tilled_dirt_only() {
        assert!(can_plant_on("tilled_dirt"));
        assert!(can_plant_on("wet_tilled_dirt"));
        assert!(!can_plant_on("dirt"));
        assert!(!can_plant_on("grass"));
        assert!(!can_plant_on("stone"));
    }

    #[test]
    fn results_do_not_depend_on_call_order() {
        let a = grow(2, [9, 9, 9], 760, 780, true);
        let _ = harvest(RIPE, [1, 1, 1]);
        let _ = fertilize(0, [8, 8, 8], 3, 4);
        assert_eq!(a, grow(2, [9, 9, 9], 760, 780, true));
    }
}
