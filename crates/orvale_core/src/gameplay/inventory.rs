//! The bag and the hotbar. The bag holds material stacks and gear. The hotbar points at bag slots, so the
//! player can select a stack with a number key.

use super::creative;
use super::data;
use super::item::{Cost, Gear};
use crate::blocks;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::block::AIR;
use terrane_core::registry::Material;

/// The block id a bag key stands for, when the key is the name of a block that can be put down. Air is nothing,
/// and water is terrain that is never placed, so neither is an item. Every other block name is an item: a block
/// stack is a material stack whose key is the block's name.
pub fn item_block(key: &str) -> Option<BlockId> {
    let id = blocks::REGISTRY.id_of(key)?;
    let def = blocks::def(id)?;
    (id != AIR && def.material != Material::Water).then_some(id)
}

/// The block an ingredient that is not itself a block puts down: a log goes down as a trunk block.
fn placed_as(key: &str) -> Option<BlockId> {
    match key {
        "orvale:oak_log" => blocks::REGISTRY.id_of("trunk"),
        // A cherry planted is a young cherry bush.
        crate::cherry_bush::CHERRY => blocks::REGISTRY.id_of(crate::cherry_bush::STAGES[0]),
        _ => None,
    }
}

/// The block a bag stack puts down. `None` for gear, for an ingredient with no block form (sap, gem dust, sapling),
/// and for an empty slot.
pub fn placed_block(stack: &Stack) -> Option<BlockId> {
    match stack {
        Stack::Material { key, .. } => placed_block_of_key(key),
        Stack::Gear(_) => None,
    }
}

/// The block a material key puts down, by its key alone. Shared by the bag (`placed_block`) and the item models, so
/// the held model of an item is always the model of the block it places.
pub fn placed_block_of_key(key: &str) -> Option<BlockId> {
    // A banner carrying its painting (`banner_designs::item_key`) places the plain banner; the app paints it.
    let key = crate::banner_designs::base_key(key);
    item_block(key).or_else(|| placed_as(key))
}

/// Most of one material in one stack.
/// One thing `/give` can hand out: its canonical key (what the bag stores) and its name for the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Giveable {
    pub key: &'static str,
    pub name: &'static str,
}

/// Every item `/give` accepts, in the order of the shared creative list (`creative::items`), built once. Each
/// listing is matched back to its table row, so the key the bag stores is the table's own. A block with no item
/// form is skipped, as `item_block` would refuse it.
pub fn giveable() -> &'static [Giveable] {
    static LIST: OnceLock<Vec<Giveable>> = OnceLock::new();
    LIST.get_or_init(|| {
        creative::items()
            .iter()
            .filter_map(|listing| {
                let bare = crate::ids::bare(&listing.id);
                if let Some(m) = data::MATERIALS
                    .iter()
                    .find(|m| crate::ids::bare(m.key) == bare)
                {
                    return Some(Giveable {
                        key: m.key,
                        name: m.name,
                    });
                }
                if let Some(i) = data::ITEMS.iter().find(|i| crate::ids::bare(i.key) == bare) {
                    return Some(Giveable {
                        key: i.key,
                        name: i.name,
                    });
                }
                blocks::DEFS
                    .iter()
                    .find(|b| b.name == bare && item_block(b.name).is_some())
                    .map(|b| Giveable {
                        key: b.name,
                        name: b.name,
                    })
            })
            .collect()
    })
}

/// The entry `text` names: a bare name such as `oak_log`, or a canonical `orvale:` key. Case is ignored. The first
/// match in `giveable` wins, so a name two tables share gives the material.
pub fn find_giveable(text: &str) -> Option<&'static Giveable> {
    let want = crate::ids::bare(text);
    giveable()
        .iter()
        .find(|g| crate::ids::bare(g.key).eq_ignore_ascii_case(want))
}

pub const STACK_LIMIT: u32 = 99;

/// Most of material `key` in one slot: tools that live in a material slot (a knife, a bucket, a rod) are one to a
/// slot, everything else stacks to `STACK_LIMIT`.
pub fn stack_limit(key: &str) -> u32 {
    if super::kind::is_tool_item(key) {
        1
    } else {
        STACK_LIMIT
    }
}

/// A recipe ingredient that takes any log kind (the wood tools): the bag counts and takes every log below as one.
/// It is never held as a stack of its own.
pub const ANY_LOG: &str = "orvale:any_log";

/// Every log kind the bag holds, the oak first, as the bag's material keys (a log block drops itself).
pub const LOG_KINDS: [&str; 8] = [
    "orvale:oak_log",
    "birch",
    "spruce_log",
    "maple_log",
    "acacia_log",
    "willow_log",
    "palm_log",
    "cherry_log",
];

/// The bag keys one recipe ingredient stands for: `ANY_LOG` is each log kind, anything else is itself.
pub fn kinds_of(key: &'static str) -> Vec<&'static str> {
    if key == ANY_LOG {
        LOG_KINDS.to_vec()
    } else {
        vec![key]
    }
}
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

    /// Empties every slot; returns how many items (summed stack counts) were removed.
    pub fn clear_all(&mut self) -> u32 {
        let n = self
            .slots
            .iter()
            .flatten()
            .map(|s| match s {
                Stack::Material { count, .. } => *count,
                Stack::Gear(_) => 1,
            })
            .sum();
        self.slots.iter_mut().for_each(|s| *s = None);
        n
    }

    pub fn free_slots(&self) -> usize {
        self.slots.iter().filter(|s| s.is_none()).count()
    }

    /// Total of material `key` across all stacks. `ANY_LOG` is every log kind together.
    pub fn count(&self, key: &str) -> u32 {
        if key == ANY_LOG {
            return LOG_KINDS.iter().map(|k| self.count(k)).sum();
        }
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
    pub fn room_for(&self, key: &str) -> u64 {
        let partial: u64 = self
            .slots
            .iter()
            .flatten()
            .map(|stack| match stack {
                Stack::Material { key: k, count } if *k == key => {
                    u64::from(stack_limit(key).saturating_sub(*count))
                }
                _ => 0,
            })
            .sum();
        partial + self.free_slots() as u64 * u64::from(stack_limit(key))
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
                if *k == key && *c < stack_limit(key) {
                    let add = (stack_limit(key) - *c).min(left);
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
                let add = left.min(stack_limit(key));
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
        if key == ANY_LOG {
            // Any log kind: the oak first, then the others in list order, until the count is met.
            let mut left = count;
            for &kind in LOG_KINDS.iter() {
                let take = self.count(kind).min(left);
                if take > 0 {
                    self.take_material(kind, take)?;
                    left -= take;
                }
            }
            return Ok(());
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

    /// Puts `count` of `item` in the bag. Materials and blocks stack. Gear takes one slot each. Refused, with the bag
    /// unchanged, when there is no room for all of it.
    pub fn give(&mut self, item: &Giveable, count: u32) -> Result<(), InvError> {
        if data::item(item.key).is_some() {
            if count as usize > self.free_slots() {
                return Err(InvError::Full);
            }
            for _ in 0..count {
                self.add_gear(Gear::new(item.key))?;
            }
            Ok(())
        } else {
            self.add_material(item.key, count)
        }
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

/// Nine quick keys. The hotbar is the first nine slots of the bag, nothing else: key `k` is bag slot `k`. There is
/// no second place a stack can be listed, so a stack is never in the hotbar and the bag at once, and a pickup that fills
/// the first free slot fills the hotbar first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hotbar {
    selected: usize,
}

impl Hotbar {
    /// Kept for old callers and saves: a key always points at its own bag slot, so this changes nothing. False if
    /// `key` is out of range.
    pub fn bind(&mut self, key: usize, _slot: usize) -> bool {
        key < HOTBAR_SIZE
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

    /// The bag slot hotbar key `key` is: its own number, for the nine keys.
    pub fn binding(&self, key: usize) -> Option<usize> {
        (key < HOTBAR_SIZE).then_some(key)
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The stack the selected key holds, if the bag has one there.
    pub fn selected_stack<'a>(&self, bag: &'a Inventory) -> Option<&'a Stack> {
        bag.get(self.selected)
    }

    /// The bag slot the selected key is, and the block that stack puts down. `None` for empty hands, gear,
    /// or a material that is not a block.
    pub fn held_block(&self, bag: &Inventory) -> Option<(usize, BlockId)> {
        let block = placed_block(bag.get(self.selected)?)?;
        Some((self.selected, block))
    }
}

/// The bag key a picked block is stored under: the block's base, so a lantern in any state picks the lantern item,
/// and its name when that name is a block that can be put down. `None` for air, water and plants that cannot be put
/// down, so a middle click on them does nothing.
pub fn pick_key(block: BlockId) -> Option<&'static str> {
    let base = terrane_core::model::base(block);
    let name = blocks::def(base)?.name;
    item_block(name).map(|_| name)
}

/// Creative pick-block: show `block` in the hand, as Minecraft's middle click does. If a hotbar slot already holds
/// it, that slot is selected. Otherwise the stack goes into the selected slot when that one is empty, else into the
/// first empty hotbar slot, and that slot is selected. With no empty slot, nothing changes. Returns whether the hand
/// now holds the block (false when the block cannot be picked or no slot was free).
pub fn pick_block(bag: &mut Inventory, hotbar: &mut Hotbar, block: BlockId) -> bool {
    let Some(key) = pick_key(block) else {
        return false;
    };
    pick_key_into(bag, hotbar, key)
}

/// Pick-block with the stack key given (a banner with its painting, `banner_designs::item_key`): the same rules as
/// `pick_block`.
pub fn pick_key_into(bag: &mut Inventory, hotbar: &mut Hotbar, key: &'static str) -> bool {
    let holds = |s: usize| matches!(bag.get(s), Some(Stack::Material { key: k, .. }) if *k == key);
    if let Some(slot) = (0..HOTBAR_SIZE).find(|&s| holds(s)) {
        return hotbar.select(slot);
    }
    let selected = hotbar.selected();
    let target = if bag.get(selected).is_none() {
        Some(selected)
    } else {
        (0..HOTBAR_SIZE).find(|&s| bag.get(s).is_none())
    };
    let Some(slot) = target else {
        return false;
    };
    bag.set_slot(
        slot,
        Some(Stack::Material {
            key,
            count: STACK_LIMIT,
        }),
    );
    hotbar.select(slot)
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
        assert_eq!(item_block("cobble"), Some(Block::Cobble as BlockId));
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
        assert_eq!(placed_block(&block), Some(Block::Cobble as BlockId));
        let log = Stack::Material {
            key: "orvale:oak_log",
            count: 3,
        };
        // A log has no block of its own name, but goes down as a trunk.
        assert_eq!(placed_block(&log), Some(Block::Trunk as BlockId));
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
        assert!(hotbar.select(0));
        assert_eq!(hotbar.selected_stack(&bag), bag.get(0));
        assert!(hotbar.select(2));
        assert_eq!(hotbar.selected_stack(&bag), None);
        assert!(!hotbar.select(9));
        assert!(!hotbar.bind(9, 0));
    }
}

#[cfg(test)]
mod give_tests {
    use super::*;

    #[test]
    fn every_registered_item_can_be_given() {
        assert!(giveable().len() > data::ITEMS.len() + data::MATERIALS.len());
        for item in giveable() {
            let mut bag = Inventory::new(DEFAULT_SLOTS);
            assert_eq!(bag.give(item, 1), Ok(()), "{} cannot be given", item.key);
            assert_eq!(
                find_giveable(crate::ids::bare(item.key)).map(|g| g.key),
                Some(item.key),
                "{} is not found by its bare name",
                item.key
            );
        }
    }

    #[test]
    fn every_shared_creative_item_can_be_given() {
        // Every entry the creative list shows can be given. Air and water are terrain, not bag items, so the creative
        // list leaves them out and nothing is refused.
        let refused: Vec<String> = creative::items()
            .iter()
            .filter(|l| find_giveable(crate::ids::bare(&l.id)).is_none())
            .map(|l| l.id.clone())
            .collect();
        assert_eq!(refused, Vec::<String>::new());
    }

    #[test]
    fn a_full_bag_takes_nothing() {
        let mut bag = Inventory::new(1);
        let gear = find_giveable("oak_axe").unwrap();
        assert_eq!(bag.give(gear, 2), Err(InvError::Full));
        assert_eq!(bag.free_slots(), 1, "a refused give changes nothing");
        assert_eq!(bag.give(gear, 1), Ok(()));
    }

    #[test]
    fn unknown_names_are_not_found() {
        assert!(find_giveable("no_such_thing").is_none());
    }
}

#[cfg(test)]
mod pick_tests {
    use super::*;
    use terrane_core::block::{Block, AIR};

    fn cobble() -> BlockId {
        Block::Cobble as BlockId
    }

    #[test]
    fn a_picked_block_is_the_one_it_places() {
        let key = pick_key(cobble()).expect("cobble is an item");
        assert_eq!(placed_block_of_key(key), Some(cobble()));
    }

    #[test]
    fn air_and_water_pick_nothing() {
        assert_eq!(pick_key(AIR), None);
        assert_eq!(pick_key(Block::Water as BlockId), None);
    }

    #[test]
    fn an_empty_selected_slot_takes_the_block() {
        let mut bag = Inventory::new(DEFAULT_SLOTS);
        let mut hotbar = Hotbar::default();
        hotbar.select(4);
        assert!(pick_block(&mut bag, &mut hotbar, cobble()));
        assert_eq!(hotbar.selected(), 4);
        assert_eq!(bag.count("cobble"), STACK_LIMIT);
    }

    #[test]
    fn a_full_selected_slot_moves_to_the_first_empty_hotbar_slot() {
        let mut bag = Inventory::new(DEFAULT_SLOTS);
        bag.add_material("orvale:oak_log", 1).unwrap();
        let mut hotbar = Hotbar::default();
        assert!(pick_block(&mut bag, &mut hotbar, cobble()));
        assert_eq!(
            hotbar.selected(),
            1,
            "slot 0 holds the log, so slot 1 is first free"
        );
        assert_eq!(bag.count("orvale:oak_log"), 1, "the log is not moved");
    }

    #[test]
    fn a_block_already_in_the_hotbar_is_selected_not_copied() {
        let mut bag = Inventory::new(DEFAULT_SLOTS);
        bag.set_slot(
            6,
            Some(Stack::Material {
                key: "cobble",
                count: 3,
            }),
        );
        let mut hotbar = Hotbar::default();
        assert!(pick_block(&mut bag, &mut hotbar, cobble()));
        assert_eq!(hotbar.selected(), 6);
        assert_eq!(bag.count("cobble"), 3);
    }

    #[test]
    fn a_full_hotbar_changes_nothing() {
        let mut bag = Inventory::new(DEFAULT_SLOTS);
        for s in 0..HOTBAR_SIZE {
            bag.set_slot(
                s,
                Some(Stack::Material {
                    key: "orvale:oak_log",
                    count: 1,
                }),
            );
        }
        let mut hotbar = Hotbar::default();
        assert!(!pick_block(&mut bag, &mut hotbar, cobble()));
        assert_eq!(bag.count("cobble"), 0);
    }
}
