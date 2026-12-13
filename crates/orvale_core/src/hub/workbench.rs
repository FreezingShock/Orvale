//! The Workbench page's tooltips: what a grid cell, the output and a recommended recipe say when hovered. They reuse
//! the Hearthbook's slot builders, so the shared tooltip plate and the recipe lines match the Recipe Book.

use super::{recipe_slot, Slot};
use crate::gameplay::profile::Profile;
use crate::gameplay::recipe::{self};
use crate::gameplay::workbench::Suggestion;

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
