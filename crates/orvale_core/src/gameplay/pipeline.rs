//! The stat calculation pipeline. It reads the profile and returns the numbers the game uses: press power,
//! action speed, Perfect chances and XP bonus. Nothing is cached; it is recomputed when asked.
//!
//! Order: (1) each stat's level is its XP level plus any levels gear adds; (2) each stat's effects apply
//! at that level; (3) gear's flat effects and its prefix apply; (4) tools set the base power; (5) the
//! sums become multipliers on the base values.

use super::action::Action;
use super::data;
use super::effect::{Effect, Modifiers};
use super::item::Gear;
use super::profile::Profile;
use super::stat;

/// Press power with no tool equipped for an action.
pub const BARE_HAND_POWER: f32 = 1.0;
/// A Perfect press yields twice its base, before bonuses.
pub const BASE_PERFECT_YIELD: f32 = 2.0;
/// Highest chance a stat can give that a Good press becomes Perfect.
pub const MAX_PERFECT_UPGRADE: f32 = 0.9;

/// The numbers the rest of the game reads. Derived from the profile on demand.
#[derive(Clone, Debug, PartialEq)]
pub struct Derived {
    /// Damage per press, per action: the equipped tool's power (or bare hands), times stat and gear bonuses.
    pub press_power: [f32; 6],
    /// Presses per second, per action, as a multiple of the base rate.
    pub action_speed: [f32; 6],
    /// Chance that a Good press is upgraded to Perfect.
    pub perfect_upgrade: f32,
    /// Yield multiplier on a Perfect press.
    pub perfect_yield: f32,
    /// Extra XP fraction for every stat.
    pub xp_bonus: f32,
}

/// Every stat's level, in `data::STATS` order: XP level plus levels that gear adds.
pub fn stat_levels(profile: &Profile) -> Vec<u32> {
    let mut levels: Vec<u32> = profile
        .xp_by_index()
        .iter()
        .map(|&xp| stat::level_from_xp(xp))
        .collect();
    for gear in profile.equipment.iter() {
        for &effect in gear_effects(gear) {
            if let Effect::StatLevels {
                stat,
                levels: extra,
            } = effect
            {
                if let Some(i) = data::stat_index(stat) {
                    levels[i] = levels[i].saturating_add(extra);
                }
            }
        }
    }
    levels
}

/// The effects an item carries, or none if its key is unknown.
fn gear_effects(gear: &Gear) -> &'static [Effect] {
    match gear.def() {
        Some(def) => def.effects,
        None => &[],
    }
}

/// Runs the whole pipeline for a profile.
pub fn derive(profile: &Profile) -> Derived {
    let levels = stat_levels(profile);
    let mut mods = Modifiers::default();

    // (2) Stats: each effect scales with its stat's level.
    for (stat, &level) in data::STATS.iter().zip(levels.iter()) {
        for &effect in stat.effects {
            mods.apply(effect, level);
        }
    }

    // (3) Gear: flat effects, plus the prefix at the item's tier.
    for gear in profile.equipment.iter() {
        for &effect in gear_effects(gear) {
            mods.apply(effect, 0);
        }
        if let (Some(def), Some(prefix)) = (gear.def(), gear.prefix.and_then(data::prefix)) {
            if let Some(effect) = prefix.effect_for(def.tier, def.layer) {
                mods.apply(effect, 0);
            }
        }
    }

    // (4) Tools set each action's base power; (5) bonuses multiply it.
    let mut press_power = [BARE_HAND_POWER; 6];
    let mut action_speed = [1.0_f32; 6];
    for action in Action::ALL {
        let i = action.index();
        if let Some(def) = profile.equipment.tools[i]
            .as_ref()
            .and_then(|gear| gear.def())
        {
            press_power[i] = def.power;
        }
        press_power[i] *= 1.0 + mods.power[i];
        action_speed[i] += mods.speed[i];
    }

    Derived {
        press_power,
        action_speed,
        perfect_upgrade: mods.perfect_chance.clamp(0.0, MAX_PERFECT_UPGRADE),
        perfect_yield: BASE_PERFECT_YIELD * (1.0 + mods.perfect_yield),
        xp_bonus: mods.xp_all,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::item::{Gear, Trinket};
    use crate::gameplay::profile::Profile;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn bare_hands_with_grain_ten() {
        let mut p = Profile::new();
        p.set_level("grain", 10);
        let d = derive(&p);
        assert!(near(d.press_power[Action::Chop.index()], 1.1));
        assert!(near(d.action_speed[Action::Chop.index()], 1.0));
    }

    #[test]
    fn gear_levels_count_toward_the_stat_level() {
        let mut p = Profile::new();
        p.equipment.accessories[Trinket::Cloak.index()] = Some(Gear::new("orvale:hearth_cloak"));
        let levels = stat_levels(&p);
        let padding = data::stat_index("padding").unwrap();
        assert_eq!(levels[padding], 2, "untrained (0) plus 2 from the cloak");
    }

    #[test]
    fn ruby_raises_the_perfect_yield_on_top_of_its_double() {
        let mut p = Profile::new();
        p.set_level("ruby", 10);
        let d = derive(&p);
        assert!(near(d.perfect_yield, 2.4), "2 × (1 + 0.02 × 10)");
    }

    #[test]
    fn knot_upgrade_is_capped() {
        let mut p = Profile::new();
        p.set_level("knot", 99);
        assert!(near(derive(&p).perfect_upgrade, 0.495));
    }
}
