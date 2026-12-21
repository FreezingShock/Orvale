//! The Hearthbook's Recipe Book: every recipe in `recipe::all()`, sorted by skill (Combat, Mining, Foraging, Farming,
//! Fishing, Carpentry) and General. It reads the same recipe table and the same unlock state (`Collections::recipes`)
//! as the crafting Recipe Book in the Pack, so the two can never disagree, and shows each recipe's real item. Each
//! recipe says where its ingredients come from (`source`), and a test makes sure every ingredient has one. Enchanting
//! has no recipes, so it is not a category.
use super::collections::Cat;
use super::{recipe_slot, Slot};
use crate::gameplay::action::Action;
use crate::gameplay::item::Layer;
use crate::gameplay::profile::Profile;
use crate::gameplay::recipe::{self, Makes, Recipe};
use terrane_core::registry::Tool;

/// The skill a recipe belongs to, so the Recipe Book can sort the one recipe table by skill. A tool goes with the skill
/// its action trains, a break tool with the work it does, and a building block with Carpentry. Armour, trinkets other
/// than the farmer's charm, and the bucket have no skill, so they are General. Fishing has no recipe yet.
pub fn category(r: &Recipe) -> Cat {
    match r.makes {
        Makes::Gear(key) => match crate::gameplay::data::item(key).map(|i| i.layer) {
            Some(Layer::Tool(a)) => match a {
                Action::Chop | Action::Forage => Cat::Foraging,
                Action::Mine => Cat::Mining,
                Action::Fish => Cat::Fishing,
                Action::Fight => Cat::Combat,
                Action::Craft => Cat::Carpentry,
            },
            Some(Layer::Break(Tool::Pick)) => Cat::Mining,
            Some(Layer::Break(Tool::Axe)) => Cat::Foraging,
            Some(Layer::Break(Tool::Hoe)) => Cat::Farming,
            Some(Layer::Break(_)) => Cat::Mining,
            Some(Layer::Talisman) => talisman_cat(key),
            Some(Layer::Companion) => companion_cat(key),
            Some(Layer::Accessory(_)) | Some(Layer::Armour(_)) | Some(Layer::Book) | None => {
                Cat::General
            }
            Some(Layer::Bow) => Cat::Combat,
        },
        Makes::Items { key, .. } => match key {
            "orvale:fertilizer"
            | "orvale:bone_meal"
            | "orvale:wheat_seeds"
            | "orvale:barley_seeds"
            | "orvale:wheat"
            | "orvale:barley"
            | "orvale:rice"
            | "orvale:rice_seeds"
            | "orvale:corn"
            | "orvale:corn_seeds"
            | "orvale:onion"
            | "orvale:onion_seeds"
            | "orvale:carrot"
            | "orvale:potato"
            | "orvale:wheat_flour"
            | "orvale:barley_flour"
            | "orvale:wheat_bread"
            | "orvale:barley_bread"
            | "orvale:golden_carrot"
            | "orvale:baked_potato"
            | "orvale:carrot_cake_slice"
            | "orvale:cherry_pie_slice"
            | "orvale:wheat_pretzel"
            | "orvale:honey_biscuit"
            | "carrot_cake"
            | "sprinkler"
            | "scarecrow"
            | "trellis"
            | "hedge"
            | "plank_bridge"
            | "compost_heap"
            | "seed_bin"
            | "tall_weeds"
            | "thornbush"
            | "rich_soil"
            | "garden_wicket"
            | "irrigation_channel"
            | "shipping_crate"
            | "sundial"
            | "bloom_lamp"
            | "cherry_pie"
            | "hay_bale"
            | "barley_bale"
            | "thatch" => Cat::Farming,
            // Wool is a farming material (tufts from the flocks); each colour, its dye and its carpet sit with it.
            k if k.ends_with("_wool") || k.ends_with("_carpet") || k.ends_with("_dye") => {
                Cat::Farming
            }
            // Candles are carpentry beside the lantern; the dyed ones stay with them, not with the dyes.
            k if k == "candle" || k.ends_with("_candle") => Cat::Carpentry,
            k if k.ends_with("_ingot") => Cat::Mining,
            // Stained glass sits with glass; its panes with the plain pane.
            k if k.ends_with("_glass_pane") => Cat::Carpentry,
            k if k.ends_with("_glass") => Cat::Mining,
            k if crate::blocks::STORAGE.iter().any(|b| b.0 == k) => Cat::Mining,
            "brick" | "chiselled_stone" | "glass" | "sandstone" | "mossy_cobble" | "dark_brick"
            | "tile" | "glow_stone" | "furnace" | "blast_furnace" | "smoker" | "cobble"
            | "stone" | "anvil" => Cat::Mining,
            "orvale:fishing_rod" => Cat::Fishing,
            "orvale:bucket" | "orvale:shears" | "orvale:flint_and_steel" => Cat::General,
            k if crate::cooking::is_knife(k) => Cat::Farming,
            "plank" | "orvale:stick" | "lantern" | "torch" | "glass_pane" | "chest" | "timber_frame"
            | "crafting_table" | "barrel" | "ladder" | "chain" | "cutting_board"
            | "compost_bin" | "bookshelf" | "lectern" | "loom" | "fletching_bench"
            | "map_table" => Cat::Carpentry,
            "whetwheel" | "stone_saw" => Cat::Mining,
            k if k.ends_with("_plank")
                || k.ends_with("_slab")
                || k.ends_with("_fence")
                || k.ends_with("_stair_south")
                || k.ends_with("_door")
                || k.ends_with("_bed") =>
            {
                Cat::Carpentry
            }
            _ => Cat::General,
        },
    }
}

/// Where an ingredient comes from, for the recipe's tooltip. `None` for an ingredient with no source yet.
pub fn source(key: &str) -> Option<&'static str> {
    Some(match key {
        "orvale:oak_log" => "Chop trees",
        "orvale:sap" => "Trunks (one break in four)",
        "orvale:hearth_mark" => "Trade with a villager who has a job",
        "orvale:gem_dust" => "Glow stone (one break in three)",
        "orvale:stick" | "plank" | "glass" => "Crafted in the 2 by 2 grid",
        "glass_pane" => "Crafted in the 2 by 2 grid",
        k if k.ends_with("_glass") => "Stained with dye, from glass",
        "stone" | "cobble" => "Break stone",
        "iron_ore" => "Mine iron ore in the first ring",
        "sand" => "Break sand",
        // The carpentry set's ingredients: blocks that drop themselves, and the planks a recipe or a village gives.
        "birch" => "Chop birch trees",
        "birch_plank" => "Crafted from a birch log",
        "spruce_log" => "Chop spruce trees",
        "spruce_plank" => "Crafted from a spruce log",
        "maple_log" => "Chop maple trees",
        "maple_plank" => "Crafted from a maple log",
        "acacia_log" => "Chop acacia trees",
        "acacia_plank" => "Crafted from a acacia log",
        "willow_log" => "Chop willow trees",
        "willow_plank" => "Crafted from a willow log",
        "palm_log" => "Chop palm trees",
        "palm_plank" => "Crafted from a palm log",
        "cherry_log" => "Chop cherry trees",
        "cherry_plank" => "Crafted from a cherry log",
        "dark_plank" => "Break a village building",
        "grass" | "forest_grass" | "pine_grass" => "Dig grass",
        "dirt" | "peat" | "packed_earth" => "Dig earth",
        "snow" | "gravel" | "path" => "Dig it up",
        "red_sand" => "Found in red sand lands (not generated yet)",
        "mossy_cobble" | "dark_stone" | "sandstone" => "Break the stone",
        "clay" => "Dig the riverbank",
        // Alloys: smelted in the furnace from the ore plan's tiers 4 to 6 (`gameplay/smelting.rs`).
        "orvale:sunbrass_ingot" | "orvale:azure_steel_ingot" | "orvale:glow_steel_ingot" => {
            "Smelt in the furnace (alloy)"
        }
        "orvale:rime_diamond_ingot" => "Cold-forge a Glow Steel Ingot with a Diamond",
        "orvale:verdant_ingot" => "Smelt a Rime Diamond Ingot with an Emerald",
        "orvale:iron_bars" => "Break iron ore",
        "orvale:gold_bars" => "Break gold ore",
        "orvale:coal" => "Break coal ore",
        "orvale:lapis_lazuli" => "Break lapis ore, or sift gravel",
        "orvale:emerald" => "Break emerald ore (rare in gold ore)",
        "orvale:iron_ingot" | "orvale:gold_ingot" => "Forge bars with coal",
        "orvale:diamond" => "Rare bonus from gravel and dark stone (Deepdelve floor)",
        "granite" | "andesite" | "slate" | "diorite" | "calcite" => "Break the stone",
        "basalt" | "deepslate" | "tuff" => "Found deep underground (not generated yet)",
        "coarse_dirt" | "forest_floor" | "tile" | "thatch" | "brick" => "Break it, or craft it",
        "pebble" => "Pick up pebbles",
        "orvale:wool" => "Shear a sheep, or hunt one",
        "orvale:hide" => "Hunt deer, hares and foxes",
        "orvale:antler" => "Hunt deer (the stags of pine woods and highlands)",
        "orvale:rotting_flesh" | "orvale:tattered_cloth" => "Defeat zombies",
        "orvale:bone" => "Defeat skeletons",
        "orvale:ember" => "Rare drop from zombies and skeletons, Lv. 10 and up",
        "orvale:fox_tail" => "Hunt foxes",
        k if crate::creatures::egg::kind_of(k).is_some() => {
            "Creative menu only: right-click a block"
        }
        "orvale:feather" => "Startle a bird, or hunt chickens",
        "orvale:flint" => "Break gravel (about one in four)",
        "orvale:bone_meal" => "Grind bones into meal",
        "orvale:raw_venison" => "Hunt deer",
        "orvale:cherry" => "Pick cherry bushes in spruce forests",
        "orvale:apple" | "orvale:pear" => "Shake fruiting trees in the Garden orchard",
        "orvale:raw_rabbit" => "Hunt hares",
        "orvale:raw_chicken" | "orvale:egg" => "Hunt chickens",
        "orvale:raw_pork" => "Hunt pigs",
        "orvale:raw_mutton" => "Hunt sheep",
        "orvale:cooked_venison"
        | "orvale:cooked_rabbit"
        | "orvale:cooked_chicken"
        | "orvale:cooked_mutton"
        | "orvale:cooked_pork" => "Cook the raw meat in a furnace",
        "orvale:wheat_flour" | "orvale:barley_flour" => {
            "Cook wheat or barley in a furnace or smoker"
        }
        "orvale:fishing_rod" => "Craft it from sticks, wool and an iron bar",
        "orvale:water_bucket" => "Fill a Bucket from still water",
        "orvale:xp_bottle" => "Bottle your own experience at the Enchanting Table",
        "orvale:redspark_dust" => "Break redspark ore, or dark stone (Deepdelve floor)",
        "orvale:enchanted_book" => "Bind enchantments into a Book at the Enchanting Table",
        k if crate::fishing::source_text(k).is_some() => crate::fishing::source_text(k)?,
        "oak_sapling" => "Leaves (one break in four)",
        "poppy" | "rose" | "flower_yellow" | "flower_blue" | "grass_tuft" => {
            "Pick it in the meadows"
        }
        "daisy_white" | "daisy_pink" | "aster" | "poppy_orange" | "heather" | "marigold"
        | "sunflower" | "lavender" | "foxglove" | "clover" | "yarrow" => "Pick it in the meadows",
        "bluebell" => "Pick it in forests and marshes",
        "fern" | "tall_fern" | "bracken" => "Pick it in forests and pine woods",
        "maple_fern" | "tall_maple_fern" => "Pick it in Maple Spruce woods",
        "double_tall_grass" => "Pick it in the meadows",
        "dry_grass" => "Pick it in deserts, on beaches and on dry steppe",
        "red_shrub" => "Pick it in deserts and on dry steppe",
        "mushroom" => "Pick it in forests",
        "cactus" => "Break a cactus in the desert",
        "sugarcane" => "Break the cane on beaches and riverbanks",
        "orvale:paper" => "Craft it from sugarcane",
        "orvale:leather" => "Cook a hide in a furnace",
        "orvale:wheat" => "Harvest ripe wheat",
        "orvale:barley" => "Harvest ripe barley",
        "orvale:rice" => "Harvest ripe rice",
        "orvale:corn" => "Harvest ripe corn",
        "orvale:onion" => "Pull ripe onions from the row",
        "orvale:carrot" => "Pull carrots from the field",
        "orvale:potato" => "Dig potatoes from the field",
        "orvale:baked_potato" => "Bake a potato in a furnace or smoker",
        "orvale:carrot_cake_slice" => "Eat a slice off a carrot cake",
        "orvale:cherry_pie_slice" => "Eat a slice off a cherry pie",
        "orvale:honeycomb" => "Buy it from a villager",
        "stripped_trunk" => "Break a village building",
        // Anything a recipe makes is sourced by that recipe (slabs, stairs, planks of every wood).
        k if crafted(k) => "Crafted at the grid",
        _ => return None,
    })
}

/// A talisman's recipe sits with the skill of its first stat; the Seedling Charm is a farmer's charm.
fn talisman_cat(key: &str) -> Cat {
    use crate::stats::Stat::*;
    if key == "orvale:seedling_charm" {
        return Cat::Farming;
    }
    match crate::gameplay::talisman::of(key).and_then(|t| t.stats.first()) {
        Some((Strength | CritChance | CritDamage | AttackSpeed, _)) => Cat::Combat,
        Some((MiningSpeed | MiningFortune | BreakingPower, _)) => Cat::Mining,
        Some((ChopPower | ForagingFortune, _)) => Cat::Foraging,
        Some((FarmingFortune, _)) => Cat::Farming,
        Some((FishingSpeed, _)) => Cat::Fishing,
        _ => Cat::General,
    }
}

/// A companion's recipe sits with the skill that feeds it.
fn companion_cat(key: &str) -> Cat {
    use crate::buttons::Skill;
    match crate::gameplay::companion::of(key).map(|c| c.skill) {
        Some(Skill::Combat) => Cat::Combat,
        Some(Skill::Mining) => Cat::Mining,
        Some(Skill::Foraging) => Cat::Foraging,
        Some(Skill::Farming) => Cat::Farming,
        Some(Skill::Fishing) => Cat::Fishing,
        Some(Skill::General) | None => Cat::General,
    }
}

/// Whether some crafting recipe makes `key`.
fn crafted(key: &str) -> bool {
    recipe::list()
        .iter()
        .any(|r| matches!(r.makes, Makes::Items { key: k, .. } if k == key))
}

/// Every recipe in the table as a slot with its skill. A recipe the player has not unlocked yet (they unlock when a
/// material it uses is obtained, `recipe::sync_unlocks`) is a locked slot that says what reveals it. Nothing here is
/// invented: the slots are exactly `recipe::all()`, the table the crafting Recipe Book and the Pack's grid read.
fn entries(p: &Profile) -> Vec<(Cat, Slot)> {
    recipe::all()
        .iter()
        .map(|r| {
            if !p.collections.recipe_unlocked(r.key) {
                let names: Vec<String> = r
                    .ingredients
                    .iter()
                    .map(|&(k, _)| recipe::kind_name(k))
                    .collect();
                let s = Slot::new("recipes", "Unknown", "Unknown", "A recipe still to find.")
                    .line("Reveals at", format!("Obtain {}", names.join(" or ")))
                    .locked();
                return (category(r), s);
            }
            let mut s = recipe_slot(r, p);
            let gathered: Vec<&str> = r
                .ingredients
                .iter()
                .filter_map(|&(k, _)| source(k))
                .collect();
            if !gathered.is_empty() {
                s = s.line("Gathered by", gathered.join("; "));
            }
            (category(r), s)
        })
        .collect()
}

/// Known and total recipes in a category.
pub fn counts(p: &Profile, cat: Cat) -> (usize, usize) {
    let es = entries(p);
    let in_cat: Vec<&Slot> = es
        .iter()
        .filter(|(c, _)| *c == cat)
        .map(|(_, s)| s)
        .collect();
    (in_cat.iter().filter(|s| !s.locked).count(), in_cat.len())
}

/// The recipes of one category, in order.
pub fn items(p: &Profile, cat: Cat) -> Vec<Slot> {
    let mut slots: Vec<Slot> = entries(p)
        .into_iter()
        .filter(|(c, _)| *c == cat)
        .map(|(_, s)| s)
        .collect();
    // The recipes the player can make now come first, then the other known ones, then the locked ones (each in table order).
    slots.sort_by_key(|s| {
        if s.locked {
            2
        } else if s.lit {
            0
        } else {
            1
        }
    });
    slots
}

/// The Recipe Book's categories: one slot each, known and total under it.
pub fn grid(p: &Profile) -> (Vec<(&'static str, String)>, Vec<Slot>) {
    let all = entries(p);
    let known = all.iter().filter(|(_, s)| !s.locked).count();
    let slots = Cat::RECIPES
        .into_iter()
        .map(|cat| {
            let (k, t) = counts(p, cat);
            // The counts live in the tooltip's lines, not as a label under the slot.
            let line = if t == 0 {
                ("Recipes", "None yet".to_string())
            } else {
                ("Known", format!("{k} / {t}"))
            };
            Slot::new(cat.sprite(), cat.name(), "", cat.blurb())
                .line(line.0, line.1)
                .lit(t > 0 && k == t)
                .opens_category(cat)
        })
        .collect();
    (vec![("Known", format!("{known} / {}", all.len()))], slots)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ingredient of every recipe has a source, so no recipe asks for something nothing gives.
    #[test]
    fn every_recipe_ingredient_has_a_drop_source() {
        for r in recipe::all() {
            for &(key, _) in r.ingredients {
                // Any log is the oak log's source: every log kind drops the same way.
                let key = if key == crate::gameplay::inventory::ANY_LOG {
                    "orvale:oak_log"
                } else {
                    key
                };
                assert!(
                    source(key).is_some(),
                    "{} needs {key}, which has no source",
                    r.name
                );
            }
        }
    }

    /// Items that nothing gives yet (audit of 13 Dec, `docs/audits/RECIPE_GAPS_2026-12-13.md`). Fill one, then delete
    /// its line here: the test below fails when a listed item turns out to have a source.
    const KNOWN_NO_SOURCE: &[&str] = &[];

    fn has_source(key: &str) -> bool {
        use crate::gameplay::recipe::Makes;
        use crate::gameplay::smelting::{ALLOYS, SMELTS, TOP_ALLOYS};
        source(key).is_some()
            || crate::gameplay::talisman::of(key).is_some()
            || recipe::list().iter().any(|r| match r.makes {
                Makes::Gear(k) => k == key,
                Makes::Items { key: k, .. } => k == key,
            })
            || SMELTS.iter().any(|s| s.output == key)
            || ALLOYS.iter().chain(TOP_ALLOYS).any(|a| a.output == key)
    }

    /// Every material and gear piece can be got: a recipe, a smelt, a drop or a shop-free source text. The few that
    /// cannot yet are listed in `KNOWN_NO_SOURCE`, so a new dead-end item fails here.
    #[test]
    fn every_item_has_a_source_but_the_known_gaps() {
        let all = crate::gameplay::data::MATERIALS
            .iter()
            .map(|m| m.key)
            .chain(crate::gameplay::data::ITEMS.iter().map(|i| i.key));
        for key in all {
            if KNOWN_NO_SOURCE.contains(&key) {
                assert!(
                    !has_source(key),
                    "{key} has a source now: drop it from KNOWN_NO_SOURCE"
                );
            } else {
                assert!(has_source(key), "{key} has no recipe, drop or source text");
            }
        }
    }

    #[test]
    fn every_recipe_and_unknown_sits_in_a_recipe_category() {
        let p = Profile::default();
        let total: usize = Cat::RECIPES.iter().map(|&c| counts(&p, c).1).sum();
        assert_eq!(total, entries(&p).len());
        for (c, _) in entries(&p) {
            assert!(Cat::RECIPES.contains(&c), "{c:?} is not a recipe category");
        }
    }

    fn unlock_all(p: &mut Profile) {
        for r in recipe::all() {
            p.collections.unlock_recipe(r.key);
        }
    }

    #[test]
    fn the_page_is_exactly_the_recipe_table_with_no_invented_recipes() {
        let mut p = Profile::default();
        unlock_all(&mut p);
        let names: Vec<String> = Cat::RECIPES
            .iter()
            .flat_map(|&c| items(&p, c))
            .map(|s| s.name)
            .collect();
        assert_eq!(names.len(), recipe::all().len());
        for r in recipe::all() {
            assert!(names.iter().any(|n| n == r.name), "{} is missing", r.name);
        }
        for stale in ["Honey Sickle", "Pearl Rod", "Mossweave Vest", "Unknown"] {
            assert!(!names.iter().any(|n| n == stale), "{stale} is not a recipe");
        }
    }

    #[test]
    fn every_recipe_sits_in_the_skill_its_work_belongs_to() {
        let of = |key: &str| {
            category(
                &recipe::all()
                    .into_iter()
                    .find(|r| r.key == key)
                    .unwrap_or_else(|| panic!("no recipe {key}")),
            )
        };
        assert_eq!(of("orvale:iron_sword"), Cat::Combat);
        assert_eq!(of("orvale:stone_pickaxe"), Cat::Mining);
        assert_eq!(of("orvale:wood_shovel"), Cat::Mining);
        assert_eq!(of("brick"), Cat::Mining);
        assert_eq!(of("orvale:wood_axe"), Cat::Foraging);
        assert_eq!(of("orvale:iron_hoe"), Cat::Farming);
        assert_eq!(of("orvale:fertilizer"), Cat::Farming);
        assert_eq!(of("orvale:seedling_charm"), Cat::Farming);
        assert_eq!(of("plank"), Cat::Carpentry);
        assert_eq!(of("orvale:stick"), Cat::Carpentry);
        assert_eq!(of("birch_plank_fence"), Cat::Carpentry);
        assert_eq!(of("stone_slab"), Cat::Carpentry);
        assert_eq!(of("lantern"), Cat::Carpentry);
        assert_eq!(of("orvale:slate_helmet"), Cat::General);
        assert_eq!(of("orvale:bucket"), Cat::General);
        assert_eq!(of("orvale:hearth_cloak"), Cat::General);
    }

    #[test]
    fn a_locked_recipe_shows_what_reveals_it_and_never_its_item() {
        let p = Profile::default();
        for c in Cat::RECIPES {
            for s in items(&p, c) {
                assert!(s.locked, "{} is open on a new player", s.name);
                assert!(s.stack.is_none());
                assert!(s
                    .lines
                    .iter()
                    .any(|(k, v)| k == "Reveals at" && v.starts_with("Obtain ")));
            }
        }
    }

    #[test]
    fn an_unlocked_recipe_shows_its_real_item_ingredients_and_craftable_count() {
        let mut p = Profile::default();
        p.inventory.add_material("orvale:oak_log", 7).unwrap();
        recipe::sync_unlocks(&mut p, &[]);
        let planks = items(&p, Cat::Carpentry)
            .into_iter()
            .find(|s| s.name == "Plank")
            .expect("planks");
        assert!(!planks.locked);
        assert_eq!(
            planks.stack,
            Some(crate::gameplay::inventory::Stack::Material {
                key: "plank",
                count: 4
            })
        );
        assert_eq!(planks.tag, "x7", "7 logs make 7 batches");
        assert!(planks
            .lines
            .iter()
            .any(|(k, v)| k == "Oak Log" && v == "7 / 1"));
        assert!(planks.lit);
    }

    #[test]
    fn the_hearthbook_and_the_crafting_book_agree_on_what_is_unlocked_and_craftable() {
        let mut p = Profile::default();
        p.inventory.add_material("orvale:oak_log", 3).unwrap();
        p.inventory.add_material("orvale:sap", 2).unwrap();
        recipe::sync_unlocks(&mut p, &[]);
        let crafting: Vec<&str> = recipe::book(&p, false, &[None; 4], "", false)
            .into_iter()
            .map(|(r, _)| r.name)
            .collect();
        let mut hearth: Vec<String> = Cat::RECIPES
            .iter()
            .flat_map(|&c| items(&p, c))
            .filter(|s| !s.locked)
            .map(|s| s.name)
            .collect();
        let mut crafting: Vec<String> = crafting.into_iter().map(str::to_owned).collect();
        hearth.sort();
        crafting.sort();
        assert!(!hearth.is_empty());
        assert_eq!(hearth, crafting);
        let ready_here = Cat::RECIPES
            .iter()
            .flat_map(|&c| items(&p, c))
            .filter(|s| s.lit)
            .count();
        let ready_there = recipe::book(&p, false, &[None; 4], "", true).len();
        assert_eq!(ready_here, ready_there);
    }

    #[test]
    fn known_recipes_come_first_and_the_counts_follow_the_unlocks() {
        let mut p = Profile::default();
        assert_eq!(counts(&p, Cat::Carpentry).0, 0);
        p.inventory.add_material("orvale:oak_log", 1).unwrap();
        recipe::sync_unlocks(&mut p, &[]);
        let (known, total) = counts(&p, Cat::Carpentry);
        assert!(known > 0 && known < total);
        let slots = items(&p, Cat::Carpentry);
        let first_locked = slots.iter().position(|s| s.locked).unwrap();
        assert!(slots[..first_locked].iter().all(|s| !s.locked));
        assert!(slots[first_locked..].iter().all(|s| s.locked));
    }

    #[test]
    fn fishing_lists_its_talisman_recipe_and_nothing_else() {
        let p = Profile::default();
        let fishing: Vec<_> = recipe::all()
            .into_iter()
            .filter(|r| category(r) == Cat::Fishing)
            .collect();
        assert_eq!(counts(&p, Cat::Fishing).1, fishing.len());
        assert!(fishing.iter().any(|r| r.key == "orvale:cork_bobber"));
    }

    #[test]
    fn the_main_grid_lists_every_skill_category_once() {
        let (_, slots) = grid(&Profile::default());
        assert_eq!(slots.len(), Cat::RECIPES.len());
        let names: Vec<&str> = slots.iter().map(|s| s.name.as_str()).collect();
        for want in [
            "Combat",
            "Mining",
            "Foraging",
            "Farming",
            "Fishing",
            "Carpentry",
            "General",
        ] {
            assert!(names.contains(&want), "{want} is missing");
        }
    }
}
