//! Recipe families built from the block tables, the way modded games fill out a block set: every slab, stair and door
//! the game registers gets its recipe, every slab turns back into its block, every plank makes sticks and a chest, and
//! every log makes the wood tools.
//! A new wood or stone added to `blocks::SLABS`, `STAIR_BASES`, `DOORS` or `FENCES` gets its recipes with no other
//! change.
//!
//! A family recipe never replaces a hand-written one: a key already in `data::BLOCK_RECIPES` (the oak slab, say) is
//! skipped. Retired blocks (`ids::RETIRED_BLOCKS`) get no recipe. Built once, on first use (`recipe::all`).

use super::data;
use super::item::Cost;
use super::recipe::{Makes, Recipe};
use crate::blocks::{self, DOORS, FENCES, FIRST_STAIR_ID, SLABS, STAIR_BASES, STAIR_STATES};
use crate::blocks::{TERRAIN2_SLABS, TERRAIN_SLABS};
use crate::ids;
use terrane_core::block::BlockId;

/// A string made once and kept for the life of the game, for a key built from two names.
fn keep(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// An ingredient list kept for the life of the game.
fn keep_costs(costs: Vec<Cost>) -> &'static [Cost] {
    Box::leak(costs.into_boxed_slice())
}

/// A block's name in Title Case, for a recipe's name (`birch_plank_slab` is "Birch Plank Slab").
fn title(key: &str) -> String {
    super::recipe::kind_name(key)
}

/// The stair item of each stair material: the first (south, bottom) state, the one a bag holds.
pub fn stair_item(material: usize) -> Option<&'static str> {
    let id = (FIRST_STAIR_ID + material * STAIR_STATES) as BlockId;
    blocks::def(id).map(|d| d.name)
}

/// Every family recipe, in a fixed order: slabs, slabs back to blocks, stairs, doors, then sticks and chests per plank.
/// `hand` is the recipes written out before these (gear and `data::BLOCK_RECIPES`): a family recipe whose key, or
/// whose exact ingredients, one of them already has is left out, so the hand-written one wins.
pub fn build(hand: &[Recipe]) -> Vec<Recipe> {
    let mut out: Vec<Recipe> = Vec::new();
    let same = |a: &Recipe, b: &Recipe| {
        let mut x = a.ingredients.to_vec();
        let mut y = b.ingredients.to_vec();
        x.sort_unstable();
        y.sort_unstable();
        a.key == b.key || x == y
    };
    let mut push = |r: Recipe| {
        if !hand.iter().chain(out.iter()).any(|o| same(o, &r)) {
            out.push(r);
        }
    };
    let slabs = SLABS
        .iter()
        .chain(TERRAIN_SLABS.iter())
        .chain(TERRAIN2_SLABS.iter())
        .filter(|(base, slab, _)| !ids::is_retired(base) && !ids::is_retired(slab));
    // Three blocks make six slabs, as in the hand-written ones.
    for &(base, slab, _) in slabs.clone() {
        push(Recipe {
            key: slab,
            name: keep(title(slab)),
            makes: Makes::Items {
                key: slab,
                count: 6,
            },
            ingredients: keep_costs(vec![(base, 3)]),
        });
    }
    // Two slabs make their block again.
    for &(base, slab, _) in slabs {
        push(Recipe {
            key: keep(format!("{base}_from_slabs")),
            name: keep(title(base)),
            makes: Makes::Items {
                key: base,
                count: 1,
            },
            ingredients: keep_costs(vec![(slab, 2)]),
        });
    }
    // Six blocks make four stairs.
    for (m, &base) in STAIR_BASES.iter().enumerate() {
        let Some(item) = stair_item(m) else { continue };
        push(Recipe {
            key: item,
            name: keep(format!("{} Stair", title(base))),
            makes: Makes::Items {
                key: item,
                count: 4,
            },
            ingredients: keep_costs(vec![(base, 6)]),
        });
    }
    // Six planks and a stick make three doors. The stick keeps the door apart from the stairs' six planks.
    for (plank, names) in DOORS.iter() {
        let door = names[0];
        push(Recipe {
            key: door,
            name: keep(title(door)),
            makes: Makes::Items {
                key: door,
                count: 3,
            },
            ingredients: keep_costs(vec![(plank, 6), ("orvale:stick", 1)]),
        });
    }
    // Every plank makes sticks and a chest, not only oak.
    for &(plank, _) in FENCES.iter() {
        push(Recipe {
            key: keep(format!("stick_from_{plank}")),
            name: "Stick",
            makes: Makes::Items {
                key: "orvale:stick",
                count: 4,
            },
            ingredients: keep_costs(vec![(plank, 2)]),
        });
        push(Recipe {
            key: if plank == "plank" {
                "chest"
            } else {
                keep(format!("chest_from_{plank}"))
            },
            name: "Chest",
            makes: Makes::Items {
                key: "chest",
                count: 1,
            },
            ingredients: keep_costs(vec![(plank, 8)]),
        });
    }
    // The wood tools from every log, not only oak: the oak recipe with the oak log swapped for another (10 Dec, Nate).
    // Holding that log unlocks them (`recipe::sync_unlocks` opens a recipe once any ingredient is held).
    for item in data::ITEMS
        .iter()
        .filter(|i| i.key.starts_with("orvale:wood_"))
        .filter(|i| i.recipe.iter().any(|(k, _)| *k == OAK_LOG))
    {
        for &log in OTHER_LOGS.iter() {
            let costs = item
                .recipe
                .iter()
                .map(|&(k, n)| (if k == OAK_LOG { log } else { k }, n))
                .collect();
            push(Recipe {
                key: keep(format!("{}_from_{log}", item.key)),
                name: item.name,
                makes: Makes::Gear(item.key),
                ingredients: keep_costs(costs),
            });
        }
    }
    out
}

/// The oak log, as the gear recipes name it.
const OAK_LOG: &str = "orvale:oak_log";

/// The other woods' logs, as the bag holds them (a log block drops itself).
pub const OTHER_LOGS: [&str; 6] = [
    "birch",
    "spruce_log",
    "maple_log",
    "acacia_log",
    "willow_log",
    "palm_log",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::item_block;

    fn hand_keys() -> Vec<Recipe> {
        data::BLOCK_RECIPES.to_vec()
    }

    #[test]
    fn every_family_recipe_makes_and_takes_real_blocks() {
        for r in build(&hand_keys()) {
            let key = match r.makes {
                Makes::Items { key, .. } => key,
                Makes::Gear(key) => {
                    assert!(data::item(key).is_some(), "{} makes unknown {key}", r.key);
                    continue;
                }
            };
            assert!(
                item_block(key).is_some() || data::material(key).is_some(),
                "{} makes unknown {key}",
                r.key
            );
            for &(k, n) in r.ingredients {
                assert!(n > 0);
                assert!(
                    item_block(k).is_some() || data::material(k).is_some(),
                    "{} takes unknown {k}",
                    r.key
                );
            }
        }
    }

    #[test]
    fn every_stair_door_and_slab_has_a_recipe() {
        let all = crate::gameplay::recipe::all();
        let made = |key: &str| {
            all.iter()
                .any(|r| matches!(r.makes, Makes::Items { key: k, .. } if k == key))
        };
        for m in 0..STAIR_BASES.len() {
            let item = stair_item(m).unwrap();
            assert!(item.ends_with("_stair_south"), "{item}");
            assert!(made(item), "no recipe for {item}");
        }
        for (_, names) in DOORS.iter() {
            assert!(made(names[0]), "no recipe for {}", names[0]);
        }
        for &(_, slab, _) in SLABS.iter().chain(TERRAIN_SLABS.iter()) {
            if !ids::is_retired(slab) {
                assert!(made(slab), "no recipe for {slab}");
            }
        }
    }

    #[test]
    fn every_log_makes_every_wood_tool_and_holding_it_unlocks_them() {
        use crate::gameplay::profile::Profile;
        use crate::gameplay::recipe::{self, Makes};
        let all = recipe::all();
        for tool in [
            "orvale:wood_pickaxe",
            "orvale:wood_axe",
            "orvale:wood_shovel",
        ] {
            for log in OTHER_LOGS {
                assert!(
                    all.iter().any(|r| r.makes == Makes::Gear(tool)
                        && r.ingredients.iter().any(|(k, _)| *k == log)),
                    "no {tool} from {log}"
                );
            }
        }
        let mut p = Profile::default();
        p.inventory.add_material("spruce_log", 3).unwrap();
        recipe::sync_unlocks(&mut p, &[]);
        assert!(p
            .collections
            .recipe_unlocked("orvale:wood_pickaxe_from_spruce_log"));
    }

    #[test]
    fn hand_written_recipes_win_over_the_family() {
        let fam = build(&hand_keys());
        assert!(fam.iter().all(|r| r.key != "plank_slab"));
        assert!(fam.iter().all(|r| !r.key.starts_with("olive")));
        assert!(
            fam.iter().all(|r| r.key != "stick_from_plank"),
            "oak sticks are hand-written"
        );
    }
}
