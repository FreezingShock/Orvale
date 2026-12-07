//! The creative menu's item list. It is built from the content registry (`catalog::all`), so a new block, material
//! or gear piece appears in the menu with no hand edit. The `/give` command reads the same list through `find`.
//!
//! Each registry entry lands in exactly one category. The match below is exhaustive on `Layer`, so a new kind of gear
//! fails to build until it is given a category. The test at the bottom fails if any registered item is missing.
use crate::catalog::{self, Kind};
use crate::gameplay::data;
use crate::gameplay::inventory::{item_block, Stack};
use crate::gameplay::item::{Gear, Layer};
use crate::ids;

/// A creative menu category: one slot on the top row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Blocks,
    Decor,
    Tools,
    Armour,
    Trinkets,
    Food,
    Materials,
    Special,
}

impl Category {
    /// The categories in the order the menu shows them.
    pub const ALL: [Category; 8] = [
        Category::Blocks,
        Category::Decor,
        Category::Tools,
        Category::Armour,
        Category::Trinkets,
        Category::Food,
        Category::Materials,
        Category::Special,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Category::Blocks => "Blocks",
            Category::Decor => "Decor",
            Category::Tools => "Tools",
            Category::Armour => "Armour",
            Category::Trinkets => "Trinkets",
            Category::Food => "Food",
            Category::Materials => "Materials",
            Category::Special => "Special",
        }
    }
}

/// One item in the creative menu: its canonical id (`orvale:<name>`), its shown name and its category.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub id: String,
    pub name: String,
    pub category: Category,
}

/// The category of a gear piece by its layer. Exhaustive: a new `Layer` must be placed here.
pub const fn gear_category(layer: Layer) -> Category {
    match layer {
        Layer::Tool(_) | Layer::Break(_) => Category::Tools,
        Layer::Armour(_) => Category::Armour,
        Layer::Accessory(_) => Category::Trinkets,
    }
}

/// The category of a block by its table name. Flowers, plants, lamps and fittings are Decor; the wheat block is Food.
/// Everything else is a Block.
pub fn block_category(name: &str) -> Category {
    match name {
        "lantern" | "glow_stone" | "rose" | "flower_yellow" | "flower_blue" | "poppy"
        | "grass_tuft" | "tall_grass" | "bush" | "mushroom" | "pebble" | "timber_frame"
        | "whitewash" | "tile" | "marble" => Category::Decor,
        "wheat" => Category::Food,
        _ => Category::Blocks,
    }
}

/// The category of a material by its shown name. Grain is edible; a sapling is a plant, so it is Decor.
pub fn material_category(name: &str) -> Category {
    match name {
        "Grain" => Category::Food,
        "Sapling" => Category::Decor,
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
            Kind::Block => item_block(entry.name).map(|_| Listing {
                id: entry.id(),
                name: title(entry.name),
                category: block_category(entry.name),
            }),
            Kind::Material => {
                let def = data::MATERIALS
                    .iter()
                    .find(|m| ids::bare(m.key) == entry.name)?;
                Some(Listing {
                    id: entry.id(),
                    name: def.name.to_string(),
                    category: material_category(def.name),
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

/// The items the creative menu shows, ordered by id, as the menu's grid reads them. Ids are unique, so the order is
/// total and the same on every run.
pub fn by_id() -> Vec<Listing> {
    let mut listed = items();
    listed.sort_by(|a, b| a.id.cmp(&b.id));
    listed
}

/// The grid's contents for a category tab and a search. `None` is the All view. The search is case-insensitive and
/// matches the shown name or the id, so `stone` finds `Stone` and `orvale:stone`. An empty search matches everything.
/// The order is `by_id`.
pub fn shown(category: Option<Category>, search: &str) -> Vec<Listing> {
    let needle = search.trim().to_lowercase();
    by_id()
        .into_iter()
        .filter(|l| category.is_none_or(|c| l.category == c))
        .filter(|l| {
            needle.is_empty()
                || l.name.to_lowercase().contains(&needle)
                || l.id.to_lowercase().contains(&needle)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_id_is_sorted_and_covers_every_item() {
        let listed = by_id();
        assert_eq!(listed.len(), items().len());
        assert!(listed.windows(2).all(|w| w[0].id < w[1].id));
    }

    #[test]
    fn the_all_view_shows_everything_in_id_order() {
        assert_eq!(shown(None, ""), by_id());
    }

    #[test]
    fn a_category_tab_shows_only_its_items() {
        let blocks = shown(Some(Category::Blocks), "");
        assert!(!blocks.is_empty());
        assert!(blocks.iter().all(|l| l.category == Category::Blocks));
        assert!(shown(Some(Category::Armour), "").is_empty());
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
                Kind::Block => item_block(entry.name).is_some(),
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

    /// The categories the registry fills each hold something. Armour is left out on purpose: no armour piece is
    /// registered yet (`data::ITEMS` has none), so that category is empty until content adds one. Special is left
    /// out too: nothing is tagged for it yet.
    #[test]
    fn the_filled_categories_are_not_empty() {
        let listed = items();
        for cat in [
            Category::Blocks,
            Category::Decor,
            Category::Food,
            Category::Tools,
            Category::Trinkets,
            Category::Materials,
        ] {
            assert!(
                listed.iter().any(|l| l.category == cat),
                "{} has no items",
                cat.label()
            );
        }
    }
}
