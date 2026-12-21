//! Openable block menus: the slots a block declares, what each slot accepts, and where a shift-click goes.
//!
//! A block that opens a menu names its `Kind`. The kind's `Layout` is the data the panel draws: a list of slots, each
//! with a label, a filter (what it accepts) and a position on a grid. A block with a smelting process also names its
//! input, fuel and output slots, so the furnace's burn and progress bars know which slots to read. New blocks add a
//! `Kind` and a `Layout`; nothing else in this file changes.
//!
//! Rules that are tested here, not in the panel:
//! - A stack in a container is materials only, up to `STACK_LIMIT` (99) per slot. Gear stays in the bag.
//! - A slot with `Filter::Any` takes any material. `Filter::Fuel` takes only fuel (see `furnace::FUELS`).
//!   `Filter::TakeOnly` takes nothing: an output slot is filled by the block itself.
//! - Shift-click from the bag goes only into slots whose filter accepts the item, topping up partial stacks first and
//!   then filling the first empty accepting slot. Shift-click from any container slot goes to the bag.
//!
//! Pure data and logic: no graphics, no clock, no file. `store` reads and writes the per-world file, and `furnace`
//! holds the smelting tables and the tick. Everything is deterministic: a container changes only when it is asked to.

pub mod furnace;
pub mod store;

use crate::gameplay::inventory::{stack_limit, Inventory, Stack};
use std::collections::BTreeMap;

/// A block's position in the world, in whole blocks.
pub type Pos = [i32; 3];

/// Every container in the world, by block position. Ordered, so the saved file is the same bytes every time.
pub type Containers = BTreeMap<Pos, Container>;

/// What a slot accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    /// Any material. Every chest slot.
    Any,
    /// Only items the block can make something from: a furnace input takes what `smelting` smelts.
    Input,
    /// Only items that burn (`furnace::fuel_ticks`).
    Fuel,
    /// Only food a smoker cooks (`smelting::is_food`).
    Food,
    /// Nothing can be put in. The block fills it; the player only takes from it.
    TakeOnly,
}

/// One slot in a menu: its label (drawn above it, may be empty), its filter and its cell on the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotDef {
    pub label: &'static str,
    pub filter: Filter,
    /// Column and row, counted from the top left of the block's grid.
    pub at: (u8, u8),
}

/// A block's process, if it has one. The slot indices point into the layout's `slots`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Process {
    /// Smelts the input into the output, burning fuel from the fuel slot.
    Smelt {
        input: usize,
        fuel: usize,
        output: usize,
    },
}

/// The menu a block opens: its title, its slots and its process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub title: &'static str,
    pub slots: &'static [SlotDef],
    pub process: Option<Process>,
}

/// The chest's 27 slots as a 9 by 3 grid. Built at compile time so the layout is plain data.
const fn chest_slots() -> [SlotDef; 27] {
    let mut out = [SlotDef {
        label: "",
        filter: Filter::Any,
        at: (0, 0),
    }; 27];
    let mut i = 0;
    while i < 27 {
        out[i] = SlotDef {
            label: "",
            filter: Filter::Any,
            at: ((i % 9) as u8, (i / 9) as u8),
        };
        i += 1;
    }
    out
}

const CHEST_SLOTS: [SlotDef; 27] = chest_slots();

const FURNACE_SLOTS: [SlotDef; 3] = [
    SlotDef {
        label: "Input",
        filter: Filter::Input,
        at: (0, 0),
    },
    SlotDef {
        label: "Fuel",
        filter: Filter::Fuel,
        at: (0, 2),
    },
    SlotDef {
        label: "Output",
        filter: Filter::TakeOnly,
        at: (3, 1),
    },
];

const SMOKER_SLOTS: [SlotDef; 3] = [
    SlotDef {
        label: "Food",
        filter: Filter::Food,
        at: (0, 0),
    },
    SlotDef {
        label: "Fuel",
        filter: Filter::Fuel,
        at: (0, 2),
    },
    SlotDef {
        label: "Output",
        filter: Filter::TakeOnly,
        at: (3, 1),
    },
];

/// The blocks that open a menu. Stored in the save by `name`, so a name never changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Chest,
    Furnace,
    Barrel,
    /// The smoker (16 Dec 2026): a furnace that takes only food and cooks it twice as fast.
    Smoker,
}

pub const CHEST_LAYOUT: Layout = Layout {
    title: "Chest",
    slots: &CHEST_SLOTS,
    process: None,
};

/// The barrel keeps the chest's slots (15 Dec 2026): it is a second kind of storage with its own name.
pub const BARREL_LAYOUT: Layout = Layout {
    title: "Barrel",
    slots: &CHEST_SLOTS,
    process: None,
};

pub const FURNACE_LAYOUT: Layout = Layout {
    title: "Furnace",
    slots: &FURNACE_SLOTS,
    process: Some(Process::Smelt {
        input: 0,
        fuel: 1,
        output: 2,
    }),
};

pub const SMOKER_LAYOUT: Layout = Layout {
    title: "Smoker",
    slots: &SMOKER_SLOTS,
    process: Some(Process::Smelt {
        input: 0,
        fuel: 1,
        output: 2,
    }),
};

impl Kind {
    pub fn layout(self) -> &'static Layout {
        match self {
            Kind::Chest => &CHEST_LAYOUT,
            Kind::Furnace => &FURNACE_LAYOUT,
            Kind::Barrel => &BARREL_LAYOUT,
            Kind::Smoker => &SMOKER_LAYOUT,
        }
    }

    /// The name the save file uses for this kind.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Chest => "chest",
            Kind::Furnace => "furnace",
            Kind::Barrel => "barrel",
            Kind::Smoker => "smoker",
        }
    }

    /// The kind a block id opens, if it is a chest or a furnace.
    pub fn of_block(id: terrane_core::block::BlockId) -> Option<Kind> {
        let name = crate::blocks::def(id)?.name;
        if crate::models::chest_quarter(id).is_some() {
            return Some(Kind::Chest);
        }
        if crate::furnace_face::is_furnace(id) {
            return Some(Kind::Furnace);
        }
        if crate::barrel::is_barrel(id) {
            return Some(Kind::Barrel);
        }
        if crate::cooking::station_of(id).is_some_and(|s| s.name == "smoker") {
            return Some(Kind::Smoker);
        }
        Kind::from_name(name)
    }

    /// The block names of this kind: its plain block, then the one the app swaps in while it is busy (a furnace
    /// burning, a chest with its lid up).
    pub fn block_names(self) -> (&'static str, &'static str) {
        match self {
            Kind::Chest => ("chest", "chest_open"),
            Kind::Furnace => ("furnace", "furnace_lit"),
            Kind::Barrel => ("barrel", "barrel_open"),
            // The smoker has no lit look yet, so busy and idle are the same block.
            Kind::Smoker => ("smoker", "smoker"),
        }
    }

    /// The two block ids of `block_names`.
    pub fn block_ids(self) -> (terrane_core::block::BlockId, terrane_core::block::BlockId) {
        let (a, b) = self.block_names();
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect("container block");
        (id(a), id(b))
    }

    /// The block that `here` (a block of this kind, any facing) becomes when the container is busy or idle, keeping its
    /// facing; `None` for a block of another kind.
    pub fn busy_block(
        here: terrane_core::block::BlockId,
        busy: bool,
    ) -> Option<terrane_core::block::BlockId> {
        match Kind::of_block(here)? {
            Kind::Chest => Some(crate::models::chest_state(
                crate::models::chest_quarter(here)?,
                busy,
            )),
            Kind::Furnace => Some(crate::furnace_face::state(
                crate::furnace_face::quarter(here)?,
                busy,
            )),
            Kind::Barrel => Some(crate::barrel::state(crate::barrel::quarter(here)?, busy)),
            Kind::Smoker => Some(here),
        }
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        match name {
            "chest" => Some(Kind::Chest),
            "furnace" => Some(Kind::Furnace),
            "barrel" => Some(Kind::Barrel),
            "smoker" => Some(Kind::Smoker),
            _ => None,
        }
    }
}

/// A block's contents: one slot per layout slot, and the furnace's process state when it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct Container {
    pub kind: Kind,
    pub slots: Vec<Option<Stack>>,
    /// Burn and progress. `Some` exactly when the kind's layout has a process.
    pub smelting: Option<furnace::Smelting>,
}

impl Container {
    pub fn new(kind: Kind) -> Self {
        let layout = kind.layout();
        Self {
            kind,
            slots: vec![None; layout.slots.len()],
            smelting: layout.process.map(|_| furnace::Smelting::default()),
        }
    }

    pub fn layout(&self) -> &'static Layout {
        self.kind.layout()
    }

    /// Whether a furnace is burning now (its fire is lit). A chest is never busy by itself: its lid follows the player.
    pub fn burning(&self) -> bool {
        self.smelting.is_some_and(|s| s.burn_left > 0)
    }

    /// Whether slot `index` would take a material with this key. Gear is never accepted.
    pub fn accepts(&self, index: usize, key: &str) -> bool {
        let Some(def) = self.layout().slots.get(index) else {
            return false;
        };
        match def.filter {
            Filter::Any => true,
            Filter::Input => crate::gameplay::smelting::smelt_for(key).is_some(),
            Filter::Food => crate::gameplay::smelting::is_food(key),
            Filter::Fuel => furnace::fuel_ticks(key).is_some(),
            Filter::TakeOnly => false,
        }
    }

    /// Shift-click from the bag: moves as much of `count` of `key` as the accepting slots take. Partial stacks of the
    /// same key fill first (up to the stack limit), then the first empty accepting slot. Returns how many moved.
    pub fn shift_in(&mut self, key: &'static str, count: u32) -> u32 {
        let mut left = count;
        for pass in 0..2 {
            for index in 0..self.slots.len() {
                if left == 0 {
                    return count - left;
                }
                if !self.accepts(index, key) {
                    continue;
                }
                match &mut self.slots[index] {
                    Some(Stack::Material { key: k, count: c }) if pass == 0 && *k == key => {
                        let add = stack_limit(key).saturating_sub(*c).min(left);
                        *c += add;
                        left -= add;
                    }
                    None if pass == 1 => {
                        let add = left.min(stack_limit(key));
                        self.slots[index] = Some(Stack::Material { key, count: add });
                        left -= add;
                    }
                    _ => {}
                }
            }
        }
        count - left
    }

    /// Empties the container and returns what was in it, for a broken block to spill.
    pub fn take_all(&mut self) -> Vec<Stack> {
        let out = self.slots.iter_mut().filter_map(Option::take).collect();
        self.smelting = self.layout().process.map(|_| furnace::Smelting::default());
        out
    }

    /// Shift-click on a bag slot: moves the stack in as far as the accepting slots take it, and leaves the rest in
    /// the bag. Gear and empty slots move nothing. Returns how many moved.
    pub fn shift_from_bag(&mut self, bag: &mut Inventory, bag_slot: usize) -> u32 {
        let Some(Stack::Material { key, count }) = bag.get(bag_slot).cloned() else {
            return 0;
        };
        let moved = self.shift_in(key, count);
        if moved == count {
            bag.set_slot(bag_slot, None);
        } else if moved > 0 {
            bag.set_slot(
                bag_slot,
                Some(Stack::Material {
                    key,
                    count: count - moved,
                }),
            );
        }
        moved
    }

    /// Shift-click on a container slot: moves the stack to the bag as far as the bag has room. Works from any slot,
    /// the output included. Returns how many moved.
    pub fn shift_to_bag(&mut self, slot: usize, bag: &mut Inventory) -> u32 {
        let Some(Some(Stack::Material { key, count })) = self.slots.get(slot).cloned() else {
            return 0;
        };
        // Add the largest amount the bag takes. `add_material` is all or nothing, so the first success is the most.
        let mut n = count;
        while n > 0 && bag.add_material(key, n).is_err() {
            n -= 1;
        }
        if n == 0 {
            return 0;
        }
        self.slots[slot] = if n == count {
            None
        } else {
            Some(Stack::Material {
                key,
                count: count - n,
            })
        };
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bag() -> Inventory {
        Inventory::new(36)
    }

    #[test]
    fn chest_has_27_slots_on_a_nine_by_three_grid() {
        let c = Container::new(Kind::Chest);
        assert_eq!(c.slots.len(), 27);
        assert!(c.smelting.is_none());
        assert_eq!(CHEST_SLOTS[0].at, (0, 0));
        assert_eq!(CHEST_SLOTS[8].at, (8, 0));
        assert_eq!(CHEST_SLOTS[9].at, (0, 1));
        assert_eq!(CHEST_SLOTS[26].at, (8, 2));
    }

    #[test]
    fn furnace_has_input_fuel_and_output_with_a_smelt_process() {
        let f = Container::new(Kind::Furnace);
        assert_eq!(f.slots.len(), 3);
        assert_eq!(f.layout().slots[0].filter, Filter::Input);
        assert_eq!(f.layout().slots[1].filter, Filter::Fuel);
        assert_eq!(f.layout().slots[2].filter, Filter::TakeOnly);
        assert_eq!(
            f.layout().process,
            Some(Process::Smelt {
                input: 0,
                fuel: 1,
                output: 2
            })
        );
        assert!(f.smelting.is_some());
    }

    #[test]
    fn blocks_name_their_kind() {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).unwrap();
        assert_eq!(Kind::of_block(id("chest")), Some(Kind::Chest));
        assert_eq!(Kind::of_block(id("furnace")), Some(Kind::Furnace));
        assert_eq!(Kind::of_block(id("stone")), None);
        assert_eq!(Kind::of_block(0), None);
    }

    #[test]
    fn busy_states_belong_to_their_kind() {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).unwrap();
        assert_eq!(Kind::of_block(id("furnace_lit")), Some(Kind::Furnace));
        assert_eq!(Kind::of_block(id("chest_open")), Some(Kind::Chest));
        for q in 0..4 {
            for open in [false, true] {
                let b = crate::models::chest_state(q, open);
                assert_eq!(Kind::of_block(b), Some(Kind::Chest));
                assert_eq!(crate::models::chest_quarter(b), Some(q));
                let back = Kind::busy_block(b, !open).unwrap();
                assert_eq!(
                    crate::models::chest_quarter(back),
                    Some(q),
                    "facing is kept"
                );
                assert_eq!(back, crate::models::chest_state(q, !open));
            }
        }
        for k in [Kind::Chest, Kind::Furnace] {
            let (plain, busy) = k.block_ids();
            assert_ne!(plain, busy);
            assert_eq!(Kind::of_block(plain), Some(k));
            assert_eq!(Kind::of_block(busy), Some(k));
        }
    }

    #[test]
    fn take_all_empties_the_container_and_stops_the_fire() {
        let mut f = Container::new(Kind::Furnace);
        f.shift_in("orvale:oak_log", 5);
        f.smelting.as_mut().unwrap().burn_left = 10;
        let out = f.take_all();
        assert_eq!(out.len(), 1);
        assert!(f.slots.iter().all(Option::is_none));
        assert_eq!(f.smelting, Some(furnace::Smelting::default()));
    }

    #[test]
    fn kind_names_round_trip() {
        for kind in [Kind::Chest, Kind::Furnace, Kind::Barrel] {
            assert_eq!(Kind::from_name(kind.name()), Some(kind));
        }
        assert_eq!(Kind::from_name("barrel"), Some(Kind::Barrel));
    }

    #[test]
    fn output_slot_refuses_everything() {
        let f = Container::new(Kind::Furnace);
        assert!(!f.accepts(2, "orvale:oak_log"));
        assert!(!f.accepts(2, "cobble"));
    }

    #[test]
    fn fuel_slot_accepts_only_fuel() {
        let f = Container::new(Kind::Furnace);
        assert!(f.accepts(1, "orvale:oak_log"));
        assert!(!f.accepts(1, "cobble"));
        assert!(f.accepts(0, "orvale:iron_bars"));
        assert!(
            !f.accepts(0, "orvale:oak_log"),
            "fuel is not smeltable, so it stays out of the input"
        );
        assert!(!f.accepts(9, "orvale:oak_log"), "out of range refuses");
    }

    #[test]
    fn shift_from_bag_into_furnace_routes_fuel_to_the_fuel_slot() {
        let mut f = Container::new(Kind::Furnace);
        let mut b = bag();
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "orvale:oak_log",
                count: 5,
            }),
        );
        let moved = f.shift_from_bag(&mut b, 0);
        assert_eq!(moved, 5);
        assert_eq!(
            f.slots[1],
            Some(Stack::Material {
                key: "orvale:oak_log",
                count: 5
            })
        );
        assert_eq!(f.slots[0], None, "fuel never goes into the input");
        assert_eq!(b.get(0), None);
    }

    #[test]
    fn shift_from_bag_never_fills_an_output_slot() {
        let mut f = Container::new(Kind::Furnace);
        f.slots[2] = Some(Stack::Material {
            key: "orvale:iron_ingot",
            count: 1,
        });
        let mut b = bag();
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "orvale:iron_ingot",
                count: 3,
            }),
        );
        assert_eq!(
            f.shift_from_bag(&mut b, 0),
            0,
            "an ingot is not smeltable and the output takes nothing"
        );
        assert_eq!(
            f.slots[2],
            Some(Stack::Material {
                key: "orvale:iron_ingot",
                count: 1
            })
        );
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "orvale:iron_bars",
                count: 3,
            }),
        );
        assert_eq!(f.shift_from_bag(&mut b, 0), 3);
        assert_eq!(
            f.slots[0],
            Some(Stack::Material {
                key: "orvale:iron_bars",
                count: 3
            })
        );
        assert_eq!(
            f.slots[2],
            Some(Stack::Material {
                key: "orvale:iron_ingot",
                count: 1
            })
        );
    }

    #[test]
    fn non_fuel_is_refused_by_the_fuel_slot_and_stays_in_the_bag() {
        let mut f = Container::new(Kind::Furnace);
        let mut b = bag();
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "dirt",
                count: 2,
            }),
        );
        assert_eq!(
            f.shift_from_bag(&mut b, 0),
            0,
            "dirt is neither smeltable nor fuel"
        );
        assert_eq!(
            b.get(0),
            Some(&Stack::Material {
                key: "dirt",
                count: 2
            })
        );
    }

    #[test]
    fn shift_from_bag_tops_up_partial_stacks_before_empty_slots() {
        let mut c = Container::new(Kind::Chest);
        c.slots[4] = Some(Stack::Material {
            key: "cobble",
            count: 90,
        });
        let mut b = bag();
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "cobble",
                count: 20,
            }),
        );
        assert_eq!(c.shift_from_bag(&mut b, 0), 20);
        assert_eq!(
            c.slots[4],
            Some(Stack::Material {
                key: "cobble",
                count: 99
            })
        );
        assert_eq!(
            c.slots[0],
            Some(Stack::Material {
                key: "cobble",
                count: 11
            })
        );
        assert_eq!(c.slots[1], None);
    }

    #[test]
    fn stacks_cap_at_ninety_nine_per_slot() {
        let mut c = Container::new(Kind::Chest);
        assert_eq!(c.shift_in("cobble", 250), 250);
        for slot in c.slots.iter().take(2) {
            assert!(matches!(slot, Some(Stack::Material { count: 99, .. })));
        }
        assert_eq!(
            c.slots[2],
            Some(Stack::Material {
                key: "cobble",
                count: 52
            })
        );
    }

    #[test]
    fn a_full_chest_takes_what_fits_and_leaves_the_rest_in_the_bag() {
        let mut c = Container::new(Kind::Chest);
        for slot in c.slots.iter_mut() {
            *slot = Some(Stack::Material {
                key: "cobble",
                count: 99,
            });
        }
        c.slots[26] = Some(Stack::Material {
            key: "cobble",
            count: 97,
        });
        let mut b = bag();
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "cobble",
                count: 10,
            }),
        );
        assert_eq!(c.shift_from_bag(&mut b, 0), 2);
        assert_eq!(
            b.get(0),
            Some(&Stack::Material {
                key: "cobble",
                count: 8
            })
        );
    }

    #[test]
    fn shift_from_bag_moves_gear_not_at_all() {
        let mut c = Container::new(Kind::Chest);
        let mut b = bag();
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "orvale:oak_log",
                count: 0,
            }),
        );
        b.set_slot(0, None);
        assert_eq!(c.shift_from_bag(&mut b, 0), 0);
    }

    #[test]
    fn shift_out_of_the_output_goes_to_the_bag() {
        let mut f = Container::new(Kind::Furnace);
        f.slots[2] = Some(Stack::Material {
            key: "cobble",
            count: 4,
        });
        let mut b = bag();
        assert_eq!(f.shift_to_bag(2, &mut b), 4);
        assert_eq!(f.slots[2], None);
        assert_eq!(b.count("cobble"), 4);
    }

    #[test]
    fn shift_out_leaves_what_the_bag_cannot_take() {
        let mut c = Container::new(Kind::Chest);
        c.slots[0] = Some(Stack::Material {
            key: "cobble",
            count: 99,
        });
        let mut b = Inventory::new(1);
        b.set_slot(
            0,
            Some(Stack::Material {
                key: "orvale:oak_log",
                count: 1,
            }),
        );
        // One bag slot holds one stack of another item: nothing fits.
        assert_eq!(c.shift_to_bag(0, &mut b), 0);
        assert_eq!(
            c.slots[0],
            Some(Stack::Material {
                key: "cobble",
                count: 99
            })
        );
    }

    #[test]
    fn smoker_takes_only_food_and_cooks_twice_as_fast() {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).unwrap();
        assert_eq!(Kind::of_block(id("smoker")), Some(Kind::Smoker));
        assert_eq!(Kind::of_block(id("smoker_n")), Some(Kind::Smoker));
        let mut s = Container::new(Kind::Smoker);
        assert!(s.accepts(0, "orvale:wheat"));
        assert!(s.accepts(0, "orvale:raw_venison"));
        assert!(!s.accepts(0, "orvale:iron_bars"));
        assert!(!s.accepts(0, "sand"));
        s.slots[0] = Some(Stack::Material {
            key: "orvale:wheat",
            count: 1,
        });
        s.slots[1] = Some(Stack::Material {
            key: "orvale:coal",
            count: 1,
        });
        let mut carry = 0.0;
        let mut all = Containers::new();
        all.insert([0, 0, 0], s);
        // 40 ticks at twice the speed finish an 80-tick milling.
        for _ in 0..8 {
            furnace::tick_all(&mut all, &mut carry, 0.25);
        }
        let out = all[&[0, 0, 0]].slots[2].as_ref().and_then(|x| match x {
            Stack::Material { key, .. } => Some(key.to_string()),
            _ => None,
        });
        assert_eq!(out.as_deref(), Some("orvale:wheat_flour"));
    }
}
