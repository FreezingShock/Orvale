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

/// The Mining bonuses, each a fraction (0.09 means +9%). Derived on every call from the Mining skill level and the
/// claimed collection tiers, so nothing is stored and a load gives the same numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MiningMods {
    /// Faster breaks on every Mining block (stone, cobble, sand, gravel, ores).
    pub mining_speed: f32,
    /// Faster breaks on ores only, on top of Mining Speed.
    pub breaking_power: f32,
    /// Chance that a Mining block's main drop comes out twice.
    pub fortune: f32,
    /// How much more often the rare Mining bonuses (lapis, spark dust, diamond, emerald) roll.
    pub ore_luck: f32,
}

/// The Farming Fortune a profile's Farming level adds (points, like the stat: 100 = one drop). Added to the
/// `Stat::FarmingFortune` total (gear, hoe, talismans, collection rewards) when a crop is broken; the Farming page's
/// "Farming Fortune" line shows the same number (`profile_page`).
pub fn farming_fortune(profile: &Profile) -> f32 {
    use crate::buttons::Skill;
    use crate::profile_page;
    let level = profile_page::level(profile, Skill::Farming);
    profile_page::lines(Skill::Farming)
        .iter()
        .filter(|a| a.name == "Farming Fortune")
        .map(|a| profile_page::value(*a, level))
        .sum()
}

/// The Mining bonuses a profile has: its Mining skill level's attribute values plus every stat reward its claimed
/// collection tiers grant. Attribute values come from `profile_page`, so the page and the game read one formula.
pub fn mining_mods(profile: &Profile) -> MiningMods {
    use crate::buttons::Skill;
    use crate::gameplay::collection::{Reward, MINING_ITEMS};
    use crate::profile_page;

    let level = profile_page::level(profile, Skill::Mining);
    let mut m = MiningMods::default();
    for attr in profile_page::lines(Skill::Mining) {
        let v = profile_page::value(*attr, level) / 100.0;
        match attr.name {
            "Mining Speed" => m.mining_speed += v,
            "Breaking Power" => m.breaking_power += v,
            "Mining Fortune" => m.fortune += v,
            _ => {}
        }
    }
    for item in MINING_ITEMS {
        let tier = profile.collections.claimed_tier(item.key) as usize;
        for rewards in item.ladder.iter().take(tier) {
            for reward in rewards.iter() {
                if let Reward::Stat { stat, amount } = *reward {
                    let v = amount as f32 / 100.0;
                    match stat {
                        "mining_speed" => m.mining_speed += v,
                        "breaking_power" => m.breaking_power += v,
                        "mining_fortune" => m.fortune += v,
                        _ => {}
                    }
                }
            }
        }
    }
    // Ore Luck is not its own attribute: it follows Mining Fortune (0.05 of it, as 0.2 per 4.0 before).
    m.ore_luck = m.fortune * 0.05;
    m
}

#[cfg(test)]
mod mining_tests {
    use super::*;

    #[test]
    fn claimed_collection_tiers_add_mining_stats_and_unclaimed_ones_do_not() {
        let mut p = Profile::default();
        let before = mining_mods(&p).mining_speed;
        // Tier I of Cobblestone (10 blocks) gives +1% Mining Speed.
        p.collections.record("cobble", 10);
        let tier_one = mining_mods(&p).mining_speed;
        assert!(
            (tier_one - before - 0.01).abs() < 1e-6,
            "tier I gave {}",
            tier_one - before
        );
        // Nine more is not tier II (50 needed), so nothing changes.
        p.collections.record("cobble", 9);
        assert!((mining_mods(&p).mining_speed - tier_one).abs() < 1e-6);
        // Tier II (50) adds the second tier's +1%, so the total is +2%.
        p.collections.record("cobble", 31);
        assert!((mining_mods(&p).mining_speed - before - 0.02).abs() < 1e-6);
    }

    #[test]
    fn mining_fortune_from_a_diamond_tier_also_lifts_ore_luck() {
        let mut p = Profile::default();
        let fortune = mining_mods(&p).fortune;
        let luck = mining_mods(&p).ore_luck;
        p.collections.record("orvale:diamond", 200);
        let m = mining_mods(&p);
        // Tiers I to III: fortune goes up; ore luck follows it at 5%, as it is no attribute of its own.
        assert!(
            m.fortune > fortune,
            "fortune +{}",
            m.fortune - fortune
        );
        assert!(
            (m.ore_luck - luck - 0.05 * (m.fortune - fortune)).abs() < 1e-6,
            "luck +{}",
            m.ore_luck - luck
        );
    }

    #[test]
    fn mining_stats_are_derived_so_a_loaded_save_gives_the_same_numbers() {
        let mut a = Profile::default();
        a.collections.record("orvale:emerald", 500);
        let mut b = Profile::default();
        b.collections.restore("orvale:emerald", 500, 4);
        assert_eq!(mining_mods(&a), mining_mods(&b));
    }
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
        if let Some(effect) = gear.def().and_then(|d| super::sets::piece_effect(d.key)) {
            mods.apply(effect, 0);
        }
        if let (Some(def), Some(prefix)) = (gear.def(), gear.prefix.and_then(data::prefix)) {
            if let Some(effect) = prefix.effect_for(def.tier, def.layer) {
                mods.apply(effect, 0);
            }
        }
    }

    // (3b) Armour sets: two worn pieces of one set add the set's bonus.
    for effect in super::sets::active_bonuses(profile) {
        mods.apply(effect, 0);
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
        p.set_level("knot", crate::gameplay::stat::MAX_LEVEL);
        // 1% a level at the cap of 50 is 50%.
        assert!(near(derive(&p).perfect_upgrade, 0.5));
    }
}
