//! What an item is, in caps, for the bottom line of a tooltip: a block is BLOCK, a resource is MATERIAL, a tool is
//! the tool's name (an axe for Chop, a sword for Fight), armour is its piece and an accessory is a CHARM.
//!
//! The tooltip's bottom line is `line`: the rarity, then the kind, e.g. "RARE BLOCK" or "COMMON SWORD".

use terrane_core::registry::Tool;

use super::action::Action;
use super::inventory::placed_block;
use super::inventory::Stack;
use super::item::{Armour, Layer, Trinket};
use super::rarity;

/// The kind of a stack, in caps.
pub fn kind(stack: &Stack) -> &'static str {
    match stack {
        Stack::Material { .. } => material_kind(stack),
        Stack::Gear(gear) => match gear.def().map(|d| d.layer) {
            Some(Layer::Tool(Action::Fight))
                if super::weapons::kind_of(gear.item) == super::weapons::Kind::Spear =>
            {
                "SPEAR"
            }
            Some(Layer::Tool(action)) => tool_kind(action),
            Some(Layer::Break(class)) => break_kind(class),
            Some(Layer::Armour(piece)) => armour_kind(piece),
            Some(Layer::Accessory(slot)) => trinket_kind(slot),
            Some(Layer::Talisman) => "TALISMAN",
            Some(Layer::Companion) => "COMPANION",
            Some(Layer::Book) => "BOOK",
            Some(Layer::Bow) => "BOW",
            // Gear that has no definition is never made by the game; the audit test keeps every real piece named.
            None => "GEAR",
        },
    }
}

/// A material stack is a BLOCK when the bag puts it down as a block (a log, a stone). A resource such as Gem
/// Dust, Ruby or Grain has no block form, so it is a MATERIAL.
pub fn material_kind(stack: &Stack) -> &'static str {
    // Anything that can be eaten reads as FOOD, even when the bag could also put it down (a cherry).
    if let Stack::Material { key, .. } = stack {
        if crate::food::of(key).is_some() {
            return "FOOD";
        }
    }
    if let Stack::Material { key, .. } = stack {
        let key = crate::banner_designs::base_key(key);
        if is_tool_item(key) {
            return "TOOL";
        }
        if super::super::bow::arrow_def(key).is_some() {
            return "AMMO";
        }
    }
    // Seeds and saplings are put down but used up (they become a plant), so they are CONSUMABLE, not BLOCK.
    if is_plantable(stack) {
        return "CONSUMABLE";
    }
    match placed_block(stack) {
        Some(_) => "BLOCK",
        // A resource that goes into a recipe is a MATERIAL; one nothing crafts with (seeds, tonics) is used up.
        None if super::recipe::is_ingredient(match stack {
            Stack::Material { key, .. } => crate::banner_designs::base_key(key),
            Stack::Gear(g) => g.item,
        }) =>
        {
            "MATERIAL"
        }
        // Used up for an effect (fertilizer, bone meal, an XP bottle): CONSUMABLE. Every other resource is a MATERIAL.
        None if is_used_up(match stack {
            Stack::Material { key, .. } => crate::banner_designs::base_key(key),
            Stack::Gear(g) => g.item,
        }) =>
        {
            "CONSUMABLE"
        }
        None => "MATERIAL",
    }
}

/// The dye colour of a coloured item (a dyed bed, wool, carpet, banner, stained glass or pane, or a dye), which earns the COLORFUL tag.
pub fn dye_colour(stack: &Stack) -> Option<[u8; 3]> {
    match stack {
        Stack::Material { key, .. } => super::tip_blocks::dye_rgb(key),
        Stack::Gear(_) => None,
    }
}

/// Whether the stack is an ingredient of any recipe, so its tooltip carries a yellow MATERIAL label. Blocks, foods
/// and resources all count; derived from the recipe tables (`recipe::is_ingredient`).
pub fn is_ingredient(stack: &Stack) -> bool {
    match stack {
        Stack::Material { key, .. } => {
            super::recipe::is_ingredient(crate::banner_designs::base_key(key))
        }
        Stack::Gear(g) => super::recipe::is_ingredient(g.item),
    }
}

/// Tools that are materials in the bag (no gear definition): knives, a rod, a bucket, shears. One to a slot.
pub fn is_tool_item(key: &str) -> bool {
    let k = key.strip_prefix("orvale:").unwrap_or(key);
    crate::cooking::is_knife(key)
        || matches!(k, "fishing_rod" | "bucket" | "water_bucket" | "shears")
}

/// Items used up for an effect when used.
fn is_used_up(key: &str) -> bool {
    let k = key.strip_prefix("orvale:").unwrap_or(key);
    matches!(
        k,
        "fertilizer" | "bone_meal" | "xp_bottle" | "experience_bottle"
    )
}

/// Whether the stack is a seed or a sapling: placed to grow, and gone once placed.
pub fn is_plantable(stack: &Stack) -> bool {
    let Stack::Material { key, .. } = stack else {
        return false;
    };
    let key = crate::banner_designs::base_key(key);
    crate::farming::is_seed(key)
        || (0..crate::saplings::KINDS.len())
            .any(|k| crate::ids::bare(crate::saplings::item(k)) == crate::ids::bare(key))
}

/// Whether the stack comes from the living world, so its tooltip gets a green NATURE pill: seeds and saplings, and
/// any item that places a leaf or plant block (leaves, ferns, bushes, flowers, mushrooms, crops, vines, and the like).
/// Derived from the block's material, so a new plant block needs no list edit.
pub fn is_nature(stack: &Stack) -> bool {
    if is_plantable(stack) {
        return true;
    }
    let Stack::Material { key, .. } = stack else {
        return false;
    };
    if crate::farming::bloom_flowers().any(|f| f == crate::ids::bare(key)) {
        return true;
    }
    placed_block(stack)
        .and_then(crate::blocks::def)
        .is_some_and(|d| {
            matches!(
                d.material,
                terrane_core::registry::Material::Leaf | terrane_core::registry::Material::Plant
            )
        })
}

/// The tool a break tool is, for its class of block.
pub const fn break_kind(class: Tool) -> &'static str {
    match class {
        Tool::Pick => "PICKAXE",
        Tool::Axe => "AXE",
        Tool::Shovel => "SHOVEL",
        Tool::Hoe => "HOE",
        Tool::Hand => "TOOL",
    }
}

/// The tool an action is done with.
pub const fn tool_kind(action: Action) -> &'static str {
    match action {
        Action::Chop => "AXE",
        Action::Mine => "PICKAXE",
        Action::Forage => "SICKLE",
        Action::Fish => "ROD",
        Action::Fight => "SWORD",
        Action::Craft => "HAMMER",
    }
}

/// The kind of a trinket, by the slot it is worn in.
pub const fn trinket_kind(slot: Trinket) -> &'static str {
    match slot {
        Trinket::Necklace => "NECKLACE",
        Trinket::Cloak => "CLOAK",
        Trinket::Belt => "BELT",
        Trinket::Gloves => "GLOVES",
    }
}

const fn armour_kind(piece: Armour) -> &'static str {
    match piece {
        Armour::Helmet => "HELMET",
        Armour::Chestplate => "CHESTPLATE",
        Armour::Leggings => "LEGGINGS",
        Armour::Boots => "BOOTS",
    }
}

/// The tooltip's bottom line: the rarity, then the kind, in caps. "RARE BLOCK", "COMMON SWORD".
pub fn line(stack: &Stack) -> String {
    format!(
        "{} {}",
        rarity::of(stack).name().to_uppercase(),
        kind(stack)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;
    use crate::gameplay::item::Gear;

    #[test]
    fn ingredients_come_from_the_recipe_tables() {
        let log = Stack::Material {
            key: "orvale:oak_log",
            count: 1,
        };
        assert!(is_ingredient(&log));
        let cooked = Stack::Material {
            key: "orvale:cooked_venison",
            count: 1,
        };
        assert!(!is_ingredient(&cooked) || kind(&cooked) == "FOOD");
        for r in super::super::recipe::list() {
            for &(k, _) in r.ingredients {
                if k != super::super::inventory::ANY_LOG {
                    assert!(super::super::recipe::is_ingredient(k), "{k}");
                }
            }
        }
    }

    #[test]
    fn knives_are_tools_one_to_a_slot() {
        for k in [
            "orvale:iron_knife",
            "orvale:gold_knife",
            "orvale:diamond_knife",
            "orvale:shears",
        ] {
            let st = Stack::Material { key: k, count: 1 };
            assert_eq!(kind(&st), "TOOL", "{k}");
            assert_eq!(crate::gameplay::inventory::stack_limit(k), 1);
        }
        assert_eq!(
            crate::gameplay::inventory::stack_limit("orvale:oak_log"),
            99
        );
        let arrow = Stack::Material {
            key: "orvale:white_tipped_arrow",
            count: 1,
        };
        assert_eq!(kind(&arrow), "AMMO");
        let leather = Stack::Material {
            key: "orvale:leather",
            count: 1,
        };
        assert_eq!(kind(&leather), "MATERIAL");
    }

    #[test]
    fn seeds_and_saplings_are_consumable_and_nature() {
        for key in ["orvale:barley_seeds", "orvale:oak_sapling"] {
            let st = Stack::Material { key, count: 1 };
            assert_eq!(kind(&st), "CONSUMABLE", "{key}");
            assert!(is_nature(&st), "{key}");
        }
        let log = Stack::Material {
            key: "orvale:oak_log",
            count: 1,
        };
        assert!(!is_nature(&log));
        let leaf = crate::gameplay::creative::items()
            .iter()
            .filter_map(|l| crate::gameplay::inventory::item_block(crate::ids::bare(&l.id)))
            .filter(|&id| {
                crate::blocks::def(id)
                    .is_some_and(|d| d.material == terrane_core::registry::Material::Leaf)
            })
            .count();
        assert!(leaf > 0, "some leaf item exists to tag");
    }

    #[test]
    fn gem_dust_is_a_rare_material_and_a_log_is_a_block() {
        let dust = Stack::Material {
            key: "orvale:gem_dust",
            count: 1,
        };
        assert_eq!(line(&dust), "RARE MATERIAL");
        let log = Stack::Material {
            key: "orvale:oak_log",
            count: 9,
        };
        assert_eq!(line(&log), "COMMON BLOCK");
    }

    #[test]
    fn every_material_says_block_only_when_the_bag_puts_it_down() {
        for m in data::MATERIALS {
            let stack = Stack::Material {
                key: m.key,
                count: 1,
            };
            let placed = placed_block(&stack).is_some();
            let label = line(&stack);
            if crate::food::of(m.key).is_some() {
                assert!(label.ends_with(" FOOD"), "{} says {label}", m.key);
            } else if placed {
                assert!(label.ends_with(" BLOCK"), "{} says {label}", m.key);
            } else {
                let ok = [" MATERIAL", " CONSUMABLE", " TOOL", " AMMO"]
                    .iter()
                    .any(|w| label.ends_with(w));
                assert!(ok, "{} says {label}", m.key);
            }
        }
    }

    #[test]
    fn a_tool_is_named_for_its_action() {
        assert_eq!(
            line(&Stack::Gear(Gear::new("orvale:oak_axe"))),
            "COMMON AXE"
        );
        assert_eq!(tool_kind(Action::Fight), "SWORD");
    }

    #[test]
    fn every_item_and_material_has_a_real_type_label() {
        // No generic label: each definition names its kind, so the tooltip footer never reads ITEM or GEAR.
        for def in data::ITEMS {
            let stack = Stack::Gear(Gear::new(def.key));
            let kind = kind(&stack);
            assert!(
                kind != "ITEM" && kind != "GEAR",
                "{} has no type: {kind}",
                def.key
            );
        }
        for def in data::MATERIALS {
            let stack = Stack::Material {
                key: def.key,
                count: 1,
            };
            let kind = kind(&stack);
            assert!(
                ["MATERIAL", "CONSUMABLE", "BLOCK", "FOOD", "TOOL", "AMMO"].contains(&kind),
                "{} has no type: {kind}",
                def.key
            );
        }
    }
}
