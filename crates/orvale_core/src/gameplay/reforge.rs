//! Prefixes and reforges. A reforge pays its cost and rerolls the item's one prefix, by weight.

use super::data;
use super::effect::{Effect, Target};
use super::inventory::{InvError, Inventory};
use super::item::{Gear, Layer};
use super::rng::Rng;

/// What a prefix does. Each kind applies to some layers only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixKind {
    /// Faster presses for the tool's own action. Tools only.
    ToolSpeed,
    /// Chance that a Good press becomes Perfect. Any layer.
    PerfectChance,
}

/// A reforge prefix, as data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefix {
    pub key: &'static str,
    pub name: &'static str,
    /// Relative share of rolls. Weight 14 comes up about twice as often as weight 7.
    pub weight: u32,
    pub kind: PrefixKind,
    /// Value at tier 1 and at tier 3. Tier 2 sits halfway between. Fractions: 0.15 is 15%.
    pub tier1: f32,
    pub tier3: f32,
}

impl Prefix {
    /// The value at an item tier. Tiers outside 1 to 3 are clamped.
    pub fn value(&self, tier: u8) -> f32 {
        let t = f32::from(tier.clamp(1, 3));
        self.tier1 + (self.tier3 - self.tier1) * (t - 1.0) / 2.0
    }

    /// The effect this prefix gives an item of `layer` at `tier`. `None` when the kind does not apply to the layer.
    pub fn effect_for(&self, tier: u8, layer: Layer) -> Option<Effect> {
        let amount = self.value(tier);
        let target = match (self.kind, layer) {
            (PrefixKind::ToolSpeed, Layer::Tool(action)) => Target::Speed(action),
            (PrefixKind::ToolSpeed, _) => return None,
            (PrefixKind::PerfectChance, _) => Target::PerfectChance,
        };
        Some(Effect::Flat { target, amount })
    }
}

/// Total weight of the prefixes that can roll on `layer`.
pub fn total_weight(layer: Layer) -> u32 {
    data::PREFIXES
        .iter()
        .filter(|p| p.effect_for(1, layer).is_some())
        .map(|p| p.weight)
        .sum()
}

/// The prefix at position `roll` on the weighted wheel for `layer`. `roll` must be below `total_weight(layer)`.
pub fn pick_prefix(layer: Layer, roll: u32) -> Option<&'static Prefix> {
    let mut left = roll;
    for prefix in data::PREFIXES
        .iter()
        .filter(|p| p.effect_for(1, layer).is_some())
    {
        if left < prefix.weight {
            return Some(prefix);
        }
        left -= prefix.weight;
    }
    None
}

/// Why a reforge was refused. A refused reforge takes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReforgeError {
    UnknownItem,
    /// No prefix can roll on this layer, or the roll was out of range.
    NoPrefix,
    /// The cost is not in the bag.
    Cost(InvError),
}

/// Reforges `gear` with a given roll: picks the prefix first, then pays the cost. Picking first means a bad roll costs nothing.
pub fn reforge_with_roll(
    gear: &mut Gear,
    inventory: &mut Inventory,
    roll: u32,
) -> Result<&'static str, ReforgeError> {
    let def = gear.def().ok_or(ReforgeError::UnknownItem)?;
    // A break tool has no reforge yet: its prefixes would act on press tools and charms only.
    if matches!(def.layer, Layer::Break(_)) {
        return Err(ReforgeError::NoPrefix);
    }
    let prefix = pick_prefix(def.layer, roll).ok_or(ReforgeError::NoPrefix)?;
    inventory
        .take_all(def.reforge_cost)
        .map_err(ReforgeError::Cost)?;
    gear.prefix = Some(prefix.key);
    Ok(prefix.key)
}

/// Reforges `gear` with a random roll from `rng`.
pub fn reforge(
    gear: &mut Gear,
    inventory: &mut Inventory,
    rng: &mut Rng,
) -> Result<&'static str, ReforgeError> {
    let def = gear.def().ok_or(ReforgeError::UnknownItem)?;
    let total = total_weight(def.layer);
    if total == 0 {
        return Err(ReforgeError::NoPrefix);
    }
    let roll = rng.below(total);
    reforge_with_roll(gear, inventory, roll)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::action::Action;
    use crate::gameplay::item::{Gear, Trinket};

    fn bag_with_reforge_materials() -> Inventory {
        let mut bag = Inventory::new(4);
        bag.add_material("orvale:gem_dust", 1).unwrap();
        bag.add_material("orvale:oak_log", 3).unwrap();
        bag
    }

    #[test]
    fn swift_and_keen_split_the_tool_wheel() {
        let tool = Layer::Tool(Action::Chop);
        assert_eq!(total_weight(tool), 26);
        assert_eq!(pick_prefix(tool, 0).map(|p| p.key), Some("orvale:swift"));
        assert_eq!(pick_prefix(tool, 13).map(|p| p.key), Some("orvale:swift"));
        assert_eq!(pick_prefix(tool, 14).map(|p| p.key), Some("orvale:keen"));
        assert_eq!(pick_prefix(tool, 26), None);
    }

    #[test]
    fn tool_speed_does_not_roll_on_armour() {
        let cloak = Layer::Accessory(Trinket::Cloak);
        assert_eq!(total_weight(cloak), 12, "only Keen can roll on armour");
        assert_eq!(pick_prefix(cloak, 0).map(|p| p.key), Some("orvale:keen"));
    }

    #[test]
    fn tier_two_sits_halfway() {
        let swift = data::prefix("orvale:swift").unwrap();
        assert!((swift.value(1) - 0.15).abs() < 1e-6);
        assert!((swift.value(2) - 0.225).abs() < 1e-6);
        assert!((swift.value(3) - 0.30).abs() < 1e-6);
    }

    #[test]
    fn reforge_pays_the_cost_and_sets_the_prefix() {
        let mut bag = bag_with_reforge_materials();
        let mut axe = Gear::new("orvale:oak_axe");
        let key = reforge_with_roll(&mut axe, &mut bag, 0).unwrap();
        assert_eq!(key, "orvale:swift");
        assert_eq!(axe.prefix, Some("orvale:swift"));
        assert_eq!(bag.count("orvale:gem_dust"), 0);
        assert_eq!(bag.count("orvale:oak_log"), 0);
    }

    #[test]
    fn short_reforge_changes_nothing() {
        let mut bag = Inventory::new(4);
        bag.add_material("orvale:oak_log", 3).unwrap();
        let mut axe = Gear::new("orvale:oak_axe");
        assert_eq!(
            reforge_with_roll(&mut axe, &mut bag, 0),
            Err(ReforgeError::Cost(InvError::NotEnough("orvale:gem_dust")))
        );
        assert_eq!(axe.prefix, None);
        assert_eq!(bag.count("orvale:oak_log"), 3);
    }

    #[test]
    fn rolls_land_on_prefixes_in_proportion_to_weight() {
        // Swift has weight 14 of 26 on the tool wheel, so about 54% of rolls should be Swift.
        let layer = Layer::Tool(Action::Chop);
        let total = total_weight(layer);
        let mut rng = Rng::new(1234);
        let trials = 20_000;
        let swift = (0..trials)
            .filter(|_| pick_prefix(layer, rng.below(total)).map(|p| p.key) == Some("orvale:swift"))
            .count();
        let share = swift as f64 / f64::from(trials);
        assert!((0.51..0.57).contains(&share), "Swift share was {share}");
    }

    #[test]
    fn random_reforge_replays_from_its_seed() {
        let mut first = Gear::new("orvale:oak_axe");
        let mut second = Gear::new("orvale:oak_axe");
        let mut bag_a = bag_with_reforge_materials();
        let mut bag_b = bag_with_reforge_materials();
        reforge(&mut first, &mut bag_a, &mut Rng::new(77)).unwrap();
        reforge(&mut second, &mut bag_b, &mut Rng::new(77)).unwrap();
        assert_eq!(first, second);
    }
}
