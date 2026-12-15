//! The villager trades. Each trade works at one kind of block (its *workstation*); a villager with no claim is a
//! Wanderer. The structure (one profession per workstation block) is the classic one; the trades, names and the
//! blocks they map to are Orvale's.
//!
//! Most trades reuse a block the game already has. Seven blocks are new with villagers (`stations`).

/// A villager's trade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Job {
    /// No workstation claimed: wanders the plaza, helps nobody in particular.
    Wanderer,
    /// Compost Bin: tends crops and fields.
    Grower,
    /// Barrel: fishes from the shore, stores the catch.
    Angler,
    /// Smoker: cures meat and fish.
    Smokehand,
    /// Cutting Board: cooks the village's meals.
    Cook,
    /// Furnace: smelts ore and fires brick.
    Smelter,
    /// Blast Furnace: forges armour.
    Armourer,
    /// Anvil: makes and mends tools.
    Toolwright,
    /// Whetwheel: grinds and balances blades.
    Bladewright,
    /// Crafting Table: builds and repairs the houses.
    Carpenter,
    /// Stone Saw: cuts stone and lays paths.
    Mason,
    /// Loom: spins wool and weaves cloth.
    Weaver,
    /// Fletching Bench: makes bows and arrows.
    Fletcher,
    /// Lectern: keeps the village's books and records.
    Lorekeeper,
    /// Map Table: charts the land round the village.
    Wayfinder,
    /// Enchanting Table: reads the Veil's marks on gear.
    Hearthseer,
}

impl Job {
    /// Every trade, Wanderer first.
    pub const ALL: [Job; 16] = [
        Job::Wanderer,
        Job::Grower,
        Job::Angler,
        Job::Smokehand,
        Job::Cook,
        Job::Smelter,
        Job::Armourer,
        Job::Toolwright,
        Job::Bladewright,
        Job::Carpenter,
        Job::Mason,
        Job::Weaver,
        Job::Fletcher,
        Job::Lorekeeper,
        Job::Wayfinder,
        Job::Hearthseer,
    ];

    /// The name shown over a villager's head and in the Hearthbook.
    pub fn name(self) -> &'static str {
        match self {
            Job::Wanderer => "Wanderer",
            Job::Grower => "Grower",
            Job::Angler => "Angler",
            Job::Smokehand => "Smokehand",
            Job::Cook => "Cook",
            Job::Smelter => "Smelter",
            Job::Armourer => "Armourer",
            Job::Toolwright => "Toolwright",
            Job::Bladewright => "Bladewright",
            Job::Carpenter => "Carpenter",
            Job::Mason => "Mason",
            Job::Weaver => "Weaver",
            Job::Fletcher => "Fletcher",
            Job::Lorekeeper => "Lorekeeper",
            Job::Wayfinder => "Wayfinder",
            Job::Hearthseer => "Hearthseer",
        }
    }

    /// The item name of the block this trade works at (the south-facing block; turned copies count too, see
    /// [`job_for_block`]). `None` for the Wanderer.
    pub fn workstation(self) -> Option<&'static str> {
        Some(match self {
            Job::Wanderer => return None,
            Job::Grower => "compost_bin",
            Job::Angler => "barrel",
            Job::Smokehand => "smoker",
            Job::Cook => "cutting_board",
            Job::Smelter => "furnace",
            Job::Armourer => "blast_furnace",
            Job::Toolwright => "anvil",
            Job::Bladewright => "whetwheel",
            Job::Carpenter => "crafting_table",
            Job::Mason => "stone_saw",
            Job::Weaver => "loom",
            Job::Fletcher => "fletching_bench",
            Job::Lorekeeper => "lectern",
            Job::Wayfinder => "map_table",
            Job::Hearthseer => "enchanting_table",
        })
    }

    /// The skill a trade's future Hearth Orders pay XP in.
    // HOOK (Hearth Orders, later): an order board per trade asks for items from this skill's line and pays coins.
    pub fn order_board(self) -> &'static str {
        match self {
            Job::Wanderer => "General",
            Job::Grower | Job::Smokehand | Job::Cook | Job::Weaver => "Farming",
            Job::Angler => "Fishing",
            Job::Smelter | Job::Armourer | Job::Toolwright | Job::Mason => "Mining",
            Job::Bladewright | Job::Fletcher => "Combat",
            Job::Carpenter | Job::Wayfinder => "Carpentry",
            Job::Lorekeeper | Job::Hearthseer => "Enchanting",
        }
    }
}

/// The base item name of a workstation block name: a turned or lit copy (`smoker_w`, `furnace_lit_n`, `anvil_z`,
/// `barrel_open_e`) maps to the item it is a state of.
pub fn base_name(name: &str) -> &str {
    if let Some(b) = crate::cooking::base_of(name) {
        return b;
    }
    if let Some(b) = super::stations::base_of(name) {
        return b;
    }
    if name.starts_with("furnace") {
        return "furnace";
    }
    if name.starts_with("barrel") {
        return "barrel";
    }
    if name.starts_with("anvil") {
        return "anvil";
    }
    name
}

/// The trade a block is the workstation of, by block name.
pub fn job_for_block(name: &str) -> Option<Job> {
    let base = base_name(name);
    Job::ALL.into_iter().find(|j| j.workstation() == Some(base))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trade_has_its_own_block() {
        let mut seen = std::collections::BTreeSet::new();
        for j in Job::ALL {
            if let Some(b) = j.workstation() {
                assert!(seen.insert(b), "{b} is two trades' block");
                assert!(
                    crate::blocks::REGISTRY.id_of(b).is_some(),
                    "{b} is not a block"
                );
                assert_eq!(job_for_block(b), Some(j));
            }
        }
        assert_eq!(seen.len(), Job::ALL.len() - 1);
    }

    #[test]
    fn turned_states_map_to_their_trade() {
        assert_eq!(job_for_block("smoker_w"), Some(Job::Smokehand));
        assert_eq!(job_for_block("furnace_lit_n"), Some(Job::Smelter));
        assert_eq!(job_for_block("anvil_z"), Some(Job::Toolwright));
        assert_eq!(job_for_block("barrel_open_e"), Some(Job::Angler));
        assert_eq!(job_for_block("loom_e"), Some(Job::Weaver));
        assert_eq!(job_for_block("stone"), None);
    }
}
