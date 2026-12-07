//! The Workbench page's tooltips: what a grid cell, the output and a recommended recipe say when hovered. They reuse
//! the Hearthbook's slot builders, so the shared tooltip plate and the recipe lines match the Recipe Book.

use super::{item_sprite, recipe_slot, Slot};
use crate::gameplay::inventory::{item_block, Inventory};
use crate::gameplay::profile::Profile;
use crate::gameplay::recipe::{self, Recipe};
use crate::gameplay::workbench::{Cell, Suggestion};

/// A grid cell's tooltip: the kind, and how many the grid holds and the bag holds.
pub fn cell_slot(cell: Cell, bag: &Inventory) -> Slot {
    let block = item_block(cell.key).is_some();
    Slot::new(
        item_sprite(cell.key),
        recipe::kind_name(cell.key),
        if block { "Block" } else { "Material" },
        "Click to clear this cell. The bag keeps its items until you craft.",
    )
    .line("In grid", cell.count.to_string())
    .line("In bag", bag.count(cell.key).to_string())
}

/// The output's tooltip: the recipe, with what a shift-click would make now.
pub fn output_slot(r: &Recipe, p: &Profile, max: u32) -> Slot {
    let hint = match max {
        0 => "Nothing to make from the bag yet.".to_string(),
        1 => "Shift-click to craft from the bag.".to_string(),
        n => format!("Shift-click crafts up to {n} from the bag."),
    };
    recipe_slot(r, p).line("Craft", hint)
}

/// A recommended recipe's tooltip: the recipe, and the ingredients the bag is short of.
pub fn suggestion_slot(s: &Suggestion, p: &Profile) -> Slot {
    let slot = recipe_slot(&s.recipe, p).line("Craftable", s.craftable.to_string());
    if s.ready {
        return slot.line("Bag", "Holds every ingredient");
    }
    let short: Vec<String> = s
        .missing
        .iter()
        .map(|&(key, n)| format!("{n} {}", recipe::kind_name(key)))
        .collect();
    slot.line("Still needs", short.join(", "))
}
