//! The creative menu's item list. It is built from the content registry (`catalog::all`), so a new block, material
//! or gear piece appears in the menu with no hand edit. The `/give` command reads the same list through `find`.
//!
//! Each registry entry lands in exactly one category. The match below is exhaustive on `Layer`, so a new kind of gear
//! fails to build until it is given a category. The test at the bottom fails if any registered item is missing.
use super::creative_order::menu_key;
use crate::catalog::{self, Kind};
use crate::gameplay::data;
use crate::gameplay::inventory::{item_block, Stack};
use crate::gameplay::item::{Gear, Layer};
use crate::ids;
use terrane_core::block::BlockId;

/// A creative menu category: one slot on the top row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Blocks,
    Decor,
    Tools,
    Armor,
    Equipment,
    Creatures,
    Food,
    Materials,
}

impl Category {
    /// The categories in the order the menu shows them.
    pub const ALL: [Category; 8] = [
        Category::Blocks,
        Category::Decor,
        Category::Tools,
        Category::Armor,
        Category::Equipment,
        Category::Creatures,
        Category::Food,
        Category::Materials,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Category::Blocks => "Blocks",
            Category::Decor => "Decor",
            Category::Tools => "Tools",
            Category::Armor => "Armor",
            Category::Equipment => "Equipment",
            Category::Creatures => "Creatures",
            Category::Food => "Food",
            Category::Materials => "Materials",
        }
    }
}

/// One item in the creative menu: its canonical id (`orvale:<name>`), its shown name and its category.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub id: String,
    pub name: String,
    pub category: Category,
    /// Which kind of thing it is inside its category (Equipment: worn trinket slot, talisman, companion, book).
    /// Only the order of the menu reads it.
    pub sub: u8,
}

/// Whether a block is the form of its model that the bag holds. The other states (a top slab, a hanging or wall
/// lantern) are what a placement picks, so they are not items of their own.
pub fn is_item_state(id: BlockId) -> bool {
    use terrane_core::{block::SlabHalf, model::Attach};
    // A turned or open chest, the anvil's other orientation and a lit furnace are states of one block.
    if crate::models::is_variant(id) {
        return false;
    }
    // Cherry bushes are planted from cherries only (Nate, 14 Dec): no stage is an item of its own.
    if crate::cherry_bush::is_bush(id) {
        return false;
    }
    // A young sapling is the sprout's other stage: the bag holds the sprout.
    if matches!(
        crate::saplings::kind_of(id),
        Some((_, crate::saplings::YOUNG))
    ) {
        return false;
    }
    // A log lying along an axis is the upright log's other state: the bag holds the upright one.
    if terrane_core::block::axis_info(id).is_some() {
        return false;
    }
    if let Some((_, half)) = crate::carpentry::slab_of(id) {
        return half == SlabHalf::Bottom;
    }
    // A stair is one item: the south-facing bottom state, which is the first of its group.
    if let Some((_, s)) = crate::stairs::stair_of(id) {
        return s.facing == terrane_core::model::Dir::South
            && s.half == crate::stairs::Half::Bottom;
    }
    // A door is its first shape; the other seven are what a swing or a placement makes.
    if let Some((_, d)) = crate::doors::door_of(id) {
        return d.index() == 0;
    }
    // A carpet of petals or leaf litter is one layer; the thicker stages are what stacking makes.
    if let Some((_, stage)) = crate::carpets::stage_of(id) {
        return stage == 0;
    }
    // A candle is one unlit candle; more candles and the flame are what stacking and lighting make.
    if let Some((_, n, lit)) = crate::candles::state_of(id) {
        return n == 1 && !lit;
    }
    // A carrot cake is the whole one; the eaten states are what eating makes.
    if let Some(n) = crate::cake::slices_of(id) {
        return n == 4;
    }
    // A pot is the empty one; a potted plant is what planting makes.
    if crate::flower_pots::is_potted(id) {
        return false;
    }
    // Snow comes as one layer; the thicker ones are what stacking and snowfall make.
    if crate::snow_layers::is_layer(id) {
        return id == crate::snow_layers::item();
    }
    // A banner is its first state; the others are what a placement makes.
    if let Some((_, b)) = crate::banners::banner_of(id) {
        return b.index() == 0;
    }
    // A sign is its first state (standing); the others are what a placement makes.
    if let Some((_, s)) = crate::signs::sign_of(id) {
        return s.index() == 0;
    }
    // A fence gate is its first state; the other five are what a placement or a use makes.
    if let Some((_, g)) = crate::fence_gates::gate_of(id) {
        return g.index() == 0;
    }
    // A trapdoor is its first state; the other fifteen are what a placement or a right click makes.
    if let Some((_, t)) = crate::trapdoors::trapdoor_of(id) {
        return t.index() == 0;
    }
    // A bed is its first shape (the east-facing foot); the others are what a placement makes.
    if let Some((_, b)) = crate::beds::bed_of(id) {
        return b.index() == 0;
    }
    crate::models::attach_of(id).is_none_or(|a| a == Attach::Floor)
}

/// `trunk_x`, `birch_z`, `spruce_log_x`: a log lying on its side. The bag holds the upright log.
pub fn is_axis_name(name: &str) -> bool {
    // Growth stages of the wheat and wet farmland are states of one crop and one soil, not items.
    if name == "wet_tilled_dirt" || name == "damp_tilled_dirt" || crate::crops::crop_of_block(name).is_some() {
        return true;
    }
    (name.ends_with("_x") || name.ends_with("_z"))
        && ids::BLOCK_NAMES.contains(&&name[..name.len() - 2])
}

/// The category of a gear piece by its layer. Exhaustive: a new `Layer` must be placed here.
pub const fn gear_category(layer: Layer) -> Category {
    match layer {
        Layer::Tool(_) | Layer::Break(_) | Layer::Bow => Category::Tools,
        Layer::Armour(_) => Category::Armor,
        Layer::Accessory(_) | Layer::Talisman | Layer::Companion | Layer::Book => {
            Category::Equipment
        }
    }
}

/// The order of Equipment inside its tab: the four worn trinket slots, then talismans, companions and books.
const fn gear_sub(layer: Layer) -> u8 {
    match layer {
        Layer::Accessory(t) => t as u8,
        Layer::Talisman => 10,
        Layer::Companion => 20,
        Layer::Book => 30,
        _ => 0,
    }
}

/// The category of a block by its table name. Flowers, plants, lamps and fittings are Decor; the wheat block is Food.
/// Everything else is a Block.
pub fn block_category(name: &str) -> Category {
    match name {
        "lantern" | "torch" | "chain" | "glow_stone" | "rose" | "flower_yellow" | "flower_blue" | "poppy"
        | "grass_tuft" | "tall_grass" | "bush" | "mushroom" | "pebble" | "timber_frame"
        | "whitewash" | "tile" | "marble" => Category::Decor,
        // The other flowers and the wool carpets are decor too.
        "daisy_white" | "daisy_pink" | "aster" | "poppy_orange" | "heather" | "marigold"
        | "sunflower" | "lavender" | "foxglove" | "clover" | "yarrow" | "bluebell" | "fern"
        | "maple_fern" | "bracken" | "tall_fern" | "tall_maple_fern" | "double_tall_grass"
        | "dry_grass" | "red_shrub" => Category::Decor,
        n if n.ends_with("_carpet") => Category::Decor,
        // The Garden's fixtures are decor (rich soil stays a block).
        n if crate::garden_blocks::is_garden(n) && n != crate::garden_blocks::RICH_SOIL => {
            Category::Decor
        }
        // Pots are decor.
        "flower_pot" => Category::Decor,
        // The carrot cake is food you put down and eat.
        "carrot_cake" | "cherry_pie" => Category::Food,
        // Candles of every wax are lamps.
        n if n == "candle" || n.ends_with("_candle") => Category::Decor,
        // Plants that grow in the world are decor; so are the thin ground covers.
        "cactus" | "sugarcane" | "moss_block" | "cherry_petals" | "maple_leaf_litter" => {
            Category::Decor
        }
        n if n.contains("fern") => Category::Decor,
        // A bed is furniture.
        n if n.ends_with("_bed") => Category::Decor,
        // A banner is a hanging.
        n if n.ends_with("_banner") => Category::Decor,
        _ => Category::Blocks,
    }
}

/// The category of a material by its shown name. Grain is edible; a sapling is a plant, so it is Decor.
pub fn material_category(name: &str) -> Category {
    match name {
        "Grain" | "Wheat" | "Wheat Seeds" | "Barley" | "Barley Seeds" | "Wheat Flour"
        | "Barley Flour" | "Wheat Bread" | "Barley Bread" | "Cherry" | "Egg" | "Golden Carrot"
        | "Baked Potato" | "Carrot Cake Slice" | "Cherry Pie Slice" | "Wheat Pretzel"
        | "Honey Biscuit" => Category::Food,
        n if n.starts_with("Raw ") || n.starts_with("Cooked ") => Category::Food,
        "Sapling" => Category::Decor,
        // A spawn egg puts down its creature.
        n if n.ends_with(" Spawn Egg") => Category::Creatures,
        // The bow's ammunition and the hand tools sit with the bow and the other tools.
        "Arrow" | "Bucket" | "Water Bucket" | "Shears" | "Fishing Rod" => Category::Tools,
        n if n.ends_with("Tipped Arrow") => Category::Tools,
        _ => Category::Materials,
    }
}

/// `oak_log` shows as `Oak Log`. Used for blocks, which carry only their table name.
fn title(name: &str) -> String {
    name.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(first) => first.to_uppercase().chain(c).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every creative item, in registry order. A registry entry that is not a block, material or gear piece is not an item.
pub fn items() -> Vec<Listing> {
    catalog::all()
        .iter()
        .filter_map(|entry| match entry.kind {
            // Air and water are not items: `item_block` refuses them, so they are not in the menu.
            // Retired blocks (olive grass) stay in the table for saves but are not on offer.
            Kind::Block if crate::ids::is_retired(entry.name) => None,
            // A log lying along an axis is the upright log's other state, not an item.
            Kind::Block if is_axis_name(entry.name) => None,
            // A leaf's other shades and spare blocks are the tree's one leaf item (`leaf_types`).
            Kind::Block
                if crate::leaf_types::item_of(entry.name).is_some_and(|i| i != entry.name) =>
            {
                None
            }
            Kind::Block => item_block(entry.name)
                .filter(|&id| is_item_state(id))
                .map(|_| Listing {
                    id: entry.id(),
                    name: {
                        let family = crate::variants::family_key(entry.name);
                        crate::leaf_types::name_of(&family)
                            .map(str::to_string)
                            .unwrap_or_else(|| title(&family))
                    },
                    category: block_category(entry.name),
                    sub: 0,
                }),
            Kind::Material => {
                let def = data::MATERIALS
                    .iter()
                    .find(|m| ids::bare(m.key) == entry.name)?;
                Some(Listing {
                    id: entry.id(),
                    name: def.name.to_string(),
                    category: material_category(def.name),
                    sub: 0,
                })
            }
            Kind::Gear => {
                let def = data::ITEMS
                    .iter()
                    .find(|i| ids::bare(i.key) == entry.name)?;
                Some(Listing {
                    id: entry.id(),
                    name: def.name.to_string(),
                    category: gear_category(def.layer),
                    sub: gear_sub(def.layer),
                })
            }
            _ => None,
        })
        .collect()
}

/// One stack of a listed item, for the bag. Blocks go in as their table name, materials and gear as their data key.
/// `None` when `id` is not a creative item. Gear is one piece, so `count` is ignored for it.
pub fn stack_for(id: &str, count: u32) -> Option<Stack> {
    let bare = ids::bare(id);
    if let Some(name) = ids::BLOCK_NAMES.iter().copied().find(|n| *n == bare) {
        return item_block(name).map(|_| Stack::Material { key: name, count });
    }
    if let Some(m) = data::MATERIALS.iter().find(|m| m.key == id) {
        return Some(Stack::Material { key: m.key, count });
    }
    data::ITEMS
        .iter()
        .find(|i| i.key == id)
        .map(|i| Stack::Gear(Gear::new(i.key)))
}

/// The items the creative menu shows, in the menu's order (`menu_key`): by category, then sets of similar things
/// together. Ids are unique and end the key, so the order is total and the same on every run.
pub fn by_id() -> Vec<Listing> {
    sorted().to_vec()
}

/// The sorted list, built once: the catalog never changes while the game runs.
fn sorted() -> &'static [Listing] {
    static SORTED: std::sync::OnceLock<Vec<Listing>> = std::sync::OnceLock::new();
    SORTED.get_or_init(|| {
        let mut listed = items();
        listed.sort_by_cached_key(menu_key);
        listed
    })
}

/// The grid's contents for a category tab and a search. `None` is the All view. The search is case-insensitive and
/// matches the shown name or the id, so `stone` finds `Stone` and `orvale:stone`. An empty search matches everything.
/// The order is `by_id`; within a search, names that start with it come before names that merely contain it.
/// The menu asks for this many times a frame (tab counts, the search count, the grid), so the answer is kept for the
/// last few (tab, search) pairs and handed out as a shared list. Nothing is rebuilt while a menu just sits open.
pub fn shown(category: Option<Category>, search: &str) -> std::sync::Arc<Vec<Listing>> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    type Key = (Option<u8>, String);
    static CACHE: Mutex<Option<HashMap<Key, Arc<Vec<Listing>>>>> = Mutex::new(None);
    let key: Key = (category.map(|c| c as u8), search.trim().to_lowercase());
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some(hit) = map.get(&key) {
        return Arc::clone(hit);
    }
    let needle = &key.1;
    let list: Vec<Listing> = sorted()
        .iter()
        .filter(|l| category.is_none_or(|c| l.category == c))
        .filter(|l| {
            needle.is_empty()
                || l.name.to_lowercase().contains(needle.as_str())
                || l.id.to_lowercase().contains(needle.as_str())
        })
        .cloned()
        .collect();
    let mut list = list;
    if !needle.is_empty() {
        // Stable: each group keeps the menu order. A whole word at the start comes first.
        list.sort_by_key(|l| {
            let n = l.name.to_lowercase();
            !(n.starts_with(needle.as_str()) || n.contains(&format!(" {needle}")))
        });
    }
    // Typing walks through many searches; start over rather than let the map grow without bound.
    if map.len() >= 64 {
        map.clear();
    }
    let list = Arc::new(list);
    map.insert(key, Arc::clone(&list));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_id_is_sorted_and_covers_every_item() {
        let listed = by_id();
        assert_eq!(listed.len(), items().len());
        assert!(listed.windows(2).all(|w| menu_key(&w[0]) < menu_key(&w[1])));
    }

    #[test]
    fn the_all_view_shows_everything_in_menu_order() {
        assert_eq!(*shown(None, ""), by_id());
    }

    #[test]
    fn a_category_tab_shows_only_its_items() {
        let blocks = shown(Some(Category::Blocks), "");
        assert!(!blocks.is_empty());
        assert!(blocks.iter().all(|l| l.category == Category::Blocks));
        assert!(!shown(Some(Category::Equipment), "").is_empty());
    }

    #[test]
    fn search_is_case_insensitive_and_matches_name_or_id() {
        let by_name = shown(None, "OAK AXE");
        assert!(by_name.iter().any(|l| l.name == "Oak Axe"));
        assert!(shown(None, "orvale:oak_axe")
            .iter()
            .any(|l| l.name == "Oak Axe"));
        assert!(shown(None, "zzz-no-such-item").is_empty());
    }

    /// Every registered block, material and gear piece is in the list, in a category.
    #[test]
    fn every_registered_item_is_in_a_creative_category() {
        let listed = items();
        for entry in catalog::all() {
            let is_item = match entry.kind {
                // Retired blocks are kept for saves, not offered (see `ids::RETIRED_BLOCKS`).
                Kind::Block if crate::ids::is_retired(entry.name) => false,
                Kind::Block if is_axis_name(entry.name) => false,
                Kind::Block
                    if crate::leaf_types::item_of(entry.name).is_some_and(|i| i != entry.name) =>
                {
                    false
                }
                Kind::Block => item_block(entry.name).is_some_and(is_item_state),
                Kind::Material | Kind::Gear => true,
                _ => false,
            };
            if is_item {
                let id = entry.id();
                assert!(
                    listed.iter().any(|l| l.id == id),
                    "{id} is registered but missing from the creative menu"
                );
            }
        }
    }

    /// Every listed item can be put in the bag, and a listed block puts down as a block.
    #[test]
    fn every_listed_item_makes_a_bag_stack() {
        for l in items() {
            let stack = stack_for(&l.id, 64)
                .unwrap_or_else(|| panic!("{} is listed but makes no stack", l.id));
            if l.category == Category::Blocks {
                assert!(
                    crate::gameplay::inventory::placed_block(&stack).is_some(),
                    "{} is a block that does not place",
                    l.id
                );
            }
        }
        assert!(stack_for("orvale:not_an_item", 1).is_none());
    }

    /// Every listed item that puts down a block puts down its own block, and holds the model of that block: the held
    /// model is `block_look` of the placed id, so what is in the hand is the block that lands in the world. The one
    /// named exception is a log, which goes down as the trunk block (see `inventory::placed_as`).
    #[test]
    fn every_placeable_item_places_its_own_block_and_holds_its_model() {
        use crate::blocks;
        use crate::gameplay::inventory::placed_block;
        use crate::item_look;
        let mut checked = 0;
        let mut wrong_model = Vec::new();
        for l in items() {
            let stack = stack_for(&l.id, 1).unwrap();
            let Some(placed) = placed_block(&stack) else {
                continue;
            };
            checked += 1;
            let bare = ids::bare(&l.id);
            // A cherry is planted as a young cherry bush; it holds the cherry, not the bush.
            if l.id == crate::cherry_bush::CHERRY {
                assert_eq!(placed, crate::cherry_bush::stage_id(0));
                continue;
            }
            let want = if bare == "oak_log" { "trunk" } else { bare };
            assert_eq!(
                blocks::def(placed).map(|d| d.name),
                Some(want),
                "{} places the wrong block",
                l.id
            );
            let held = item_look::of(&stack);
            let block = item_look::block_look(placed);
            if held.pieces != block.pieces || held.form != block.form {
                wrong_model.push(l.id.clone());
            }
        }
        assert!(checked > 40, "only {checked} placeable items were checked");
        assert!(
            wrong_model.is_empty(),
            "held model differs from the placed block's model: {wrong_model:?}"
        );
    }

    /// Air and water are terrain, not items: they never appear in the menu, and no stack is made for them.
    #[test]
    fn air_and_water_are_not_creative_items() {
        let listed = items();
        assert!(!listed
            .iter()
            .any(|l| l.id == "orvale:air" || l.id == "orvale:water"));
        assert!(stack_for("orvale:air", 1).is_none());
        assert!(stack_for("orvale:water", 1).is_none());
    }

    /// A chest, an anvil and a furnace are one item each, whatever their facing or state.
    #[test]
    fn a_stateful_block_is_one_creative_item() {
        let listed = items();
        for family in ["chest", "anvil", "furnace", "enchanting_table"] {
            // Its own states ("chest_w", "anvil_z", "furnace_lit") start with the name; other items ("chestplate") do not
            // continue with an underscore.
            let n = listed
                .iter()
                .filter(|l| {
                    let rest = l.id.strip_prefix("orvale:").unwrap_or(&l.id);
                    rest == family
                        || rest
                            .strip_prefix(family)
                            .is_some_and(|r| r.starts_with('_'))
                })
                .count();
            assert_eq!(n, 1, "{family} is listed {n} times");
        }
    }

    /// The list has no duplicates and no empty names.
    #[test]
    fn creative_list_has_unique_ids_and_names() {
        let listed = items();
        let mut ids: Vec<&str> = listed.iter().map(|l| l.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), listed.len());
        assert!(listed.iter().all(|l| !l.name.is_empty()));
    }

    /// Every category the registry fills holds something.
    #[test]
    fn the_filled_categories_are_not_empty() {
        let listed = items();
        for cat in Category::ALL {
            assert!(
                listed.iter().any(|l| l.category == cat),
                "{} has no items",
                cat.label()
            );
        }
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    /// The kept answer is the same list a fresh filter of `by_id` gives, for every tab and a few searches, twice.
    #[test]
    fn the_kept_list_matches_a_fresh_filter() {
        let tabs = [
            None,
            Some(Category::Blocks),
            Some(Category::Tools),
            Some(Category::Food),
        ];
        for _ in 0..2 {
            for tab in tabs {
                for search in ["", "  Oak ", "STONE", "zzz-none"] {
                    let needle = search.trim().to_lowercase();
                    let mut fresh: Vec<Listing> = by_id()
                        .into_iter()
                        .filter(|l| tab.is_none_or(|c| l.category == c))
                        .filter(|l| {
                            needle.is_empty()
                                || l.name.to_lowercase().contains(&needle)
                                || l.id.to_lowercase().contains(&needle)
                        })
                        .collect();
                    if !needle.is_empty() {
                        fresh.sort_by_key(|l| {
                            let n = l.name.to_lowercase();
                            !(n.starts_with(needle.as_str()) || n.contains(&format!(" {needle}")))
                        });
                    }
                    assert_eq!(*shown(tab, search), fresh);
                }
            }
        }
    }
}

#[cfg(test)]
mod banner_list_tests {
    #[test]
    fn every_banner_colour_is_in_the_creative_list() {
        let items = super::items();
        for (_, names) in crate::blocks::BANNERS.iter() {
            assert!(
                items.iter().any(|l| crate::ids::bare(&l.id) == names[0]),
                "{} missing",
                names[0]
            );
            assert_eq!(super::block_category(names[0]), super::Category::Decor);
        }
    }
}

#[cfg(test)]
mod cloth_recipe_tests {
    #[test]
    fn tattered_cloth_makes_cloth() {
        assert!(crate::gameplay::recipe::all()
            .iter()
            .any(|r| r.key == "cloth_from_tattered_cloth"));
    }
}

#[cfg(test)]
mod order_tests {
    use super::*;

    fn names(cat: Category) -> Vec<String> {
        shown(Some(cat), "")
            .iter()
            .map(|l| ids::bare(&l.id).to_string())
            .collect()
    }
    fn pos(v: &[String], n: &str) -> usize {
        v.iter()
            .position(|x| x == n)
            .unwrap_or_else(|| panic!("{n} missing"))
    }

    #[test]
    fn food_is_food_and_special_is_gone() {
        let food = names(Category::Food);
        for n in [
            "wheat",
            "raw_cod",
            "cooked_cod",
            "raw_venison",
            "wheat_seeds",
            "barley",
            "barley_seeds",
            "wheat_flour",
            "barley_flour",
            "wheat_bread",
            "barley_bread",
            "cherry",
            "egg",
            "raw_chicken",
            "cooked_pork",
        ] {
            assert!(food.contains(&n.to_string()), "{n}");
        }
        assert!(!names(Category::Materials)
            .iter()
            .any(|n| n.starts_with("raw_")));
        assert!(names(Category::Materials).contains(&"ember".to_string()));
        assert!(pos(&food, "raw_cod") + 1 == pos(&food, "cooked_cod"));
    }

    #[test]
    fn ammo_sits_with_the_bow_and_colours_run_in_order() {
        let tools = names(Category::Tools);
        let bow = pos(&tools, "oak_bow");
        assert!(pos(&tools, "arrow") == bow + 1);
        assert!(pos(&tools, "white_tipped_arrow") == bow + 2);
        assert!(pos(&tools, "pink_tipped_arrow") == bow + 17);
        let decor = names(Category::Decor);
        assert!(pos(&decor, "white_bed") < pos(&decor, "pink_bed"));
        assert!(
            pos(&decor, "pink_bed") < pos(&decor, "white_banner")
                || pos(&decor, "pink_carpet") < pos(&decor, "white_bed")
        );
    }

    #[test]
    fn a_wood_set_is_together_and_armor_is_by_set() {
        let b = names(Category::Blocks);
        let p = pos(&b, "spruce_log");
        assert_eq!(pos(&b, "spruce_plank"), p + 1);
        assert_eq!(pos(&b, "spruce_plank_slab"), p + 2);
        assert_eq!(pos(&b, "spruce_fence_gate"), p + 5);
        assert_eq!(pos(&b, "spruce_door"), p + 6);
        let a = names(Category::Armor);
        assert_eq!(a.len(), 36);
        assert_eq!(pos(&a, "slate_boots"), pos(&a, "slate_helmet") + 3);
        assert!(!names(Category::Equipment)
            .iter()
            .any(|n| n.ends_with("_helmet")));
    }
}
