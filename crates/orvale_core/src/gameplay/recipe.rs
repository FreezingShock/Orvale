//! Recipes: what the bag's materials and blocks make. The Pack's 2 by 2 grid, the crafting window and the
//! Hearthbook's Recipe Book all read the same list, so a recipe that works in one works in all three.
//!
//! A recipe takes ingredients out of the bag and makes either one piece of gear or a stack of items (a block
//! or a material). Gear recipes are the `recipe` of each `ItemDef` in `data::ITEMS`; item recipes are
//! `data::BLOCK_RECIPES`. Adding a gear item with a non-empty `recipe` adds its recipe with no other change.
//!
//! Pure logic: no graphics. Every craft is all or nothing: a short recipe, or a full bag, leaves the bag as it was.

use super::data;
use super::inventory::{kinds_of, InvError, Inventory, Stack, ANY_LOG, LOG_KINDS};
use super::item::{Cost, Gear};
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

/// Whether a recipe ingredient `ingredient` takes the bag or grid kind `held`: the same key, or `ANY_LOG` and any log.
pub fn accepts(ingredient: &str, held: &str) -> bool {
    ingredient == held || (ingredient == ANY_LOG && LOG_KINDS.contains(&held))
}

/// Whether `key` is an ingredient anywhere: a crafting recipe, a single smelt or an alloy. Derived from the tables
/// once, so a new recipe makes its ingredients read MATERIAL in the tooltip with nothing else to edit. `ANY_LOG`
/// stands for every log kind.
pub fn is_ingredient(key: &str) -> bool {
    use super::smelting::{ALLOYS, SMELTS, TOP_ALLOYS};
    static SET: std::sync::OnceLock<std::collections::HashSet<&'static str>> =
        std::sync::OnceLock::new();
    SET.get_or_init(|| {
        let mut set = std::collections::HashSet::new();
        for r in list() {
            for &(k, _) in r.ingredients {
                if k == ANY_LOG {
                    set.extend(LOG_KINDS.iter().copied());
                } else {
                    set.insert(k);
                }
            }
        }
        set.extend(SMELTS.iter().map(|s| s.input));
        for a in ALLOYS.iter().chain(TOP_ALLOYS.iter()) {
            set.extend(a.inputs.iter().map(|&(k, _)| k));
        }
        set
    })
    .contains(key)
}

/// Every recipe: the gear recipes first, in item order, then the hand-written item recipes, then the families built
/// from the block tables (`recipe_sets`: slabs, stairs, doors, sticks and chests for every wood and stone). Built once.
/// The Pack's book, the Workbench, the Hearthbook's Recipe Book and its recipe viewer all read this list.
pub fn all() -> Vec<Recipe> {
    list().to_vec()
}

/// The recipe list itself, built on first use.
pub fn list() -> &'static [Recipe] {
    static ALL: std::sync::OnceLock<Vec<Recipe>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let gear = data::ITEMS
            .iter()
            .filter(|item| !item.recipe.is_empty())
            .map(|item| Recipe {
                key: item.key,
                name: item.name,
                makes: Makes::Gear(item.key),
                ingredients: item.recipe,
            });
        let mut out: Vec<Recipe> = gear.chain(data::BLOCK_RECIPES.iter().copied()).collect();
        let family = super::recipe_sets::build(&out);
        out.extend(family);
        out
    })
}

/// The recipe with this key, if any.
pub fn by_key(key: &str) -> Option<Recipe> {
    list().iter().find(|r| r.key == key).copied()
}

/// Whether `recipe` fits the Pack's 2 by 2 grid (one ingredient kind per cell). Every recipe fits the Workbench's 3 by 3.
pub fn fits_pack(recipe: &Recipe) -> bool {
    recipe.ingredients.len() <= 4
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
    all().into_iter().find(|r| {
        let every_kind_wanted = totals
            .iter()
            .all(|(k, _)| r.ingredients.iter().any(|(ik, _)| accepts(ik, k)));
        let each_count_exact = r.ingredients.iter().all(|&(ik, need)| {
            totals
                .iter()
                .filter(|(k, _)| accepts(ik, k))
                .map(|(_, n)| n)
                .sum::<u32>()
                == need
        });
        every_kind_wanted && each_count_exact && r.ready(bag)
    })
}

/// Crafts `recipe` from the bag. The ingredients are taken and the result is put in a free slot, all or nothing:
/// a result that does not fit leaves the ingredients in the bag.
pub fn craft(recipe: &Recipe, inventory: &mut Inventory) -> Result<(), InvError> {
    match recipe.makes {
        // A second way to a piece (the wood tools from another log) takes its own ingredients, not the item's.
        Makes::Gear(key) => {
            let mut trial = inventory.clone();
            trial.take_all(recipe.ingredients)?;
            trial.add_gear(Gear::new(key))?;
            *inventory = trial;
            Ok(())
        }
        Makes::Items { key, count } => {
            let mut trial = inventory.clone();
            trial.take_all(recipe.ingredients)?;
            trial.add_material(key, count)?;
            *inventory = trial;
            Ok(())
        }
    }
}

/// The 2 by 2 grid's cells, as the Pack holds them: a material key and how many of it, or empty.
pub type Cells = [Option<(&'static str, u32)>; 4];

/// One crafting cell. The functions below take any run of cells: the Pack's four or the Workbench's nine.
pub type Cell = Option<(&'static str, u32)>;

/// The recipe the Pack's 2 by 2 grid makes from what its cells really hold. Every kind in the grid must be one of
/// the recipe's ingredients, and the grid must hold at least each count (a cell may hold more than one craft's worth;
/// the rest stays). When several recipes fit, `prefer` (the recipe the book filled the grid for) wins if it fits;
/// else a recipe whose counts the grid holds exactly, or a whole number of times over, wins (the more demanding
/// one when two do); else the one that asks for the fewest items, so spare logs never turn a plank craft into an
/// axe by accident. `None` when no recipe fits.
pub fn match_cells(cells: &[Cell], prefer: Option<&str>) -> Option<Recipe> {
    let mut totals: Vec<(&str, u32)> = Vec::new();
    for &(key, n) in cells.iter().flatten() {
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
    let held = |ik: &str| -> u32 {
        totals
            .iter()
            .filter(|(k, _)| accepts(ik, k))
            .map(|(_, n)| n)
            .sum()
    };
    let fits: Vec<Recipe> = all()
        .into_iter()
        .filter(|r| {
            totals
                .iter()
                .all(|(k, _)| r.ingredients.iter().any(|(ik, _)| accepts(ik, k)))
                && r.ingredients.iter().all(|&(ik, need)| held(ik) >= need)
        })
        .collect();
    let items = |r: &Recipe| r.ingredients.iter().map(|&(_, n)| n).sum::<u32>();
    if let Some(p) = prefer.and_then(|p| fits.iter().find(|r| r.key == p)) {
        return Some(*p);
    }
    // A whole number of times over: every ingredient total is the same multiple of its count.
    let multiple = |r: &Recipe| {
        let k = r
            .ingredients
            .iter()
            .map(|&(ik, need)| held(ik) / need)
            .min()
            .unwrap_or(0);
        k > 0 && r.ingredients.iter().all(|&(ik, need)| held(ik) == need * k)
    };
    fits.iter()
        .copied()
        .filter(multiple)
        .max_by_key(items)
        .or_else(|| fits.iter().copied().min_by_key(items))
}

/// How many times the cells hold `recipe` in full: the smallest of each ingredient's total over its count.
pub fn batches(recipe: &Recipe, cells: &[Cell]) -> u32 {
    recipe
        .ingredients
        .iter()
        .map(|&(key, need)| {
            let have: u32 = cells
                .iter()
                .flatten()
                .filter(|(k, _)| accepts(key, k))
                .map(|(_, n)| *n)
                .sum();
            if need == 0 {
                0
            } else {
                have / need
            }
        })
        .min()
        .unwrap_or(0)
}

/// What a craft from the grid made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    pub recipe: Recipe,
    /// How many times the recipe was crafted.
    pub batches: u32,
}

impl Made {
    /// The items made in all: the recipe's count times the batches (one piece of gear per batch).
    pub fn items(&self) -> u32 {
        match self.recipe.makes {
            Makes::Gear(_) => self.batches,
            Makes::Items { count, .. } => count * self.batches,
        }
    }
}

/// Crafts from the grid's real cells into the bag: one batch, or as many as the cells hold and the bag has room for
/// when `max` is set (a shift-click on the output). Each batch takes exactly the recipe's counts out of the cells and
/// leaves the rest where it was; the output goes into the bag. A batch the bag has no room for is not made, and
/// nothing is taken for it. `prefer` is `match_cells`'s. `Err(InvError::Full)` when not even one batch fits, `Err(NotEnough)` when no recipe fits.
pub fn craft_cells(
    cells: &mut [Cell],
    bag: &mut Inventory,
    max: bool,
    prefer: Option<&str>,
) -> Result<Made, InvError> {
    let recipe = match_cells(cells, prefer).ok_or(InvError::NotEnough("recipe"))?;
    let want = if max { batches(&recipe, cells) } else { 1 };
    let mut trial = bag.clone();
    let mut made = 0;
    while made < want {
        let mut next = trial.clone();
        let fits = match recipe.makes {
            Makes::Gear(key) => next.add_gear(Gear::new(key)).is_ok(),
            Makes::Items { key, count } => next.add_material(key, count).is_ok(),
        };
        if !fits {
            break;
        }
        trial = next;
        made += 1;
    }
    if made == 0 {
        return Err(InvError::Full);
    }
    *bag = trial;
    for &(key, need) in recipe.ingredients {
        let mut left = need * made;
        for cell in cells.iter_mut() {
            if left == 0 {
                break;
            }
            if let Some((k, n)) = *cell {
                if accepts(key, k) {
                    let take = n.min(left);
                    left -= take;
                    *cell = (n > take).then_some((k, n - take));
                }
            }
        }
    }
    Ok(Made {
        recipe,
        batches: made,
    })
}

/// Fills the grid for `recipe` from the bag, the way the recipe book does: whatever the cells held goes back to the
/// bag first, then one batch of each ingredient moves from the bag into its own cell (one kind per cell). With
/// `max` set, the cells take as many batches as the bag holds, up to one stack per cell. All or nothing: a recipe
/// the bag cannot fill in full, or that has more kinds than cells, changes nothing. Returns how many batches the
/// grid holds.
pub fn fill_cells(recipe: &Recipe, cells: &mut [Cell], bag: &mut Inventory, max: bool) -> u32 {
    if recipe.ingredients.len() > cells.len() {
        return 0;
    }
    let mut trial_bag = bag.clone();
    let mut trial_cells = cells.to_vec();
    for cell in trial_cells.iter_mut() {
        if let Some((key, n)) = *cell {
            if trial_bag.add_material(key, n).is_err() {
                return 0;
            }
            *cell = None;
        }
    }
    // An ingredient that takes any log fills its cell with the one log kind the bag holds the most of.
    let concrete: Vec<&'static str> = recipe
        .ingredients
        .iter()
        .map(|&(key, _)| {
            kinds_of(key)
                .into_iter()
                .max_by_key(|k| trial_bag.count(k))
                .unwrap_or(key)
        })
        .collect();
    let mut times = recipe
        .ingredients
        .iter()
        .zip(&concrete)
        .map(|(&(_, need), &kind)| trial_bag.count(kind).checked_div(need).unwrap_or(0))
        .min()
        .unwrap_or(0);
    if !max {
        times = times.min(1);
    }
    for &(_, need) in recipe.ingredients {
        times = times.min(super::inventory::STACK_LIMIT.checked_div(need).unwrap_or(0));
    }
    if times == 0 {
        return 0;
    }
    for (i, &(_, need)) in recipe.ingredients.iter().enumerate() {
        let kind = concrete[i];
        if trial_bag.take_material(kind, need * times).is_err() {
            return 0;
        }
        trial_cells[i] = Some((kind, need * times));
    }
    *bag = trial_bag;
    cells.copy_from_slice(&trial_cells);
    times
}

/// Unlocks every recipe that uses a material the player has obtained: held in the bag or the grid, or ever counted in
/// Collections. `extra` is the keys held in the crafting cells. Returns the recipes newly unlocked. Collections can
/// also call `Collections::unlock_recipe` directly, so a recipe can open for another reason later.
pub fn sync_unlocks(profile: &mut super::profile::Profile, extra: &[&str]) -> Vec<&'static str> {
    let mut fresh = Vec::new();
    for r in all() {
        if profile.collections.recipe_unlocked(r.key) {
            continue;
        }
        let owned = r.ingredients.iter().any(|&(key, _)| {
            kinds_of(key).into_iter().any(|kind| {
                profile.collections.count(kind) > 0
                    || profile.inventory.count(kind) > 0
                    || extra.contains(&kind)
            })
        });
        if owned && profile.collections.unlock_recipe(r.key) {
            fresh.push(r.key);
        }
    }
    fresh
}

/// Whether the recipe book shows `recipe`: unlocked, or every recipe in Creative.
pub fn visible(profile: &super::profile::Profile, creative: bool, recipe: &Recipe) -> bool {
    creative || profile.collections.recipe_unlocked(recipe.key)
}

/// How many batches of `recipe` the bag holds in full (the number the recipe book shows with the stack).
pub fn craftable(recipe: &Recipe, bag: &Inventory) -> u32 {
    recipe
        .ingredients
        .iter()
        .map(|&(key, need)| bag.count(key).checked_div(need).unwrap_or(0))
        .min()
        .unwrap_or(0)
}

/// How many batches of `recipe` the bag and the crafting cells hold together: what the book can fill, since the cells'
/// own items come back to the bag when it fills again.
pub fn craftable_with(recipe: &Recipe, bag: &Inventory, cells: &Cells) -> u32 {
    recipe
        .ingredients
        .iter()
        .map(|&(key, need)| {
            let in_cells: u32 = cells
                .iter()
                .flatten()
                .filter(|(k, _)| accepts(key, k))
                .map(|(_, n)| *n)
                .sum();
            (bag.count(key) + in_cells).checked_div(need).unwrap_or(0)
        })
        .min()
        .unwrap_or(0)
}

/// What the recipe book lists: each visible recipe the search matches, with how many batches the player can make now.
/// With `craftable_only` set, recipes that cannot be made right now are left out. The craftable ones come first, then
/// the rest, each group in the list's own order.
pub fn book(
    profile: &super::profile::Profile,
    creative: bool,
    cells: &Cells,
    query: &str,
    craftable_only: bool,
) -> Vec<(Recipe, u32)> {
    let mut rows: Vec<(Recipe, u32)> = matching(query)
        .into_iter()
        .filter(|r| visible(profile, creative, r))
        .map(|r| {
            let n = craftable_with(&r, &profile.inventory, cells);
            (r, n)
        })
        .filter(|&(_, n)| !craftable_only || n > 0)
        .collect();
    rows.sort_by_key(|&(_, n)| n == 0);
    rows
}

/// A key's name for a player, in Title Case: a material's name as its table gives it, a block's key with each word
/// capitalised (`chiselled_stone` is "Chiselled Stone"), or the key itself when neither knows it. A block whose key
/// is not its display name is in `BLOCK_NAMES`; the key (the save's id) never changes.
pub fn kind_name(key: &str) -> String {
    if key == ANY_LOG {
        return "Any Log".to_string();
    }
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
const BLOCK_NAMES: &[(&str, &str)] = &[
    ("grass_tuft", "Grass"),
    ("flower_yellow", "Buttercup"),
    ("flower_blue", "Cornflower"),
    // The slab reads plural like the block and its stairs do ("Tiles Slab", "Tiles Stair"); the id stays `tile_slab`.
    ("tile", "Tiles"),
    ("tile_slab", "Tiles Slab"),
    ("tile_stair", "Tiles Stair"),
    ("tile_slab_top", "Tiles Slab"),
];

/// A block's display name: its entry in `BLOCK_NAMES`, else its key with each word in Title Case.
fn block_name(key: &str) -> String {
    // A stair's facing, a slab's half, a chest's lid: one name for the family (`variants`).
    let family = crate::variants::family_key(key);
    let key = family.as_str();
    if let Some(n) = crate::leaf_types::name_of(key) {
        return n.to_string();
    }
    if let Some((_, name)) = BLOCK_NAMES.iter().find(|(k, _)| *k == key) {
        return name.to_string();
    }
    // A door or bed shape (`oak_door_3`, `red_bed_5`) reads as its item.
    let key = key
        .rsplit_once('_')
        .filter(|(head, n)| {
            (head.ends_with("_door") || head.ends_with("_bed"))
                && n.chars().all(|c| c.is_ascii_digit())
        })
        .map_or(key, |(head, _)| head);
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
    use terrane_core::block::BlockId;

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
    fn no_two_recipes_take_the_same_ingredients() {
        // The grid is shapeless: two recipes with the same kinds and counts could never be told apart.
        let recipes = all();
        let mut seen: Vec<(Vec<(&str, u32)>, &str)> = Vec::new();
        for r in &recipes {
            let mut want = r.ingredients.to_vec();
            want.sort_unstable();
            if let Some((_, other)) = seen.iter().find(|(w, _)| *w == want) {
                panic!("{} and {other} take the same ingredients", r.key);
            }
            seen.push((want, r.key));
        }
    }

    #[test]
    fn every_recipe_fits_the_pack_grid() {
        for r in all() {
            assert!(
                fits_pack(&r),
                "{} has more kinds than the Pack has cells",
                r.key
            );
        }
    }

    #[test]
    fn every_ingredient_is_a_material_or_a_placeable_block() {
        for r in all() {
            assert!(!r.ingredients.is_empty(), "{} has no ingredients", r.key);
            for &(key, n) in r.ingredients {
                assert!(n > 0, "{} asks for none of {key}", r.key);
                assert!(
                    data::material(key).is_some() || item_block(key).is_some() || key == ANY_LOG,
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
        // Each item's own recipe, under its own key; the other ways (wood tools from other logs) come on top.
        assert_eq!(
            gear()
                .iter()
                .filter(|r| data::item(r.key).is_some())
                .count(),
            gear_items
        );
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
        // The tile family reads plural: the block, its slab and its stairs.
        assert_eq!(kind_name("tile"), "Tiles");
        assert_eq!(kind_name("tile_slab"), "Tiles Slab");
        assert_eq!(kind_name("tile_stair_south"), "Tiles Stair");
    }

    /// Every name a player can see for an item, material, recipe output or block is Title Case: each word starts with
    /// a capital (so "Oak Log", not "oak log").
    #[test]
    fn every_item_name_is_title_case() {
        // Small joining words stay lower case inside a name ("Flint and Steel"), as titles write them.
        fn title_case(name: &str) -> bool {
            !name.is_empty()
                && name.split(' ').enumerate().all(|(i, w)| {
                    (i > 0 && matches!(w, "and" | "of"))
                        || w.chars().next().is_some_and(|f| f.is_uppercase())
                })
        }
        let mut names: Vec<String> = data::MATERIALS.iter().map(|m| m.name.to_string()).collect();
        names.extend(data::ITEMS.iter().map(|i| i.name.to_string()));
        names.extend(data::BLOCK_RECIPES.iter().map(|r| r.name.to_string()));
        for (id, def) in blocks::DEFS.iter().enumerate().skip(1) {
            // Flowing water is a level of the water, not an item a player holds, so it has no name to show.
            if terrane_core::block::flow_amount(id as BlockId).is_some() {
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

#[cfg(test)]
mod grid_craft_tests {
    use super::*;
    use crate::gameplay::profile::Profile;

    const LOG: &str = "orvale:oak_log";
    const SAP: &str = "orvale:sap";

    fn roomy() -> Inventory {
        Inventory::new(36)
    }

    #[test]
    fn one_log_in_a_cell_makes_four_planks_and_leaves_the_rest() {
        let mut cells: Cells = [Some((LOG, 5)), None, None, None];
        let mut bag = roomy();
        let made = craft_cells(&mut cells, &mut bag, false, None).unwrap();
        assert_eq!(made.recipe.key, "plank");
        assert_eq!(made.batches, 1);
        assert_eq!(made.items(), 4);
        assert_eq!(
            bag.count("plank"),
            4,
            "the output count is the recipe's count"
        );
        assert_eq!(
            cells[0],
            Some((LOG, 4)),
            "exactly one log was used, four stay"
        );
    }

    #[test]
    fn the_last_ingredient_empties_its_cell() {
        let mut cells: Cells = [Some((LOG, 1)), None, None, None];
        let mut bag = roomy();
        craft_cells(&mut cells, &mut bag, false, None).unwrap();
        assert_eq!(cells, [None; 4]);
    }

    #[test]
    fn shift_craft_makes_as_many_as_the_cells_hold() {
        let mut cells: Cells = [Some((LOG, 7)), None, None, None];
        let mut bag = roomy();
        let made = craft_cells(&mut cells, &mut bag, true, None).unwrap();
        assert_eq!(made.batches, 7);
        assert_eq!(bag.count("plank"), 28);
        assert_eq!(cells, [None; 4]);
    }

    #[test]
    fn leftovers_stay_after_a_max_craft() {
        // 7 planks make 3 batches of sticks (2 planks each, 4 sticks each) and leave 1 plank.
        let mut cells: Cells = [Some(("plank", 7)), None, None, None];
        let mut bag = roomy();
        let made = craft_cells(&mut cells, &mut bag, true, None).unwrap();
        assert_eq!(made.batches, 3);
        assert_eq!(bag.count("orvale:stick"), 12);
        assert_eq!(cells[0], Some(("plank", 1)));
    }

    #[test]
    fn a_recipe_with_two_kinds_takes_each_count_from_its_own_cell() {
        let mut cells: Cells = [Some((LOG, 20)), Some((SAP, 5)), None, None];
        let mut bag = roomy();
        let made = craft_cells(&mut cells, &mut bag, false, Some("orvale:oak_axe")).unwrap();
        assert_eq!(made.recipe.key, "orvale:oak_axe");
        assert_eq!(cells, [Some((LOG, 12)), Some((SAP, 3)), None, None]);
        assert!(bag
            .slots()
            .iter()
            .flatten()
            .any(|s| matches!(s, Stack::Gear(_))));
        let max = craft_cells(&mut cells, &mut bag, true, Some("orvale:oak_axe")).unwrap();
        assert_eq!(max.batches, 1, "12 logs and 3 sap hold one more axe");
        assert_eq!(cells, [Some((LOG, 4)), Some((SAP, 1)), None, None]);
    }

    #[test]
    fn an_ingredient_split_over_two_cells_adds_up() {
        let mut cells: Cells = [Some((LOG, 5)), Some((SAP, 2)), Some((LOG, 3)), None];
        let mut bag = roomy();
        let made = craft_cells(&mut cells, &mut bag, false, None).unwrap();
        assert_eq!(made.recipe.key, "orvale:oak_axe");
        assert_eq!(cells, [None; 4]);
    }

    #[test]
    fn a_stray_kind_or_a_short_count_makes_nothing_and_changes_nothing() {
        let mut bag = roomy();
        for start in [
            [Some((LOG, 1)), Some((SAP, 1)), None, None],
            [
                Some((LOG, 8)),
                Some((SAP, 2)),
                Some(("orvale:coal", 1)),
                None,
            ],
            [None; 4],
        ] {
            let mut cells: Cells = start;
            assert_eq!(
                craft_cells(&mut cells, &mut bag, true, None),
                Err(InvError::NotEnough("recipe"))
            );
            assert_eq!(cells, start);
        }
        assert!(bag.slots().iter().all(Option::is_none));
    }

    #[test]
    fn an_exact_match_wins_and_spare_items_pick_the_smallest_recipe() {
        let cells: Cells = [Some((LOG, 8)), Some((SAP, 2)), None, None];
        assert_eq!(match_cells(&cells, None).unwrap().key, "orvale:oak_axe");
        // Twice the axe is still the axe, not the wood shovel that also fits.
        let twice: Cells = [Some((LOG, 16)), Some((SAP, 4)), None, None];
        assert_eq!(match_cells(&twice, None).unwrap().key, "orvale:oak_axe");
        let planks: Cells = [Some((LOG, 8)), None, None, None];
        assert_eq!(match_cells(&planks, None).unwrap().key, "plank");
        // Spare planks make sticks (2 planks), not the 3-plank recipe.
        let spare: Cells = [Some(("plank", 7)), None, None, None];
        assert_eq!(match_cells(&spare, None).unwrap().key, "orvale:stick");
        // The book's own pick wins when it fits.
        let pick = all()
            .into_iter()
            .find(|r| r.ingredients == [("plank", 3)])
            .unwrap();
        assert_eq!(match_cells(&spare, Some(pick.key)).unwrap().key, pick.key);
        // And is ignored when it does not.
        assert_eq!(match_cells(&planks, Some(pick.key)).unwrap().key, "plank");
    }

    #[test]
    fn a_full_bag_blocks_the_craft_and_keeps_the_ingredients() {
        let mut bag = Inventory::new(1);
        bag.add_material("orvale:coal", 99).unwrap();
        let mut cells: Cells = [Some((LOG, 3)), None, None, None];
        assert_eq!(
            craft_cells(&mut cells, &mut bag, false, None),
            Err(InvError::Full)
        );
        assert_eq!(cells[0], Some((LOG, 3)));
        assert_eq!(bag.count("plank"), 0);
    }

    #[test]
    fn a_max_craft_stops_when_the_bag_fills_and_keeps_the_unmade() {
        // Two slots: one holds coal, one is free for planks (99 fit). 40 logs would make 160 planks.
        let mut bag = Inventory::new(2);
        bag.add_material("orvale:coal", 1).unwrap();
        let mut cells: Cells = [Some((LOG, 40)), None, None, None];
        let made = craft_cells(&mut cells, &mut bag, true, None).unwrap();
        assert_eq!(
            made.batches, 24,
            "24 batches is 96 planks, the last batch of 4 would make 100"
        );
        assert_eq!(bag.count("plank"), 96);
        assert_eq!(
            cells[0],
            Some((LOG, 16)),
            "the logs for the unmade batches stay"
        );
    }

    #[test]
    fn items_are_conserved_by_a_craft() {
        let mut cells: Cells = [Some((LOG, 6)), None, None, None];
        let mut bag = roomy();
        let made = craft_cells(&mut cells, &mut bag, true, None).unwrap();
        // 1 log -> 4 planks, so logs used + logs left is what we started with.
        assert_eq!(made.batches + cells[0].map_or(0, |c| c.1), 6);
    }

    #[test]
    fn batches_counts_the_scarcest_ingredient() {
        let axe = all()
            .into_iter()
            .find(|r| r.key == "orvale:oak_axe")
            .unwrap();
        let cells: Cells = [Some((LOG, 24)), Some((SAP, 4)), None, None];
        assert_eq!(batches(&axe, &cells), 2);
    }

    #[test]
    fn the_book_fills_the_grid_from_the_bag_for_one_batch() {
        let mut bag = roomy();
        bag.add_material(LOG, 30).unwrap();
        bag.add_material(SAP, 5).unwrap();
        let axe = all()
            .into_iter()
            .find(|r| r.key == "orvale:oak_axe")
            .unwrap();
        let mut cells: Cells = [None; 4];
        assert_eq!(fill_cells(&axe, &mut cells, &mut bag, false), 1);
        assert_eq!(cells, [Some((LOG, 8)), Some((SAP, 2)), None, None]);
        assert_eq!(bag.count(LOG), 22);
        assert_eq!(bag.count(SAP), 3);
    }

    #[test]
    fn a_max_fill_takes_every_batch_the_bag_holds() {
        let mut bag = roomy();
        bag.add_material(LOG, 20).unwrap();
        bag.add_material(SAP, 5).unwrap();
        let axe = all()
            .into_iter()
            .find(|r| r.key == "orvale:oak_axe")
            .unwrap();
        let mut cells: Cells = [None; 4];
        assert_eq!(fill_cells(&axe, &mut cells, &mut bag, true), 2);
        assert_eq!(cells, [Some((LOG, 16)), Some((SAP, 4)), None, None]);
    }

    #[test]
    fn filling_returns_what_the_grid_held_first() {
        let mut bag = roomy();
        bag.add_material(LOG, 3).unwrap();
        let planks = all().into_iter().find(|r| r.key == "plank").unwrap();
        let mut cells: Cells = [Some((SAP, 4)), None, None, None];
        assert_eq!(fill_cells(&planks, &mut cells, &mut bag, false), 1);
        assert_eq!(cells, [Some((LOG, 1)), None, None, None]);
        assert_eq!(bag.count(SAP), 4, "the sap went back to the bag");
        assert_eq!(bag.count(LOG), 2);
    }

    #[test]
    fn a_recipe_the_bag_cannot_fill_changes_nothing() {
        let mut bag = roomy();
        bag.add_material(LOG, 3).unwrap();
        let axe = all()
            .into_iter()
            .find(|r| r.key == "orvale:oak_axe")
            .unwrap();
        let mut cells: Cells = [Some((SAP, 1)), None, None, None];
        assert_eq!(fill_cells(&axe, &mut cells, &mut bag, false), 0);
        assert_eq!(cells, [Some((SAP, 1)), None, None, None]);
        assert_eq!(bag.count(LOG), 3);
        assert_eq!(bag.count(SAP), 0);
    }

    #[test]
    fn craftable_counts_whole_batches_in_the_bag() {
        let mut bag = roomy();
        bag.add_material("plank", 5).unwrap();
        let stick = all().into_iter().find(|r| r.key == "orvale:stick").unwrap();
        assert_eq!(craftable(&stick, &bag), 2);
        assert_eq!(craftable(&stick, &roomy()), 0);
    }

    #[test]
    fn getting_a_material_unlocks_the_recipes_that_use_it() {
        let mut profile = Profile::new();
        assert!(sync_unlocks(&mut profile, &[]).is_empty());
        assert!(!profile.collections.recipe_unlocked("plank"));
        profile.inventory.add_material(LOG, 1).unwrap();
        let fresh = sync_unlocks(&mut profile, &[]);
        assert!(fresh.contains(&"plank"));
        assert!(fresh.contains(&"orvale:oak_axe"), "the axe uses logs too");
        assert!(!profile.collections.recipe_unlocked("orvale:bucket"));
        // A second sync unlocks nothing new.
        assert!(sync_unlocks(&mut profile, &[]).is_empty());
    }

    #[test]
    fn a_recipe_stays_unlocked_after_the_material_is_gone() {
        let mut profile = Profile::new();
        profile.inventory.add_material(LOG, 1).unwrap();
        sync_unlocks(&mut profile, &[]);
        profile.inventory.take_material(LOG, 1).unwrap();
        sync_unlocks(&mut profile, &[]);
        assert!(profile.collections.recipe_unlocked("plank"));
    }

    #[test]
    fn collections_counts_and_cells_unlock_too() {
        let mut profile = Profile::new();
        profile.collections.record("orvale:iron_bars", 1);
        sync_unlocks(&mut profile, &["orvale:sap"]);
        assert!(profile.collections.recipe_unlocked("orvale:bucket"));
        assert!(
            profile.collections.recipe_unlocked("orvale:oak_axe"),
            "sap in a cell counts"
        );
    }

    #[test]
    fn creative_sees_every_recipe_and_survival_only_unlocked_ones() {
        let profile = Profile::new();
        let r = all().into_iter().next().unwrap();
        assert!(visible(&profile, true, &r));
        assert!(!visible(&profile, false, &r));
    }

    #[test]
    fn the_book_lists_unlocked_recipes_and_counts_the_bag_and_the_cells() {
        let mut profile = Profile::new();
        let cells: Cells = [Some((LOG, 2)), None, None, None];
        assert!(
            book(&profile, false, &cells, "", false).is_empty(),
            "nothing is unlocked yet"
        );
        profile.inventory.add_material(LOG, 3).unwrap();
        sync_unlocks(&mut profile, &[LOG]);
        let rows = book(&profile, false, &cells, "", false);
        let planks = rows.iter().find(|(r, _)| r.key == "plank").unwrap();
        assert_eq!(
            planks.1, 5,
            "3 logs in the bag and 2 in the grid make 5 batches"
        );
        assert!(
            rows.windows(2).all(|w| (w[0].1 == 0) <= (w[1].1 == 0)),
            "craftable first"
        );
    }

    #[test]
    fn the_craftable_filter_and_the_search_narrow_the_book() {
        let mut profile = Profile::new();
        profile.inventory.add_material(LOG, 1).unwrap();
        sync_unlocks(&mut profile, &[]);
        let none: Cells = [None; 4];
        let all_rows = book(&profile, false, &none, "", false);
        let ready = book(&profile, false, &none, "", true);
        assert!(ready.len() < all_rows.len());
        assert!(ready.iter().all(|&(_, n)| n > 0));
        assert!(ready.iter().any(|(r, _)| r.key == "plank"));
        let found = book(&profile, false, &none, "plank", false);
        assert!(found
            .iter()
            .all(|(r, _)| r.name.to_lowercase().contains("plank")
                || r.ingredients.iter().any(|(k, _)| k.contains("plank"))));
        assert!(book(&profile, false, &none, "zzzz", false).is_empty());
    }

    #[test]
    fn creative_lists_every_recipe_without_unlocking() {
        let profile = Profile::new();
        let rows = book(&profile, true, &[None; 4], "", false);
        assert_eq!(rows.len(), all().len());
    }
}

#[cfg(test)]
mod log_group_tests {
    use super::*;

    fn bag(items: &[(&'static str, u32)]) -> Inventory {
        let mut bag = Inventory::new(36);
        for &(key, n) in items {
            bag.add_material(key, n).unwrap();
        }
        bag
    }

    fn pickaxe(key: &str) -> bool {
        key == "orvale:wood_pickaxe"
    }

    #[test]
    fn the_grid_makes_a_wood_pickaxe_from_any_one_log_kind() {
        let b = bag(&[("birch", 3), ("orvale:sap", 2)]);
        let r = from_grid(&[("birch", 3), ("orvale:sap", 2)], &b).unwrap();
        assert!(pickaxe(r.key));
    }

    #[test]
    fn the_grid_adds_different_log_kinds_into_one_count() {
        let b = bag(&[("birch", 1), ("orvale:oak_log", 2), ("orvale:sap", 2)]);
        let grid: Cells = [
            Some(("birch", 1)),
            Some(("orvale:oak_log", 2)),
            Some(("orvale:sap", 2)),
            None,
        ];
        let r = match_cells(&grid, None).unwrap();
        assert!(pickaxe(r.key));
        assert!(from_grid(
            &[("birch", 1), ("orvale:oak_log", 2), ("orvale:sap", 2)],
            &b
        )
        .is_some());
    }

    #[test]
    fn a_wood_tool_takes_its_log_count_from_the_bag_whatever_the_kind() {
        let mut b = bag(&[("birch", 2), ("spruce_log", 2), ("orvale:sap", 1)]);
        // Wood shovel: 2 logs of any kind and 1 sap. The bag's two kinds count as one log total.
        let shovel = by_key("orvale:wood_shovel").unwrap();
        assert!(shovel.ready(&b));
        craft(&shovel, &mut b).unwrap();
        assert_eq!(b.count(ANY_LOG), 2);
        assert_eq!(b.count("orvale:sap"), 0);
    }

    #[test]
    fn a_grid_of_logs_fills_from_the_kind_the_bag_holds_most() {
        let mut b = bag(&[("palm_log", 4), ("orvale:sap", 1)]);
        let recipe = by_key("orvale:wood_axe").unwrap();
        let mut cells: Cells = [None; 4];
        assert_eq!(fill_cells(&recipe, &mut cells, &mut b, false), 1);
        assert_eq!(cells[0], Some(("palm_log", 4)));
    }
}
