//! Block menus that work on the player's own things: the crafting table, the anvil and the enchanting table.
//!
//! A station is a block a right-click opens a menu for (Dec 2026). The block table (`blocks::STATION_DEFS`) holds the
//! blocks; this file says which menu each one opens and holds the rules the anvil and the enchanting table run, so the
//! HUD only draws them. Pure logic: no graphics, no clock. Randomness comes only from a seeded `Rng`.
//!
//! - The crafting table opens the Hearthbook's Workbench page. It has no rules of its own: the Workbench is the
//!   `workbench` module's.
//! - The anvil reforges: it takes one piece of gear from the bag, pays the cost and rerolls the item's one prefix
//!   (`reforge`). Combining two pieces and renaming need gear that can carry a name and wear, which gear does not have
//!   yet; they are the anvil's next rows (`AnvilJob`).
//! - The enchanting table offers the enchantments that can go on a piece of gear. The offers come from `enchant_offers`
//!   and are applied by `enchant`, both empty hooks: the enchants thread fills them, and the menu already draws what
//!   they return (a title, lines of effect text and a cost), so nothing in the menu changes when they do.

use super::data;
use super::inventory::{Inventory, Stack};
use super::item::{Cost, Gear};
use super::reforge;
use super::rng::Rng;
use crate::blocks;
use terrane_core::block::BlockId;

/// The blocks that open a menu on a right-click, in the order of `blocks::STATION_DEFS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    CraftingTable,
    Anvil,
    EnchantingTable,
}

/// Every station.
pub const ALL: [Station; 3] = [
    Station::CraftingTable,
    Station::Anvil,
    Station::EnchantingTable,
];

impl Station {
    /// The block's name in the table.
    pub fn block_name(self) -> &'static str {
        match self {
            Station::CraftingTable => "crafting_table",
            Station::Anvil => "anvil",
            Station::EnchantingTable => "enchanting_table",
        }
    }

    /// The menu's title.
    pub fn title(self) -> &'static str {
        match self {
            Station::CraftingTable => "Crafting Table",
            Station::Anvil => "Anvil",
            Station::EnchantingTable => "Enchanting Table",
        }
    }

    /// One line under the title.
    pub fn blurb(self) -> &'static str {
        match self {
            Station::CraftingTable => "Craft on the Workbench's three by three grid.",
            Station::Anvil => "Reforge a piece of gear to reroll its prefix.",
            Station::EnchantingTable => "Set an enchantment on a piece of gear.",
        }
    }

    /// The station a block id is, if it is one.
    pub fn of_block(id: BlockId) -> Option<Station> {
        let name = blocks::def(id)?.name;
        // The anvil's second orientation (`anvil_z`) is the same station.
        let name = if name == "anvil_z" { "anvil" } else { name };
        ALL.into_iter().find(|s| s.block_name() == name)
    }

    /// Whether the menu is the Hearthbook's Workbench page rather than a face of its own.
    pub fn is_workbench(self) -> bool {
        self == Station::CraftingTable
    }
}

// ----------------------------------------------------------------------------------------------------------------
// The anvil.
// ----------------------------------------------------------------------------------------------------------------

/// What the anvil can do to a piece of gear. Combining and renaming are added here when gear can carry them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnvilJob {
    Reforge,
}

/// What the anvil charges for an item with no reforge cost of its own (armour, swords and break tools list none yet),
/// so that rerolling is never free.
pub const ANVIL_FEE: &[Cost] = &[("orvale:gem_dust", 1)];

/// The cost to reforge `gear` at the anvil: the item's own reforge cost, or `ANVIL_FEE` when it lists none.
pub fn reforge_cost(gear: &Gear) -> &'static [Cost] {
    match gear.def() {
        Some(def) if !def.reforge_cost.is_empty() => def.reforge_cost,
        _ => ANVIL_FEE,
    }
}

/// What a reforge of one bag slot would do, for the menu to show before the player commits.
#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    /// The piece of gear, as it is now.
    pub gear: Gear,
    /// The prefix it carries now (its display name), if any.
    pub prefix: Option<&'static str>,
    /// Each cost line with how many the bag holds: `(key, needed, held)`.
    pub cost: Vec<(&'static str, u32, u32)>,
    /// Whether the bag covers every line.
    pub can_pay: bool,
    /// Prefix names that can roll on this item, for the menu's list.
    pub rolls: Vec<&'static str>,
}

/// The bag slot's gear, if it holds some the anvil can work on.
pub fn gear_in(inventory: &Inventory, slot: usize) -> Option<&Gear> {
    match inventory.get(slot) {
        Some(Stack::Gear(g)) if g.def().is_some() => Some(g),
        _ => None,
    }
}

/// Every bag slot that holds gear the anvil can work on, in bag order.
pub fn gear_slots(inventory: &Inventory) -> Vec<usize> {
    (0..inventory.slots().len())
        .filter(|&i| gear_in(inventory, i).is_some())
        .collect()
}

/// What reforging the gear in bag slot `slot` would cost and roll. `None` when the slot holds no gear.
pub fn quote(inventory: &Inventory, slot: usize) -> Option<Quote> {
    let gear = gear_in(inventory, slot)?;
    let def = gear.def()?;
    let cost = reforge_cost(gear)
        .iter()
        .map(|&(key, n)| (key, n, inventory.count(key)))
        .collect::<Vec<_>>();
    let can_pay = cost.iter().all(|&(_, need, held)| held >= need);
    let rolls = data::PREFIXES
        .iter()
        .filter(|p| p.applies_to(def.layer))
        .map(|p| p.name)
        .collect();
    Some(Quote {
        gear: gear.clone(),
        prefix: gear.prefix.and_then(data::prefix).map(|p| p.name),
        cost,
        can_pay,
        rolls,
    })
}

/// Why the anvil refused a job. A refused job takes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnvilError {
    /// The slot holds no gear.
    NoGear,
    /// No prefix can roll on this item.
    NoPrefix,
    /// The bag does not hold the cost.
    Cost,
}

/// Reforges the gear in bag slot `slot` with a roll from `rng`, paying `reforge_cost`. Returns the new prefix's key.
pub fn reforge(
    inventory: &mut Inventory,
    slot: usize,
    rng: &mut Rng,
) -> Result<&'static str, AnvilError> {
    let total = {
        let gear = gear_in(inventory, slot).ok_or(AnvilError::NoGear)?;
        reforge::total_weight(gear.def().ok_or(AnvilError::NoGear)?.layer)
    };
    if total == 0 {
        return Err(AnvilError::NoPrefix);
    }
    reforge_with_roll(inventory, slot, rng.below(total))
}

/// `reforge` with a given roll, so a test can pick the prefix.
pub fn reforge_with_roll(
    inventory: &mut Inventory,
    slot: usize,
    roll: u32,
) -> Result<&'static str, AnvilError> {
    let mut gear = gear_in(inventory, slot).ok_or(AnvilError::NoGear)?.clone();
    let layer = gear.def().ok_or(AnvilError::NoGear)?.layer;
    let prefix = reforge::pick_prefix(layer, roll).ok_or(AnvilError::NoPrefix)?;
    let cost = reforge_cost(&gear);
    // The gear stays in its slot while the cost is taken from the rest of the bag. A failed payment changes nothing.
    inventory.take_all(cost).map_err(|_| AnvilError::Cost)?;
    gear.prefix = Some(prefix.key);
    inventory.set_slot(slot, Some(Stack::Gear(gear)));
    Ok(prefix.key)
}

// ----------------------------------------------------------------------------------------------------------------
// The enchanting table: the hook the enchants thread fills.
// ----------------------------------------------------------------------------------------------------------------

/// One enchantment row the table lists for a piece of gear: the shape the enchants rules return (`table_rows`).
#[derive(Clone, Debug, PartialEq)]
pub struct EnchantOffer {
    /// The enchantment's id, which `enchant` takes back.
    pub id: &'static str,
    /// Its name, as the menu shows it: "Sharpness".
    pub name: String,
    /// The effect text under the name.
    pub desc: String,
    /// The level it has on the item now (0 when it has none) and the highest level it can reach.
    pub level: u32,
    pub max_level: u32,
    /// The highest level the player's Enchanting level unlocks.
    pub unlocked_level: u32,
    /// Why the row is locked, when it is.
    pub locked: Option<String>,
}

/// Why an enchantment was refused. A refused enchant takes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnchantError {
    NoGear,
    /// The offer is not on the table for this item, or the level is not open.
    NotOffered,
    /// The bag does not hold the cost.
    Cost,
    /// The player does not have enough XP levels.
    Levels {
        needs: u32,
    },
}

/// The enchantments the table offers for `gear` at Enchanting level `skill_level`: every enchant that fits it
/// (`enchant::table_rows`).
pub fn enchant_offers(gear: &Gear, skill_level: u32) -> Vec<EnchantOffer> {
    let Some(layer) = gear.def().map(|d| d.layer) else {
        return Vec::new();
    };
    super::enchant::table_rows(gear, skill_level)
        .into_iter()
        .map(|r| EnchantOffer {
            id: r.def.key,
            name: r.def.name.to_string(),
            desc: r
                .def
                .text(r.offered.max(r.current + 1).min(r.def.max), layer),
            level: u32::from(r.current),
            max_level: u32::from(r.def.max),
            unlocked_level: u32::from(r.offered),
            locked: r.locked,
        })
        .collect()
}

/// The enchantments the table can bind to a book at Enchanting level `skill_level`: every enchant, whatever it fits,
/// since a book needs no piece of gear. `level` is 0 (a book has none yet).
pub fn book_offers(skill_level: u32) -> Vec<EnchantOffer> {
    super::enchant::ENCHANTS
        .iter()
        .map(|d| {
            let offered = d.table_max(skill_level);
            EnchantOffer {
                id: d.key,
                name: d.name.to_string(),
                desc: d.blurb.to_string(),
                level: 0,
                max_level: u32::from(d.max),
                unlocked_level: u32::from(offered),
                locked: (offered == 0).then(|| format!("Needs Enchanting {}", d.unlock)),
            }
        })
        .collect()
}

/// The item cost of binding `id` at `level` to a book: the table's cost and the pages (`book::bind_cost`).
pub fn book_cost(id: &str, level: u32) -> Vec<Cost> {
    super::enchant::def(id).map_or_else(Vec::new, |d| {
        super::book::bind_cost(d, level.min(255) as u8)
    })
}

/// Binds enchantment `id` at `level` to a new book in the bag: takes the items and the XP levels, trains Enchanting
/// (Wisdom included) and rolls the surge with `roll`. Nothing is taken on a refusal.
pub fn bind_book(
    profile: &mut super::profile::Profile,
    id: &str,
    level: u32,
    roll: u32,
) -> Result<super::book::Bound, EnchantError> {
    let wisdom = crate::stats::totals(profile).get(crate::stats::Stat::WisdomEnchanting);
    let level = u8::try_from(level).map_err(|_| EnchantError::NotOffered)?;
    let needs = enchant_levels(id, u32::from(level));
    super::book::can_bind(&profile.inventory, profile.enchanting.level(), id, level).map_err(
        |e| match e {
            super::book::BookError::Enchant(super::enchant::EnchantError::Cost(_)) => {
                EnchantError::Cost
            }
            _ => EnchantError::NotOffered,
        },
    )?;
    if profile.xp.level() < needs {
        return Err(EnchantError::Levels { needs });
    }
    let bound = super::book::bind(
        &mut profile.inventory,
        &mut profile.enchanting,
        wisdom,
        id,
        level,
        roll,
    )
    .map_err(|_| EnchantError::NotOffered)?;
    profile.xp.spend_levels(needs);
    Ok(bound)
}

/// The item cost of enchantment `id` at `level`: key and count, as for a recipe (lapis, gem dust from IV, and the
/// rest `enchant::cost` names). Empty for an unknown id.
pub fn enchant_cost(id: &str, level: u32) -> Vec<Cost> {
    super::enchant::def(id).map_or_else(Vec::new, |d| super::enchant::cost(d, level.min(255) as u8))
}

/// The XP levels enchantment `id` at `level` takes (`xp::enchant_levels`). 0 for an unknown id.
pub fn enchant_levels(id: &str, level: u32) -> u32 {
    super::enchant::def(id).map_or(0, |d| {
        super::xp::enchant_levels(d.kind, level.min(255) as u8)
    })
}

/// Sets enchantment `id` at `level` on the gear in bag slot `slot`: takes the items and the XP levels, trains
/// Enchanting, and rolls the surge with `roll` (below 100, from the caller's seeded `Rng`). Nothing is taken on a
/// refusal.
pub fn enchant(
    profile: &mut super::profile::Profile,
    slot: usize,
    id: &str,
    level: u32,
    roll: u32,
) -> Result<super::enchant::Applied, EnchantError> {
    let mut gear = gear_in(&profile.inventory, slot)
        .ok_or(EnchantError::NoGear)?
        .clone();
    // Enchanting Wisdom (worn gear, talismans, companions) raises the skill XP this enchant gives.
    let wisdom = crate::stats::totals(profile).get(crate::stats::Stat::WisdomEnchanting);
    let level = u8::try_from(level).map_err(|_| EnchantError::NotOffered)?;
    let needs = enchant_levels(id, u32::from(level));
    super::enchant::can_apply(
        &gear,
        &profile.inventory,
        profile.enchanting.level(),
        id,
        level,
    )
    .map_err(|e| match e {
        super::enchant::EnchantError::Cost(_) => EnchantError::Cost,
        _ => EnchantError::NotOffered,
    })?;
    if profile.xp.level() < needs {
        return Err(EnchantError::Levels { needs });
    }
    let applied = super::enchant::apply(
        &mut gear,
        &mut profile.inventory,
        &mut profile.enchanting,
        wisdom,
        id,
        level,
        roll,
    )
    .map_err(|_| EnchantError::NotOffered)?;
    profile.xp.spend_levels(needs);
    profile.inventory.set_slot(slot, Some(Stack::Gear(gear)));
    Ok(applied)
}

// ----------------------------------------------------------------------------------------------------------------
// The anvil's merge: a book onto gear (or a book onto a book), or two of the same piece into one.
// ----------------------------------------------------------------------------------------------------------------

/// What a merge on the anvil would do: the enchants raised, the items it takes and the XP levels it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct MergeQuote {
    pub merge: super::enchant::Combined,
    pub cost: Vec<Cost>,
    pub levels: u32,
    /// The second slot holds a book (it is used up either way; the label says "Apply" rather than "Combine").
    pub book: bool,
}

/// Why the anvil refused a merge. A refused merge takes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeError {
    NoGear,
    /// The two cannot merge: not the same item and the second is not a book, or nothing would change.
    Cannot,
    Cost,
    Levels {
        needs: u32,
    },
}

/// The XP levels a merge takes: one for each enchant level raised, at least one.
pub fn merge_levels(merge: &super::enchant::Combined) -> u32 {
    merge
        .raised
        .iter()
        .map(|e| u32::from(e.level))
        .sum::<u32>()
        .max(1)
}

/// Quotes merging the piece in `other` onto the piece in `target`. None when they cannot merge.
pub fn merge_quote(bag: &Inventory, target: usize, other: usize) -> Option<MergeQuote> {
    if target == other {
        return None;
    }
    let t = gear_in(bag, target)?;
    let o = gear_in(bag, other)?;
    let (merge, cost, book) = if super::book::is_book(o) {
        let (m, c) = super::book::preview(bag, target, other).ok()?;
        (m, c, true)
    } else {
        let m = super::enchant::combine_preview(t, o).ok()?;
        let c = super::enchant::combine_cost(&m);
        (m, c, false)
    };
    let levels = merge_levels(&merge);
    Some(MergeQuote {
        merge,
        cost,
        levels,
        book,
    })
}

/// Merges `other` onto `target`: takes the items and the XP levels and uses `other` up. Returns what changed and the
/// result's shimmer colour, for the burst.
pub fn merge(
    profile: &mut super::profile::Profile,
    target: usize,
    other: usize,
) -> Result<(super::enchant::Combined, [u8; 3]), MergeError> {
    if gear_in(&profile.inventory, target).is_none() || gear_in(&profile.inventory, other).is_none()
    {
        return Err(MergeError::NoGear);
    }
    let q = merge_quote(&profile.inventory, target, other).ok_or(MergeError::Cannot)?;
    if !profile.inventory.has_all(&q.cost) {
        return Err(MergeError::Cost);
    }
    if profile.xp.level() < q.levels {
        return Err(MergeError::Levels { needs: q.levels });
    }
    let done = if q.book {
        super::book::apply(&mut profile.inventory, target, other).map_err(|_| MergeError::Cannot)?
    } else {
        let mut piece = gear_in(&profile.inventory, target)
            .ok_or(MergeError::NoGear)?
            .clone();
        let sacrifice = gear_in(&profile.inventory, other)
            .ok_or(MergeError::NoGear)?
            .clone();
        profile
            .inventory
            .take_all(&q.cost)
            .map_err(|_| MergeError::Cost)?;
        let m = super::enchant::combine(&mut piece, &sacrifice).map_err(|_| MergeError::Cannot)?;
        let glint = super::enchant::glint(&piece).unwrap_or([110, 150, 255]);
        profile.inventory.set_slot(target, Some(Stack::Gear(piece)));
        profile.inventory.set_slot(other, None);
        (m, glint)
    };
    profile.xp.spend_levels(q.levels);
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bag_with(gear: &'static str, dust: u32, logs: u32) -> Inventory {
        let mut bag = Inventory::new(12);
        bag.add_gear(Gear::new(gear)).unwrap();
        if dust > 0 {
            bag.add_material("orvale:gem_dust", dust).unwrap();
        }
        if logs > 0 {
            bag.add_material("orvale:oak_log", logs).unwrap();
        }
        bag
    }

    #[test]
    fn the_blocks_open_their_stations() {
        for s in ALL {
            let id = blocks::REGISTRY
                .id_of(s.block_name())
                .expect("in the table");
            assert_eq!(Station::of_block(id), Some(s));
        }
        assert_eq!(
            Station::of_block(blocks::REGISTRY.id_of("stone").unwrap()),
            None
        );
        assert_eq!(Station::of_block(0), None);
    }

    #[test]
    fn only_the_crafting_table_is_the_workbench() {
        assert!(Station::CraftingTable.is_workbench());
        assert!(!Station::Anvil.is_workbench());
        assert!(!Station::EnchantingTable.is_workbench());
    }

    #[test]
    fn a_reforge_pays_the_cost_and_sets_the_prefix() {
        let mut bag = bag_with("orvale:oak_axe", 2, 5);
        let slot = gear_slots(&bag)[0];
        let q = quote(&bag, slot).unwrap();
        assert!(q.can_pay);
        assert!(!q.rolls.is_empty());
        let key = reforge_with_roll(&mut bag, slot, 0).unwrap();
        assert_eq!(key, "orvale:swift");
        // The oak axe costs 1 gem dust and 3 oak logs.
        assert_eq!(bag.count("orvale:gem_dust"), 1);
        assert_eq!(bag.count("orvale:oak_log"), 2);
        match bag.get(slot) {
            Some(Stack::Gear(g)) => assert_eq!(g.prefix, Some("orvale:swift")),
            other => panic!("gear moved: {other:?}"),
        }
    }

    #[test]
    fn a_short_bag_refuses_and_changes_nothing() {
        let mut bag = bag_with("orvale:oak_axe", 0, 3);
        let before = bag.clone();
        let slot = gear_slots(&bag)[0];
        assert!(!quote(&bag, slot).unwrap().can_pay);
        assert_eq!(reforge_with_roll(&mut bag, slot, 0), Err(AnvilError::Cost));
        assert_eq!(bag, before);
    }

    #[test]
    fn an_item_with_no_listed_cost_pays_the_anvil_fee() {
        let gear = Gear::new("orvale:wood_chestplate");
        assert!(gear.def().unwrap().reforge_cost.is_empty());
        assert_eq!(reforge_cost(&gear), ANVIL_FEE);
        let mut bag = bag_with("orvale:wood_chestplate", 1, 0);
        let slot = gear_slots(&bag)[0];
        reforge_with_roll(&mut bag, slot, 0).unwrap();
        assert_eq!(bag.count("orvale:gem_dust"), 0);
    }

    #[test]
    fn a_slot_without_gear_is_refused() {
        let mut bag = Inventory::new(4);
        bag.add_material("orvale:gem_dust", 1).unwrap();
        assert_eq!(reforge_with_roll(&mut bag, 0, 0), Err(AnvilError::NoGear));
        assert!(quote(&bag, 0).is_none());
        assert!(gear_slots(&bag).is_empty());
    }

    #[test]
    fn the_same_seed_rolls_the_same_prefix() {
        let roll = |seed| {
            let mut bag = bag_with("orvale:oak_axe", 1, 3);
            reforge(&mut bag, 0, &mut Rng::new(seed)).unwrap()
        };
        assert_eq!(roll(7), roll(7));
    }

    #[test]
    fn two_of_one_piece_merge_for_levels() {
        let mut p = super::super::profile::Profile::new();
        p.inventory = Inventory::new(12);
        let mut a = Gear::new("orvale:oak_axe");
        let e = super::super::enchant::ENCHANTS
            .iter()
            .find(|d| d.fits_layer(a.def().unwrap().layer) && d.max >= 2)
            .unwrap();
        super::super::enchant::force(&mut a, e.key, 1);
        let b = a.clone();
        p.inventory.add_gear(a).unwrap();
        p.inventory.add_gear(b).unwrap();
        let q = merge_quote(&p.inventory, 0, 1).expect("two equal levels raise one");
        assert_eq!(q.merge.raised[0].level, 2);
        assert!(!q.book);
        for &(k, n) in &q.cost {
            p.inventory.add_material(k, n).unwrap();
        }
        assert_eq!(
            merge(&mut p, 0, 1),
            Err(MergeError::Levels { needs: q.levels })
        );
        p.xp.total = super::super::xp::total_for(q.levels);
        merge(&mut p, 0, 1).unwrap();
        assert!(p.inventory.get(1).is_none());
        assert_eq!(
            super::super::enchant::level_on(gear_in(&p.inventory, 0).unwrap(), e.key),
            2
        );
        assert_eq!(p.xp.level(), 0);
    }

    #[test]
    fn the_table_takes_items_and_levels() {
        let mut p = super::super::profile::Profile::new();
        p.inventory = bag_with("orvale:oak_axe", 0, 0);
        p.enchanting.xp = crate::buttons::xp_for(40);
        let gear = gear_in(&p.inventory, 0).unwrap().clone();
        let offers = enchant_offers(&gear, p.enchanting.level());
        let open = offers
            .iter()
            .find(|o| o.locked.is_none())
            .expect("one opens at Enchanting 40");
        let id = open.id;
        let cost = enchant_cost(id, 1);
        assert!(!cost.is_empty());
        let needs = enchant_levels(id, 1);
        assert!(needs > 0);
        assert_eq!(enchant(&mut p, 0, id, 1, 99), Err(EnchantError::Cost));
        for &(k, n) in &cost {
            p.inventory.add_material(k, n).unwrap();
        }
        assert_eq!(
            enchant(&mut p, 0, id, 1, 99),
            Err(EnchantError::Levels { needs })
        );
        p.xp.total = super::super::xp::total_for(needs) + 3;
        let done = enchant(&mut p, 0, id, 1, 99).unwrap();
        assert_eq!(done.level, 1);
        assert_eq!(p.xp.progress().0, 0);
        assert!(cost.iter().all(|&(k, _)| p.inventory.count(k) == 0));
        assert_eq!(
            super::super::enchant::level_on(gear_in(&p.inventory, 0).unwrap(), id),
            1
        );
        assert_eq!(enchant(&mut p, 5, id, 1, 99), Err(EnchantError::NoGear));
        // The table trains the Enchanting skill by what it reports.
        assert!(done.xp > 0);
        assert_eq!(p.enchanting.xp, crate::buttons::xp_for(40) + done.xp);
    }

    #[test]
    fn the_table_binds_a_book_without_gear() {
        let mut p = crate::gameplay::profile::Profile::default();
        p.enchanting.xp = crate::buttons::xp_for(40);
        let offers = book_offers(p.enchanting.level());
        let open = offers
            .iter()
            .find(|o| o.locked.is_none())
            .expect("one opens at Enchanting 40");
        let id = open.id;
        let cost = book_cost(id, 1);
        assert!(!cost.is_empty());
        assert_eq!(bind_book(&mut p, id, 1, 99), Err(EnchantError::Cost));
        for &(k, n) in &cost {
            p.inventory.add_material(k, n).unwrap();
        }
        let needs = enchant_levels(id, 1);
        p.xp.total = super::super::xp::total_for(needs) + 3;
        let before = p.enchanting.xp;
        let bound = bind_book(&mut p, id, 1, 99).unwrap();
        assert!(bound.applied.xp > 0);
        assert_eq!(p.enchanting.xp, before + bound.applied.xp);
        assert!(cost.iter().all(|&(k, _)| p.inventory.count(k) == 0));
        assert!(gear_in(&p.inventory, bound.slot).is_some_and(super::super::book::is_book));
    }
}
