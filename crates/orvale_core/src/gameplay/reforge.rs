//! Prefixes and reforges. A reforge pays its cost and rerolls the item's one prefix, by weight.

use super::data;
use super::effect::{Effect, Target};
use super::inventory::{InvError, Inventory};
use super::item::{Gear, Layer};
use super::rng::Rng;
use crate::gameplay::action::Action;
use crate::stats::Stat;

/// The gear a prefix can be written for. A prefix lists the categories it rolls on. The four broad ones match
/// `Category::of`; the narrow ones pick out one tool family, so a pickaxe roll never offers a fishing bonus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    /// A sword: the fight tool.
    Weapon,
    /// Any press tool or break tool except the sword.
    Tool,
    Armour,
    Accessory,
    /// Pickaxes: the Mine press tool and the pick break tool.
    Mining,
    /// Shovels.
    Digging,
    /// Axes: the Chop press tool and the axe break tool.
    Chopping,
    /// Hoes and the Forage press tool.
    Farming,
    /// Rods: the Fish press tool.
    Fishing,
}

/// How rare a prefix is on the anvil wheel. A rarer grade comes up less often and carries more, or more specific,
/// stats. Independent of the item's own rarity, which still sets the size of each bonus (`Bonus::by_rarity`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Grade {
    /// Share of rolls for one prefix of this grade.
    pub const fn weight(self) -> u32 {
        match self {
            Grade::Common => 12,
            Grade::Uncommon => 9,
            Grade::Rare => 6,
            Grade::Epic => 3,
            Grade::Legendary => 1,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Grade::Common => "Common",
            Grade::Uncommon => "Uncommon",
            Grade::Rare => "Rare",
            Grade::Epic => "Epic",
            Grade::Legendary => "Legendary",
        }
    }

    /// The matching item rarity, for the tooltip colour.
    pub fn rarity(self) -> super::rarity::Rarity {
        use super::rarity::Rarity;
        match self {
            Grade::Common => Rarity::Common,
            Grade::Uncommon => Rarity::Uncommon,
            Grade::Rare => Rarity::Rare,
            Grade::Epic => Rarity::Epic,
            Grade::Legendary => Rarity::Legendary,
        }
    }
}

impl Category {
    /// The category of a layer. Every layer has one.
    pub fn of(layer: Layer) -> Category {
        match layer {
            Layer::Tool(Action::Fight) | Layer::Bow => Category::Weapon,
            Layer::Tool(_) | Layer::Break(_) => Category::Tool,
            Layer::Armour(_) => Category::Armour,
            Layer::Accessory(_) | Layer::Talisman | Layer::Companion | Layer::Book => {
                Category::Accessory
            }
        }
    }

    /// Whether gear of `layer` is in this category.
    pub fn fits(self, layer: Layer) -> bool {
        use terrane_core::registry::Tool;
        match self {
            Category::Weapon | Category::Tool | Category::Armour | Category::Accessory => {
                Category::of(layer) == self
            }
            Category::Mining => {
                matches!(layer, Layer::Tool(Action::Mine) | Layer::Break(Tool::Pick))
            }
            Category::Digging => matches!(layer, Layer::Break(Tool::Shovel)),
            Category::Chopping => {
                matches!(layer, Layer::Tool(Action::Chop) | Layer::Break(Tool::Axe))
            }
            Category::Farming => {
                matches!(layer, Layer::Tool(Action::Forage) | Layer::Break(Tool::Hoe))
            }
            Category::Fishing => matches!(layer, Layer::Tool(Action::Fish)),
        }
    }
}

/// One stat a prefix adds; a negative value is a trade-off. `by_rarity` is indexed by `Rarity as usize` (0 Common to 6 Divine), so a value for the
/// rarity a prefixed piece has: a tier 1 piece with a prefix is Uncommon (index 1). Index 0 is never read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bonus {
    pub stat: Stat,
    pub by_rarity: [f32; 7],
}

/// What a prefix does. Each kind applies to some layers only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PrefixKind {
    /// Faster presses for the tool's own action. Tools only.
    ToolSpeed,
    /// Chance that a Good press becomes Perfect. Any layer.
    PerfectChance,
    /// Adds stat bonuses on the listed categories, scaled by the piece's rarity. Shows as a reforge part on the
    /// piece's stat lines.
    Attribute {
        categories: &'static [Category],
        bonuses: &'static [Bonus],
    },
}

/// A reforge prefix, as data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefix {
    pub key: &'static str,
    pub name: &'static str,
    /// Relative share of rolls. Weight 14 comes up about twice as often as weight 7.
    pub weight: u32,
    /// How rare the prefix is; `weight` is `grade.weight()`.
    pub grade: Grade,
    /// Its use case in one line, shown under the stats.
    pub blurb: &'static str,
    pub kind: PrefixKind,
    /// Value at tier 1 and at tier 3, for `ToolSpeed` and `PerfectChance`. Tier 2 sits halfway between. Fractions:
    /// 0.15 is 15%. `Attribute` prefixes read `Bonus::by_rarity` instead and leave these at zero.
    pub tier1: f32,
    pub tier3: f32,
}

impl Prefix {
    /// The value at an item tier. Tiers outside 1 to 3 are clamped.
    pub fn value(&self, tier: u8) -> f32 {
        let t = f32::from(tier.clamp(1, 3));
        self.tier1 + (self.tier3 - self.tier1) * (t - 1.0) / 2.0
    }

    /// Whether this prefix can roll on an item of `layer`.
    pub fn applies_to(&self, layer: Layer) -> bool {
        match self.kind {
            PrefixKind::ToolSpeed => matches!(layer, Layer::Tool(_)),
            PrefixKind::PerfectChance => true,
            PrefixKind::Attribute { categories, .. } => categories.iter().any(|c| c.fits(layer)),
        }
    }

    /// The effect this prefix gives an item of `layer` at `tier`. `None` when the kind does not apply to the layer,
    /// or when the prefix is an attribute bonus (those are read by `stats::piece_parts`, not the pipeline).
    pub fn effect_for(&self, tier: u8, layer: Layer) -> Option<Effect> {
        let amount = self.value(tier);
        let target = match (self.kind, layer) {
            (PrefixKind::ToolSpeed, Layer::Tool(action)) => Target::Speed(action),
            (PrefixKind::ToolSpeed, _) => return None,
            (PrefixKind::PerfectChance, _) => Target::PerfectChance,
            (PrefixKind::Attribute { .. }, _) => return None,
        };
        Some(Effect::Flat { target, amount })
    }
}

/// Total weight of the prefixes that can roll on `layer`.
pub fn total_weight(layer: Layer) -> u32 {
    data::PREFIXES
        .iter()
        .filter(|p| p.applies_to(layer))
        .map(|p| p.weight)
        .sum()
}

/// The prefix at position `roll` on the weighted wheel for `layer`. `roll` must be below `total_weight(layer)`.
pub fn pick_prefix(layer: Layer, roll: u32) -> Option<&'static Prefix> {
    let mut left = roll;
    for prefix in data::PREFIXES.iter().filter(|p| p.applies_to(layer)) {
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
    fn swift_leads_the_tool_wheel_and_the_wheel_ends() {
        let tool = Layer::Tool(Action::Chop);
        let total = total_weight(tool);
        assert_eq!(pick_prefix(tool, 0).map(|p| p.key), Some("orvale:swift"));
        assert_eq!(pick_prefix(tool, 12).map(|p| p.key), Some("orvale:keen"));
        assert!(pick_prefix(tool, total - 1).is_some());
        assert_eq!(pick_prefix(tool, total), None);
    }

    #[test]
    fn tool_speed_does_not_roll_on_armour() {
        let cloak = Layer::Accessory(Trinket::Cloak);
        let total = total_weight(cloak);
        assert_eq!(pick_prefix(cloak, 0).map(|p| p.key), Some("orvale:keen"));
        assert!(
            (0..total).all(|roll| pick_prefix(cloak, roll).map(|p| p.key) != Some("orvale:swift"))
        );
    }

    #[test]
    fn every_family_has_many_prefixes_across_grades() {
        use terrane_core::registry::Tool;
        let families = [
            Layer::Tool(Action::Fight),
            Layer::Break(Tool::Pick),
            Layer::Break(Tool::Shovel),
            Layer::Break(Tool::Axe),
            Layer::Break(Tool::Hoe),
            Layer::Tool(Action::Fish),
            Layer::Armour(crate::gameplay::item::Armour::Helmet),
            Layer::Accessory(Trinket::Cloak),
        ];
        for layer in families {
            let rolls: Vec<_> = data::PREFIXES
                .iter()
                .filter(|p| p.applies_to(layer))
                .collect();
            assert!(
                rolls.len() >= 8,
                "{layer:?} has only {} prefixes",
                rolls.len()
            );
            for grade in [Grade::Common, Grade::Uncommon, Grade::Rare, Grade::Epic] {
                assert!(
                    rolls.iter().any(|p| p.grade == grade),
                    "{layer:?} has no {grade:?}"
                );
            }
        }
    }

    #[test]
    fn tool_prefixes_stay_on_their_tool() {
        use terrane_core::registry::Tool;
        let vein = data::prefix("orvale:veinseeker").unwrap();
        assert!(vein.applies_to(Layer::Break(Tool::Pick)));
        assert!(vein.applies_to(Layer::Tool(Action::Mine)));
        assert!(!vein.applies_to(Layer::Break(Tool::Axe)));
        assert!(!vein.applies_to(Layer::Tool(Action::Fish)));
        let tide = data::prefix("orvale:tidewise").unwrap();
        assert!(tide.applies_to(Layer::Tool(Action::Fish)));
        assert!(!tide.applies_to(Layer::Break(Tool::Pick)));
    }

    #[test]
    fn weight_follows_grade_and_every_prefix_has_a_use() {
        for prefix in data::PREFIXES {
            assert_eq!(prefix.weight, prefix.grade.weight(), "{}", prefix.key);
            assert!(!prefix.blurb.is_empty(), "{} has no use case", prefix.key);
        }
    }

    #[test]
    fn no_two_prefixes_share_a_bonus_set() {
        let mut seen: Vec<(Vec<String>, Vec<String>)> = Vec::new();
        for prefix in data::PREFIXES {
            if let PrefixKind::Attribute {
                categories,
                bonuses,
            } = prefix.kind
            {
                let mut c: Vec<String> = categories.iter().map(|c| format!("{c:?}")).collect();
                let mut b: Vec<String> = bonuses
                    .iter()
                    .map(|b| format!("{:?}{}", b.stat, b.by_rarity[1] > 0.0))
                    .collect();
                c.sort();
                b.sort();
                assert!(
                    !seen.contains(&(c.clone(), b.clone())),
                    "{} repeats another prefix",
                    prefix.key
                );
                seen.push((c, b));
            }
        }
    }

    #[test]
    fn trade_offs_only_on_uncommon_and_up() {
        for prefix in data::PREFIXES {
            if let PrefixKind::Attribute { bonuses, .. } = prefix.kind {
                let minus = bonuses.iter().any(|b| b.by_rarity[1] < 0.0);
                let plus = bonuses.iter().any(|b| b.by_rarity[1] > 0.0);
                assert!(plus, "{} gives nothing", prefix.key);
                if minus {
                    assert!(
                        prefix.grade > Grade::Common,
                        "{}: Common prefixes have no catch",
                        prefix.key
                    );
                }
            }
        }
    }

    #[test]
    fn attribute_prefixes_roll_only_on_their_categories() {
        let sword = Layer::Tool(Action::Fight);
        let helmet = Layer::Armour(crate::gameplay::item::Armour::Helmet);
        let ember = data::prefix("orvale:cinder").unwrap();
        assert!(ember.applies_to(sword));
        assert!(
            !ember.applies_to(Layer::Tool(Action::Chop)),
            "Ember is for weapons"
        );
        assert!(!ember.applies_to(helmet));
        let hearty = data::prefix("orvale:hearty").unwrap();
        assert!(hearty.applies_to(helmet));
        assert!(!hearty.applies_to(sword));
    }

    #[test]
    fn every_attribute_prefix_lists_a_category_and_a_bonus() {
        for prefix in data::PREFIXES {
            if let PrefixKind::Attribute {
                categories,
                bonuses,
            } = prefix.kind
            {
                assert!(!categories.is_empty(), "{} has no category", prefix.key);
                assert!(!bonuses.is_empty(), "{} has no bonus", prefix.key);
                for bonus in bonuses {
                    assert_eq!(
                        bonus.by_rarity[0], 0.0,
                        "{} sets Common, which is never read",
                        prefix.key
                    );
                    let sign = bonus.by_rarity[1].signum();
                    assert!(bonus.by_rarity[1..].iter().all(|v| v.signum() == sign));
                    assert!(
                        bonus.by_rarity[1..]
                            .windows(2)
                            .all(|w| w[0].abs() <= w[1].abs()),
                        "{} must not shrink as rarity rises",
                        prefix.key
                    );
                }
            }
        }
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
        let layer = Layer::Tool(Action::Chop);
        let total = total_weight(layer);
        let expected = f64::from(Grade::Common.weight()) / f64::from(total);
        let mut rng = Rng::new(1234);
        let trials = 20_000;
        let swift = (0..trials)
            .filter(|_| pick_prefix(layer, rng.below(total)).map(|p| p.key) == Some("orvale:swift"))
            .count();
        let share = swift as f64 / f64::from(trials);
        assert!(
            (share - expected).abs() < 0.01,
            "Swift share was {share}, expected about {expected}"
        );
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

    #[test]
    fn attribute_bonus_scales_with_the_piece_rarity() {
        // Forgeplate is tier 3; with a prefix it is Epic (index 3), so Hearty gives its Epic value, 15 Health.
        let mut helmet = Gear::new("orvale:forgeplate_helmet");
        helmet.prefix = Some("orvale:hearty");
        let health: Vec<f32> = crate::stats::piece_parts(&helmet)
            .iter()
            .filter(|p| p.stat == Stat::Health && p.source == crate::stats::Source::Reforge)
            .map(|p| p.value)
            .collect();
        assert_eq!(health, vec![15.0]);
        // Slate is tier 2: with a prefix it is Rare, so 10.
        let mut slate = Gear::new("orvale:slate_helmet");
        slate.prefix = Some("orvale:hearty");
        let rare: f32 = crate::stats::piece_parts(&slate)
            .iter()
            .filter(|p| p.stat == Stat::Health && p.source == crate::stats::Source::Reforge)
            .map(|p| p.value)
            .sum();
        assert_eq!(rare, 10.0);
    }
}
