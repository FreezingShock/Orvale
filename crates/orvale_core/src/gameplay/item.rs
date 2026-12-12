//! Items: materials, the gear layers (tools, armour, accessories) that stats and effects come from, and crafting.

use terrane_core::registry::Tool;

use super::action::Action;
use super::data;
use super::effect::Effect;
use super::inventory::{InvError, Inventory};

/// A material and how many of it, for example `("orvale:oak_log", 8)`.
pub type Cost = (&'static str, u32);

/// A material, as data. Its family is the stat line it belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialDef {
    pub key: &'static str,
    pub name: &'static str,
    pub family: super::stat::Family,
}

/// The four armour slots' pieces. The set bonus is not built yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Armour {
    Helmet,
    Chestplate,
    Leggings,
    Boots,
}

impl Armour {
    pub const ALL: [Armour; 4] = [
        Armour::Helmet,
        Armour::Chestplate,
        Armour::Leggings,
        Armour::Boots,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}

/// The four trinket slots, after SkyBlock's accessory names. Each takes one kind of trinket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trinket {
    Necklace,
    Cloak,
    Belt,
    Gloves,
}

impl Trinket {
    pub const ALL: [Trinket; 4] = [
        Trinket::Necklace,
        Trinket::Cloak,
        Trinket::Belt,
        Trinket::Gloves,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// The key a save file uses for this slot.
    pub const fn key(self) -> &'static str {
        match self {
            Trinket::Necklace => "necklace",
            Trinket::Cloak => "cloak",
            Trinket::Belt => "belt",
            Trinket::Gloves => "gloves",
        }
    }
}

/// Where a piece of gear goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// One tool per action. Its power sets the damage of each press of that action.
    Tool(Action),
    /// A pickaxe, axe or shovel: it breaks blocks of its class faster, and the blocks that need a tier of that
    /// class, at its tier (`ItemDef::tier`). It lives in the bag and the hotbar, and is never worn. `Tool::Hand` is
    /// not a break tool.
    Break(Tool),
    Armour(Armour),
    /// One of four trinket slots. Trinkets carry the custom effects.
    Accessory(Trinket),
    /// A talisman: never worn. It counts while carried in the Talismans bag or the Pack (`gameplay/talisman.rs`).
    Talisman,
    /// A companion: never worn. It counts while it is at your side in the Companions pen (`gameplay/companion.rs`).
    Companion,
    /// An enchanted book: never worn. It carries enchants from the table to the anvil (`gameplay/book.rs`).
    Book,
    /// A bow: right-click draws it, release looses an arrow from the bag (`crate::bow`). Held, never worn.
    Bow,
}

/// An item's definition: the kind of gear, not one piece of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemDef {
    pub key: &'static str,
    pub name: &'static str,
    pub layer: Layer,
    /// 1 to 3. Sets how strong a reforge prefix rolls.
    pub tier: u8,
    /// Press power for a tool. Zero for other layers.
    pub power: f32,
    /// What crafting uses.
    pub recipe: &'static [Cost],
    /// What a reforge uses: Gem Dust and the item's base material.
    pub reforge_cost: &'static [Cost],
    pub effects: &'static [Effect],
}

/// One piece of gear: which item it is, and its prefix once reforged.
#[derive(Clone, Debug, PartialEq)]
pub struct Gear {
    pub item: &'static str,
    pub prefix: Option<&'static str>,
    /// Enchantments, in table order (`enchant::sort`). Empty on new gear.
    pub enchants: Vec<super::enchant::Enchantment>,
}

impl Gear {
    /// A new piece of gear. The key is stored as the table has it (canonical), so a bare name still matches.
    pub fn new(item: &'static str) -> Self {
        let item = data::item(item).map_or(item, |def| def.key);
        Self {
            item,
            prefix: None,
            enchants: Vec::new(),
        }
    }

    /// The item's definition, or `None` if the key is not in the data.
    pub fn def(&self) -> Option<&'static ItemDef> {
        data::item(self.item)
    }
}

/// Crafts `key` from its recipe into a free bag slot, and returns that slot.
/// Materials are taken only when the whole recipe is there and a slot is free, so a failed craft
/// leaves the bag as it was.
pub fn craft(key: &'static str, inventory: &mut Inventory) -> Result<usize, InvError> {
    let def = data::item(key).ok_or(InvError::UnknownKey(key))?;
    // Work on a copy, so the recipe's materials can free a slot for the gear, and a failure
    // part-way leaves the real bag untouched.
    let mut trial = inventory.clone();
    trial.take_all(def.recipe)?;
    let slot = trial.add_gear(Gear::new(key))?;
    *inventory = trial;
    Ok(slot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::Stack;

    #[test]
    fn craft_takes_the_recipe_and_gives_gear() {
        let mut bag = Inventory::new(4);
        bag.add_material("orvale:oak_log", 8).unwrap();
        bag.add_material("orvale:sap", 2).unwrap();
        let slot = craft("orvale:oak_axe", &mut bag).unwrap();
        assert_eq!(bag.count("orvale:oak_log"), 0);
        assert_eq!(bag.count("orvale:sap"), 0);
        assert_eq!(
            bag.get(slot),
            Some(&Stack::Gear(Gear::new("orvale:oak_axe")))
        );
    }

    #[test]
    fn short_recipe_takes_nothing() {
        let mut bag = Inventory::new(4);
        bag.add_material("orvale:oak_log", 8).unwrap();
        bag.add_material("orvale:sap", 1).unwrap();
        assert_eq!(
            craft("orvale:oak_axe", &mut bag),
            Err(InvError::NotEnough("orvale:sap"))
        );
        assert_eq!(
            bag.count("orvale:oak_log"),
            8,
            "logs must not be spent on a failed craft"
        );
    }

    #[test]
    fn craft_needs_a_slot_the_recipe_does_not_free() {
        // Both slots hold recipe materials that do not empty them (99 logs, 5 sap), so no room for the axe.
        let mut bag = Inventory::new(2);
        bag.add_material("orvale:oak_log", 99).unwrap();
        bag.add_material("orvale:sap", 5).unwrap();
        assert_eq!(craft("orvale:oak_axe", &mut bag), Err(InvError::Full));
        assert_eq!(bag.count("orvale:oak_log"), 99);
        assert_eq!(bag.count("orvale:sap"), 5);
    }

    #[test]
    fn craft_may_reuse_a_slot_its_recipe_empties() {
        // The bag is full, but the recipe uses up all 2 sap, which frees slot 1 for the axe.
        let mut bag = Inventory::new(2);
        bag.add_material("orvale:oak_log", 99).unwrap();
        bag.add_material("orvale:sap", 2).unwrap();
        let slot = craft("orvale:oak_axe", &mut bag).unwrap();
        assert_eq!(slot, 1);
        assert_eq!(bag.count("orvale:sap"), 0);
        assert_eq!(bag.count("orvale:oak_log"), 91);
    }

    #[test]
    fn unknown_items_are_refused() {
        let mut bag = Inventory::new(1);
        assert_eq!(
            craft("no_such_item", &mut bag),
            Err(InvError::UnknownKey("no_such_item"))
        );
    }
}
