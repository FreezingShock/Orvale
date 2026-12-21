//! Smelting and alloy recipes, and fuel values, as tables. The furnace block, its menu and its slot rules belong
//! to the block-menus work and are not here. This file only says what can be made and what burns.
//!
//! Keys are materials as the catalogue names them (a test checks every one is registered). An ore drops its bars
//! (`loot.rs`), so the bars are what the furnace refines into ingots. Until the furnace has a menu, the same metals
//! are also made at the crafting grid with coal (`data::BLOCK_RECIPES`, "The forge").

/// One single-input smelt: an input material, what it makes, and how many ticks the furnace takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Smelt {
    pub input: &'static str,
    pub output: &'static str,
    pub ticks: u32,
}

/// One alloy: two or more inputs, what it makes, and the ticks. `fuel` names the item an alloy must burn when it
/// is set (the ore plan's Sunbrass fuel for Azure Steel and later). `None` means any fuel from `FUELS` works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alloy {
    pub inputs: &'static [(&'static str, u32)],
    pub output: &'static str,
    pub ticks: u32,
    pub fuel: Option<&'static str>,
}

/// One fuel: a material and how many ticks one of it burns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fuel {
    pub key: &'static str,
    pub ticks: u32,
}

/// Single-input smelts, the first two metals.
pub const SMELTS: &[Smelt] = &[
    Smelt {
        input: "orvale:iron_bars",
        output: "orvale:iron_ingot",
        ticks: 200,
    },
    Smelt {
        input: "orvale:gold_bars",
        output: "orvale:gold_ingot",
        ticks: 240,
    },
    // Block-stuff: sand to glass, cobble to stone. Blocks are items by their name, so these keys are block names.
    Smelt {
        input: "sand",
        output: "glass",
        ticks: 120,
    },
    Smelt {
        input: "cobble",
        output: "stone",
        ticks: 160,
    },
    // Milling by fire (16 Dec 2026): any wheat or barley smelts to flour.
    Smelt {
        input: "orvale:wheat",
        output: "orvale:wheat_flour",
        ticks: 80,
    },
    Smelt {
        input: "orvale:barley",
        output: "orvale:barley_flour",
        ticks: 80,
    },
    // Cooking: raw meat to cooked, quicker than ore.
    Smelt {
        input: "orvale:raw_venison",
        output: "orvale:cooked_venison",
        ticks: 120,
    },
    Smelt {
        input: "orvale:raw_rabbit",
        output: "orvale:cooked_rabbit",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_chicken",
        output: "orvale:cooked_chicken",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_mutton",
        output: "orvale:cooked_mutton",
        ticks: 120,
    },
    Smelt {
        input: "orvale:raw_pork",
        output: "orvale:cooked_pork",
        ticks: 120,
    },
    // A potato baked in the fire (17 Dec 2026).
    Smelt {
        input: "orvale:potato",
        output: "orvale:baked_potato",
        ticks: 100,
    },
    // Tanning: a hide cooks into leather, the cover of a book.
    Smelt {
        input: "orvale:hide",
        output: "orvale:leather",
        ticks: 120,
    },
    // Fish, cooked like meat.
    Smelt {
        input: "orvale:raw_carp",
        output: "orvale:cooked_carp",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_perch",
        output: "orvale:cooked_perch",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_trout",
        output: "orvale:cooked_trout",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_char",
        output: "orvale:cooked_char",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_catfish",
        output: "orvale:cooked_catfish",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_pike",
        output: "orvale:cooked_pike",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_cod",
        output: "orvale:cooked_cod",
        ticks: 100,
    },
    Smelt {
        input: "orvale:raw_bream",
        output: "orvale:cooked_bream",
        ticks: 100,
    },
    Smelt {
        input: "clay",
        output: "brick",
        ticks: 160,
    },
];

/// The alloys of the ore plan, tiers 4 to 8. Tier 4 (Sunbrass) is the bridge from iron. Tiers 5 to 8 need the
/// tier before them, and burn Sunbrass as fuel.
pub const ALLOYS: &[Alloy] = &[
    // Tier 4: bridge from iron and gold, coal fuel.
    Alloy {
        inputs: &[("orvale:iron_ingot", 2), ("orvale:gold_ingot", 1)],
        output: "orvale:sunbrass_ingot",
        ticks: 320,
        fuel: None,
    },
    // Tier 5: iron plus lapis, fuelled with Sunbrass.
    Alloy {
        inputs: &[("orvale:iron_ingot", 1), ("orvale:lapis_lazuli", 1)],
        output: "orvale:azure_steel_ingot",
        ticks: 400,
        fuel: Some("orvale:sunbrass_ingot"),
    },
    // Tier 6: Azure Steel plus glowstone dust, fuelled with Sunbrass.
    Alloy {
        inputs: &[("orvale:azure_steel_ingot", 1), ("orvale:gem_dust", 1)],
        output: "orvale:glow_steel_ingot",
        ticks: 480,
        fuel: Some("orvale:sunbrass_ingot"),
    },
];

/// Tier 7 and 8 alloys. Rime Diamond is cold-forged at a workbench with no fuel (`fuel: None`, the block-menus
/// work decides where it is made). Verdant is smelted in a furnace burning Rime Diamond Ingot.
pub const TOP_ALLOYS: &[Alloy] = &[
    Alloy {
        inputs: &[("orvale:glow_steel_ingot", 1), ("orvale:diamond", 1)],
        output: "orvale:rime_diamond_ingot",
        ticks: 0,
        fuel: None,
    },
    Alloy {
        inputs: &[("orvale:rime_diamond_ingot", 1), ("orvale:emerald", 1)],
        output: "orvale:verdant_ingot",
        ticks: 560,
        fuel: Some("orvale:rime_diamond_ingot"),
    },
];

/// Fuels. Coal and oak are the first two; the ore plan adds Sunbrass for the alloys above.
pub const FUELS: &[Fuel] = &[
    Fuel {
        key: "orvale:coal",
        ticks: 800,
    },
    Fuel {
        key: "orvale:oak_log",
        ticks: 300,
    },
    Fuel {
        key: "orvale:sunbrass_ingot",
        ticks: 1200,
    },
];

/// The smelt for an input, if any.
pub fn smelt_for(input: &str) -> Option<&'static Smelt> {
    SMELTS.iter().find(|s| s.input == input)
}

/// Whether a smoker takes this item: it has a smelt whose product is food (cooked meat or fish, or flour).
pub fn is_food(input: &str) -> bool {
    smelt_for(input).is_some_and(|s| {
        let o = s.output.strip_prefix("orvale:").unwrap_or(s.output);
        o.starts_with("cooked_") || o.ends_with("_flour")
    })
}

/// The fuel for a key, if it burns.
pub fn fuel_for(key: &str) -> Option<&'static Fuel> {
    FUELS.iter().find(|f| f.key == key)
}

/// The alloy that makes `output`, if any. Looks in the tier 4 to 6 table, then the tier 7 and 8 one.
pub fn alloy_for(output: &str) -> Option<&'static Alloy> {
    ALLOYS
        .iter()
        .chain(TOP_ALLOYS.iter())
        .find(|a| a.output == output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smelts_turn_an_ore_into_a_different_ingot() {
        for s in SMELTS {
            assert_ne!(s.input, s.output);
            assert!(s.ticks > 0);
        }
    }

    #[test]
    fn alloys_need_at_least_two_inputs_and_a_positive_time() {
        // Rime Diamond is cold-forged (no furnace time), so its tick count is zero by design.
        for a in ALLOYS
            .iter()
            .chain(TOP_ALLOYS.iter())
            .filter(|a| a.ticks > 0)
        {
            assert!(a.inputs.len() >= 2, "{} has one input", a.output);
            assert!(a.inputs.iter().all(|(_, n)| *n > 0));
        }
    }

    #[test]
    fn each_alloy_tier_needs_the_tier_before_it() {
        // Azure Steel uses Iron Ingot, Glow Steel uses Azure Steel, so the chain never skips a metal.
        assert!(alloy_for("orvale:sunbrass_ingot")
            .unwrap()
            .inputs
            .iter()
            .any(|(k, _)| *k == "orvale:iron_ingot"));
        assert!(alloy_for("orvale:azure_steel_ingot")
            .unwrap()
            .inputs
            .iter()
            .any(|(k, _)| *k == "orvale:iron_ingot"));
        assert!(alloy_for("orvale:glow_steel_ingot")
            .unwrap()
            .inputs
            .iter()
            .any(|(k, _)| *k == "orvale:azure_steel_ingot"));
    }

    #[test]
    fn sunbrass_fuels_the_later_alloys_and_burns_longest() {
        let sb = fuel_for("orvale:sunbrass_ingot").expect("sunbrass burns");
        assert!(sb.ticks > fuel_for("orvale:coal").unwrap().ticks);
        assert_eq!(
            alloy_for("orvale:azure_steel_ingot").unwrap().fuel,
            Some("orvale:sunbrass_ingot")
        );
    }

    #[test]
    fn every_key_is_registered() {
        use crate::gameplay::{data, inventory::item_block};
        let real = |k: &str| data::material(k).is_some() || item_block(k).is_some();
        let mut keys: Vec<&str> = Vec::new();
        for s in SMELTS {
            keys.extend([s.input, s.output]);
        }
        for a in ALLOYS.iter().chain(TOP_ALLOYS.iter()) {
            keys.push(a.output);
            keys.extend(a.inputs.iter().map(|(k, _)| *k));
            keys.extend(a.fuel);
        }
        keys.extend(FUELS.iter().map(|f| f.key));
        for k in keys {
            assert!(real(k), "{k} is not a registered material or block");
        }
    }

    #[test]
    fn fuel_keys_are_unique() {
        for (i, f) in FUELS.iter().enumerate() {
            assert!(
                FUELS[i + 1..].iter().all(|g| g.key != f.key),
                "{} listed twice",
                f.key
            );
        }
    }
}
