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

/// How big a crop is drawn, as a fraction of a full sprite. Set by eye on the 7 Dec captures: full size read too
/// large next to the tilled patch.
pub const CROP_SCALE: f32 = 0.9;

/// Dry tilled dirt with no crop in it turns back to dirt. Each one-second check gives this chance, so a dry cell
/// lasts about a minute on average, and each one's roll is its own (see `world` checks in `terrane_app::worker`).
pub const DRY_REVERT_CHANCE: f32 = 1.0 / 60.0;

/// The world checks its crops once every this many ticks (one second). Each check covers the ticks since the last one,
/// so no crop skips a stage period however often the check runs.
pub const SCAN_TICKS: u64 = 20;

/// The block name of each growing stage, 0 to 6 (sprout to flower). Stage `RIPE` is the `wheat` plant block itself.
pub const STAGE_BLOCKS: [&str; 7] = [
    "wheat_sprout",
    "wheat_seedling",
    "wheat_shoot",
    "wheat_stalk",
    "wheat_joint",
    "wheat_boot",
    "wheat_flower",
];

/// The block a crop at `stage` is: a growing block for 0 to 6, the `wheat` plant for `RIPE`.
pub fn stage_block(stage: u8) -> Option<&'static str> {
    match stage {
        s if s < RIPE => STAGE_BLOCKS.get(usize::from(s)).copied(),
        s if s == RIPE => Some("wheat_crop"),
        _ => None,
    }
}

/// The stage a block name stands for, or `None` when it is not a crop block.
pub fn stage_of_block(name: &str) -> Option<u8> {
    if name == "wheat_crop" {
        return Some(RIPE);
    }
    STAGE_BLOCKS
        .iter()
        .position(|&b| b == name)
        .map(|i| i as u8)
}

/// Seeds plant only on tilled dirt, dry or wet, by block name.
pub fn can_plant_on(ground: &str) -> bool {
    matches!(ground, "tilled_dirt" | "wet_tilled_dirt")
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
    if !hydrated || stage >= RIPE || to <= from {
        return stage;
    }
    let phase = hash(pos[0], pos[1], pos[2], 0, 0x51) % TICKS_PER_STAGE;
    let period = |t: u64| (t + phase) / TICKS_PER_STAGE;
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

/// The random height of ripe wheat, as a fraction of its full height, in `0.7..=1.0`, deterministic per position. It
/// is the same every time the cell is drawn, so the field looks the same after a reload.
pub fn wheat_height(pos: [i32; 3]) -> f32 {
    0.7 + 0.3 * unit(pos[0], pos[1], pos[2], 0, 0x7E)
}

/// What one break of a crop at each stage gives, before Farming Fortune: `(wheat, wheat chance of one more, seeds,
/// seeds chance of one more)`. Seeds come at every stage, so a trampled sprout is never a total loss; wheat only starts
/// once the stalk has formed and gets surer and fuller as the ear ripens, so a ripe crop always gives more wheat than
/// seeds (2 to 3 against 1 to 2) and cutting early is worse than waiting. Nate, 14 Dec 2026.
pub const STAGE_DROPS: [(u8, f32, u8, f32); 8] = [
    (0, 0.00, 1, 0.00), // 0 sprout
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn wheat_height_is_deterministic_and_varies() {
        assert_eq!(wheat_height([4, 0, 9]), wheat_height([4, 0, 9]));
        let mut seen = std::collections::HashSet::new();
        for x in 0..40 {
            let h = wheat_height([x, 0, 0]);
            assert!((0.7..=1.0).contains(&h));
            seen.insert((h * 100.0) as i32);
        }
        assert!(seen.len() > 5, "heights vary across a field");
    }

    #[test]
    fn every_stage_gives_seeds_and_ripe_gives_more_wheat_than_seeds() {
        let (mut wheat, mut seeds) = (0u32, 0u32);
        for x in 0..400 {
            for stage in 0..=RIPE {
                let (w, sd) = harvest(stage, [x, 0, 1]);
                assert!(sd >= 1, "stage {stage} always gives a seed");
                if stage < 3 {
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
