//! What an item is, in caps, for the bottom line of a tooltip: a material is a BLOCK, a tool is the tool's
//! name (an axe for Chop, a sword for Fight), armour is its piece and an accessory is a CHARM.
//!
//! The tooltip's bottom line is `line`: the rarity, then the kind, e.g. "RARE BLOCK" or "COMMON SWORD".

use terrane_core::registry::Tool;

use super::action::Action;
use super::inventory::Stack;
use super::item::{Armour, Layer};
use super::rarity;

/// The kind of a stack, in caps.
pub fn kind(stack: &Stack) -> &'static str {
    match stack {
        Stack::Material { .. } => "BLOCK",
        Stack::Gear(gear) => match gear.def().map(|d| d.layer) {
            Some(Layer::Tool(action)) => tool_kind(action),
            Some(Layer::Break(class)) => break_kind(class),
            Some(Layer::Armour(piece)) => armour_kind(piece),
            Some(Layer::Accessory(_)) => "CHARM",
            None => "ITEM",
        },
    }
}

/// The tool a break tool is, for its class of block.
pub const fn break_kind(class: Tool) -> &'static str {
    match class {
        Tool::Pick => "PICKAXE",
        Tool::Axe => "AXE",
        Tool::Shovel => "SHOVEL",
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
    use crate::gameplay::item::Gear;

    #[test]
    fn a_material_is_a_block_and_gem_dust_is_rare() {
        let dust = Stack::Material {
            key: "orvale:gem_dust",
            count: 1,
        };
        assert_eq!(line(&dust), "RARE BLOCK");
        let log = Stack::Material {
            key: "orvale:oak_log",
            count: 9,
        };
        assert_eq!(line(&log), "COMMON BLOCK");
    }

    #[test]
    fn a_tool_is_named_for_its_action() {
        assert_eq!(
            line(&Stack::Gear(Gear::new("orvale:oak_axe"))),
            "COMMON AXE"
        );
        assert_eq!(tool_kind(Action::Fight), "SWORD");
    }
}
