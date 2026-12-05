//! The bag and the hotbar. The bag holds material stacks and gear. The hotbar points at bag slots, so the
//! player can select a stack with a number key.

use super::data;
use super::item::{Cost, Gear};
use crate::blocks;
use terrane_core::block::AIR;
use terrane_core::registry::Material;

/// The block id a bag key stands for, when the key is the name of a block that can be put down. Air is nothing,
/// and water is terrain that is never placed, so neither is an item. Every other block name is an item: a block
/// stack is a material stack whose key is the block's name.
pub fn item_block(key: &str) -> Option<u8> {
    let id = blocks::REGISTRY.id_of(key)?;
    let def = blocks::def(id)?;
    (id != AIR && def.material != Material::Water).then_some(id)
}

/// The block an ingredient that is not itself a block puts down: a log goes down as a trunk block.
fn placed_as(key: &str) -> Option<u8> {
    match key {
        "orvale:oak_log" => blocks::REGISTRY.id_of("trunk"),
        _ => None,
    }
}

/// The block a bag stack puts down. `None` for gear, for an ingredient with no block form (sap, gem dust, sapling),
/// and for an empty slot.
pub fn placed_block(stack: &Stack) -> Option<u8> {
    match stack {
        Stack::Material { key, .. } => item_block(key).or_else(|| placed_as(key)),
        Stack::Gear(_) => None,
    }
}

/// Most of one material in one stack.
pub const STACK_LIMIT: u32 = 99;
/// Number of hotbar keys. The hotbar's stacks live in the first `HOTBAR_SIZE` bag slots.
pub const HOTBAR_SIZE: usize = 9;
/// The storage slots: three rows of nine, as the Pack shows them below the hotbar's own slots.
pub const STORAGE_SLOTS: usize = 27;
/// Bag size for a new profile: the hotbar's nine slots, then the storage rows.
pub const DEFAULT_SLOTS: usize = HOTBAR_SIZE + STORAGE_SLOTS;

/// What one bag slot holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Stack {
    Material { key: &'static str, count: u32 },
    Gear(Gear),
}

/// Why a bag operation was refused. Refused operations change nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvError {
    /// Not enough free room in the bag.
    Full,
    /// Not enough of this material (or of a recipe ingredient).
    NotEnough(&'static str),
    /// No material or item has this key.
    UnknownKey(&'static str),
}

/// The bag: a fixed number of slots, each empty or holding one stack.
#[derive(Clone, Debug, PartialEq)]
pub struct Inventory {
    slots: Vec<Option<Stack>>,
}

impl Inventory {
    pub fn new(slots: usize) -> Self {
        Self {
            slots: vec![None; slots],
        }
    }

    pub fn slots(&self) -> &[Option<Stack>] {
        &self.slots
    }

    pub fn get(&self, slot: usize) -> Option<&Stack> {
        self.slots.get(slot).and_then(|s| s.as_ref())
    }

    /// Replaces a slot's contents. Out-of-range slots are ignored.
    pub fn set_slot(&mut self, slot: usize, stack: Option<Stack>) {
        if let Some(target) = self.slots.get_mut(slot) {
            *target = stack;
        }
    }

    pub fn free_slots(&self) -> usize {
        self.slots.iter().filter(|s| s.is_none()).count()
    }

    /// Total of material `key` across all stacks.
    pub fn count(&self, key: &str) -> u32 {
        self.slots
            .iter()
            .flatten()
            .map(|stack| match stack {
                Stack::Material { key: k, count } if *k == key => *count,
                _ => 0,
            })
            .sum()
    }

    /// Room left for material `key`: the gap in partial stacks plus every empty slot.
    fn room_for(&self, key: &str) -> u64 {
        let partial: u64 = self
            .slots
            .iter()
            .flatten()
            .map(|stack| match stack {
                Stack::Material { key: k, count } if *k == key => {
                    u64::from(STACK_LIMIT.saturating_sub(*count))
                }
                _ => 0,
            })
            .sum();
        partial + self.free_slots() as u64 * u64::from(STACK_LIMIT)
    }

    /// Adds `count` of material `key`, topping up partial stacks first. All or nothing.
    pub fn add_material(&mut self, key: &'static str, count: u32) -> Result<(), InvError> {
        if data::material(key).is_none() && item_block(key).is_none() {
            return Err(InvError::UnknownKey(key));
        }
        if u64::from(count) > self.room_for(key) {
            return Err(InvError::Full);
        }
        let mut left = count;
        for stack in self.slots.iter_mut().flatten() {
            if let Stack::Material { key: k, count: c } = stack {
                if *k == key && *c < STACK_LIMIT {
                    let add = (STACK_LIMIT - *c).min(left);
                    *c += add;
                    left -= add;
                }
            }
        }
        for slot in self.slots.iter_mut() {
            if left == 0 {
                break;
            }
            if slot.is_none() {
                let add = left.min(STACK_LIMIT);
                *slot = Some(Stack::Material { key, count: add });
                left -= add;
            }
        }
        Ok(())
    }

    /// Removes `count` of material `key`. Refused, and nothing removed, if there is not enough.
    pub fn take_material(&mut self, key: &'static str, count: u32) -> Result<(), InvError> {
        if self.count(key) < count {
            return Err(InvError::NotEnough(key));
        }
        let mut left = count;
        for slot in self.slots.iter_mut() {
            if left == 0 {
                break;
            }
            let emptied = match slot {
                Some(Stack::Material { key: k, count: c }) if *k == key => {
                    let take = (*c).min(left);
                    *c -= take;
                    left -= take;
                    *c == 0
                }
                _ => false,
            };
            if emptied {
                *slot = None;
            }
        }
        Ok(())
    }

    /// Takes one unit of the stack in `slot` (a single gear piece counts as one). The slot empties when its
    /// last unit goes. Returns what was taken, or `None` if the slot is empty or out of range.
    pub fn take_one(&mut self, slot: usize) -> Option<Stack> {
        let entry = self.slots.get_mut(slot)?;
        match entry.take()? {
            Stack::Material { key, count } if count > 1 => {
                *entry = Some(Stack::Material {
                    key,
                    count: count - 1,
                });
                Some(Stack::Material { key, count: 1 })
            }
            other => Some(other),
        }
    }

    /// Puts a whole stack back in the bag (a pickup). All or nothing, like `add_material` and `add_gear`.
    pub fn add_stack(&mut self, stack: Stack) -> Result<(), InvError> {
        match stack {
            Stack::Material { key, count } => self.add_material(key, count),
            Stack::Gear(gear) => self.add_gear(gear).map(|_| ()),
        }
    }

    /// True when every cost is covered.
    pub fn has_all(&self, costs: &[Cost]) -> bool {
        costs.iter().all(|&(key, n)| self.count(key) >= n)
    }

    /// Takes every cost, or nothing: a short recipe leaves the bag exactly as it was.
    pub fn take_all(&mut self, costs: &[Cost]) -> Result<(), InvError> {
        // A key listed twice must be checked against its total, or the first line can take what the second needs.
        for &(key, _) in costs {
            let needed: u32 = costs
                .iter()
                .filter(|&&(k, _)| k == key)
                .map(|&(_, n)| n)
                .sum();
            if self.count(key) < needed {
                return Err(InvError::NotEnough(key));
            }
        }
        for &(key, n) in costs {
            self.take_material(key, n)?;
        }
        Ok(())
    }

    /// Puts gear in the first free slot and returns that slot.
    pub fn add_gear(&mut self, gear: Gear) -> Result<usize, InvError> {
        if data::item(gear.item).is_none() {
            return Err(InvError::UnknownKey(gear.item));
        }
        let slot = self
            .slots
            .iter()
            .position(|s| s.is_none())
            .ok_or(InvError::Full)?;
        self.slots[slot] = Some(Stack::Gear(gear));
        Ok(slot)
    }
}

/// Nine quick keys. Each points at a bag slot, so a stack can be in the bag and selected at once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hotbar {
    bindings: [Option<usize>; HOTBAR_SIZE],
    selected: usize,
}

impl Hotbar {
    /// Points hotbar key `key` (0 to 8) at bag slot `slot`. False if `key` is out of range.
    pub fn bind(&mut self, key: usize, slot: usize) -> bool {
        match self.bindings.get_mut(key) {
            Some(binding) => {
                *binding = Some(slot);
                true
            }
            None => false,
        }
    }

    /// Selects hotbar key `key`. False if it is out of range.
    pub fn select(&mut self, key: usize) -> bool {
        if key < HOTBAR_SIZE {
            self.selected = key;
            true
        } else {
            false
        }
    }

    /// Moves the selection by `steps` (scroll wheel), wrapping from the last key to the first.
    pub fn step(&mut self, steps: i32) {
        self.selected =
            (self.selected as i64 + i64::from(steps)).rem_euclid(HOTBAR_SIZE as i64) as usize;
    }

    /// The bag slot hotbar key `key` points at, if any.
    pub fn binding(&self, key: usize) -> Option<usize> {
        self.bindings.get(key).copied().flatten()
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The stack the selected key points at, if the bag still holds one there.
    pub fn selected_stack<'a>(&self, bag: &'a Inventory) -> Option<&'a Stack> {
        self.bindings[self.selected].and_then(|slot| bag.get(slot))
    }

    /// The bag slot the selected key points at, and the block that stack puts down. `None` for empty hands, gear,
    /// or a material that is not a block.
    pub fn held_block(&self, bag: &Inventory) -> Option<(usize, u8)> {
        let slot = self.bindings[self.selected]?;
        let block = placed_block(bag.get(slot)?)?;
        Some((slot, block))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_stack_up_to_the_limit_then_spill() {
        let mut bag = Inventory::new(3);
        bag.add_material("orvale:oak_log", 150).unwrap();
        assert_eq!(bag.count("orvale:oak_log"), 150);
        assert_eq!(bag.free_slots(), 1);
        bag.add_material("orvale:oak_log", 10).unwrap();
        assert_eq!(bag.count("orvale:oak_log"), 160);
    }

    #[test]
    fn full_bag_refuses_all_of_it() {
        let mut bag = Inventory::new(1);
        bag.add_material("orvale:oak_log", 99).unwrap();
        assert_eq!(bag.add_material("orvale:sap", 1), Err(InvError::Full));
        assert_eq!(bag.count("orvale:sap"), 0, "a refused add must add nothing");
    }

    #[test]
    fn take_removes_across_stacks_and_frees_empty_slots() {
        let mut bag = Inventory::new(3);
        bag.add_material("orvale:oak_log", 150).unwrap();
        bag.take_material("orvale:oak_log", 120).unwrap();
        assert_eq!(bag.count("orvale:oak_log"), 30);
        assert_eq!(bag.free_slots(), 2);
    }

    #[test]
    fn take_refuses_when_short() {
        let mut bag = Inventory::new(2);
        bag.add_material("orvale:sap", 3).unwrap();
        assert_eq!(
            bag.take_material("orvale:sap", 4),
            Err(InvError::NotEnough("orvale:sap"))
        );
        assert_eq!(bag.count("orvale:sap"), 3);
    }

    #[test]
    fn unknown_material_is_refused() {
        let mut bag = Inventory::new(2);
        assert_eq!(
            bag.add_material("moon_rock", 1),
            Err(InvError::UnknownKey("moon_rock"))
        );
    }

    #[test]
    fn a_block_name_is_an_item_but_air_and_water_are_not() {
        use terrane_core::block::Block;
        assert_eq!(item_block("cobble"), Some(Block::Cobble as u8));
        assert_eq!(
            item_block("grass_tuft"),
            crate::blocks::REGISTRY.id_of("grass_tuft")
        );
        assert_eq!(item_block("air"), None);
        assert_eq!(item_block("water"), None);
        assert_eq!(
            item_block("orvale:oak_log"),
            None,
            "an ingredient is not a block"
        );
        assert_eq!(item_block("moon_rock"), None);
        let mut bag = Inventory::new(2);
        assert_eq!(bag.add_material("cobble", 120), Ok(()));
        assert_eq!(bag.count("cobble"), 120);
        assert_eq!(bag.free_slots(), 0);
    }

    #[test]
    fn placed_block_reads_block_stacks_and_logs() {
        use terrane_core::block::Block;
        let block = Stack::Material {
            key: "cobble",
            count: 3,
        };
        assert_eq!(placed_block(&block), Some(Block::Cobble as u8));
        let log = Stack::Material {
            key: "orvale:oak_log",
            count: 3,
        };
        // A log has no block of its own name, but goes down as a trunk.
        assert_eq!(placed_block(&log), Some(Block::Trunk as u8));
        let sap = Stack::Material {
            key: "orvale:sap",
            count: 1,
        };
        assert_eq!(placed_block(&sap), None);
    }

    #[test]
    fn take_all_is_all_or_nothing() {
        let mut bag = Inventory::new(2);
        bag.add_material("orvale:oak_log", 3).unwrap();
        let costs: &[Cost] = &[("orvale:oak_log", 3), ("orvale:gem_dust", 1)];
        assert!(!bag.has_all(costs));
        assert_eq!(
            bag.take_all(costs),
            Err(InvError::NotEnough("orvale:gem_dust"))
        );
        assert_eq!(bag.count("orvale:oak_log"), 3);
    }

    #[test]
    fn take_all_checks_a_repeated_key_as_one_total() {
        // Each line passes on its own (4 logs, 3 needed twice), but together they need 6.
        let mut bag = Inventory::new(2);
        bag.add_material("orvale:oak_log", 4).unwrap();
        let costs: &[Cost] = &[("orvale:oak_log", 3), ("orvale:oak_log", 3)];
        assert_eq!(
            bag.take_all(costs),
            Err(InvError::NotEnough("orvale:oak_log"))
        );
        assert_eq!(
            bag.count("orvale:oak_log"),
            4,
            "a refused take must remove nothing"
        );
    }

    #[test]
    fn adds_top_up_partial_stacks_before_opening_a_new_slot() {
        let mut bag = Inventory::new(3);
        bag.add_material("orvale:oak_log", 50).unwrap();
        bag.add_material("orvale:sap", 1).unwrap();
        bag.add_material("orvale:oak_log", 60).unwrap();
        // 50 + 49 fill slot 0 to 99; the other 11 open the first empty slot, which is slot 2.
        assert_eq!(
            bag.get(0),
            Some(&Stack::Material {
                key: "orvale:oak_log",
                count: 99
            })
        );
        assert_eq!(
            bag.get(1),
            Some(&Stack::Material {
                key: "orvale:sap",
                count: 1
            })
        );
        assert_eq!(
            bag.get(2),
            Some(&Stack::Material {
                key: "orvale:oak_log",
                count: 11
            })
        );
    }

    #[test]
    fn hotbar_points_at_nothing_once_its_slot_is_emptied() {
        let mut bag = Inventory::new(2);
        bag.add_material("orvale:sap", 1).unwrap();
        let mut hotbar = Hotbar::default();
        hotbar.bind(0, 0);
        hotbar.select(0);
        assert!(hotbar.selected_stack(&bag).is_some());
        bag.take_material("orvale:sap", 1).unwrap();
        assert_eq!(hotbar.selected_stack(&bag), None);
    }

    #[test]
    fn hotbar_selects_a_bag_slot() {
        let mut bag = Inventory::new(4);
        bag.add_material("orvale:sap", 1).unwrap();
        let mut hotbar = Hotbar::default();
        assert!(hotbar.bind(2, 0));
        assert!(hotbar.select(2));
        assert_eq!(hotbar.selected_stack(&bag), bag.get(0));
        assert!(!hotbar.select(9));
        assert!(!hotbar.bind(9, 0));
    }
}
