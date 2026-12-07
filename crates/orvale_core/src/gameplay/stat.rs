//! Stat families and stat levels. A stat's level comes from the XP it has earned; gear adds levels on top.

use super::action::Action;
use super::effect::Effect;

/// The families. Each is a material line, and most are trained by one action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Oak,
    Iron,
    Honey,
    Pearl,
    Elements,
    Clay,
    Gems,
    Wool,
    Mineral,
}

impl Family {
    pub const ALL: [Family; 9] = [
        Family::Oak,
        Family::Iron,
        Family::Honey,
        Family::Pearl,
        Family::Elements,
        Family::Clay,
        Family::Gems,
        Family::Wool,
        Family::Mineral,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Family::Oak => "Oak",
            Family::Iron => "Iron",
            Family::Honey => "Honey",
            Family::Pearl => "Pearl",
            Family::Elements => "Elements",
            Family::Clay => "Clay",
            Family::Gems => "Gems",
            Family::Wool => "Wool",
            Family::Mineral => "Mineral",
        }
    }

    /// The material theme, from the design doc.
    pub const fn theme(self) -> &'static str {
        match self {
            Family::Mineral => "Coal, bars, lapis, Redspark and gems from the mine",
            Family::Oak => "Wood and bark",
            Family::Iron => "Ore and metal bars",
            Family::Honey => "Flowers and comb",
            Family::Pearl => "Sea, shell and tide",
            Family::Elements => "Ember, frost, spark, gale, stone, tide, shade",
            Family::Clay => "Kiln and glaze",
            Family::Gems => "Amethyst, ruby, sapphire, emerald, topaz, opal",
            Family::Wool => "Hearth and comfort",
        }
    }

    /// The action that trains this family. Gems take any press and Wool takes rest, so both give `None`.
    pub const fn trained_by(self) -> Option<Action> {
        match self {
            Family::Oak => Some(Action::Chop),
            Family::Iron | Family::Mineral => Some(Action::Mine),
            Family::Honey => Some(Action::Forage),
            Family::Pearl => Some(Action::Fish),
            Family::Elements => Some(Action::Fight),
            Family::Clay => Some(Action::Craft),
            Family::Gems | Family::Wool => None,
        }
    }
}

/// What trains a stat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainedBy {
    /// Each press of this action earns this stat XP.
    Press(Action),
    /// Every press earns XP (the Gems family).
    AnyPress,
    /// Its trigger is not built yet, so it earns no XP. The text says what the trigger will be.
    Pending(&'static str),
}

/// One stat, as data. Its effects scale with its level; see `effect::Effect`.
#[derive(Clone, Copy, Debug)]
pub struct StatDef {
    pub key: &'static str,
    pub name: &'static str,
    pub family: Family,
    pub trained_by: TrainedBy,
    /// Player-facing effect, in the design doc's words.
    pub text: &'static str,
    pub effects: &'static [Effect],
}

/// Highest stat level.
pub const MAX_LEVEL: u32 = 99;

/// Placeholder XP curve: level L needs `40 × L²` total XP. To be tuned in the balance pass.
const XP_UNIT: f64 = 40.0;

/// Total XP needed to reach `level`. Level 0 is untrained (no XP needed). Above `MAX_LEVEL` counts as `MAX_LEVEL`.
pub fn xp_for_level(level: u32) -> f64 {
    let l = f64::from(level.min(MAX_LEVEL));
    XP_UNIT * l * l
}

/// The level for a total XP. Untrained (0) until 40 XP, capped at `MAX_LEVEL`.
pub fn level_from_xp(xp: f64) -> u32 {
    if xp <= 0.0 {
        return 0;
    }
    // floor(sqrt(xp / 40)) is the level reached.
    ((xp / XP_UNIT).sqrt().floor() as u32).min(MAX_LEVEL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;

    #[test]
    fn level_curve_round_trips() {
        for level in 0..=MAX_LEVEL {
            assert_eq!(level_from_xp(xp_for_level(level)), level);
        }
    }

    #[test]
    fn just_under_a_level_stays_under() {
        for level in 1..=MAX_LEVEL {
            assert_eq!(level_from_xp(xp_for_level(level) - 0.5), level - 1);
        }
    }

    #[test]
    fn untrained_stats_are_level_zero() {
        assert_eq!(level_from_xp(0.0), 0);
        assert_eq!(level_from_xp(39.0), 0);
    }

    #[test]
    fn levels_cap_at_ninety_nine() {
        assert_eq!(level_from_xp(1.0e12), MAX_LEVEL);
        assert_eq!(xp_for_level(500), xp_for_level(MAX_LEVEL));
    }

    #[test]
    fn pressed_stats_match_their_family_action() {
        for stat in data::STATS {
            if let TrainedBy::Press(action) = stat.trained_by {
                assert_eq!(
                    stat.family.trained_by(),
                    Some(action),
                    "{} is trained by {:?} but its family {:?} is not",
                    stat.key,
                    action,
                    stat.family
                );
            }
        }
    }
}
