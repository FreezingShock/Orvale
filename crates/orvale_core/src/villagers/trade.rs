//! Trading with villagers who hold a trade. Each trade has its own short list of offers. In some, the villager buys
//! what its work uses and pays in Hearth Marks, the village coin. In the others, it sells what it makes for Marks.
//! Offers have stock that runs out and comes back when the villager works at its block. The deeper offers open once
//! the player has traded with that villager a few times ("Familiar"). A Wanderer has no block and so no offers.
//!
//! The rules live here. The game's menu draws them (`orvale_game::menu::trade`), and the app passes clicks to
//! `sim::Villagers::trade`.
use super::jobs::Job;
use crate::gameplay::inventory::{find_giveable, InvError, Inventory};

/// The village coin's item key.
pub const MARK: &str = "orvale:hearth_mark";
/// How many uses an offer has before it waits for the villager to work again.
pub const STOCK: u8 = 6;
/// Trades with one villager that make the player Familiar and open its deeper offers.
pub const FAMILIAR: u32 = 6;
/// Seconds of work at the block before stock comes back (it comes back in full).
pub const RESTOCK_WORK: f32 = 12.0;

/// One offer: the player hands over `give` and gets `get`. `deep` offers wait until the player is Familiar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub give: (&'static str, u32),
    pub get: (&'static str, u32),
    pub deep: bool,
}

const fn buy(item: &'static str, n: u32, marks: u32) -> Offer {
    Offer {
        give: (item, n),
        get: (MARK, marks),
        deep: false,
    }
}
const fn sell(marks: u32, item: &'static str, n: u32) -> Offer {
    Offer {
        give: (MARK, marks),
        get: (item, n),
        deep: false,
    }
}
const fn deep(o: Offer) -> Offer {
    Offer { deep: true, ..o }
}

/// The bought items that count toward their Collection: honeycomb has no other source, and Tide Regatta asks for it.
/// Everything else is gathered in the world, so Marks can't buy a Collection.
pub fn counts_for_collection(item: &str) -> bool {
    item == "orvale:honeycomb"
}

/// A trade's offers, buys first. The Wanderer has none.
pub fn offers(job: Job) -> &'static [Offer] {
    match job {
        Job::Wanderer => &[],
        Job::Grower => {
            const O: &[Offer] = &[
                buy("orvale:wheat", 16, 1),
                buy("orvale:barley", 16, 1),
                // Wheat, barley and seeds come out of the Grower's barrel (`barrel_backed`).
                sell(2, "orvale:wheat", 4),
                sell(2, "orvale:barley", 4),
                sell(1, "orvale:wheat_seeds", 6),
                sell(1, "orvale:bone_meal", 6),
                sell(2, "orvale:cherry", 4),
                deep(sell(3, "orvale:fertilizer", 8)),
                deep(sell(2, "hay_bale", 2)),
            ];
            O
        }
        Job::Angler => {
            const O: &[Offer] = &[
                buy("orvale:raw_cod", 8, 1),
                buy("orvale:raw_trout", 6, 1),
                sell(1, "orvale:cooked_cod", 4),
                sell(3, "orvale:fishing_rod", 1),
                deep(sell(6, "orvale:pearl", 1)),
            ];
            O
        }
        Job::Smokehand => {
            const O: &[Offer] = &[
                buy("orvale:raw_pork", 6, 1),
                buy("orvale:raw_venison", 6, 1),
                buy("orvale:raw_mutton", 6, 1),
                sell(1, "orvale:cooked_venison", 3),
                sell(1, "orvale:cooked_pork", 3),
                deep(buy("orvale:coal", 12, 1)),
            ];
            O
        }
        Job::Cook => {
            const O: &[Offer] = &[
                buy("orvale:egg", 8, 1),
                buy("orvale:wheat", 12, 1),
                sell(1, "orvale:cooked_chicken", 3),
                sell(1, "orvale:cooked_rabbit", 3),
                deep(sell(2, "orvale:honeycomb", 2)),
            ];
            O
        }
        Job::Smelter => {
            const O: &[Offer] = &[
                buy("orvale:coal", 10, 1),
                buy("orvale:gold_ingot", 1, 2),
                sell(3, "orvale:iron_ingot", 2),
                sell(2, "orvale:iron_bars", 2),
                deep(sell(8, "orvale:gold_ingot", 2)),
            ];
            O
        }
        Job::Armourer => {
            const O: &[Offer] = &[
                buy("orvale:iron_ingot", 4, 1),
                buy("orvale:coal", 12, 1),
                sell(4, "orvale:leather_helmet", 1),
                sell(10, "orvale:forgeplate_helmet", 1),
                deep(sell(14, "orvale:forgeplate_chestplate", 1)),
                deep(sell(9, "orvale:forgeplate_boots", 1)),
            ];
            O
        }
        Job::Toolwright => {
            const O: &[Offer] = &[
                buy("orvale:iron_ingot", 4, 1),
                buy("orvale:flint", 10, 1),
                sell(3, "orvale:shears", 1),
                sell(2, "orvale:bucket", 1),
                deep(sell(12, "orvale:gold_knife", 1)),
            ];
            O
        }
        Job::Bladewright => {
            const O: &[Offer] = &[
                buy("orvale:flint", 12, 1),
                buy("orvale:iron_ingot", 3, 1),
                sell(4, "orvale:iron_knife", 1),
                deep(sell(24, "orvale:diamond_knife", 1)),
            ];
            O
        }
        Job::Carpenter => {
            const O: &[Offer] = &[
                buy("orvale:oak_log", 16, 1),
                buy("orvale:stick", 32, 1),
                sell(1, "plank", 16),
                sell(2, "crafting_table", 1),
                deep(sell(3, "chest", 1)),
            ];
            O
        }
        Job::Mason => {
            const O: &[Offer] = &[
                buy("cobble", 24, 1),
                buy("orvale:flint", 10, 1),
                sell(1, "polished_andesite", 12),
                sell(2, "glass", 8),
                deep(sell(2, "lantern", 2)),
            ];
            O
        }
        Job::Weaver => {
            const O: &[Offer] = &[
                buy("orvale:wool", 12, 1),
                buy("orvale:hide", 4, 1),
                sell(1, "orvale:cloth", 3),
                sell(2, "white_wool", 4),
                deep(sell(1, "white_carpet", 6)),
                deep(sell(2, "orvale:leather", 3)),
            ];
            O
        }
        Job::Fletcher => {
            const O: &[Offer] = &[
                buy("orvale:stick", 32, 1),
                buy("orvale:feather", 12, 1),
                sell(1, "orvale:arrow", 12),
                deep(sell(2, "orvale:red_tipped_arrow", 8)),
            ];
            O
        }
        Job::Lorekeeper => {
            const O: &[Offer] = &[
                buy("orvale:paper", 18, 1),
                sell(1, "orvale:paper", 8),
                sell(2, "orvale:xp_bottle", 2),
                deep(sell(4, "orvale:lapis_lazuli", 4)),
            ];
            O
        }
        Job::Wayfinder => {
            const O: &[Offer] = &[
                buy("orvale:paper", 18, 1),
                buy("orvale:feather", 10, 1),
                sell(2, "lantern", 1),
                deep(sell(6, "orvale:pearl", 1)),
            ];
            O
        }
        Job::Hearthseer => {
            const O: &[Offer] = &[
                buy("orvale:gem_dust", 8, 1),
                buy("orvale:lapis_lazuli", 6, 1),
                sell(2, "orvale:xp_bottle", 3),
                deep(sell(5, "orvale:diamond", 1)),
            ];
            O
        }
    }
}

/// The Garden market stall's offers (`garden::Role::Stall`): the keeper buys any harvest for Marks and sells seeds and
/// a few things for the plaza. Every buy is cheap per crop so a full field is a real reward, never a fortune.
pub const STALL: &[Offer] = &[
    buy("orvale:wheat", 12, 1),
    buy("orvale:barley", 12, 1),
    buy("orvale:rice", 10, 1),
    buy("orvale:corn", 8, 1),
    buy("orvale:carrot", 10, 1),
    buy("orvale:potato", 10, 1),
    buy("orvale:cherry", 8, 1),
    sell(1, "orvale:wheat_seeds", 8),
    sell(1, "orvale:barley_seeds", 8),
    sell(1, "orvale:rice_seeds", 6),
    sell(1, "orvale:corn_seeds", 6),
    sell(2, "flower_pot", 2),
    sell(2, "lantern", 1),
    deep(sell(3, "hay_bale", 4)),
    deep(sell(4, "sunflower", 4)),
];

/// The offers a villager shows: the stall's if it keeps the market stall, else its trade's.
pub fn offers_for(job: Job, stall: bool) -> &'static [Offer] {
    if stall {
        STALL
    } else {
        offers(job)
    }
}

/// Whether `item`, bought from or sold to a Grower, moves in and out of the Grower's barrel: its crops and seeds.
pub fn barrel_backed(job: Job, item: &str) -> bool {
    job == Job::Grower
        && crate::crops::Crop::ALL
            .iter()
            .any(|c| c.item() == item || c.seeds() == item)
}

/// How one offer stands for one villager and one player, for the menu.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub offer: Offer,
    /// Uses left before restock.
    pub left: u8,
    /// Waiting until the player is Familiar.
    pub locked: bool,
    /// The player holds enough to pay.
    pub affordable: bool,
}

/// Why a trade did not go through. Nothing changes when it is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NoSuchOffer,
    Locked,
    SoldOut,
    CannotPay,
    BagFull,
    /// The Grower's barrel has none of what the offer sells.
    BarrelEmpty,
}

impl Refused {
    /// A short line for the menu's note.
    pub fn line(self) -> &'static str {
        match self {
            Refused::NoSuchOffer => "That offer is gone.",
            Refused::Locked => "Trade a little more first.",
            Refused::SoldOut => "Sold out until they work again.",
            Refused::CannotPay => "You can't pay that.",
            Refused::BagFull => "No room in your bag.",
            Refused::BarrelEmpty => "Their barrel is empty.",
        }
    }
}

/// Makes the trade in `bag`: takes `give`, puts in `get`, all or nothing.
pub fn exchange(bag: &mut Inventory, o: &Offer) -> Result<(), Refused> {
    if bag.count(o.give.0) < o.give.1 {
        return Err(Refused::CannotPay);
    }
    let mut trial = bag.clone();
    trial
        .take_material(o.give.0, o.give.1)
        .map_err(|_| Refused::CannotPay)?;
    let item = find_giveable(o.get.0).ok_or(Refused::NoSuchOffer)?;
    match trial.give(item, o.get.1) {
        Ok(()) => {
            *bag = trial;
            Ok(())
        }
        Err(InvError::Full) => Err(Refused::BagFull),
        Err(_) => Err(Refused::NoSuchOffer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::find_giveable;

    #[test]
    fn honeycomb_is_sold_and_counts_for_the_regatta() {
        use crate::gameplay::collection::Collections;
        use crate::hub::quests;
        let offer = offers(Job::Cook)
            .iter()
            .find(|o| counts_for_collection(o.get.0))
            .expect("the cook sells honeycomb");
        let need = quests::ALL
            .iter()
            .find(|q| q.key == "tide_regatta")
            .and_then(|q| {
                q.goals.iter().find_map(|g| match g {
                    quests::Goal::Gather(k, n) if *k == offer.get.0 => Some(*n),
                    _ => None,
                })
            })
            .expect("the regatta asks for honeycomb");
        // One restock of the offer is enough, and the Collection keeps what was bought.
        assert!(offer.get.1 * u32::from(STOCK) >= need);
        let mut c = Collections::default();
        c.record(offer.get.0, need);
        assert_eq!(c.count(offer.get.0), need);
    }

    #[test]
    fn stall_offers_name_real_items() {
        for o in STALL {
            for key in [o.give.0, o.get.0] {
                assert!(find_giveable(key).is_some(), "stall: {key} is not an item");
            }
            assert!(o.give.0 == MARK || o.get.0 == MARK);
        }
    }

    #[test]
    fn every_offer_names_real_items() {
        for job in Job::ALL {
            for o in offers(job) {
                for key in [o.give.0, o.get.0] {
                    assert!(
                        find_giveable(key).is_some(),
                        "{job:?}: {key} is not an item"
                    );
                }
                assert!(o.give.1 > 0 && o.get.1 > 0);
                assert!(
                    o.give.0 == MARK || o.get.0 == MARK,
                    "{job:?} offers are paid in Marks"
                );
            }
        }
    }

    #[test]
    fn every_trade_but_the_wanderer_has_buys_sells_and_a_deep_offer() {
        for job in Job::ALL {
            let o = offers(job);
            if job == Job::Wanderer {
                assert!(o.is_empty());
                continue;
            }
            assert!(o.iter().any(|x| x.get.0 == MARK), "{job:?} buys");
            assert!(o.iter().any(|x| x.give.0 == MARK), "{job:?} sells");
            assert!(o.iter().any(|x| x.deep), "{job:?} has a deep offer");
        }
    }

    #[test]
    fn a_trade_is_all_or_nothing() {
        let mut bag = Inventory::new(4);
        let o = offers(Job::Grower)[0];
        bag.add_material("orvale:wheat", 10).unwrap();
        assert_eq!(exchange(&mut bag, &o), Err(Refused::CannotPay));
        assert_eq!(bag.count("orvale:wheat"), 10);
        bag.add_material("orvale:wheat", 6).unwrap();
        assert_eq!(exchange(&mut bag, &o), Ok(()));
        assert_eq!(bag.count("orvale:wheat"), 0);
        assert_eq!(bag.count(MARK), 1);
    }
}
