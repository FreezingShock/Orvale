//! The Hearthbook's Collections: every material the skill buttons and the world give, sorted into seven
//! categories. Each category is a grid of items; each item has a tier ladder, and each tier can grant recipes,
//! permanent stat boosts, or both (`Reward`). The rewards are data only: nothing applies them yet.
use super::{roman, Slot, COLLECTION_TIERS};
use crate::gameplay::data;
use crate::gameplay::profile::Profile;
use crate::gameplay::stat::Family;

/// One of the seven categories: the five button skills, General (items no one skill owns) and Special (rare
/// drops, guardians and one-offs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cat {
    Combat,
    Fishing,
    Foraging,
    Mining,
    Farming,
    General,
    Special,
}

impl Cat {
    /// The order on the Collections page: five on the top row, two centred below.
    pub const ALL: [Cat; 7] = [
        Cat::Combat,
        Cat::Fishing,
        Cat::Foraging,
        Cat::Mining,
        Cat::Farming,
        Cat::General,
        Cat::Special,
    ];

    /// The top row's size. The rest sit on the row below, centred.
    pub const TOP_ROW: usize = 5;

    /// The Recipe Book's categories: the five skills and General. Special and enchanting have no recipes.
    pub const RECIPES: [Cat; 6] = [
        Cat::Combat,
        Cat::Fishing,
        Cat::Foraging,
        Cat::Mining,
        Cat::Farming,
        Cat::General,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Cat::Combat => "combat",
            Cat::Fishing => "fishing",
            Cat::Foraging => "foraging",
            Cat::Mining => "mining",
            Cat::Farming => "farming",
            Cat::General => "general",
            Cat::Special => "special",
        }
    }

    pub fn from_key(k: &str) -> Option<Cat> {
        Cat::ALL.into_iter().find(|c| c.key() == k)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Cat::Combat => "Combat",
            Cat::Fishing => "Fishing",
            Cat::Foraging => "Foraging",
            Cat::Mining => "Mining",
            Cat::Farming => "Farming",
            Cat::General => "General",
            Cat::Special => "Special",
        }
    }

    /// The category's icon. The five skills reuse their skill icons; General and Special have their own.
    pub const fn sprite(self) -> &'static str {
        match self {
            Cat::Combat => "blade",
            Cat::Fishing => "rod",
            Cat::Foraging => "axe",
            Cat::Mining => "pick",
            Cat::Farming => "sickle",
            Cat::General => "dust",
            Cat::Special => "ember",
        }
    }

    pub const fn blurb(self) -> &'static str {
        match self {
            Cat::Combat => "What the blade brings back from the fights.",
            Cat::Fishing => "What the line pulls from the cove and the river.",
            Cat::Foraging => "Wood, sap and the meadow's gifts.",
            Cat::Mining => "Stone, ore and the riverbank's clay.",
            Cat::Farming => "The fields, the flocks and the hives.",
            Cat::General => "Materials that belong to no one skill.",
            Cat::Special => "Rare drops, guardians and one-off finds.",
        }
    }
}

/// What a collection tier grants. A tier can grant any number of these, so a tier can unlock recipes, give a
/// permanent stat boost, or both. Nothing applies these yet: the data is here for the reward pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reward {
    /// Unlocks a recipe, by its key (see `recipe::all`).
    Recipe(&'static str),
    /// A permanent boost, by stat key (e.g. "padding") or a named buff (e.g. "health"), with its amount.
    Stat { stat: &'static str, amount: u32 },
}

/// The rewards for each tier of one item's ladder, in tier order. Shorter than `COLLECTION_TIERS` means the
/// later tiers grant nothing yet.
pub type Ladder = &'static [&'static [Reward]];

/// One item in a category. `count` is what the player has gathered; `found` is `count > 0`.
struct Row {
    cat: Cat,
    sprite: &'static str,
    name: &'static str,
    family: &'static str,
    blurb: &'static str,
    count: u32,
    ladder: Ladder,
}

/// The rewards for one item's tiers. Empty until the reward pass fills them in.
const NO_LADDER: Ladder = &[];

/// Every collectable: the materials first, in table order, then the ones not found yet. Found items show their
/// real icon and count; unseen items show their icon greyed, so the player can see what is still to find.
fn rows(p: &Profile) -> Vec<Row> {
    let mut out: Vec<Row> = data::MATERIALS
        .iter()
        .map(|m| {
            let cat = match m.family {
                Family::Gems => Cat::General,
                _ => Cat::Foraging,
            };
            let sprite = match m.key {
                "orvale:oak_log" => "log",
                "orvale:sap" => "orvale:sap",
                "orvale:sapling" => "orvale:sapling",
                "orvale:gem_dust" => "dust",
                _ => super::family_sprite(m.family),
            };
            Row {
                cat,
                sprite,
                name: m.name,
                family: m.family.name(),
                blurb: "",
                count: p.collections.count(m.key),
                ladder: NO_LADDER,
            }
        })
        .collect();
    let undiscovered = [
        (
            Cat::Mining,
            "ore",
            "Iron Ore",
            "Iron",
            "Shallow ore in the first ring.",
        ),
        (
            Cat::Foraging,
            "comb",
            "Honeycomb",
            "Honey",
            "From the meadow patches past the clearing.",
        ),
        (
            Cat::Fishing,
            "pearl",
            "Pearl",
            "Pearl",
            "Fish the deep cove to find one.",
        ),
        (
            Cat::Mining,
            "clay",
            "Clay",
            "Clay",
            "Dig at the riverbank once the Kiln stands.",
        ),
        (
            Cat::Farming,
            "wool",
            "Wool",
            "Wool",
            "Shear the hill flocks.",
        ),
        (
            Cat::Special,
            "ember",
            "Ember",
            "Elements",
            "Dropped by the guardians of the far rings.",
        ),
    ];
    for (cat, sp, name, fam, how) in undiscovered {
        out.push(Row {
            cat,
            sprite: sp,
            name,
            family: fam,
            blurb: how,
            count: 0,
            ladder: NO_LADDER,
        });
    }
    out
}

/// The item's slot: its tier from the count, its ladder of tiers, and its family.
fn slot(r: &Row) -> Slot {
    let found = r.count > 0;
    let tier = COLLECTION_TIERS.iter().filter(|&&n| r.count >= n).count() as u32;
    let blurb = if r.blurb.is_empty() {
        format!("A {} material.", r.family)
    } else {
        r.blurb.to_string()
    };
    let mut s = Slot::new(
        r.sprite,
        r.name,
        if found {
            format!("Tier {}", roman(tier))
        } else {
            "Not found".to_string()
        },
        blurb,
    )
    .line("Collected", r.count.to_string())
    .line("Family", r.family)
    .pips(tier)
    .locked_if(!found)
    .lit(tier as usize == COLLECTION_TIERS.len());
    for (i, &need) in COLLECTION_TIERS.iter().enumerate() {
        let value = if r.count >= need {
            "Reached".to_string()
        } else {
            format!("{need} needed")
        };
        s = s.line(format!("Tier {}", roman(i as u32 + 1)), value);
        if let Some(rewards) = r.ladder.get(i) {
            if !rewards.is_empty() {
                s = s.line("Grants", reward_text(rewards));
            }
        }
    }
    s
}

/// A short line for a tier's rewards: recipe names as keys, stat boosts as "+amount stat".
fn reward_text(rewards: &[Reward]) -> String {
    rewards
        .iter()
        .map(|r| match r {
            Reward::Recipe(k) => format!("recipe {k}"),
            Reward::Stat { stat, amount } => format!("+{amount} {stat}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The items of one category, in order.
pub fn items(p: &Profile, cat: Cat) -> Vec<Slot> {
    rows(p).iter().filter(|r| r.cat == cat).map(slot).collect()
}

/// Found and total items in a category.
pub fn counts(p: &Profile, cat: Cat) -> (usize, usize) {
    let rs: Vec<Row> = rows(p).into_iter().filter(|r| r.cat == cat).collect();
    (rs.iter().filter(|r| r.count > 0).count(), rs.len())
}

/// Found and total items across every category.
pub fn totals(p: &Profile) -> (usize, usize) {
    let rs = rows(p);
    (rs.iter().filter(|r| r.count > 0).count(), rs.len())
}

/// The Collections page: one slot per category, found and total under each.
pub fn grid(p: &Profile) -> (Vec<(&'static str, String)>, Vec<Slot>) {
    let (found, total) = totals(p);
    let slots = Cat::ALL
        .into_iter()
        .map(|cat| {
            let (f, t) = counts(p, cat);
            // The counts live in the tooltip's lines, not as a label under the slot.
            Slot::new(cat.sprite(), cat.name(), "", cat.blurb())
                .line("Found", f.to_string())
                .line("Items", t.to_string())
                .lit(t > 0 && f == t)
                .opens_category(cat)
        })
        .collect();
    (
        vec![
            ("Found", format!("{found} / {total}")),
            ("Tiers", COLLECTION_TIERS.len().to_string()),
        ],
        slots,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_collectable_has_one_category_and_keys_are_unique() {
        let p = Profile::default();
        let rs = rows(&p);
        let total: usize = Cat::ALL.iter().map(|&c| counts(&p, c).1).sum();
        assert_eq!(total, rs.len(), "every item sits in exactly one category");
        let mut seen = HashSet::new();
        for r in &rs {
            assert!(seen.insert(r.name), "duplicate item {}", r.name);
        }
    }

    #[test]
    fn categories_round_trip_their_keys() {
        for c in Cat::ALL {
            assert_eq!(Cat::from_key(c.key()), Some(c));
        }
        assert_eq!(Cat::TOP_ROW + 2, Cat::ALL.len());
    }

    #[test]
    fn unseen_items_are_locked_and_found_items_are_not() {
        let p = Profile::default();
        let rs = rows(&p);
        for r in &rs {
            assert_eq!(slot(r).locked, r.count == 0);
        }
    }
}
