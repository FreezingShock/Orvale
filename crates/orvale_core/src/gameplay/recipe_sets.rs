//! Recipe families built from the block tables, the way modded games fill out a block set: every slab, stair and door
//! the game registers gets its recipe, every slab turns back into its block, every plank makes sticks and a chest, and
//! the wood tools take any log through `ANY_LOG` (their own entry in `data::ITEMS`), not through a family here.
//! A new wood or stone added to `blocks::SLABS`, `STAIR_BASES`, `DOORS`, `FENCES` or `WALLS` gets its recipes with no other
//! change.
//!
//! A family recipe never replaces a hand-written one: a key already in `data::BLOCK_RECIPES` (the oak slab, say) is
//! skipped. Retired blocks (`ids::RETIRED_BLOCKS`) get no recipe. Built once, on first use (`recipe::all`).

use super::item::Cost;
use super::recipe::{Makes, Recipe};
use crate::blocks::{
    self, DOORS, FENCES, FENCE_GATES, FIRST_STAIR_ID, SIGNS, SLABS, STAIR_BASES, STAIR_STATES,
    TRAPDOORS,
};
use crate::blocks::{BEDS, POLISH_SLABS, TERRAIN2_SLABS, TERRAIN_SLABS, WALLS};
use crate::dyes;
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
        .chain(POLISH_SLABS.iter())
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
    // Four of a rock make four polished; four stone make four stone bricks; the dressed stones make tiles and bricks the
    // same way (four for four).
    for (base, made) in [
        ("andesite", "polished_andesite"),
        ("granite", "polished_granite"),
        ("diorite", "polished_diorite"),
        ("stone", "stone_brick"),
        ("basalt", "smooth_basalt"),
        ("deepslate", "smooth_deepslate"),
        ("smooth_deepslate", "deepslate_bricks"),
        ("deepslate_bricks", "deepslate_tiles"),
        ("tuff", "polished_tuff"),
        ("polished_tuff", "tuff_bricks"),
        ("gravel", "gravel_bricks"),
        ("sandstone", "smooth_sandstone"),
        ("smooth_sandstone", "sandstone_bricks"),
        ("sandstone_bricks", "sandstone_tiles"),
        ("red_sandstone", "smooth_red_sandstone"),
        ("smooth_red_sandstone", "red_sandstone_bricks"),
        ("red_sandstone_bricks", "red_sandstone_tiles"),
    ] {
        push(Recipe {
            key: made,
            name: keep(title(made)),
            makes: Makes::Items {
                key: made,
                count: 4,
            },
            ingredients: keep_costs(vec![(base, 4)]),
        });
    }
    // A stone brick and a mossy cobble make two mossy stone bricks.
    push(Recipe {
        key: "mossy_stone_brick",
        name: keep(title("mossy_stone_brick")),
        makes: Makes::Items {
            key: "mossy_stone_brick",
            count: 2,
        },
        ingredients: keep_costs(vec![("stone_brick", 1), ("mossy_cobble", 1)]),
    });
    // Five blocks make six walls (five, so a wall is told apart from the stairs' six and the slabs' three).
    for &(base, wall) in WALLS.iter() {
        if ids::is_retired(base) {
            continue;
        }
        push(Recipe {
            key: wall,
            name: keep(title(wall)),
            makes: Makes::Items {
                key: wall,
                count: 6,
            },
            ingredients: keep_costs(vec![(base, 5)]),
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
    // Four planks and a stick make two signs.
    for (plank, names) in SIGNS.iter() {
        let sign = names[0];
        push(Recipe {
            key: sign,
            name: keep(title(sign)),
            makes: Makes::Items {
                key: sign,
                count: 2,
            },
            ingredients: keep_costs(vec![(plank, 4), ("orvale:stick", 1)]),
        });
    }
    // Two planks and four sticks make a fence gate (a fence is four planks and two sticks).
    for (plank, names) in FENCE_GATES.iter() {
        let gate = names[0];
        push(Recipe {
            key: gate,
            name: keep(title(gate)),
            makes: Makes::Items {
                key: gate,
                count: 1,
            },
            ingredients: keep_costs(vec![(plank, 2), ("orvale:stick", 4)]),
        });
    }
    // Five planks and a stick make two trapdoors (six planks alone is the stairs' recipe, four and two sticks a fence).
    for (plank, names) in TRAPDOORS.iter() {
        let trapdoor = names[0];
        push(Recipe {
            key: trapdoor,
            name: keep(title(trapdoor)),
            makes: Makes::Items {
                key: trapdoor,
                count: 2,
            },
            ingredients: keep_costs(vec![(plank, 5), ("orvale:stick", 1)]),
        });
    }
    // Two clay make two flower pots (`flower_pots.rs`; three and four clay alone are other recipes).
    push(Recipe {
        key: crate::flower_pots::EMPTY,
        name: keep(title(crate::flower_pots::EMPTY)),
        makes: Makes::Items {
            key: crate::flower_pots::EMPTY,
            count: 2,
        },
        ingredients: keep_costs(vec![("clay", 2)]),
    });
    // Three planks and a stick, two blocks of stone or two ingots make a pressure plate (`plates.rs`).
    for (i, &(src, plate, _)) in crate::plates::PLATES.iter().enumerate() {
        let ingredient = match i {
            crate::plates::GOLD => "orvale:gold_ingot",
            crate::plates::IRON => "orvale:iron_ingot",
            _ => src,
        };
        push(Recipe {
            key: plate,
            name: keep(title(plate)),
            makes: Makes::Items {
                key: plate,
                count: 1,
            },
            // Two or three planks alone are sticks or slabs, so a wooden plate is three planks and a stick for its spring, a stone one two blocks and a stick.
            ingredients: keep_costs(if i < crate::plates::WOODS {
                vec![(ingredient, 3), ("orvale:stick", 1)]
            } else if i < crate::plates::GOLD {
                vec![(ingredient, 2), ("orvale:stick", 1)]
            } else {
                vec![(ingredient, 2)]
            }),
        });
    }
    // Four tufts of wool make a white wool block; white wool and a dye make each colour; three wool of a colour and
    // three planks make its bed.
    push(Recipe {
        key: "white_wool",
        name: "White Wool",
        makes: Makes::Items {
            key: "white_wool",
            count: 1,
        },
        ingredients: keep_costs(vec![("orvale:wool", 4)]),
    });
    // Dyes (`dyes`): a flower or other plain source makes two of its colour, two dyes make a mixed colour, white wool and
    // a dye make that colour of wool, and two wool make three carpets.
    for &(source, colour) in dyes::FLOWERS.iter() {
        let c = dyes::colour_of(colour).expect("a dye colour");
        let src = source.strip_prefix("orvale:").unwrap_or(source);
        push(Recipe {
            key: keep(format!("{colour}_dye_from_{src}")),
            name: c.dye_name,
            makes: Makes::Items {
                key: c.dye,
                count: dyes::FLOWER_YIELD,
            },
            ingredients: keep_costs(vec![(source, 1)]),
        });
    }
    for &(made, a, b) in dyes::MIXES.iter() {
        let c = dyes::colour_of(made).expect("a dye colour");
        let (pa, pb) = (
            dyes::colour_of(a).expect("a dye"),
            dyes::colour_of(b).expect("a dye"),
        );
        push(Recipe {
            key: keep(format!("{made}_dye_from_{a}_and_{b}")),
            name: c.dye_name,
            makes: Makes::Items {
                key: c.dye,
                count: 2,
            },
            ingredients: keep_costs(vec![(pa.dye, 1), (pb.dye, 1)]),
        });
    }
    for c in dyes::COLOURS.iter().skip(1) {
        push(Recipe {
            key: c.wool,
            name: keep(title(c.wool)),
            makes: Makes::Items {
                key: c.wool,
                count: 1,
            },
            ingredients: keep_costs(vec![("white_wool", 1), (c.dye, 1)]),
        });
    }
    for c in dyes::COLOURS.iter() {
        push(Recipe {
            key: c.carpet,
            name: keep(title(c.carpet)),
            makes: Makes::Items {
                key: c.carpet,
                count: 3,
            },
            ingredients: keep_costs(vec![(c.wool, 2)]),
        });
    }
    // Candles (`candles`): a wool tuft for the wick in a lump of sap make two natural candles; a natural candle and a
    // dye make that colour.
    push(Recipe {
        key: "candle",
        name: "Candle",
        makes: Makes::Items {
            key: "candle",
            count: 2,
        },
        ingredients: keep_costs(vec![("orvale:wool", 1), ("orvale:sap", 1)]),
    });
    for c in dyes::COLOURS.iter() {
        let candle = crate::candles::CANDLES
            .iter()
            .find(|(n, _)| *n == c.name)
            .expect("a candle per dye")
            .1[0];
        push(Recipe {
            key: candle,
            name: keep(title(candle)),
            makes: Makes::Items {
                key: candle,
                count: 1,
            },
            ingredients: keep_costs(vec![("candle", 1), (c.dye, 1)]),
        });
    }
    // Cloth and banners (`banners`): three wool weave a cloth, two tattered cloth (a zombie drop) patch one; six
    // cloth and a stick make a white banner, and with a dye that colour of banner.
    push(Recipe {
        key: "orvale:cloth",
        name: "Cloth",
        makes: Makes::Items {
            key: "orvale:cloth",
            count: 1,
        },
        ingredients: keep_costs(vec![("orvale:wool", 3)]),
    });
    push(Recipe {
        key: "cloth_from_tattered_cloth",
        name: "Cloth",
        makes: Makes::Items {
            key: "orvale:cloth",
            count: 1,
        },
        ingredients: keep_costs(vec![(crate::creatures::drops::TATTERED_CLOTH, 2)]),
    });
    for (c, (_, names)) in crate::blocks::BANNERS.iter().enumerate() {
        let banner = names[0];
        let mut ingredients = vec![("orvale:cloth", 6), ("orvale:stick", 1)];
        if c > 0 {
            ingredients.push((dyes::COLOURS[c].dye, 1));
        }
        push(Recipe {
            key: banner,
            name: keep(title(banner)),
            makes: Makes::Items {
                key: banner,
                count: 1,
            },
            ingredients: keep_costs(ingredients),
        });
    }
    for (wool, names) in BEDS.iter() {
        let bed = names[0];
        push(Recipe {
            key: bed,
            name: keep(title(bed)),
            makes: Makes::Items { key: bed, count: 1 },
            ingredients: keep_costs(vec![(wool, 3), ("plank", 3)]),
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
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;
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
        for (_, names) in TRAPDOORS.iter() {
            assert!(made(names[0]), "no recipe for {}", names[0]);
        }
        for (_, names) in FENCE_GATES.iter() {
            assert!(made(names[0]), "no recipe for {}", names[0]);
        }
        for (_, plate, _) in crate::plates::PLATES.iter() {
            assert!(made(plate), "no recipe for {plate}");
        }
        assert!(
            made(crate::flower_pots::EMPTY),
            "no recipe for the flower pot"
        );
        for (_, names) in SIGNS.iter() {
            assert!(made(names[0]), "no recipe for {}", names[0]);
        }
        // Every candle.
        for (_, names) in crate::candles::CANDLES.iter() {
            assert!(made(names[0]), "no recipe for {}", names[0]);
        }
        // Every wool and every bed.
        for (wool, names) in BEDS.iter() {
            assert!(made(wool), "no recipe for {wool}");
            assert!(made(names[0]), "no recipe for {}", names[0]);
        }
        for &(_, slab, _) in SLABS.iter().chain(TERRAIN_SLABS.iter()) {
            if !ids::is_retired(slab) {
                assert!(made(slab), "no recipe for {slab}");
            }
        }
    }

    #[test]
    fn each_wood_tool_is_one_recipe_that_takes_any_log() {
        use crate::gameplay::inventory::ANY_LOG;
        use crate::gameplay::profile::Profile;
        use crate::gameplay::recipe::{self, Makes};
        let all = recipe::all();
        for tool in [
            "orvale:wood_pickaxe",
            "orvale:wood_axe",
            "orvale:wood_shovel",
        ] {
            let made: Vec<_> = all
                .iter()
                .filter(|r| r.makes == Makes::Gear(tool))
                .collect();
            assert_eq!(made.len(), 1, "{tool} has {} recipes", made.len());
            assert!(made[0].ingredients.iter().any(|(k, _)| *k == ANY_LOG));
        }
        let mut p = Profile::default();
        p.inventory.add_material("spruce_log", 3).unwrap();
        recipe::sync_unlocks(&mut p, &[]);
        assert!(p.collections.recipe_unlocked("orvale:wood_pickaxe"));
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
