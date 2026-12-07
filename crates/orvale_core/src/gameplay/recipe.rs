//! Recipes: what the bag's materials and blocks make. The Pack's 2 by 2 grid, the crafting window and the
//! Hearthbook's Recipe Book all read the same list, so a recipe that works in one works in all three.
//!
//! A recipe takes ingredients out of the bag and makes either one piece of gear or a stack of items (a block
//! or a material). Gear recipes are the `recipe` of each `ItemDef` in `data::ITEMS`; item recipes are
//! `data::BLOCK_RECIPES`. Adding a gear item with a non-empty `recipe` adds its recipe with no other change.
//!
//! Pure logic: no graphics. Every craft is all or nothing: a short recipe, or a full bag, leaves the bag as it was.

use super::data;
use super::inventory::{InvError, Inventory, Stack};
use super::item::{self, Cost, Gear};
use crate::blocks;
use terrane_core::block::AIR;

/// What a recipe makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Makes {
    /// One piece of gear, by item key.
    Gear(&'static str),
    /// `count` of a block or material, by key. Blocks are placed from the bag; materials are not.
    Items { key: &'static str, count: u32 },
}

/// One recipe. `key` is unique across all recipes: a gear item's key, or a item recipe's own key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub key: &'static str,
    pub name: &'static str,
    pub makes: Makes,
    pub ingredients: &'static [Cost],
}

impl Recipe {
    /// The bag stack this recipe makes, for the output slot and the tooltip.
    pub fn output(&self) -> Stack {
        match self.makes {
            Makes::Gear(key) => Stack::Gear(Gear::new(key)),
            Makes::Items { key, count } => Stack::Material { key, count },
        }
    }

    /// True when the bag holds every ingredient in full.
    pub fn ready(&self, bag: &Inventory) -> bool {
        bag.has_all(self.ingredients)
    }
}

/// Every recipe: the gear recipes first, in item order, then the item recipes.
pub fn all() -> Vec<Recipe> {
    let gear = data::ITEMS
        .iter()
        .filter(|item| !item.recipe.is_empty())
        .map(|item| Recipe {
            key: item.key,
            name: item.name,
            makes: Makes::Gear(item.key),
            ingredients: item.recipe,
        });
    gear.chain(data::BLOCK_RECIPES.iter().copied()).collect()
}

/// The recipes that make gear: the Workbench's list.
pub fn gear() -> Vec<Recipe> {
    all()
        .into_iter()
        .filter(|r| matches!(r.makes, Makes::Gear(_)))
        .collect()
}

/// The recipes whose name, or one of whose ingredients' names, contains `query` (any case). An empty query lists
/// them all.
pub fn matching(query: &str) -> Vec<Recipe> {
    let q = query.trim().to_lowercase();
    all()
        .into_iter()
        .filter(|r| {
            q.is_empty()
                || r.name.to_lowercase().contains(&q)
                || r.ingredients.iter().any(|(key, _)| {
                    key.contains(q.as_str()) || kind_name(key).to_lowercase().contains(&q)
                })
        })
        .collect()
}

/// The recipe the 2 by 2 grid makes. The cells hold the materials as counts: each cell is a kind and how many of it,
/// and a kind in two cells adds up. The totals must match the recipe's counts exactly, so a grid with 3 logs and 1 sap
/// makes nothing: the Oak Axe needs 8 logs and 2 sap. The bag must also hold each count. `None` when nothing matches.
pub fn from_grid(cells: &[(&str, u32)], bag: &Inventory) -> Option<Recipe> {
    let mut totals: Vec<(&str, u32)> = Vec::new();
    for &(key, n) in cells {
        if n == 0 {
            continue;
        }
        match totals.iter_mut().find(|(k, _)| *k == key) {
            Some(total) => total.1 += n,
            None => totals.push((key, n)),
        }
    }
    if totals.is_empty() {
        return None;
    }
    totals.sort_unstable();
    all().into_iter().find(|r| {
        let mut want: Vec<(&str, u32)> = r.ingredients.to_vec();
        want.sort_unstable();
        want == totals && r.ready(bag)
    })
}

/// Crafts `recipe` from the bag. The ingredients are taken and the result is put in a free slot, all or nothing:
/// a result that does not fit leaves the ingredients in the bag.
pub fn craft(recipe: &Recipe, inventory: &mut Inventory) -> Result<(), InvError> {
    match recipe.makes {
        Makes::Gear(key) => item::craft(key, inventory).map(|_| ()),
        Makes::Items { key, count } => {
            let mut trial = inventory.clone();
            trial.take_all(recipe.ingredients)?;
            trial.add_material(key, count)?;
            *inventory = trial;
            Ok(())
        }
    }
}

/// A key's name for a player, in Title Case: a material's name as its table gives it, a block's key with each word
/// capitalised (`chiselled_stone` is "Chiselled Stone"), or the key itself when neither knows it. A block whose key
/// is not its display name is in `BLOCK_NAMES`; the key (the save's id) never changes.
pub fn kind_name(key: &str) -> String {
    if let Some(m) = data::material(key) {
        return m.name.to_string();
    }
    if let Some(id) = blocks::REGISTRY.id_of(key) {
        if id != AIR {
            return block_name(key);
        }
    }
    key.to_string()
}

/// Blocks whose player-facing name is not their key in Title Case. Only the display changes: the key is still the
/// save's id, so an old save with a `grass_tuft` still loads.
const BLOCK_NAMES: &[(&str, &str)] = &[("grass_tuft", "Grass")];

/// A block's display name: its entry in `BLOCK_NAMES`, else its key with each word in Title Case.
fn block_name(key: &str) -> String {
    if let Some((_, name)) = BLOCK_NAMES.iter().find(|(k, _)| *k == key) {
        return name.to_string();
    }
    key.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::{item_block, DEFAULT_SLOTS};
    use std::collections::HashSet;

    fn bag_with(items: &[(&'static str, u32)]) -> Inventory {
        let mut bag = Inventory::new(DEFAULT_SLOTS);
        for &(key, n) in items {
            bag.add_material(key, n).unwrap();
        }
        bag
    }

    fn recipe(key: &str) -> Recipe {
        all().into_iter().find(|r| r.key == key).unwrap()
    }

    #[test]
    fn recipe_keys_are_unique() {
        let recipes = all();
        let keys: HashSet<&str> = recipes.iter().map(|r| r.key).collect();
        assert_eq!(keys.len(), recipes.len());
    }

    #[test]
    fn every_ingredient_is_a_material_or_a_placeable_block() {
        for r in all() {
            assert!(!r.ingredients.is_empty(), "{} has no ingredients", r.key);
            for &(key, n) in r.ingredients {
                assert!(n > 0, "{} asks for none of {key}", r.key);
                assert!(
                    data::material(key).is_some() || item_block(key).is_some(),
                    "{} uses {key}, which is neither a material nor a block",
                    r.key
                );
            }
        }
    }

    #[test]
    fn every_item_recipe_makes_a_real_item() {
        for r in data::BLOCK_RECIPES {
            let Makes::Items { key, count } = r.makes else {
                panic!("{} is in BLOCK_RECIPES but makes gear", r.key);
            };
            assert!(count > 0, "{} makes none", r.key);
            assert!(
                data::material(key).is_some() || item_block(key).is_some(),
                "{} makes {key}, which is neither a material nor a block",
                r.key
            );
        }
    }

    #[test]
    fn the_gear_recipes_are_the_items_with_a_recipe() {
        let gear_items = data::ITEMS.iter().filter(|i| !i.recipe.is_empty()).count();
        assert_eq!(gear().len(), gear_items);
        assert_eq!(
            recipe("orvale:oak_axe").makes,
            Makes::Gear("orvale:oak_axe")
        );
        assert_eq!(
            recipe("orvale:oak_axe").ingredients,
            data::item("orvale:oak_axe").unwrap().recipe
        );
    }

    #[test]
    fn a_log_makes_planks() {
        let mut bag = bag_with(&[("orvale:oak_log", 1)]);
        craft(&recipe("plank"), &mut bag).unwrap();
        assert_eq!(bag.count("orvale:oak_log"), 0);
        assert_eq!(bag.count("plank"), 4);
    }

    #[test]
    fn two_planks_make_sticks_and_the_grid_finds_them() {
        let bag = bag_with(&[("plank", 2)]);
        let made = from_grid(&[("plank", 2)], &bag).unwrap();
        assert_eq!(made.key, "orvale:stick");
        assert_eq!(
            made.output(),
            Stack::Material {
                key: "orvale:stick",
                count: 4
            }
        );
    }

    #[test]
    fn the_grid_makes_the_axe_from_its_real_counts_in_any_order() {
        let bag = bag_with(&[("orvale:oak_log", 8), ("orvale:sap", 2)]);
        // 8 logs and 2 sap, split over cells in any order and with a kind in two cells.
        let made = from_grid(
            &[
                ("orvale:sap", 2),
                ("orvale:oak_log", 5),
                ("orvale:oak_log", 3),
            ],
            &bag,
        )
        .unwrap();
        assert_eq!(made.key, "orvale:oak_axe");
        assert_eq!(made.output(), Stack::Gear(Gear::new("orvale:oak_axe")));
    }

    #[test]
    fn the_grid_needs_the_real_counts_not_just_the_kinds() {
        // The Oak Axe needs 8 logs and 2 sap: 3 logs and 1 sap in the grid makes nothing, even with a full bag.
        let bag = bag_with(&[("orvale:oak_log", 64), ("orvale:sap", 9)]);
        assert!(from_grid(&[("orvale:oak_log", 3), ("orvale:sap", 1)], &bag).is_none());
        assert!(from_grid(&[("orvale:oak_log", 8), ("orvale:sap", 1)], &bag).is_none());
        assert!(from_grid(&[("orvale:oak_log", 8), ("orvale:sap", 3)], &bag).is_none());
        assert!(from_grid(&[("orvale:oak_log", 8), ("orvale:sap", 2)], &bag).is_some());
    }

    #[test]
    fn the_grid_needs_the_whole_recipe_in_the_bag() {
        let short = bag_with(&[("orvale:oak_log", 1), ("orvale:sap", 2)]);
        assert!(from_grid(&[("orvale:oak_log", 8), ("orvale:sap", 2)], &short).is_none());
        assert!(from_grid(&[], &short).is_none());
        // One log alone is the plank recipe, and the bag holds enough for it.
        let bag = bag_with(&[("orvale:oak_log", 8), ("orvale:sap", 2)]);
        assert_eq!(
            from_grid(&[("orvale:oak_log", 1)], &bag).unwrap().key,
            "plank"
        );
        // A kind the recipe does not name makes nothing.
        assert!(from_grid(
            &[
                ("orvale:oak_log", 8),
                ("orvale:sap", 2),
                ("orvale:gem_dust", 1)
            ],
            &bag
        )
        .is_none());
        // A zero count is an empty cell.
        assert!(from_grid(&[("orvale:oak_log", 0)], &bag).is_none());
    }

    #[test]
    fn a_craft_needs_room_for_its_result() {
        // One slot holds the logs. Taking them frees the slot for the planks, so the craft fits.
        let mut bag = Inventory::new(1);
        bag.add_material("orvale:oak_log", 1).unwrap();
        assert_eq!(craft(&recipe("plank"), &mut bag), Ok(()));
        assert_eq!(bag.count("plank"), 4);

        // Two logs leave one in the slot, so there is no room for the planks: nothing changes.
        let mut full = Inventory::new(1);
        full.add_material("orvale:oak_log", 2).unwrap();
        assert_eq!(craft(&recipe("plank"), &mut full), Err(InvError::Full));
        assert_eq!(full.count("orvale:oak_log"), 2);
        assert_eq!(full.count("plank"), 0);
    }

    #[test]
    fn a_short_item_recipe_takes_nothing() {
        let mut bag = bag_with(&[("plank", 1)]);
        assert_eq!(
            craft(&recipe("orvale:stick"), &mut bag),
            Err(InvError::NotEnough("plank"))
        );
        assert_eq!(bag.count("plank"), 1);
    }

    #[test]
    fn matching_finds_by_name_and_by_ingredient() {
        assert_eq!(matching("").len(), all().len());
        assert!(matching("plank").iter().any(|r| r.key == "orvale:stick"));
        assert!(matching("Stone").iter().any(|r| r.key == "chiselled_stone"));
        assert!(matching("no such thing").is_empty());
    }

    #[test]
    fn kind_names_read_for_a_player() {
        assert_eq!(kind_name("orvale:oak_log"), "Oak Log");
        assert_eq!(kind_name("chiselled_stone"), "Chiselled Stone");
        assert_eq!(kind_name("grass_tuft"), "Grass");
        assert_eq!(kind_name("air"), "air");
    }

    /// Every name a player can see for an item, material, recipe output or block is Title Case: each word starts with
    /// a capital (so "Oak Log", not "oak log").
    #[test]
    fn every_item_name_is_title_case() {
        fn title_case(name: &str) -> bool {
            !name.is_empty()
                && name
                    .split(' ')
                    .all(|w| w.chars().next().is_some_and(|f| f.is_uppercase()))
        }
        let mut names: Vec<String> = data::MATERIALS.iter().map(|m| m.name.to_string()).collect();
        names.extend(data::ITEMS.iter().map(|i| i.name.to_string()));
        names.extend(data::BLOCK_RECIPES.iter().map(|r| r.name.to_string()));
        for (id, def) in blocks::DEFS.iter().enumerate().skip(1) {
            // Flowing water is a level of the water, not an item a player holds, so it has no name to show.
            if terrane_core::block::flow_amount(id as u8).is_some() {
                continue;
            }
            names.push(kind_name(def.name));
        }
        for name in &names {
            assert!(title_case(name), "{name:?} is not Title Case");
        }
    }

    /// No name a player can read says "Tuft": the block's save key is `grass_tuft`, but its display name is "Grass".
    /// Every item, material, recipe output and block is checked, so a new name that leaks the key fails here.
    #[test]
    fn no_display_name_says_tuft() {
        let mut names: Vec<String> = data::MATERIALS.iter().map(|m| m.name.to_string()).collect();
        names.extend(data::ITEMS.iter().map(|i| i.name.to_string()));
        names.extend(data::BLOCK_RECIPES.iter().map(|r| r.name.to_string()));
        names.extend(blocks::DEFS.iter().skip(1).map(|d| kind_name(d.name)));
        for name in &names {
            assert!(
                !name.to_lowercase().contains("tuft"),
                "{name:?} shows the key"
            );
        }
        assert_eq!(kind_name("grass_tuft"), "Grass");
    }
}
