//! Level tracks: what a skill's level opens (docs/plans/skill-stats.md, section 1c).
//!
//! Two things open with a skill's level: stat rows (the 12 rows of a skill, opened in groups early on so the
//! first session has real choice) and button tiers (`TIERS`, the one table the tier gates read). Unlocks never
//! close. Pure data: no clock, no graphics. The window and the Hearthbook read it.

use super::{Skill, MAX_SKILL_LEVEL, TIERS};

/// Stat rows in one skill family (the plan's 12 rows; the primary is row 1).
pub const ROWS_PER_SKILL: u8 = 12;

/// Set to true when the enemy layer exists. Until then Combat's rows stay locked whatever its level.
pub const ENEMIES_BUILT: bool = false;

/// One step of the grouped schedule: at `level`, the skill has `rows` rows open in total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub level: u32,
    pub rows: u8,
}

/// The row schedule. Early levels open several rows at once; later ones open one at a time.
pub const STEPS: [Step; 6] = [
    Step { level: 1, rows: 4 },
    Step { level: 2, rows: 6 },
    Step { level: 3, rows: 7 },
    Step { level: 5, rows: 9 },
    Step { level: 8, rows: 11 },
    Step {
        level: 12,
        rows: 12,
    },
];

/// Stat rows open for `skill` at `level`. Level 0 opens none; the tier-1 button still works at level 0.
pub fn rows_open(skill: Skill, level: u32) -> u8 {
    if skill == Skill::Combat && !ENEMIES_BUILT {
        return 0;
    }
    STEPS
        .iter()
        .filter(|s| level >= s.level)
        .map(|s| s.rows)
        .max()
        .unwrap_or(0)
}

/// Highest button tier open at `level` (tier 1 from level 0).
pub fn tier_at(level: u32) -> u8 {
    TIERS
        .iter()
        .filter(|t| level >= t.opens_at)
        .map(|t| t.tier)
        .max()
        .unwrap_or(1)
}

/// The next level above `level` where a row or a tier opens, or None once nothing more opens below the max.
pub fn next_unlock(level: u32) -> Option<u32> {
    let rows = STEPS.iter().map(|s| s.level);
    let tiers = TIERS.iter().map(|t| t.opens_at);
    rows.chain(tiers)
        .filter(|&l| l > level && l <= MAX_SKILL_LEVEL)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_levels_open_in_groups() {
        assert_eq!(rows_open(Skill::Farming, 0), 0);
        assert_eq!(rows_open(Skill::Farming, 1), 4);
        assert_eq!(rows_open(Skill::Farming, 2), 6);
        assert_eq!(rows_open(Skill::Farming, 4), 7);
        assert_eq!(rows_open(Skill::Farming, 99), ROWS_PER_SKILL);
    }

    #[test]
    fn rows_never_close() {
        let mut last = 0;
        for l in 0..=MAX_SKILL_LEVEL {
            let r = rows_open(Skill::Mining, l);
            assert!(r >= last, "rows closed at level {l}");
            last = r;
        }
    }

    #[test]
    fn combat_rows_stay_locked() {
        assert_eq!(rows_open(Skill::Combat, 50), 0);
    }

    #[test]
    fn tiers_follow_the_table() {
        assert_eq!(tier_at(0), 1);
        assert_eq!(tier_at(2), 1);
        assert_eq!(tier_at(3), 2);
        assert_eq!(tier_at(8), 3);
        assert_eq!(tier_at(14), 4);
        assert_eq!(tier_at(MAX_SKILL_LEVEL), 4);
    }

    #[test]
    fn every_tier_opens_on_the_schedule() {
        for t in TIERS.iter().filter(|t| t.opens_at > 0) {
            assert!(
                STEPS.iter().any(|s| s.level == t.opens_at) || t.opens_at == 14,
                "tier {} opens at {} with no schedule step",
                t.tier,
                t.opens_at
            );
        }
    }

    #[test]
    fn next_unlock_walks_up() {
        assert_eq!(next_unlock(0), Some(1));
        assert_eq!(next_unlock(1), Some(2));
        assert_eq!(next_unlock(2), Some(3));
        assert_eq!(next_unlock(8), Some(12));
        assert_eq!(next_unlock(14), None);
        assert_eq!(next_unlock(MAX_SKILL_LEVEL), None);
    }
}
