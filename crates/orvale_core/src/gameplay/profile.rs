//! The player's state: stat XP, the bag and hotbar, what is equipped, and the press that ties them together.

use super::action::{judge_offset, Action, Judge, Streak};
use super::data;
use super::effect::Effect;
use super::inventory::{Hotbar, Inventory, Stack, DEFAULT_SLOTS};
use super::item::Gear;
use super::pipeline::{derive, Derived};
use super::rng::Rng;
use super::stat::{self, TrainedBy};
use terrane_core::block::BlockId;

/// What is worn or held. One tool per action, one piece per armour slot, one trinket per trinket slot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Equipment {
    pub tools: [Option<Gear>; 6],
    pub armour: [Option<Gear>; 4],
    pub accessories: [Option<Gear>; 4],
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

    /// Puts `gear` in its slot and returns the piece it displaced. A trinket goes to its own slot only.
    pub fn place(&mut self, gear: Gear) -> Result<Option<Gear>, EquipError> {
        let def = gear.def().ok_or(EquipError::UnknownItem)?;
        let slot: &mut Option<Gear> = match def.layer {
            super::item::Layer::Tool(action) => &mut self.tools[action.index()],
            super::item::Layer::Armour(piece) => &mut self.armour[piece.index()],
            super::item::Layer::Break(_)
            | super::item::Layer::Talisman
            | super::item::Layer::Companion
            | super::item::Layer::Book
            | super::item::Layer::Bow => return Err(EquipError::NotWearable),
            super::item::Layer::Accessory(slot) => &mut self.accessories[slot.index()],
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

/// Milli-XP per XP. Stat XP is stored as whole thousandths, so it is exact and the save holds no decimal.
pub const XP_SCALE: f64 = 1000.0;

/// XP (decimal) to milli-XP, rounded to the nearest. Negative and non-finite amounts count as nothing.
pub fn to_milli(xp: f64) -> u64 {
    if xp.is_finite() && xp > 0.0 {
        (xp * XP_SCALE).round() as u64
    } else {
        0
    }
}

/// The whole player state. Everything the game reads about the player comes through here.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Stat XP in milli-XP (1 XP = 1000), a whole number, so it never drifts.
    stat_xp: Vec<u64>,
    press_counts: [u32; 6],
    streak: Streak,
    pub inventory: Inventory,
    pub equipment: Equipment,
    pub hotbar: Hotbar,
    /// The button line's stats, skill XP and presses (see `crate::buttons`). Kept apart from `stat_xp`.
    pub buttons: crate::buttons::Ledger,
    /// Lifetime item counts, claimed collection tiers, and the recipes and buffs they unlocked.
    pub collections: super::collection::Collections,
    /// The Talismans bag: no slots, sorted, up to its capacity (`gameplay/talisman.rs`).
    pub talismans: super::talisman::TalismanBag,
    /// The five sacks and what they hold (`gameplay/sack.rs`). Saved as `sack` lines.
    pub sacks: super::sack::Sacks,
    /// The Enchanting skill's XP (`gameplay/enchant.rs`). The table trains it; the button line does not.
    pub enchanting: super::enchant::Enchanting,
    /// Player XP and levels (`gameplay/xp.rs`), apart from the skills; the enchanting table spends it.
    pub xp: super::xp::PlayerXp,
    /// Hearth Level: first-time finds and the cached level (`gameplay/hearth.rs`, `hub::hearth`).
    pub hearth: super::hearth::Ledger,
    /// The Companions pen: no slots, sorted, one companion at your side (`gameplay/companion.rs`).
    pub companions: super::companion::CompanionPen,
    /// Kills and knock-outs per creature, and the tiers they reach (`gameplay/bestiary.rs`).
    pub bestiary: super::bestiary::Bestiary,
    /// Which bag without slots the open book page shows, so the shared pouch moves (`slots::to_pouch` and the rest)
    /// reach the right one. The page sets it each frame it draws; it is not saved.
    pub pouch: Pouch,
    /// Amounts the `/attribute` cheat added per stat. Added to the totals as `Source::Cheat`. Not saved: a load
    /// starts clean.
    pub cheat_stats: Vec<(crate::stats::Stat, f32)>,
    /// The foods eaten and still running (`food.rs`). Added to the totals as `Source::Food`. Saved as `meal` lines
    /// (`save/codec.rs`).
    pub meals: crate::food::Meals,
    /// The character's race (`race.rs`): its body, colour and inherent buffs. `None` on a save from before races.
    pub race: Option<crate::character::Kind>,
    /// The character's name, shown on the character screen. Empty on a save from before characters.
    pub name: String,
    /// The quests pinned to the sidebar, newest last, by key (`hub::quests::track`). Saved as `qtrack` lines.
    pub quest_tracks: Vec<String>,
    /// The guided first hour's own flags (`hub::first_hour`) and how many of its gifts were handed over.
    pub guide: u8,
    pub guide_paid: u8,
    /// The villagers' bonds as the app last read them (the crop errands taken and handed in), for the Quests page.
    /// Not saved: `villagers.txt` keeps them. The app sets it each frame it changes.
    pub villager_bonds: crate::villagers::bond::Bonds,
}

/// The bags without slots that share the pouch moves: the Talismans bag and the Companions pen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pouch {
    #[default]
    Talismans,
    Companions,
}

impl Default for Profile {
    fn default() -> Self {
        Self::new()
    }
}

impl Profile {
    /// How many pieces the open pouch (the Talismans bag or the Companions pen) holds. Scripted checks read it as
    /// `expect pouch`.
    pub fn pouch_len(&self) -> usize {
        self.pouch_items().len()
    }

    /// Kills of the creature named `name` (`zombie`, any case) on record, 0 for a name no creature has. Scripted checks
    /// read it as `expect kills`.
    pub fn creature_kills(&self, name: &str) -> u32 {
        crate::creatures::Kind::from_name(name).map_or(0, |k| self.bestiary.kills(k))
    }

    /// The pieces in the open pouch, in its sorted order.
    pub fn pouch_items(&self) -> &[Gear] {
        match self.pouch {
            Pouch::Talismans => self.talismans.items(),
            Pouch::Companions => self.companions.items(),
        }
    }

    /// Whether `gear` is the kind the open pouch holds (a talisman, or a companion).
    pub fn pouch_accepts(&self, gear: &Gear) -> bool {
        match self.pouch {
            Pouch::Talismans => super::talisman::is_talisman(gear),
            Pouch::Companions => super::companion::is_companion(gear),
        }
    }

    /// Grows the Talismans bag to what the Enchanting level allows (`talisman::room_for`). It never shrinks.
    pub fn sync_talisman_room(&mut self) {
        let room = super::talisman::room_for(self.enchanting.level())
            + super::hearth::room_for(self.hearth.level);
        if room > self.talismans.capacity() {
            self.talismans.set_capacity(room);
        }
    }

    /// Recomputes the Hearth Level from everything that feeds it and caches it on the ledger (the stat code reads
    /// the cache). Returns the levels gained since the last call, for the toast; the first call after a load only
    /// sets the level, so a save never announces levels it already had.
    pub fn sync_hearth(&mut self) -> Vec<u32> {
        let level = crate::hub::hearth_level(self).level;
        self.hearth.level = level;
        self.sync_talisman_room();
        if !self.hearth.primed {
            self.hearth.primed = true;
            self.hearth.told = level;
            return Vec::new();
        }
        let from = self.hearth.told;
        self.hearth.told = level.max(from);
        (from + 1..=level).collect()
    }

    /// Hands over what reaching Hearth Level `level` gives that is an item: the next Hearth Mark (which replaces the
    /// lower one in the bag) and any Experience Bottles. Stats, titles and bag room are derived, so they need nothing
    /// here. Returns every reward of the level, for the toast.
    pub fn grant_hearth(&mut self, level: u32) -> Vec<super::hearth::Reward> {
        use super::hearth::Reward;
        let rewards = super::hearth::rewards_at(level);
        for r in &rewards {
            match r {
                Reward::Mark(rank) => {
                    let key = super::hearth::MARK_KEYS[*rank as usize - 1];
                    let lower: Vec<usize> = self
                        .talismans
                        .items()
                        .iter()
                        .enumerate()
                        .filter(|(_, g)| {
                            super::talisman::of(g.item)
                                .is_some_and(|t| t.family == "mark" && t.rank < *rank)
                        })
                        .map(|(i, _)| i)
                        .collect();
                    for i in lower.into_iter().rev() {
                        self.talismans.take(i);
                    }
                    self.sync_talisman_room();
                    if self.talismans.is_full() {
                        self.talismans.set_capacity(self.talismans.len() + 1);
                    }
                    let _ = self.talismans.insert(Gear::new(key));
                }
                Reward::Bottles(n) => {
                    let _ = self.inventory.add_material("orvale:xp_bottle", *n);
                }
                _ => {}
            }
        }
        rewards
    }

    /// How many pieces the Companions pen (`companions`) or the Talismans bag holds, whichever page is open. Scripted
    /// checks read it as `expect bag`.
    pub fn bag_len(&self, companions: bool) -> usize {
        if companions {
            self.companions.len()
        } else {
            self.talismans.len()
        }
    }

    pub fn pouch_is_full(&self) -> bool {
        match self.pouch {
            Pouch::Talismans => {
                self.talismans.is_full()
                    && self.talismans.len()
                        >= super::talisman::room_for(self.enchanting.level())
                            + super::hearth::room_for(self.hearth.level)
            }
            Pouch::Companions => self.companions.is_full(),
        }
    }

    /// Puts `gear` in the open pouch in its sorted place and returns the index, or gives it back when refused.
    pub fn pouch_insert(&mut self, gear: Gear) -> Result<usize, Gear> {
        self.sync_talisman_room();
        match self.pouch {
            Pouch::Talismans => self.talismans.insert(gear).map_err(|(_, g)| g),
            Pouch::Companions => self.companions.insert(gear).map_err(|(_, g)| g),
        }
    }

    /// Takes the piece at index `i` out of the open pouch.
    pub fn pouch_take(&mut self, i: usize) -> Option<Gear> {
        match self.pouch {
            Pouch::Talismans => self.talismans.take(i),
            Pouch::Companions => self.companions.take(i),
        }
    }

    /// Puts a piece back in the open pouch without the capacity check (a swap that just freed its place).
    pub fn pouch_restore(&mut self, gear: Gear) {
        match self.pouch {
            Pouch::Talismans => self.talismans.restore(gear),
            Pouch::Companions => self.companions.restore(gear),
        }
    }

    /// Creative pick-block: the bag and hotbar change as `inventory::pick_block` says. True when the hand now holds
    /// the block.
    pub fn pick_block(&mut self, block: BlockId) -> bool {
        super::inventory::pick_block(&mut self.inventory, &mut self.hotbar, block)
    }

    /// Creative pick-block of a stack key (a painted banner keeps its painting).
    pub fn pick_key(&mut self, key: &'static str) -> bool {
        super::inventory::pick_key_into(&mut self.inventory, &mut self.hotbar, key)
    }

    /// The bag key of the stack in the selected hotbar slot (`none` when the hand is empty).
    pub fn held_key(&self) -> &'static str {
        match self.hotbar.selected_stack(&self.inventory) {
            Some(super::inventory::Stack::Material { key, .. }) => key,
            _ => "none",
        }
    }

    /// The item key of the bag slot's stack (a material's key, or a piece of gear's item), or `""` when the slot is
    /// empty. Scripted checks read the bag through this.
    pub fn bag_key(&self, slot: usize) -> &'static str {
        match self.inventory.get(slot) {
            Some(super::inventory::Stack::Material { key, .. }) => key,
            Some(super::inventory::Stack::Gear(g)) => g.item,
            None => "",
        }
    }

    /// The name of the block a block id stands for, as the blocks table names it (its model base for a model
    /// state). `none` when the id is not a block.
    pub fn block_name(&self, block: BlockId) -> &'static str {
        crate::blocks::def(terrane_core::model::base(block)).map_or("none", |d| d.name)
    }

    /// A new player: no XP, an empty bag of `DEFAULT_SLOTS`, nothing equipped.
    pub fn new() -> Self {
        Self {
            stat_xp: vec![0; data::STATS.len()],
            press_counts: [0; 6],
            streak: Streak::default(),
            inventory: Inventory::new(DEFAULT_SLOTS),
            equipment: Equipment::default(),
            hotbar: Hotbar::default(),
            buttons: crate::buttons::Ledger::default(),
            collections: super::collection::Collections::default(),
            talismans: super::talisman::TalismanBag::default(),
            sacks: super::sack::Sacks::default(),
            enchanting: super::enchant::Enchanting::default(),
            xp: super::xp::PlayerXp::default(),
            hearth: super::hearth::Ledger::default(),
            companions: super::companion::CompanionPen::default(),
            bestiary: super::bestiary::Bestiary::default(),
            pouch: Pouch::default(),
            cheat_stats: Vec::new(),
            meals: crate::food::Meals::default(),
            race: None,
            name: String::new(),
            quest_tracks: Vec::new(),
            guide: 0,
            guide_paid: 0,
            villager_bonds: Default::default(),
        }
    }

    /// Total XP of the stat `key`. Zero for an unknown key.
    pub fn xp(&self, key: &str) -> f64 {
        data::stat_index(key).map_or(0.0, |i| self.stat_xp[i] as f64 / XP_SCALE)
    }

    /// XP per stat, in `data::STATS` order, as XP (a copy; use `xp_milli_by_index` to read the exact values).
    pub fn xp_by_index(&self) -> Vec<f64> {
        self.stat_xp.iter().map(|&m| m as f64 / XP_SCALE).collect()
    }

    /// Exact XP per stat in milli-XP, in `data::STATS` order. What the save writes.
    pub fn xp_milli_by_index(&self) -> &[u64] {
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
            *slot = to_milli(*xp);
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
                self.stat_xp[i] = to_milli(stat::xp_for_level(level));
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
                self.stat_xp[i] = self.stat_xp[i].saturating_add(to_milli(xp));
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
                match self.inventory.add_material(key, count) {
                    Ok(()) => {
                        yielded = count;
                        self.collections.record(key, count);
                    }
                    Err(_) => lost = true,
                }
            }
        }

        // Accessory hooks: count this action's presses and fire any that come due.
        let index = action.index();
        self.press_counts[index] += 1;
        let presses = self.press_counts[index];
        let mut drops = Vec::new();
        // Worn trinkets and every talisman that counts (carried in the Talismans bag or the Pack).
        let effects: Vec<Effect> = self
            .equipment
            .accessories
            .iter()
            .flatten()
            .chain(super::talisman::active(self))
            .filter_map(|gear| gear.def())
            .flat_map(|def| def.effects.iter().copied())
            .collect();
        {
            for effect in effects {
                if let Effect::EveryNthPress {
                    action: due,
                    n,
                    drop,
                } = effect
                {
                    if due == action && n > 0 && presses.is_multiple_of(n) {
                        match self.inventory.add_material(drop, 1) {
                            Ok(()) => {
                                drops.push(drop);
                                self.collections.record(drop, 1);
                            }
                            Err(_) => lost = true,
                        }
                    }
                }
            }
        }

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
    use crate::gameplay::inventory::InvError;
    use crate::gameplay::item::{craft, Trinket};
    use crate::gameplay::reforge::reforge_with_roll;

    const OAK_TREE_HP: f32 = 24.0;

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
        // A talisman is never worn: carried in the Pack, it counts.
        craft("orvale:seedling_charm", &mut p.inventory).unwrap();
        let mut rng = Rng::new(3);
        for n in 1..=20 {
            let report = p.press(Action::Chop, 0.0, false, &mut rng);
            if n % 10 == 0 {
                assert_eq!(report.drops, vec!["oak_sapling"], "press {n}");
            } else {
                assert!(report.drops.is_empty(), "press {n}");
            }
        }
        assert_eq!(p.inventory.count("oak_sapling"), 2);
    }

    #[test]
    fn knot_upgrades_good_presses_at_about_its_chance() {
        let mut p = Profile::new();
        p.set_level("knot", crate::gameplay::stat::MAX_LEVEL);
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
        // At the cap of 50, Knot makes about half of Good presses Perfect.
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
    fn a_second_trinket_of_one_kind_swaps_with_the_first() {
        let mut p = Profile::new();
        let first = p
            .inventory
            .add_gear(Gear::new("orvale:bead_necklace"))
            .unwrap();
        let second = p
            .inventory
            .add_gear(Gear::new("orvale:bead_necklace"))
            .unwrap();
        p.equip(first).unwrap();
        p.equip(second).unwrap();
        // One necklace slot: the worn necklace goes back to the bag slot the new one came from.
        assert_eq!(
            p.inventory.get(second),
            Some(&Stack::Gear(Gear::new("orvale:bead_necklace")))
        );
        assert_eq!(p.equipment.accessories.iter().flatten().count(), 1);
    }

    #[test]
    fn armour_goes_to_its_own_slot() {
        let mut p = Profile::new();
        p.inventory.add_material("orvale:sap", 4).unwrap();
        p.inventory.add_material("orvale:oak_log", 4).unwrap();
        let slot = craft("orvale:hearth_cloak", &mut p.inventory).unwrap();
        p.equip(slot).unwrap();
        assert!(p.equipment.accessories[Trinket::Cloak.index()].is_some());
        assert!(p.equipment.armour.iter().all(Option::is_none));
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
