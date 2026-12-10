//! Randomised checks for the bag, the hotbar, the gear slots, the crafting grid and the ground.
//!
//! Each seed plays a long random sequence of the things a player can do with items: add and take materials,
//! drop and pick up stacks, move stacks between slots (drag, tap-tap, merge, swap), craft, equip, bind and step
//! the hotbar. After every step the tests check three things:
//!
//! - Counts are conserved. Materials in the bag and on the ground, and gear in the bag, on the ground and worn,
//!   change only by what the step says it did (a craft spends its ingredients and makes its output, a placed
//!   block leaves the bag, and so on).
//! - A refused step changes nothing at all: the profile, the grid and the ground are exactly as they were.
//! - The state stays well formed: no empty or oversized material stack, only known keys, and every hotbar key
//!   points at a bag slot that exists.
//!
//! Randomness comes from the seeded `Rng`, so a failure names its seed and step and replays exactly.

use std::collections::BTreeMap;

use super::data;
use super::inventory::{
    item_block, Stack, ANY_LOG, DEFAULT_SLOTS, HOTBAR_SIZE, LOG_KINDS, STACK_LIMIT,
};
use super::item::Gear;
use super::profile::Profile;
use super::recipe::{self, Makes, Recipe};
use super::rng::Rng;
use super::slots::{self, Slot};
use crate::mode::GameMode;
use crate::save::codec::{decode, encode};
use crate::save::Snapshot;

/// Seeds played. Each seed is a separate game from an empty bag.
const SEEDS: u64 = 400;
/// Steps per seed.
const STEPS: usize = 300;

type Grid = [Option<(&'static str, u32)>; 4];

/// The whole item state a player can touch: the profile (bag, hotbar, worn gear), the crafting grid and the
/// stacks lying on the ground.
#[derive(Clone, Debug, PartialEq)]
struct World {
    profile: Profile,
    grid: Grid,
    ground: Vec<Stack>,
}

/// How much of each material and how much gear a successful step should add (positive) or remove (negative).
#[derive(Default)]
struct Delta {
    mats: Vec<(&'static str, i64)>,
    gear: i64,
}

impl Delta {
    fn none() -> Option<Self> {
        Some(Self::default())
    }
    fn mat(key: &'static str, n: i64) -> Option<Self> {
        Some(Self {
            mats: vec![(key, n)],
            gear: 0,
        })
    }
    fn gear(n: i64) -> Option<Self> {
        Some(Self {
            mats: Vec::new(),
            gear: n,
        })
    }
}

/// The counts of everything that must be conserved, read fresh from the world.
#[derive(Debug, PartialEq, Eq)]
struct Tally {
    materials: BTreeMap<&'static str, i64>,
    gear: i64,
}

fn tally(world: &World) -> Tally {
    let mut materials: BTreeMap<&'static str, i64> = BTreeMap::new();
    let mut gear = 0i64;
    let stacks = world
        .profile
        .inventory
        .slots()
        .iter()
        .flatten()
        .chain(world.ground.iter())
        .cloned()
        .chain(
            world
                .grid
                .iter()
                .flatten()
                .map(|&(key, count)| Stack::Material { key, count }),
        );
    for stack in stacks {
        match stack {
            Stack::Material { key, count } => {
                // Every log kind is one bucket here: a recipe that takes any log takes it from whichever kind.
                let key = if LOG_KINDS.contains(&key) {
                    ANY_LOG
                } else {
                    key
                };
                *materials.entry(key).or_insert(0) += i64::from(count);
            }
            Stack::Gear(_) => gear += 1,
        }
    }
    gear += world.profile.equipment.iter().count() as i64;
    materials.retain(|_, n| *n != 0);
    Tally { materials, gear }
}

/// `before` with `delta` applied: what the tally should read after a successful step.
fn expected(before: &Tally, delta: &Delta) -> Tally {
    let mut materials = before.materials.clone();
    for &(key, n) in &delta.mats {
        // Same bucket as `tally`: a log kind counts as any log.
        let key = if LOG_KINDS.contains(&key) {
            ANY_LOG
        } else {
            key
        };
        *materials.entry(key).or_insert(0) += n;
    }
    materials.retain(|_, n| *n != 0);
    Tally {
        materials,
        gear: before.gear + delta.gear,
    }
}

/// Every material key the game knows, block items included.
fn material_keys() -> Vec<&'static str> {
    data::MATERIALS
        .iter()
        .map(|m| m.key)
        .chain(["cobble", "grass_tuft"])
        .collect()
}

fn pick<T: Copy>(rng: &mut Rng, items: &[T]) -> T {
    items[rng.below(items.len() as u32) as usize]
}

fn random_slot(rng: &mut Rng) -> Slot {
    match rng.below(4) {
        0 => Slot::Bag(rng.below(DEFAULT_SLOTS as u32) as usize),
        1 => Slot::Hotbar(rng.below(HOTBAR_SIZE as u32) as usize),
        2 => Slot::Gear(rng.below(8) as usize),
        _ => Slot::Craft(rng.below(4) as usize),
    }
}

impl World {
    fn new() -> Self {
        Self {
            profile: Profile::new(),
            grid: [None; 4],
            ground: Vec::new(),
        }
    }

    /// Plays one random step. Returns a label for failure messages and what the step should have changed:
    /// `Some(delta)` for a step that succeeded, `None` for one that was refused (and so changed nothing).
    fn step(&mut self, rng: &mut Rng, keys: &[&'static str]) -> (String, Option<Delta>) {
        let recipes = recipe::all();
        match rng.below(16) {
            0 => {
                let key = pick(rng, keys);
                let n = 1 + rng.below(120);
                let ok = self.profile.inventory.add_material(key, n).is_ok();
                (
                    format!("add_material {key} {n}"),
                    if ok {
                        Delta::mat(key, i64::from(n))
                    } else {
                        None
                    },
                )
            }
            1 => {
                let key = pick(rng, keys);
                let n = 1 + rng.below(60);
                let ok = self.profile.inventory.take_material(key, n).is_ok();
                (
                    format!("take_material {key} {n}"),
                    if ok {
                        Delta::mat(key, -i64::from(n))
                    } else {
                        None
                    },
                )
            }
            2 => {
                let from = random_slot(rng);
                let to = random_slot(rng);
                let ok = slots::apply(&mut self.grid, &mut self.profile, from, to);
                (
                    format!("drop {from:?} -> {to:?}"),
                    if ok { Delta::none() } else { None },
                )
            }
            3 => {
                let slot = rng.below(DEFAULT_SLOTS as u32) as usize;
                let taken = self.profile.inventory.take_one(slot);
                let label = format!("take_one {slot}");
                match taken {
                    // The unit leaves the bag: it went down in the world or into a craft.
                    Some(Stack::Material { key, count }) => {
                        (label, Delta::mat(key, -i64::from(count)))
                    }
                    Some(Stack::Gear(_)) => (label, Delta::gear(-1)),
                    None => (label, None),
                }
            }
            4 => {
                let items: Vec<&'static str> = data::ITEMS.iter().map(|i| i.key).collect();
                let item = pick(rng, &items);
                let ok = self.profile.inventory.add_gear(Gear::new(item)).is_ok();
                (
                    format!("add_gear {item}"),
                    if ok { Delta::gear(1) } else { None },
                )
            }
            5 => {
                let slot = rng.below(DEFAULT_SLOTS as u32) as usize;
                let ok = self.profile.equip(slot).is_ok();
                (
                    format!("equip {slot}"),
                    if ok { Delta::none() } else { None },
                )
            }
            6 => {
                let r = &recipes[rng.below(recipes.len() as u32) as usize];
                let label = format!("craft {}", r.key);
                let ok = recipe::craft(r, &mut self.profile.inventory).is_ok();
                (label, if ok { Some(craft_delta(r)) } else { None })
            }
            7 => {
                let r = &recipes[rng.below(recipes.len() as u32) as usize];
                let costs: Vec<(&'static str, i64)> = r
                    .ingredients
                    .iter()
                    .map(|&(k, n)| (k, -i64::from(n)))
                    .collect();
                let ok = self.profile.inventory.take_all(r.ingredients).is_ok();
                let delta = Delta {
                    mats: costs,
                    gear: 0,
                };
                (
                    format!("take_all {}", r.key),
                    if ok { Some(delta) } else { None },
                )
            }
            8 => {
                let key = rng.below(HOTBAR_SIZE as u32) as usize;
                let slot = rng.below(DEFAULT_SLOTS as u32) as usize;
                self.profile.hotbar.bind(key, slot);
                (format!("bind {key} {slot}"), Delta::none())
            }
            9 => {
                let key = rng.below(HOTBAR_SIZE as u32) as usize;
                self.profile.hotbar.select(key);
                let steps = rng.below(7) as i32 - 3;
                self.profile.hotbar.step(steps);
                (format!("select {key} step {steps}"), Delta::none())
            }
            10 => {
                // Drop a whole stack from its bag slot onto the ground.
                let slot = rng.below(DEFAULT_SLOTS as u32) as usize;
                match self.profile.inventory.get(slot).cloned() {
                    Some(stack) => {
                        self.profile.inventory.set_slot(slot, None);
                        self.ground.push(stack);
                        (format!("ground_drop {slot}"), Delta::none())
                    }
                    None => (format!("ground_drop {slot} (empty)"), None),
                }
            }
            12 => {
                // Craft from the grid's real cells, one batch or the most they hold.
                let max = rng.below(2) == 0;
                let label = format!("craft_cells max={max}");
                match recipe::craft_cells(&mut self.grid, &mut self.profile.inventory, max, None) {
                    Ok(made) => {
                        let mut d = craft_delta(&made.recipe);
                        for (_, n) in d.mats.iter_mut() {
                            *n *= i64::from(made.batches);
                        }
                        d.gear *= i64::from(made.batches);
                        (label, Some(d))
                    }
                    Err(_) => (label, None),
                }
            }
            13 => {
                // The recipe book fills the grid from the bag. Nothing is made or lost.
                let r = &recipes[rng.below(recipes.len() as u32) as usize];
                let max = rng.below(2) == 0;
                let label = format!("fill_cells {} max={max}", r.key);
                let times = recipe::fill_cells(r, &mut self.grid, &mut self.profile.inventory, max);
                (label, if times > 0 { Delta::none() } else { None })
            }
            14 => {
                let from = random_slot(rng);
                let ok = slots::shift_move(&mut self.grid, &mut self.profile, from);
                (
                    format!("shift_move {from:?}"),
                    if ok { Delta::none() } else { None },
                )
            }
            15 => {
                // The Pack closes: the grid goes back to the bag as far as it fits.
                let had = self.grid.iter().any(Option::is_some);
                slots::return_grid(&mut self.grid, &mut self.profile);
                ("return_grid".into(), if had { Delta::none() } else { None })
            }
            _ => {
                // Pick up the newest stack on the ground. A refused pickup leaves it there.
                match self.ground.pop() {
                    Some(stack) => match self.profile.inventory.add_stack(stack.clone()) {
                        Ok(()) => ("ground_pickup".into(), Delta::none()),
                        Err(_) => {
                            self.ground.push(stack);
                            ("ground_pickup (refused)".into(), None)
                        }
                    },
                    None => ("ground_pickup (none)".into(), None),
                }
            }
        }
    }

    /// The state is well formed. Checked after every step.
    fn check_well_formed(&self, seed: u64, step: usize, label: &str) {
        let at = || format!("seed {seed} step {step} ({label})");
        for (slot, stack) in self.profile.inventory.slots().iter().enumerate() {
            match stack {
                Some(Stack::Material { key, count }) => {
                    assert!(
                        *count >= 1 && *count <= STACK_LIMIT,
                        "{}: slot {slot} holds {count} of {key}",
                        at()
                    );
                    assert!(
                        data::material(key).is_some() || item_block(key).is_some(),
                        "{}: slot {slot} holds unknown key {key}",
                        at()
                    );
                }
                Some(Stack::Gear(gear)) => assert!(
                    data::item(gear.item).is_some(),
                    "{}: slot {slot} holds unknown gear {}",
                    at(),
                    gear.item
                ),
                None => {}
            }
        }
        for (i, cell) in self.grid.iter().enumerate() {
            if let Some((key, count)) = cell {
                assert!(
                    (1..=STACK_LIMIT).contains(count),
                    "{}: cell {i} holds {count} of {key}",
                    at()
                );
                assert!(
                    data::material(key).is_some() || item_block(key).is_some(),
                    "{}: cell {i} holds unknown key {key}",
                    at()
                );
            }
        }
        for key in 0..HOTBAR_SIZE {
            if let Some(slot) = self.profile.hotbar.binding(key) {
                assert!(
                    slot < DEFAULT_SLOTS,
                    "{}: hotbar key {key} points at slot {slot}, past the bag",
                    at()
                );
            }
        }
        assert!(self.profile.hotbar.selected() < HOTBAR_SIZE, "{}", at());
    }
}

impl World {
    /// Saving and loading gives back the same bag, hotbar and grid. The ground is saved as drops, not here.
    fn check_save_round_trip(&self, seed: u64, step: usize) {
        let snapshot = Snapshot {
            seed: 7,
            mode: GameMode::default(),
            pose: None,
            profile: self.profile.clone(),
            grid: self.grid,
            drops: Vec::new(),
        };
        let read = decode(&encode(&snapshot, 0))
            .unwrap_or_else(|e| panic!("seed {seed} step {step}: a save did not read back: {e:?}"));
        let got = read.snapshot;
        assert_eq!(
            got.profile.inventory.slots(),
            self.profile.inventory.slots(),
            "seed {seed} step {step}: the bag changed across a save"
        );
        assert_eq!(
            got.grid, self.grid,
            "seed {seed} step {step}: the grid changed across a save"
        );
        for key in 0..HOTBAR_SIZE {
            assert_eq!(
                got.profile.hotbar.binding(key),
                self.profile.hotbar.binding(key),
                "seed {seed} step {step}: hotbar key {key} changed across a save"
            );
        }
        assert_eq!(
            got.profile.hotbar.selected(),
            self.profile.hotbar.selected(),
            "seed {seed} step {step}: the selected hotbar key changed across a save"
        );
    }
}

/// What a craft changes: the ingredients leave the bag, and the output comes in.
fn craft_delta(r: &Recipe) -> Delta {
    let mut mats: Vec<(&'static str, i64)> = r
        .ingredients
        .iter()
        .map(|&(k, n)| (k, -i64::from(n)))
        .collect();
    match r.makes {
        Makes::Gear(_) => Delta { mats, gear: 1 },
        Makes::Items { key, count } => {
            mats.push((key, i64::from(count)));
            Delta { mats, gear: 0 }
        }
    }
}

#[test]
fn random_item_sequences_conserve_counts_and_refuse_cleanly() {
    let keys = material_keys();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5);
        let mut world = World::new();
        for step in 0..STEPS {
            let before = world.clone();
            let before_tally = tally(&before);
            let (label, change) = world.step(&mut rng, &keys);
            let after_tally = tally(&world);
            match change {
                Some(delta) => assert_eq!(
                    after_tally,
                    expected(&before_tally, &delta),
                    "seed {seed} step {step} ({label}): counts changed by more than the step did"
                ),
                None => assert_eq!(
                    world, before,
                    "seed {seed} step {step} ({label}): a refused step changed the state"
                ),
            }
            world.check_well_formed(seed, step, &label);
            if step % 25 == 24 {
                world.check_save_round_trip(seed, step);
            }
        }
    }
}

#[test]
fn a_full_bag_refuses_a_drop_and_keeps_its_count() {
    // Every bag slot holds a full stack, so a second material cannot be picked up and nothing may move.
    let mut world = World::new();
    for slot in 0..DEFAULT_SLOTS {
        world.profile.inventory.set_slot(
            slot,
            Some(Stack::Material {
                key: "orvale:sap",
                count: STACK_LIMIT,
            }),
        );
    }
    world.ground.push(Stack::Material {
        key: "cobble",
        count: 4,
    });
    let before = world.clone();
    assert!(world.ground.last().is_some());
    assert!(world
        .profile
        .inventory
        .add_stack(world.ground[0].clone())
        .is_err());
    assert_eq!(world, before);
}

#[test]
fn a_refused_equip_changes_nothing() {
    // A material in the bag is not gear, so equipping it is refused and the bag keeps it.
    let mut world = World::new();
    world.profile.inventory.set_slot(
        3,
        Some(Stack::Material {
            key: "orvale:sap",
            count: 2,
        }),
    );
    let before = world.clone();
    assert!(world.profile.equip(3).is_err());
    assert_eq!(world, before);
}

#[test]
fn a_refused_craft_takes_no_ingredients() {
    // Give the bag only half of an axe's ingredients: the craft must take none of them.
    let mut world = World::new();
    world
        .profile
        .inventory
        .add_material("orvale:oak_log", 8)
        .unwrap();
    let before = world.clone();
    let axe = recipe::all()
        .into_iter()
        .find(|r| r.key == "orvale:oak_axe")
        .expect("the oak axe has a recipe");
    assert!(recipe::craft(&axe, &mut world.profile.inventory).is_err());
    assert_eq!(world, before);
}
