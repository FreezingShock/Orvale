//! The Hearthbook's Collections: every material the skill buttons and the world give, sorted into seven
//! categories. Each category is a grid of items; each item has a tier ladder, and each tier can grant recipes,
//! permanent stat boosts, or both (`Reward`). The rewards are data only: nothing applies them yet.
use super::{roman, Slot, SlotReward, COLLECTION_TIERS};
use crate::gameplay::profile::Profile;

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
    /// A Recipe Book category only: Collections' `ALL` leaves it out (Carpentry has no collection items yet).
    Carpentry,
}

impl Cat {
    /// The order on the Collections page: five on the top row, two centred below.
    pub const ALL: [Cat; 7] = [
        Cat::Combat,
        Cat::Mining,
        Cat::Foraging,
        Cat::Farming,
        Cat::Fishing,
        Cat::General,
        Cat::Special,
    ];

    /// The top row's size. The rest sit on the row below, centred.
    pub const TOP_ROW: usize = 5;

    /// The Recipe Book's categories: the five skills and General. Special and enchanting have no recipes.
    pub const RECIPES: [Cat; 7] = [
        Cat::Combat,
        Cat::Mining,
        Cat::Foraging,
        Cat::Farming,
        Cat::Fishing,
        Cat::Carpentry,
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
            Cat::Carpentry => "carpentry",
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
            Cat::Carpentry => "Carpentry",
        }
    }

    /// The category's icon: Nate's glyph for it (`glyphs::skill_glyph`), in the skill's chat colour.
    pub const fn sprite(self) -> &'static str {
        match self {
            Cat::Combat => "skill_combat",
            Cat::Fishing => "skill_fishing",
            Cat::Foraging => "skill_foraging",
            Cat::Mining => "skill_mining",
            Cat::Farming => "skill_farming",
            Cat::General => "skill_general",
            Cat::Special => "skill_special",
            Cat::Carpentry => "skill_carpentry",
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
            Cat::Carpentry => "Planks, slabs, fences and lanterns.",
        }
    }
}

use crate::gameplay::collection::{rewards_at, Reward, MINING_ITEMS, SKILL_ITEMS};

/// One material in a category. `count` is what the player has gathered; `found` is `count > 0`.
struct Row {
    cat: Cat,
    key: &'static str,
    name: &'static str,
    family: &'static str,
    blurb: &'static str,
    count: u32,
}

/// Every collectable, Mining first and then each other skill's materials. Each is a real item with its own icon, so
/// an unseen one shows its icon greyed and the player can see what is still to find.
fn rows(p: &Profile) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    out.extend(MINING_ITEMS.iter().map(|m| Row {
        cat: Cat::Mining,
        key: m.key,
        name: m.name,
        family: "Mineral",
        blurb: m.source,
        count: p.collections.count(m.key),
    }));
    out.extend(SKILL_ITEMS.iter().filter_map(|m| {
        Some(Row {
            cat: Cat::from_key(m.skill)?,
            key: m.key,
            name: m.name,
            family: "Material",
            blurb: m.source,
            count: p.collections.count(m.key),
        })
    }));
    out
}

/// The real item an icon draws for a collectable. Falls back to a block item's own name.
pub fn stack_of(key: &str) -> Option<crate::gameplay::inventory::Stack> {
    super::viewer::resolve(key).map(super::viewer::stack_of)
}

/// The milestone reached for `count` (0 to 5), and what the next one needs (None at the top).
fn milestone(key: &str, count: u32) -> (u32, Option<u32>) {
    crate::gameplay::collection::tier_of(key, count)
}

/// The item's slot: its milestone from the count, a progress bar to the next, and its family.
fn slot(r: &Row) -> Slot {
    let found = r.count > 0;
    let (reached, next) = milestone(r.key, r.count);
    let blurb = if r.blurb.is_empty() {
        format!("A {} material.", r.family)
    } else {
        r.blurb.to_string()
    };
    let mut s = Slot::new(
        "dust",
        r.name,
        if found {
            format!("Milestone {reached}")
        } else {
            "Not found".to_string()
        },
        blurb,
    )
    .line("Collected", r.count.to_string())
    .badge(reached)
    .locked_if(!found)
    .lit(next.is_none())
    .opens_material(r.key);
    s = match next {
        Some(need) => s.progress(
            format!("MILESTONE {}", reached + 1),
            r.count as u64,
            need as u64,
        ),
        None => s.progress("MAXED", r.count as u64, r.count as u64),
    };
    if let Some(st) = stack_of(r.key) {
        s = s.item(st);
    }
    s.ghost()
}

/// The stat a reward key stands for, so its row shows that stat's icon and colour.
pub(super) fn stat_for(key: &str) -> crate::stats::Stat {
    use crate::stats::Stat;
    match key {
        "health" => Stat::Health,
        "intelligence" => Stat::Intelligence,
        "mining_speed" => Stat::MiningSpeed,
        "breaking_power" => Stat::BreakingPower,
        "mining_fortune" | "mining_fortune" => Stat::MiningFortune,
        "chop_power" => Stat::ChopPower,
        "foraging_fortune" => Stat::ForagingFortune,
        "farming_fortune" | "farming_fortune" | "farming_fortune" => Stat::FarmingFortune,
        "fishing_speed" => Stat::FishingSpeed,
        _ => Stat::XpGain,
    }
}

/// A number with thousands commas (5,000).
fn comma(n: u32) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A milestone's reward rows: stat boosts, then recipes, then Hearth XP.
fn reward_rows(rewards: &[Reward], hearth_xp: u32) -> Vec<SlotReward> {
    let mut out: Vec<SlotReward> = rewards
        .iter()
        .map(|r| match r {
            Reward::Recipe(k) => SlotReward::Recipe(
                crate::gameplay::recipe::by_key(k).map_or(k.to_string(), |r| r.name.to_string()),
            ),
            Reward::Stat { stat, amount } => SlotReward::Stat {
                stat: stat_for(stat),
                name: stat_name(stat),
                amount: *amount,
            },
            Reward::FarmingXp(n) => SlotReward::Line(format!("&6+{} Farming XP", comma(*n))),
        })
        .collect();
    // Hearth XP joins before the sort so it lands right under the attributes, ahead of the recipes (Nate, 18 Dec).
    out.push(SlotReward::HearthXpRow(hearth_xp));
    out.sort_by_key(|r| match r {
        SlotReward::Stat { .. } | SlotReward::StatGain { .. } | SlotReward::StatStep { .. } => 0,
        SlotReward::HearthXp(_) | SlotReward::HearthXpRow(_) | SlotReward::HearthXpStep { .. } => 1,
        SlotReward::Recipe(_) => 2,
        SlotReward::Head(_) | SlotReward::HeadCentre(_) => 3,
        // Farming XP is the one line here: it reads with the attributes.
        SlotReward::Line(_) => 0,
    });
    out
}

/// A stat key as a player reads it: `mining_speed` is "Mining Speed".
pub(super) fn stat_name(key: &str) -> String {
    key.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A Collections material's own key from a short name: `coal` or `orvale:coal` is `orvale:coal`, `cobble` is `cobble`.
pub fn find(name: &str) -> Option<&'static str> {
    let long = format!("orvale:{name}");
    rows(&Profile::default())
        .iter()
        .find(|r| r.key == name || r.key == long)
        .map(|r| r.key)
}

/// The category a material belongs to.
pub fn cat_of(key: &str) -> Option<Cat> {
    rows(&Profile::default())
        .iter()
        .find(|r| r.key == key)
        .map(|r| r.cat)
}

/// One material's page: a slot for each of its five milestones, with what each grants.
pub fn material(p: &Profile, key: &str) -> Option<super::PageView> {
    let r = rows(p).into_iter().find(|r| r.key == key)?;
    let (reached, _) = milestone(r.key, r.count);
    let stack = stack_of(r.key);
    let slots = crate::gameplay::collection::tiers_for(r.key)
        .iter()
        .enumerate()
        .map(|(i, &need)| {
            let done = r.count >= need;
            let rows = reward_rows(
                &rewards_at(r.key, i),
                crate::gameplay::collection::hearth_xp_for(r.key),
            );
            let mut s = Slot::new(
                "dust",
                format!("{} {}", r.name, roman(i as u32 + 1)),
                String::new(),
                format!("Gather {need} {}.", r.name),
            )
            .progress("", r.count.min(need) as u64, need as u64)
            .badge(i as u32 + 1)
            .locked_if(!done)
            .lit(done && i + 1 == reached as usize);
            s.rewards = rows;
            // A click opens the milestone's rewards page (`hub::rewards`).
            s.opens_milestone = Some((r.key, i as u8));
            // Status colours (chat palette): reached green, the one being worked on yellow, the rest red.
            s.status = Some(match (done, i as u32 == reached) {
                (true, _) => crate::chat_palette::Chat::Green.rgb(),
                (_, true) => crate::chat_palette::Chat::Yellow.rgb(),
                _ => crate::chat_palette::Chat::Red.rgb(),
            });
            s = s.hint("Click to view!").ghost();
            if let Some(st) = stack.clone() {
                s = s.item(st);
            }
            s
        })
        .collect();
    Some(super::PageView {
        chips: vec![
            ("Collected", r.count.to_string()),
            (
                "Milestone",
                format!(
                    "{} / {}",
                    roman(reached),
                    roman(crate::gameplay::collection::tiers_for(r.key).len() as u32)
                ),
            ),
        ],
        slots,
        note: None,
    })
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
            ("Milestones", COLLECTION_TIERS.len().to_string()),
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
    fn mining_shows_every_item_and_a_claimed_tier_lights_the_pips() {
        let mut p = Profile::default();
        assert_eq!(counts(&p, Cat::Mining).1, 22);
        assert_eq!(items(&p, Cat::Mining).len(), 22);
        p.collections.record("orvale:coal", 60);
        let coal = items(&p, Cat::Mining)
            .into_iter()
            .find(|s| s.name == "Coal")
            .expect("coal is in Mining");
        assert!(!coal.locked);
        assert_eq!(counts(&p, Cat::Mining).0, 1);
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

    #[test]
    fn every_material_is_a_real_item_with_five_milestones() {
        let p = Profile::default();
        for r in rows(&p) {
            assert!(stack_of(r.key).is_some(), "{} has no real item", r.key);
            let page = material(&p, r.key).expect("page");
            assert_eq!(
                page.slots.len(),
                crate::gameplay::collection::tiers_for(r.key).len()
            );
            let has =
                |i: usize, f: &dyn Fn(&SlotReward) -> bool| page.slots[i].rewards.iter().any(f);
            assert!(has(0, &|r| matches!(
                r,
                SlotReward::Stat {
                    stat: crate::stats::Stat::Health,
                    amount: 5,
                    ..
                }
            )));
            assert!(has(2, &|r| matches!(
                r,
                SlotReward::Stat {
                    stat: crate::stats::Stat::Intelligence,
                    amount: 1,
                    ..
                }
            )));
            let xp = crate::gameplay::collection::hearth_xp_for(r.key);
            assert!(has(
                4,
                &|r| matches!(r, SlotReward::HearthXpRow(n) if *n == xp)
            ));
            assert!(slot(&r).progress.is_some());
        }
    }
}
