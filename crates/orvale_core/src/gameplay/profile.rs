//! The player's state: stat XP, the bag and hotbar, what is equipped, and the press that ties them together.

use super::action::{judge_offset, Action, Judge, Streak};
use super::data;
use super::effect::Effect;
use super::inventory::{Hotbar, InvError, Inventory, Stack, DEFAULT_SLOTS, HOTBAR_SIZE};
use super::item::Gear;
use super::pipeline::{derive, Derived};
use super::rng::Rng;
use super::stat::{self, TrainedBy};

/// What is worn or held. One tool per action, one piece per armour slot, two accessories.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Equipment {
    pub tools: [Option<Gear>; 6],
    pub armour: [Option<Gear>; 3],
    pub accessories: [Option<Gear>; 2],
}

impl Equipment {
    /// Every equipped piece.
    pub fn iter(&self) -> impl Iterator<Item = &Gear> {
        self.tools
            .iter()
            .chain(self.armour.iter())
            .chain(self.accessories.iter())
            .flatten()
    }

    /// Puts `gear` in its slot and returns the piece it displaced. Accessories fill the first empty slot;
    /// when both are full, the first is displaced.
    pub fn place(&mut self, gear: Gear) -> Result<Option<Gear>, EquipError> {
        let def = gear.def().ok_or(EquipError::UnknownItem)?;
        let slot: &mut Option<Gear> = match def.layer {
            super::item::Layer::Tool(action) => &mut self.tools[action.index()],
            super::item::Layer::Armour(piece) => &mut self.armour[piece.index()],
            super::item::Layer::Break(_) => return Err(EquipError::NotWearable),
            super::item::Layer::Accessory => {
                match self.accessories.iter().position(|s| s.is_none()) {
                    Some(i) => &mut self.accessories[i],
                    None => &mut self.accessories[0],
                }
            }
        };
        Ok(slot.replace(gear))
    }
}

/// Why an equip was refused. A refused equip changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipError {
    /// The bag slot is empty.
    Empty,
    /// The bag slot holds materials, not gear.
    NotGear,
    UnknownItem,
    /// A break tool (pickaxe, axe, shovel) is held in the hand, not worn.
    NotWearable,
}

/// What one press did.
#[derive(Clone, Debug, PartialEq)]
pub struct PressReport {
    pub judge: Judge,
    /// Damage this press deals to the node, from `Derived::press_power`.
    pub damage: f32,
    /// XP each trained stat earned from this press.
    pub xp: f64,
    /// Materials added to the bag from the press's yield.
    pub yielded: u32,
    /// Materials from accessories that fired on this press.
    pub drops: Vec<&'static str>,
    /// Something was lost because the bag was full.
    pub lost: bool,
}

/// The whole player state. Everything the game reads about the player comes through here.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    stat_xp: Vec<f64>,
    press_counts: [u32; 6],
    streak: Streak,
    pub inventory: Inventory,
    pub equipment: Equipment,
    pub hotbar: Hotbar,
    /// The button line's stats, skill XP and presses (see `crate::buttons`). Kept apart from `stat_xp`.
    pub buttons: crate::buttons::Ledger,
}

impl Default for Profile {
    fn default() -> Self {
        Self::new()
    }
}

impl Profile {
    /// A new player: no XP, an empty bag of `DEFAULT_SLOTS`, nothing equipped.
    pub fn new() -> Self {
        Self {
            stat_xp: vec![0.0; data::STATS.len()],
            press_counts: [0; 6],
            streak: Streak::default(),
            inventory: Inventory::new(DEFAULT_SLOTS),
            equipment: Equipment::default(),
            hotbar: Hotbar::default(),
            buttons: crate::buttons::Ledger::default(),
        }
    }

    /// Which bag slots hold something, to compare with `bind_new` after an add.
    fn occupied(&self) -> Vec<bool> {
        self.inventory.slots().iter().map(Option::is_some).collect()
    }

    /// Gives every slot filled since `before` a hotbar key, when no key points at it yet: the first key that is
    /// unbound, or bound to an empty slot, takes it. A picked-up stack therefore shows on an empty hotbar, wherever
    /// in the bag it landed.
    fn bind_new(&mut self, before: &[bool]) {
        for slot in 0..self.inventory.slots().len() {
            let was = before.get(slot).copied().unwrap_or(false);
            if was || self.inventory.get(slot).is_none() {
                continue;
            }
            let bound = (0..HOTBAR_SIZE).any(|k| self.hotbar.binding(k) == Some(slot));
            if bound {
                continue;
            }
            let free = (0..HOTBAR_SIZE).find(|&k| match self.hotbar.binding(k) {
                None => true,
                Some(b) => self.inventory.get(b).is_none(),
            });
            if let Some(k) = free {
                self.hotbar.bind(k, slot);
            }
        }
    }

    /// `Inventory::add_material`, and an empty hotbar key takes any new stack it makes.
    pub fn add_material(&mut self, key: &'static str, count: u32) -> Result<(), InvError> {
        let before = self.occupied();
        let r = self.inventory.add_material(key, count);
        self.bind_new(&before);
        r
    }

    /// `Inventory::add_stack` (a pickup), and an empty hotbar key takes any new stack it makes.
    pub fn add_stack(&mut self, stack: Stack) -> Result<(), InvError> {
        let before = self.occupied();
        let r = self.inventory.add_stack(stack);
        self.bind_new(&before);
        r
    }

    /// Total XP of the stat `key`. Zero for an unknown key.
    pub fn xp(&self, key: &str) -> f64 {
        data::stat_index(key).map_or(0.0, |i| self.stat_xp[i])
    }

    /// Raw XP per stat, in `data::STATS` order.
    pub fn xp_by_index(&self) -> &[f64] {
        &self.stat_xp
    }

    /// Presses of each action so far, in `Action::ALL` order.
    pub fn press_counts(&self) -> [u32; 6] {
        self.press_counts
    }

    /// Puts back saved progress on a new profile: XP for each stat in `data::STATS` order, the press counts and
    /// the Perfect streak. Only the save loader calls this. A slice shorter than the stat list leaves the rest at zero.
    pub fn restore_progress(&mut self, stat_xp: &[f64], press_counts: [u32; 6], streak: u32) {
        for (slot, xp) in self.stat_xp.iter_mut().zip(stat_xp) {
            *slot = *xp;
        }
        self.press_counts = press_counts;
        self.streak = Streak::from_count(streak);
    }

    pub fn streak(&self) -> Streak {
        self.streak
    }

    /// Sets the stat `key` to the XP for `level`. For tests and debug views. False if the key is unknown.
    pub fn set_level(&mut self, key: &str, level: u32) -> bool {
        match data::stat_index(key) {
            Some(i) => {
                self.stat_xp[i] = stat::xp_for_level(level);
                true
            }
            None => false,
        }
    }

    /// The derived numbers for the current profile.
    pub fn derived(&self) -> Derived {
        derive(self)
    }

    /// One press of `action`. `offset_px` is the press's distance from the ring's bright band centre.
    /// `auto` is the auto-press option: it always lands Good, never Perfect, and gets no Perfect upgrade.
    pub fn press(
        &mut self,
        action: Action,
        offset_px: f32,
        auto: bool,
        rng: &mut Rng,
    ) -> PressReport {
        let d = derive(self);

        let mut judge = if auto {
            Judge::Good
        } else {
            judge_offset(offset_px)
        };
        // Stats can upgrade a Good press to Perfect (Knot). Miss stays Miss.
        if !auto && judge == Judge::Good && rng.next_f32() < d.perfect_upgrade {
            judge = Judge::Perfect;
        }
        self.streak.record(judge);

        // XP: judge base, then the streak bonus, then the stat bonus (Sapphire).
        let xp = judge_xp(judge)
            * (1.0 + f64::from(self.streak.xp_bonus()))
            * (1.0 + f64::from(d.xp_bonus));
        for (i, stat) in data::STATS.iter().enumerate() {
            let trains = match stat.trained_by {
                TrainedBy::Press(a) => a == action,
                TrainedBy::AnyPress => true,
                TrainedBy::Pending(_) => false,
            };
            if trains {
                self.stat_xp[i] += xp;
            }
        }

        // Yield: a Perfect yields double (plus Ruby), Good yields one, Miss yields half, rounded at random.
        let multiplier = match judge {
            Judge::Perfect => d.perfect_yield,
            Judge::Good => 1.0,
            Judge::Miss => 0.5,
        };
        let mut yielded = 0;
        let mut lost = false;
        if let Some(key) = data::yield_for(action) {
            let count = stochastic_round(multiplier, rng);
            if count > 0 {
                match self.add_material(key, count) {
                    Ok(()) => yielded = count,
                    Err(_) => lost = true,
                }
            }
        }

        // Accessory hooks: count this action's presses and fire any that come due.
        let index = action.index();
        self.press_counts[index] += 1;
        let presses = self.press_counts[index];
        let mut drops = Vec::new();
        let before = self.occupied();
        for gear in self.equipment.accessories.iter().flatten() {
            let effects: &[Effect] = match gear.def() {
                Some(def) => def.effects,
                None => &[],
            };
            for &effect in effects {
                if let Effect::EveryNthPress {
                    action: due,
                    n,
                    drop,
                } = effect
                {
                    if due == action && n > 0 && presses.is_multiple_of(n) {
                        match self.inventory.add_material(drop, 1) {
                            Ok(()) => drops.push(drop),
                            Err(_) => lost = true,
                        }
                    }
                }
            }
        }

        self.bind_new(&before);

        PressReport {
            judge,
            damage: d.press_power[index],
            xp,
            yielded,
            drops,
            lost,
        }
    }

    /// Equips the gear in bag slot `bag_slot`. The piece it displaces goes back into the same slot.
    pub fn equip(&mut self, bag_slot: usize) -> Result<(), EquipError> {
        let gear = match self.inventory.get(bag_slot) {
            Some(Stack::Gear(gear)) => gear.clone(),
            Some(Stack::Material { .. }) => return Err(EquipError::NotGear),
            None => return Err(EquipError::Empty),
        };
        let displaced = self.equipment.place(gear)?;
        self.inventory
            .set_slot(bag_slot, displaced.map(Stack::Gear));
        Ok(())
    }
}

/// XP per press before bonuses: Perfect is double, Good and Miss are single.
fn judge_xp(judge: Judge) -> f64 {
    match judge {
        Judge::Perfect => 2.0,
        Judge::Good | Judge::Miss => 1.0,
    }
}

/// Rounds `x` up or down at random, in proportion. 2.4 gives 2 about 60% of the time and 3 about 40%.
fn stochastic_round(x: f32, rng: &mut Rng) -> u32 {
    let base = x.floor();
    base as u32 + u32::from(rng.next_f32() < x - base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::item::{craft, Armour};
    use crate::gameplay::reforge::reforge_with_roll;

    const OAK_TREE_HP: f32 = 24.0;

    /// A hotbar bound to bag slots 20 to 28, as left behind by dragging things around.
    fn rebound() -> Profile {
        let mut p = Profile::new();
        for k in 0..HOTBAR_SIZE {
            p.hotbar.bind(k, 20 + k);
        }
        p
    }

    #[test]
    fn a_pickup_lands_on_an_empty_hotbar_wherever_the_bag_put_it() {
        // The bag fills from slot 0, but the hotbar looks at 20 to 28: the new stack must still show.
        let mut p = rebound();
        p.add_stack(Stack::Material {
            key: "orvale:oak_log",
            count: 3,
        })
        .unwrap();
        assert_eq!(p.hotbar.binding(0), Some(0));
        assert_eq!(
            p.hotbar
                .selected_stack(&p.inventory)
                .map(|s| matches!(s, Stack::Material { .. })),
            Some(true)
        );
        // A second kind takes the next empty key.
        p.add_material("orvale:sap", 2).unwrap();
        assert_eq!(p.hotbar.binding(1), Some(1));
        // Topping up a stack already on the hotbar binds nothing new.
        p.add_material("orvale:oak_log", 1).unwrap();
        assert_eq!(p.hotbar.binding(2), Some(22));
    }

    #[test]
    fn a_pickup_on_an_unbound_hotbar_binds_the_first_key() {
        let mut p = Profile::new();
        p.add_material("orvale:oak_log", 1).unwrap();
        assert_eq!(p.hotbar.binding(0), Some(0));
    }

    #[test]
    fn a_full_hotbar_leaves_its_bindings_alone() {
        let mut p = Profile::new();
        for k in 0..HOTBAR_SIZE {
            p.add_stack(Stack::Material {
                key: "orvale:oak_log",
                count: crate::gameplay::inventory::STACK_LIMIT,
            })
            .unwrap();
            assert_eq!(p.hotbar.binding(k), Some(k));
        }
        p.add_material("orvale:sap", 1).unwrap();
        for k in 0..HOTBAR_SIZE {
            assert_eq!(p.hotbar.binding(k), Some(k));
        }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-4
    }

    /// Chops centred presses until the tree falls. Returns the press count and the logs gathered.
    fn fell_tree(p: &mut Profile, hp: f32, rng: &mut Rng) -> (u32, u32) {
        let mut hp = hp;
        let mut presses = 0;
        let mut logs = 0;
        while hp > 0.0 {
            let report = p.press(Action::Chop, 0.0, false, rng);
            hp -= report.damage;
            presses += 1;
            logs += report.yielded;
        }
        (presses, logs)
    }

    #[test]
    fn bare_hands_fell_the_oak_in_22_presses() {
        let mut p = Profile::new();
        p.set_level("grain", 10);
        let (presses, logs) = fell_tree(&mut p, OAK_TREE_HP, &mut Rng::new(1));
        assert_eq!(presses, 22, "1.0 × 1.10 per press against 24 HP");
        assert_eq!(logs, 44, "a Perfect yields two logs");
    }

    #[test]
    fn oak_chain_from_bare_hands_to_swift_axe() {
        let mut p = Profile::new();
        p.set_level("grain", 10);
        p.inventory.add_material("orvale:oak_log", 20).unwrap();
        p.inventory.add_material("orvale:sap", 2).unwrap();
        p.inventory.add_material("orvale:gem_dust", 1).unwrap();
        let mut rng = Rng::new(7);
        let chop = Action::Chop.index();

        // 1. Bare hands: 22 presses.
        let (bare, _) = fell_tree(&mut p, OAK_TREE_HP, &mut rng);
        assert_eq!(bare, 22);

        // 2. Craft and equip an Oak Axe: power 4 × 1.10 = 4.4, so 6 presses.
        let slot = craft("orvale:oak_axe", &mut p.inventory).unwrap();
        assert_eq!(
            p.inventory.count("orvale:sap"),
            0,
            "the recipe used the two Sap"
        );
        p.equip(slot).unwrap();
        assert!(near(f64::from(p.derived().press_power[chop]), 4.4));
        let (axe, _) = fell_tree(&mut p, OAK_TREE_HP, &mut rng);
        assert_eq!(axe, 6);

        // 3. Reforge with roll 0, which lands on Swift. Swift is +15% action speed (the prefix table).
        //    It leaves power alone, so the press count stays at 6. No press-time model exists yet, so this
        //    checks the speed value that a time model will read.
        let gear = p.equipment.tools[chop].as_mut().unwrap();
        let prefix = reforge_with_roll(gear, &mut p.inventory, 0).unwrap();
        assert_eq!(prefix, "orvale:swift");
        assert_eq!(p.inventory.count("orvale:gem_dust"), 0);
        let d = p.derived();
        assert!(near(f64::from(d.action_speed[chop]), 1.15));
        assert!(near(f64::from(d.press_power[chop]), 4.4));
        let (swift_presses, _) = fell_tree(&mut p, OAK_TREE_HP, &mut rng);
        assert_eq!(
            swift_presses, axe,
            "speed does not change how many presses a tree takes"
        );
    }

    #[test]
    fn a_centred_press_trains_grain_and_gems_but_not_iron() {
        let mut p = Profile::new();
        let report = p.press(Action::Chop, 0.0, false, &mut Rng::new(2));
        assert_eq!(report.judge, Judge::Perfect);
        // Perfect is 2 XP, times 1.05 from a streak of one.
        assert!(near(p.xp("grain"), 2.1));
        assert!(near(p.xp("ruby"), 2.1), "Gems take any press");
        assert_eq!(p.xp("hardness"), 0.0, "Iron trains on Mine only");
    }

    #[test]
    fn seedling_charm_drops_a_sapling_every_tenth_chop() {
        let mut p = Profile::new();
        p.inventory.add_material("orvale:oak_log", 10).unwrap();
        p.inventory.add_material("orvale:gem_dust", 1).unwrap();
        let slot = craft("orvale:seedling_charm", &mut p.inventory).unwrap();
        p.equip(slot).unwrap();
        let mut rng = Rng::new(3);
        for n in 1..=20 {
            let report = p.press(Action::Chop, 0.0, false, &mut rng);
            if n % 10 == 0 {
                assert_eq!(report.drops, vec!["orvale:sapling"], "press {n}");
            } else {
                assert!(report.drops.is_empty(), "press {n}");
            }
        }
        assert_eq!(p.inventory.count("orvale:sapling"), 2);
    }

    #[test]
    fn knot_upgrades_good_presses_at_about_its_chance() {
        let mut p = Profile::new();
        p.set_level("knot", 99);
        let mut rng = Rng::new(11);
        let mut perfect = 0;
        let total = 10_000;
        for _ in 0..total {
            // Offset 5 is inside the Good band, so only Knot can make it Perfect.
            if p.press(Action::Chop, 5.0, false, &mut rng).judge == Judge::Perfect {
                perfect += 1;
            }
            // Keep the bag from filling: clear it between presses.
            p.inventory = Inventory::new(DEFAULT_SLOTS);
        }
        let share = f64::from(perfect) / f64::from(total);
        assert!((0.45..0.55).contains(&share), "share was {share}");
    }

    #[test]
    fn auto_press_never_lands_perfect() {
        let mut p = Profile::new();
        p.set_level("knot", 99);
        let mut rng = Rng::new(4);
        for _ in 0..1_000 {
            let report = p.press(Action::Chop, 0.0, true, &mut rng);
            assert_eq!(report.judge, Judge::Good);
            p.inventory = Inventory::new(DEFAULT_SLOTS);
        }
    }

    #[test]
    fn a_miss_halves_the_yield_on_average() {
        let mut p = Profile::new();
        let mut rng = Rng::new(5);
        for _ in 0..1_000 {
            p.press(Action::Chop, 20.0, false, &mut rng);
        }
        let logs = p.inventory.count("orvale:oak_log");
        assert!((430..=570).contains(&logs), "logs were {logs}");
    }

    #[test]
    fn equip_refuses_materials_and_empty_slots() {
        let mut p = Profile::new();
        p.inventory.add_material("orvale:sap", 1).unwrap();
        assert_eq!(p.equip(0), Err(EquipError::NotGear));
        assert_eq!(p.equip(5), Err(EquipError::Empty));
        assert_eq!(
            p.inventory.count("orvale:sap"),
            1,
            "a refused equip changes nothing"
        );
    }

    #[test]
    fn a_third_accessory_displaces_the_first_back_into_the_bag() {
        let mut p = Profile::new();
        p.inventory.add_material("orvale:oak_log", 10).unwrap();
        p.inventory.add_material("orvale:gem_dust", 3).unwrap();
        let first = craft("orvale:seedling_charm", &mut p.inventory).unwrap();
        let second = craft("orvale:seedling_charm", &mut p.inventory).unwrap();
        let third = craft("orvale:seedling_charm", &mut p.inventory).unwrap();
        p.equip(first).unwrap();
        p.equip(second).unwrap();
        p.equip(third).unwrap();
        assert_eq!(
            p.inventory.get(third),
            Some(&Stack::Gear(Gear::new("orvale:seedling_charm")))
        );
        assert_eq!(p.equipment.accessories.iter().flatten().count(), 2);
    }

    #[test]
    fn armour_goes_to_its_own_slot() {
        let mut p = Profile::new();
        p.inventory.add_material("orvale:sap", 4).unwrap();
        p.inventory.add_material("orvale:oak_log", 4).unwrap();
        let slot = craft("orvale:hearth_cloak", &mut p.inventory).unwrap();
        p.equip(slot).unwrap();
        assert!(p.equipment.armour[Armour::Cloak.index()].is_some());
    }

    #[test]
    fn short_craft_error_is_reported() {
        let mut p = Profile::new();
        assert_eq!(
            craft("orvale:oak_axe", &mut p.inventory),
            Err(InvError::NotEnough("orvale:oak_log"))
        );
    }

    #[test]
    fn stochastic_round_keeps_whole_numbers_exact() {
        let mut rng = Rng::new(0);
        for _ in 0..100 {
            assert_eq!(stochastic_round(2.0, &mut rng), 2);
        }
        assert!(near(judge_xp(Judge::Perfect), 2.0));
    }
}
