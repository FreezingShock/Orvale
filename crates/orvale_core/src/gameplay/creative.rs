//! The creative menu's item list. It is built from the content registry (`catalog::all`), so a new block, material
//! or gear piece appears in the menu with no hand edit. The `/give` command reads the same list through `find`.
//!
//! Each registry entry lands in exactly one category. The match below is exhaustive on `Layer`, so a new kind of gear
//! fails to build until it is given a category. The test at the bottom fails if any registered item is missing.
use crate::catalog::{self, Kind};
use crate::gameplay::data;
use crate::gameplay::item::Layer;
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
            Kind::Block => Some(Listing {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Every registered block, material and gear piece is in the list, in a category.
    #[test]
    fn every_registered_item_is_in_a_creative_category() {
        let listed = items();
        for entry in catalog::all() {
            if matches!(entry.kind, Kind::Block | Kind::Material | Kind::Gear) {
                let id = entry.id();
                assert!(
                    listed.iter().any(|l| l.id == id),
                    "{id} is registered but missing from the creative menu"
                );
            }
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
