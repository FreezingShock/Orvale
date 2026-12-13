//! How hard the player hits a creature. The shape follows the Hypixel SkyBlock wiki's public formula (read 8 Dec
//! 2026, `docs/game/CREATURES.md`), with Orvale's own numbers:
//!
//! ```text
//! Hit = (BASE + Weapon Power) x (1 + Strength / 100) x (1 + Crit Damage / 100, only when the hit crits)
//! ```
//!
//! Weapon Power is the held sword's `power` (1 + 3 x tier); anything else in the hand has none, so a bare hand hits
//! for `BASE`. A hit crits when a roll under 100 lands below Crit Chance. Sword abilities hit for their own damage
//! (`sword_ability::Ability::damage`), scaled by Strength the same way, and never crit.
//!
//! What a creature does to the player goes through `health::warded` and Defense like every other hurt.

use crate::gameplay::action::Action;
use crate::gameplay::data;
use crate::gameplay::inventory::Stack;
use crate::gameplay::item::Layer;
use crate::stats::{Stat, Totals};

/// Damage of a hit with nothing to add to it.
pub const BASE: f32 = 5.0;
/// Horizontal knockback of a plain hit, in blocks per second, and the extra on a crit.
pub const KNOCK: f32 = 5.0;
pub const KNOCK_CRIT: f32 = 2.0;
/// Knockback of an ability hit.
pub const KNOCK_ABILITY: f32 = 8.0;
/// The furthest a melee hit reaches, in blocks, whatever the Reach stat (Reach is a building reach).
pub const MELEE_REACH: f32 = 3.5;
/// The furthest a melee hit reaches for a player holding `held`: `MELEE_REACH`, plus the Reach a held spear adds (the
/// Reach line its tooltip shows). Swords and everything else reach `MELEE_REACH`.
pub fn melee_reach(held: Option<&Stack>) -> f32 {
    MELEE_REACH
        + match held {
            Some(Stack::Gear(g)) => data::item(g.item)
                .filter(|d| {
                    d.layer == Layer::Tool(Action::Fight)
                        && crate::gameplay::weapons::kind_of(d.key)
                            == crate::gameplay::weapons::Kind::Spear
                })
                .map_or(0.0, |d| crate::gameplay::weapons::spear_reach(d.tier)),
            _ => 0.0,
        }
}

/// A swing with no creature under the crosshair still hits one this close in front, inside this half-angle.
/// How far from the landing an air slam hurts, in blocks.
pub const SLAM_REACH: f32 = 2.5;
pub const SWEEP_REACH: f32 = 2.6;
pub const SWEEP_CONE: f32 = 0.6;

/// One hit's damage and whether it was a crit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub amount: f32,
    pub crit: bool,
}

/// The power of the weapon in `held`: a sword's power, zero for anything else.
pub fn weapon_power(held: Option<&Stack>) -> f32 {
    match held {
        Some(Stack::Gear(g)) => data::item(g.item)
            .filter(|d| d.layer == Layer::Tool(Action::Fight))
            .map_or(0.0, |d| d.power),
        _ => 0.0,
    }
}

/// A melee hit with a weapon of `power`, for a player with totals `t`. `roll` is a number in 0..1 for the crit.
pub fn melee(power: f32, t: &Totals, roll: f32) -> Hit {
    let strength = t.get(Stat::Strength).max(0.0);
    let crit = roll * 100.0 < t.get(Stat::CritChance);
    let mut amount = (BASE + power.max(0.0)) * (1.0 + strength / 100.0);
    if crit {
        amount *= 1.0 + t.get(Stat::CritDamage).max(0.0) / 100.0;
    }
    Hit { amount, crit }
}

/// A sword ability's hit of `damage` for a player with totals `t`.
pub fn ability(damage: u32, t: &Totals) -> Hit {
    let strength = t.get(Stat::Strength).max(0.0);
    Hit {
        amount: damage as f32 * (1.0 + strength / 100.0),
        crit: false,
    }
}

/// The formula as numbers alone, for tests and the docs: (BASE + power) x (1 + strength/100) x crit factor.
pub fn formula(power: f32, strength: f32, crit_damage: Option<f32>) -> f32 {
    (BASE + power) * (1.0 + strength / 100.0) * crit_damage.map_or(1.0, |c| 1.0 + c / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worked_example_from_the_plan() {
        // Sword tier 4 (power 13), Strength 60: 28.8 plain, 72 with a crit at Crit Damage 150%.
        assert!((formula(13.0, 60.0, None) - 28.8).abs() < 1e-4);
        assert!((formula(13.0, 60.0, Some(150.0)) - 72.0).abs() < 1e-4);
        // Against Defense 100 the 72 hit halves.
        assert!((crate::health::after_defense(72.0, 100.0) - 36.0).abs() < 1e-4);
    }

    #[test]
    fn a_bare_hand_hits_for_the_base() {
        assert_eq!(weapon_power(None), 0.0);
        assert_eq!(formula(0.0, 0.0, None), BASE);
    }

    #[test]
    fn swords_have_power_and_tools_do_not() {
        use crate::gameplay::item::Gear;
        let sword = Stack::Gear(Gear::new("orvale:iron_sword"));
        assert!(weapon_power(Some(&sword)) > 0.0, "iron sword power");
        let axe = Stack::Gear(Gear::new("orvale:oak_axe"));
        assert_eq!(weapon_power(Some(&axe)), 0.0);
        let wool = Stack::Material {
            key: "orvale:wool",
            count: 1,
        };
        assert_eq!(weapon_power(Some(&wool)), 0.0);
    }
}
