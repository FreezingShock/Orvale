//! The Hearthbook's Recipe Book: every recipe, sorted into the five skills plus General. Each recipe says where
//! its ingredients come from (`source`), and a test makes sure every ingredient has one. Enchanting and Carpentry
//! have no recipes yet, so they are not categories.
use super::collections::Cat;
use super::{recipe_slot, Slot};
use crate::gameplay::action::Action;
use crate::gameplay::item::Layer;
use crate::gameplay::profile::Profile;
use crate::gameplay::recipe::{self, Makes, Recipe};
use terrane_core::registry::Tool;

/// The category a recipe belongs to: a tool goes with its action's skill, a break tool with its block class, and
/// a block or material with the skill that gathers its ingredients.
pub fn category(r: &Recipe) -> Cat {
    match r.makes {
        Makes::Gear(key) => match crate::gameplay::data::item(key).map(|i| i.layer) {
            Some(Layer::Tool(a)) => match a {
                Action::Chop | Action::Forage => Cat::Foraging,
                Action::Mine => Cat::Mining,
                Action::Fish => Cat::Fishing,
                Action::Fight => Cat::Combat,
                Action::Craft => Cat::General,
            },
            Some(Layer::Break(Tool::Pick)) => Cat::Mining,
            Some(Layer::Break(Tool::Axe)) => Cat::Foraging,
            Some(Layer::Break(Tool::Hoe)) => Cat::Farming,
            Some(Layer::Break(_)) => Cat::Mining,
            Some(Layer::Accessory(_)) => Cat::Farming,
            Some(Layer::Armour(_)) | None => Cat::General,
        },
        Makes::Items { key, .. } => match key {
            "plank" | "orvale:stick" => Cat::Foraging,
            k if k.ends_with("_plank") => Cat::Foraging,
            "brick" | "chiselled_stone" => Cat::Mining,
            _ => Cat::General,
        },
    }
}

/// Where an ingredient comes from, for the recipe's tooltip. `None` for an ingredient with no source yet.
pub fn source(key: &str) -> Option<&'static str> {
    Some(match key {
        "orvale:oak_log" => "Chop trees",
        "orvale:sap" => "Trunks (one break in four)",
        "orvale:gem_dust" => "Glow stone (one break in three)",
        "orvale:stick" | "plank" | "glass" => "Crafted in the 2 by 2 grid",
        "stone" | "cobble" => "Break stone",
        "iron_ore" => "Mine iron ore in the first ring",
        "sand" => "Break sand",
        // The carpentry set's ingredients: blocks that drop themselves, and the planks a recipe or a village gives.
        "birch" => "Chop birch trees",
        "birch_plank" => "Crafted from a birch log",
        "spruce_log" => "Chop spruce trees",
        "spruce_plank" => "Crafted from a spruce log",
        "maple_log" => "Chop maple trees",
        "maple_plank" => "Crafted from a maple log",
        "acacia_log" => "Chop acacia trees",
        "acacia_plank" => "Crafted from a acacia log",
        "willow_log" => "Chop willow trees",
        "willow_plank" => "Crafted from a willow log",
        "palm_log" => "Chop palm trees",
        "palm_plank" => "Crafted from a palm log",
        "dark_plank" => "Break a village building",
        "grass" | "forest_grass" | "pine_grass" => "Dig grass",
        "dirt" | "peat" | "packed_earth" => "Dig earth",
        "snow" | "gravel" | "path" => "Dig it up",
        "mossy_cobble" | "dark_stone" | "sandstone" => "Break the stone",
        "clay" => "Dig the riverbank",
        // Alloys: smelted in the furnace from the ore plan's tiers 4 to 6 (`gameplay/smelting.rs`).
        "orvale:sunbrass_ingot" | "orvale:azure_steel_ingot" | "orvale:glow_steel_ingot" => {
            "Smelt in the furnace (alloy)"
        }
        "orvale:rime_diamond_ingot" => "Cold-forge a Glow Steel Ingot with a Diamond",
        "orvale:verdant_ingot" => "Smelt a Rime Diamond Ingot with an Emerald",
        "orvale:iron_bars" => "Break iron ore",
        "orvale:diamond" => "Rare bonus from gravel and dark stone (Deepdelve floor)",
        _ => return None,
    })
}

/// The recipes the player has not found yet: they show greyed, with what reveals them.
const UNKNOWN: [(&str, &str, Cat, &str); 3] = [
    (
        "sickle",
        "Honey Sickle",
        Cat::Farming,
        "Honey collection Tier I",
    ),
    ("rod", "Pearl Rod", Cat::Fishing, "Pearl collection Tier I"),
    (
        "wool",
        "Mossweave Vest",
        Cat::Farming,
        "Wool collection Tier II",
    ),
];

/// Every recipe as a slot, with its category: the known ones first, then the unknown ones.
fn entries(p: &Profile) -> Vec<(Cat, Slot)> {
    let mut out: Vec<(Cat, Slot)> = recipe::all()
        .iter()
        .map(|r| {
            // A recipe stays hidden until the player has obtained one of its materials (`recipe::sync_unlocks`).
            if !p.collections.recipe_unlocked(r.key) {
                let first = r.ingredients.first().map_or("a material", |&(k, _)| k);
                let s = Slot::new("recipes", "Unknown", "Unknown", "A recipe still to find.")
                    .line("Reveals at", format!("Obtain {}", recipe::kind_name(first)))
                    .locked();
                return (category(r), s);
            }
            let mut s = recipe_slot(r, p);
            let gathered: Vec<&str> = r
                .ingredients
                .iter()
                .filter_map(|&(k, _)| source(k))
                .collect();
            if !gathered.is_empty() {
                s = s.line("Gathered by", gathered.join("; "));
            }
            (category(r), s)
        })
        .collect();
    for (sp, n, cat, how) in UNKNOWN {
        out.push((
            cat,
            Slot::new(sp, n, "Unknown", "A recipe still to find.")
                .line("Reveals at", how)
                .locked(),
        ));
    }
    out
}

/// Known and total recipes in a category.
pub fn counts(p: &Profile, cat: Cat) -> (usize, usize) {
    let es = entries(p);
    let in_cat: Vec<&Slot> = es
        .iter()
        .filter(|(c, _)| *c == cat)
        .map(|(_, s)| s)
        .collect();
    (in_cat.iter().filter(|s| !s.locked).count(), in_cat.len())
}

/// The recipes of one category, in order.
pub fn items(p: &Profile, cat: Cat) -> Vec<Slot> {
    entries(p)
        .into_iter()
        .filter(|(c, _)| *c == cat)
        .map(|(_, s)| s)
        .collect()
}

/// The Recipe Book's categories: one slot each, known and total under it.
pub fn grid(p: &Profile) -> (Vec<(&'static str, String)>, Vec<Slot>) {
    let all = entries(p);
    let known = all.iter().filter(|(_, s)| !s.locked).count();
    let slots = Cat::RECIPES
        .into_iter()
        .map(|cat| {
            let (k, t) = counts(p, cat);
            // The counts live in the tooltip's lines, not as a label under the slot.
            Slot::new(cat.sprite(), cat.name(), "", cat.blurb())
                .line("Known", k.to_string())
                .line("Recipes", t.to_string())
                .lit(t > 0 && k == t)
                .opens_category(cat)
        })
        .collect();
    (vec![("Known", format!("{known} / {}", all.len()))], slots)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ingredient of every recipe has a source, so no recipe asks for something nothing gives.
    #[test]
    fn every_recipe_ingredient_has_a_drop_source() {
        for r in recipe::all() {
            for &(key, _) in r.ingredients {
                assert!(
                    source(key).is_some(),
                    "{} needs {key}, which has no source",
                    r.name
                );
            }
        }
    }

    #[test]
    fn every_recipe_and_unknown_sits_in_a_recipe_category() {
        let p = Profile::default();
        let total: usize = Cat::RECIPES.iter().map(|&c| counts(&p, c).1).sum();
        assert_eq!(total, entries(&p).len());
        for (c, _) in entries(&p) {
            assert!(Cat::RECIPES.contains(&c), "{c:?} is not a recipe category");
        }
    }
}
