//! What a broken block gives. A trunk gives a log and leaves may give a sapling (their loot tables). Any other
//! block that can be put down drops itself, as an item in its own name, so what you dig you can hold and place.

use crate::blocks;
use crate::gameplay::inventory::item_block;
use terrane_core::block::Block;
use terrane_core::block::BlockId;
use terrane_core::registry::Material;

/// A second, rarer drop from a broken block: a trunk sometimes gives sap (one break in four), and glow stone
/// sometimes crumbles to gem dust (one in three). Chosen from `cell`: a break passes the `salted` cell, so each one
/// rolls afresh.
/// Sap and gem dust are the ingredients of the oak axe and the charms, so these two are how the chain starts.
pub fn bonus_for_block(block: BlockId, cell: [i32; 3]) -> Option<&'static str> {
    // Every log gives sap, whichever way it lies (10 Dec: every wood makes the wood tools, which need sap).
    if block == Block::Trunk as BlockId || is_log(block) {
        return one_in(cell, 4, 0x5bd1_e995).then_some("orvale:sap");
    }
    // Wool comes from sheep now (shears, or a kill), not from bushes (Nate, 12 Dec 2026).
    if blocks::REGISTRY.id_of("glow_stone") == Some(block) {
        return one_in(cell, 3, 0x2545_f491).then_some("orvale:gem_dust");
    }
    None
}

/// Whether `block` is a log of any wood, standing or lying (`blocks::AXIS_LOGS`), stripped ones aside.
fn is_log(block: BlockId) -> bool {
    blocks::AXIS_LOGS
        .iter()
        .filter(|(base, _, _)| *base != "stripped_trunk")
        .any(|&(base, x, z)| named(block, base) || named(block, x) || named(block, z))
}

/// True for one cell in `n`, by a hash of the cell and a salt. The high bits are used, which vary across cells.
fn one_in(cell: [i32; 3], n: u32, salt: u32) -> bool {
    let h = cell[0].wrapping_mul(73_856_093)
        ^ cell[1].wrapping_mul(19_349_663)
        ^ cell[2].wrapping_mul(83_492_791)
        ^ salt as i32;
    ((h as u32) >> 16).is_multiple_of(n)
}

/// A fraction in [0, 1) from the cell and a salt. The same cell always gives the same fraction.
fn roll(cell: [i32; 3], salt: u32) -> f32 {
    let h = cell[0].wrapping_mul(73_856_093)
        ^ cell[1].wrapping_mul(19_349_663)
        ^ cell[2].wrapping_mul(83_492_791)
        ^ salt as i32;
    ((h as u32) >> 16) as f32 / 65_536.0
}

/// Whether `block` is the registry block called `name`.
fn named(block: BlockId, name: &str) -> bool {
    blocks::REGISTRY.id_of(name) == Some(block)
}

/// The ore blocks and what each gives when broken: the bars or coal, not the ore itself (Mining collection).
const ORE_DROPS: &[(&str, &str)] = &[
    ("coal_ore", "orvale:coal"),
    ("iron_ore", "orvale:iron_bars"),
    ("gold_ore", "orvale:gold_bars"),
    ("lapis_ore", "orvale:lapis_lazuli"),
    ("redspark_ore", "orvale:redspark_dust"),
    ("diamond_ore", "orvale:diamond"),
    ("emerald_ore", "orvale:emerald"),
];

/// The blocks the Mining skill works: stone-class blocks and ores. Breaking Power, Mining Speed and Mining
/// Fortune reach these, and nothing else.
const MINING_BLOCKS: &[&str] = &[
    "stone",
    "cobble",
    "sand",
    "gravel",
    "dark_stone",
    "glow_stone",
    "coal_ore",
    "iron_ore",
    "gold_ore",
    "lapis_ore",
    "redspark_ore",
    "diamond_ore",
    "emerald_ore",
];

/// The rare Mining bonus drops: block, drop, one chance in `n` before Ore Luck, and a salt so each row rolls on
/// its own. A block gives at most one bonus per break (the first row that hits).
const MINING_BONUS: &[(&str, &str, u32, u32)] = &[
    ("gravel", "orvale:lapis_lazuli", 12, 0x9e37_79b9),
    // Flint for arrowheads: about one gravel in four (Nate, 13 Dec: arrows from feather and flint).
    ("gravel", "orvale:flint", 4, 0x51ed_270b),
    ("dark_stone", "orvale:redspark_dust", 8, 0x7f4a_7c15),
    ("dark_stone", "orvale:diamond", 80, 0x2c1b_3c6d),
    ("gold_ore", "orvale:emerald", 60, 0x6a09_e667),
];

/// Whether `block` is an ore (Breaking Power reaches only these).
pub fn is_ore(block: BlockId) -> bool {
    ORE_DROPS.iter().any(|(name, _)| named(block, name))
}

/// Whether `block` is worked by the Mining skill (see `MINING_BLOCKS`).
pub fn is_mining_block(block: BlockId) -> bool {
    MINING_BLOCKS.iter().any(|name| named(block, name))
}

/// The rare Mining bonus a broken block gives, or `None`. Ore Luck is a fraction that scales each row's chance
/// (0.2 means 20% more often). Chosen from `cell`, which for a break is the `salted` one: a lucky place is not lucky
/// every time.
pub fn mining_bonus_for_block(
    block: BlockId,
    cell: [i32; 3],
    ore_luck: f32,
) -> Option<&'static str> {
    MINING_BONUS.iter().find_map(|&(name, key, n, salt)| {
        let chance = (1.0 / n as f32) * (1.0 + ore_luck.max(0.0));
        (named(block, name) && roll(cell, salt) < chance).then_some(key)
    })
}

/// The one bonus a broken block gives, if any: the old bonuses (sap, glowstone dust) first, then the rare Mining
/// bonuses. Both the world drop and the Collections count read this, so they always agree.
pub fn bonus_drop(block: BlockId, cell: [i32; 3], ore_luck: f32) -> Option<&'static str> {
    bonus_for_block(block, cell).or_else(|| mining_bonus_for_block(block, cell, ore_luck))
}

/// Which skill's Fortune applies to a broken block's main drop: Mining for ores and stone, Foraging for logs,
/// Farming for wheat. `None` for everything else.
pub fn fortune_skill(block: BlockId) -> Option<crate::buttons::Skill> {
    use crate::buttons::Skill;
    if is_mining_block(block) {
        Some(Skill::Mining)
    } else if block == Block::Trunk as BlockId || is_log(block) {
        Some(Skill::Foraging)
    } else if crate::farming::crop_stage(block).is_some() {
        Some(Skill::Farming)
    } else {
        None
    }
}

/// Skill XP for breaking one Mining block: about 2,000 blocks (an hour of mining) to Lv 10.
pub const MINING_BREAK_XP: u64 = 5;
/// Skill XP for breaking one log: about 830 logs (an hour of felling) to Lv 10.
pub const FORAGING_BREAK_XP: u64 = 12;

/// The gathering skill a broken block trains: Mining for `MINING_BLOCKS`, Foraging for a log of any wood. `None` for
/// everything else; crops pay Farming XP through `garden_rules::xp_for`.
pub fn break_xp_skill(block: BlockId) -> Option<crate::buttons::Skill> {
    use crate::buttons::Skill;
    if is_mining_block(block) {
        Some(Skill::Mining)
    } else if block == Block::Trunk as BlockId || is_log(block) {
        Some(Skill::Foraging)
    } else {
        None
    }
}

/// How many drops a Fortune of `fortune` gives (Nate, 14 Dec): 100 is one drop, 200 is two, 150 is one drop always and
/// a second half the time. The roll comes from the cell, so the same break gives the same answer.
pub fn fortune_drops(fortune: f32, cell: [i32; 3]) -> u32 {
    let f = fortune.max(0.0) / 100.0;
    let sure = f.floor();
    sure as u32 + u32::from(roll(cell, 0x3c6e_f372) < f - sure)
}

/// How many copies past the first a Fortune of `fortune` (percent, 100 = one drop) gives a block's main drop.
/// Zero for a block no Fortune covers.
pub fn fortune_extra(block: BlockId, cell: [i32; 3], fortune: f32) -> u32 {
    if fortune_skill(block).is_none() {
        return 0;
    }
    fortune_drops(fortune, cell).saturating_sub(1)
}

/// The cell a break's random rolls read: the broken cell mixed with a number fresh to that break, so the same plant
/// rolls differently every time (Nate, 14 Dec 2026: drop rolls are fresh per break, like Sweep).
pub fn salted(cell: [i32; 3], nonce: u32) -> [i32; 3] {
    [
        cell[0].wrapping_add(nonce as i32),
        cell[1],
        cell[2].wrapping_add((nonce >> 16) as i32),
    ]
}

/// The wheat and seeds one set of a broken crop gives, by its growth stage (`crops::STAGE_DROPS`). `None` for any
/// block that is not a crop.
pub fn crop_drops(block: BlockId, cell: [i32; 3]) -> Option<(u8, u8)> {
    crate::farming::crop_of(block)
        .map(|(crop, stage)| crate::crops::harvest_crop(crop, stage, cell))
}

/// How many of a broken block's main drop to spawn when `count` sets were earned (skill perks and Farming Fortune). A
/// crop's wheat comes from its stage table and each set repeats it; every other block gives `count`.
pub fn main_drop_count(block: BlockId, cell: [i32; 3], count: u32) -> u32 {
    match crop_drops(block, cell) {
        Some((wheat, _)) => u32::from(wheat) * count.max(1),
        None => count,
    }
}

/// The seeds a broken crop gives on top of its wheat, at every stage, `sets` times over (Farming Fortune repeats the
/// set). Cherry bushes give their fruit. `None` for any other block.
pub fn seeds_for_block(
    block: BlockId,
    cell: [i32; 3],
    sets: u32,
) -> Option<(&'static str, BlockId)> {
    // A cherry bush with fruit: the cherries it carries, as a pick would give them.
    if let Some(stage) = crate::cherry_bush::stage_of(block) {
        let n = crate::cherry_bush::pick(stage, cell, 0);
        return (n > 0).then_some((crate::cherry_bush::CHERRY, n as BlockId));
    }
    let (_, seeds) = crop_drops(block, cell)?;
    let (crop, _) = crate::farming::crop_of(block)?;
    // A root crop's root is its seed: it comes as the main drop, never on top.
    if seeds == 0 {
        return None;
    }
    Some((crop.seeds(), seeds as BlockId * sets.max(1) as BlockId))
}

/// A leaf gives a sapling one time in this many (Nate, 14 Dec), whether it is broken by hand or falls with its tree.
pub const LEAF_SAPLING_ONE_IN: u32 = 10;

/// The sapling a broken leaf at `cell` gives, or `None`. Chosen from the cell, so the same leaf always answers the same.
pub fn leaf_sapling(cell: [i32; 3]) -> Option<&'static str> {
    leaf_sapling_of(None, cell)
}

/// `leaf_sapling` for a known leaf block: the sapling of the tree that wears it (`saplings::item_for_leaf`), else an oak's.
pub fn leaf_sapling_of(block: Option<BlockId>, cell: [i32; 3]) -> Option<&'static str> {
    let h = cell[0].wrapping_mul(73_856_093)
        ^ cell[1].wrapping_mul(19_349_663)
        ^ cell[2].wrapping_mul(83_492_791);
    (h as u32).is_multiple_of(LEAF_SAPLING_ONE_IN).then(|| {
        block
            .and_then(|b| crate::saplings::item_for_leaf(b, cell))
            .unwrap_or("oak_sapling")
    })
}

/// The material a broken block drops, or `None` for no drop. `cell` is the block's world cell: leaves drop a
/// sapling in one of ten cells, chosen from the cell so the same block always gives the same answer.
pub fn material_for_block(block: BlockId, cell: [i32; 3]) -> Option<&'static str> {
    if block == Block::Trunk as BlockId {
        return Some("orvale:oak_log");
    }
    if let Some((_, key)) = ORE_DROPS.iter().find(|(name, _)| named(block, name)) {
        return Some(key);
    }
    // A hanging fruit gives its fruit (a pick, `orchard`); the stalk it leaves gives nothing.
    if crate::orchard::is_stem(block) {
        return None;
    }
    if let Some(fruit) = crate::orchard::fruit_of(block) {
        return Some(fruit);
    }
    // A cherry bush gives a cherry (a young bush planted again); its fruit comes on top (`seeds_for_block`).
    if crate::cherry_bush::is_bush(block) {
        return Some(crate::cherry_bush::CHERRY);
    }
    // Ripe wheat gives the wheat item (its seeds come on top, `seeds_for_block`); a growing stage gives no wheat.
    // A crop names wheat; how many come (maybe none at an early stage) is `main_drop_count`'s roll.
    if let Some((crop, _)) = crate::farming::crop_of(block) {
        return Some(crop.item());
    }
    // A sapling, sprout or young, gives its sprout back.
    if let Some((k, _)) = crate::saplings::kind_of(block) {
        return Some(crate::saplings::item(k));
    }
    // Tilled dirt, dry or wet, drops the dirt it was turned from.
    if crate::farming::is_tilled(block) {
        return Some("dirt");
    }
    // A carrot cake with a slice gone breaks into nothing.
    if crate::cake::is_eaten(block) {
        return None;
    }
    // A potted plant gives its plant (the pot stays; `flower_pots::peel`).
    if let Some(p) = crate::flower_pots::plant_of(block) {
        return Some(p.plant);
    }
    let def = blocks::def(block)?;
    if def.material == Material::Leaf {
        return leaf_sapling_of(Some(block), cell);
    }
    // A busy container (a lit furnace, a chest with its lid up) drops the plain block.
    let name = match def.name {
        _ if crate::furnace_face::is_furnace(block) => "furnace",
        n if crate::models::chest_quarter(block).is_some() && n.starts_with("chest") => "chest",
        other => other,
    };
    // Any other block drops itself, if it is an item (air and water are not).
    item_block(name).map(|_| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wood_gives_logs_and_stone_gives_itself() {
        assert_eq!(
            material_for_block(Block::Trunk as BlockId, [1, 2, 3]),
            Some("orvale:oak_log")
        );
        assert_eq!(
            material_for_block(Block::Stone as BlockId, [1, 2, 3]),
            Some("stone")
        );
    }

    #[test]
    fn ripe_wheat_gives_one_to_three_seeds_and_nothing_else_does() {
        for x in 0..40 {
            let (key, n) =
                seeds_for_block(Block::Wheat as BlockId, [x, 4, 9], 1).expect("wheat gives seeds");
            assert_eq!(key, crate::farming::SEEDS);
            assert!((1..=2).contains(&n), "{n} seeds");
        }
        assert_eq!(seeds_for_block(Block::Path as BlockId, [1, 2, 3], 1), None);
    }

    #[test]
    fn every_stage_gives_seeds_and_fortune_repeats_the_set() {
        let cell = [3, 4, 5];
        for stage in 0..crate::crops::RIPE {
            let id = crate::farming::crop_id(stage).expect("stage block");
            let (wheat, seeds) = crop_drops(id, cell).unwrap();
            assert!(seeds >= 1, "stage {stage} gives seeds");
            assert_eq!(material_for_block(id, cell), Some("orvale:wheat"));
            let _ = wheat;
        }
        assert_eq!(
            material_for_block(Block::Wheat as BlockId, cell),
            Some("orvale:wheat")
        );
        // Fortune repeats the whole set: two sets give twice the seeds and twice the wheat.
        let ripe = Block::Wheat as BlockId;
        let (w, _) = crop_drops(ripe, cell).unwrap();
        assert_eq!(main_drop_count(ripe, cell, 2), 2 * u32::from(w));
        let one = seeds_for_block(ripe, cell, 1).unwrap().1;
        assert_eq!(seeds_for_block(ripe, cell, 2).unwrap().1, one * 2);
        // Barley: the same table, its own item and seeds, from every stage.
        use crate::crops::Crop;
        for stage in 0..=crate::crops::RIPE {
            let id = crate::farming::crop_block(Crop::Barley, stage).unwrap();
            assert_eq!(material_for_block(id, cell), Some("orvale:barley"));
            assert_eq!(
                seeds_for_block(id, cell, 1).unwrap().0,
                "orvale:barley_seeds"
            );
        }
    }

    #[test]
    fn a_path_drops_a_path_and_never_wheat() {
        assert_eq!(
            material_for_block(Block::Path as BlockId, [1, 2, 3]),
            Some("path")
        );
        assert_ne!(
            material_for_block(Block::Path as BlockId, [1, 2, 3]),
            material_for_block(Block::Wheat as BlockId, [1, 2, 3])
        );
    }

    /// Every block in the table, checked against its family: a wood block gives its log, a leaf gives a sapling or
    /// nothing, and every other block that can be put down drops itself. Air and water give nothing.
    #[test]
    fn every_block_drops_its_own_family_of_item() {
        use terrane_core::registry::Material;
        for id in 1..blocks::DEFS.len() as BlockId {
            let def = blocks::def(id).expect("the table has this id");
            let drop = material_for_block(id, [0, 5, 0]);
            if id == Block::Trunk as BlockId {
                assert_eq!(drop, Some("orvale:oak_log"), "{} gives its log", def.name);
            } else if let Some((_, key)) = ORE_DROPS.iter().find(|(n, _)| *n == def.name) {
                assert_eq!(drop, Some(*key), "{} gives its bars or coal", def.name);
            } else if crate::orchard::is_fruiting(id) {
                assert_eq!(drop, crate::orchard::fruit_of(id), "{}", def.name);
            } else if crate::orchard::is_stem(id) {
                assert_eq!(drop, None, "{}", def.name);
            } else if def.material == Material::Leaf {
                assert!(
                    drop.is_none_or(|d| d.ends_with("_sapling"))
                        || crate::orchard::fruit_of(id) == drop,
                    "{} gives a sapling or nothing, not {drop:?}",
                    def.name
                );
            } else if let Some((k, _)) = crate::saplings::kind_of(id) {
                assert_eq!(drop, Some(crate::saplings::item(k)));
            } else if crate::cherry_bush::is_bush(id) {
                assert_eq!(
                    drop,
                    Some(crate::cherry_bush::CHERRY),
                    "{} gives a cherry",
                    def.name
                );
            } else if let Some(stage) = crate::farming::crop_stage(id) {
                assert!(
                    drop.is_none()
                        || crate::crops::Crop::ALL
                            .iter()
                            .any(|c| Some(c.item()) == drop),
                    "{} gives its crop's item or nothing",
                    def.name
                );
                assert!(
                    stage < crate::crops::RIPE || drop.is_some(),
                    "ripe always gives wheat"
                );
            } else if crate::farming::is_tilled(id) {
                assert_eq!(
                    drop,
                    Some("dirt"),
                    "{} gives the dirt it was turned from",
                    def.name
                );
            } else if crate::furnace_face::is_furnace(id)
                || crate::models::chest_quarter(id).is_some()
            {
                let plain = if crate::furnace_face::is_furnace(id) {
                    "furnace"
                } else {
                    "chest"
                };
                assert_eq!(drop, Some(plain), "{} drops the plain block", def.name);
            } else if let Some(p) = crate::flower_pots::plant_of(id) {
                assert_eq!(drop, Some(p.plant), "{} gives its plant", def.name);
            } else if crate::cake::is_eaten(id) {
                assert_eq!(drop, None, "{} is eaten, so it gives nothing", def.name);
            } else if item_block(def.name).is_some() {
                assert_eq!(drop, Some(def.name), "{} drops itself", def.name);
            } else {
                assert_eq!(
                    drop, None,
                    "{} is not an item, so it gives nothing",
                    def.name
                );
            }
        }
    }

    /// The only blocks that may give nothing when broken are liquids and leaves (a sapling one time in ten). Every
    /// other block in the table, doors, beds, stairs, lanterns and wool included, drops an item.
    #[test]
    fn only_liquids_and_leaves_ever_give_nothing() {
        use terrane_core::registry::Material;
        for id in 1..blocks::DEFS.len() as BlockId {
            let def = blocks::def(id).expect("the table has this id");
            if def.material == Material::Water || def.material == Material::Leaf {
                continue;
            }
            // A carrot cake with a slice gone breaks into nothing.
            if crate::cake::is_eaten(id) {
                continue;
            }
            // A picked fruit's stalk holds nothing (`orchard`).
            if crate::orchard::is_stem(id) {
                continue;
            }
            // A crop still growing gives seeds, not a material (`seeds_for_block`).
            if crate::farming::crop_stage(id).is_some_and(|s| s < crate::crops::RIPE) {
                continue;
            }
            for x in 0..8 {
                assert!(
                    material_for_block(id, [x, 5, 0]).is_some(),
                    "{} (id {id}) gives nothing when broken",
                    def.name
                );
            }
        }
    }

    #[test]
    fn air_and_water_give_nothing() {
        assert_eq!(material_for_block(Block::Air as BlockId, [1, 2, 3]), None);
        assert_eq!(material_for_block(Block::Water as BlockId, [1, 2, 3]), None);
    }

    #[test]
    fn trunks_give_sap_and_glow_stone_gives_gem_dust_some_of_the_time() {
        let sap = (0..400)
            .filter(|&x| bonus_for_block(Block::Trunk as BlockId, [x, 5, 9]).is_some())
            .count();
        // About one in four: far from none and far from all.
        assert!(
            (60..140).contains(&sap),
            "sap came from {sap} of 400 trunks"
        );
        let glow = blocks::REGISTRY.id_of("glow_stone").unwrap();
        let dust = (0..400)
            .filter(|&x| bonus_for_block(glow, [x, 5, 9]) == Some("orvale:gem_dust"))
            .count();
        assert!(
            (80..200).contains(&dust),
            "gem dust came from {dust} of 400 stones"
        );
        assert_eq!(bonus_for_block(Block::Stone as BlockId, [1, 2, 3]), None);
    }

    #[test]
    fn ores_give_their_bars_or_coal_and_not_themselves() {
        let ore = |n: &str| blocks::REGISTRY.id_of(n).unwrap();
        assert_eq!(
            material_for_block(ore("coal_ore"), [1, 2, 3]),
            Some("orvale:coal")
        );
        assert_eq!(
            material_for_block(ore("iron_ore"), [1, 2, 3]),
            Some("orvale:iron_bars")
        );
        assert_eq!(
            material_for_block(ore("gold_ore"), [1, 2, 3]),
            Some("orvale:gold_bars")
        );
    }

    /// Counts the cells in a 2000-cell sample that give `key` as a Mining bonus, at the given Ore Luck.
    fn bonus_hits(block: BlockId, key: &str, ore_luck: f32) -> usize {
        (0..2000)
            .filter(|&x| mining_bonus_for_block(block, [x, 7, -x / 3], ore_luck) == Some(key))
            .count()
    }

    #[test]
    fn rare_mining_bonuses_are_rare_and_ore_luck_raises_them() {
        let gravel = blocks::REGISTRY.id_of("gravel").unwrap();
        // One in twelve of 2000 is about 167.
        let base = bonus_hits(gravel, "orvale:lapis_lazuli", 0.0);
        assert!((110..230).contains(&base), "lapis came from {base} of 2000");
        // Ore Luck of 1.0 doubles the chance.
        let lucky = bonus_hits(gravel, "orvale:lapis_lazuli", 1.0);
        assert!(lucky > base + 100, "luck gave {lucky}, base {base}");
        // A block with no bonus table gives none.
        let stone = Block::Stone as BlockId;
        assert_eq!(mining_bonus_for_block(stone, [1, 2, 3], 9.0), None);
    }

    #[test]
    fn stone_trains_mining_and_every_log_trains_foraging() {
        use crate::buttons::Skill;
        let id = |n: &str| blocks::REGISTRY.id_of(n).unwrap();
        assert_eq!(break_xp_skill(id("iron_ore")), Some(Skill::Mining));
        assert_eq!(break_xp_skill(Block::Stone as BlockId), Some(Skill::Mining));
        assert_eq!(
            break_xp_skill(Block::Trunk as BlockId),
            Some(Skill::Foraging)
        );
        for (base, x, z) in blocks::AXIS_LOGS.iter().filter(|l| l.0 != "stripped_trunk") {
            for name in [base, x, z] {
                if let Some(log) = blocks::REGISTRY.id_of(name) {
                    assert_eq!(break_xp_skill(log), Some(Skill::Foraging), "{name}");
                }
            }
        }
        assert_eq!(break_xp_skill(Block::Plank as BlockId), None);
    }

    #[test]
    fn foraging_fortune_covers_every_log_whichever_way_it_lies() {
        use crate::buttons::Skill;
        for (base, x, z) in blocks::AXIS_LOGS.iter().filter(|l| l.0 != "stripped_trunk") {
            for name in [base, x, z] {
                if let Some(log) = blocks::REGISTRY.id_of(name) {
                    assert_eq!(fortune_skill(log), Some(Skill::Foraging), "{name}");
                    assert_eq!(fortune_extra(log, [1, 2, 3], 200.0), 1, "{name}");
                }
            }
        }
    }

    #[test]
    fn fortune_100_is_one_drop_200_is_two_and_150_is_between() {
        let stone = Block::Stone as BlockId;
        let sum = |f: f32| -> u32 { (0..2000).map(|x| fortune_drops(f, [x, 3, 5])).sum() };
        assert_eq!(sum(100.0), 2000);
        assert_eq!(sum(200.0), 4000);
        assert!(
            (2900..3100).contains(&sum(150.0)),
            "150 gave {}",
            sum(150.0)
        );
        assert_eq!(fortune_extra(stone, [1, 2, 3], 200.0), 1);
        assert_eq!(fortune_extra(Block::Stone as BlockId, [1, 2, 3], 100.0), 0);
        assert_eq!(fortune_extra(Block::Plank as BlockId, [1, 2, 3], 500.0), 0);
    }

    #[test]
    fn leaves_are_deterministic_per_cell() {
        let a = material_for_block(Block::Leaf as BlockId, [10, 20, 30]);
        assert_eq!(a, material_for_block(Block::Leaf as BlockId, [10, 20, 30]));
    }

    /// One dark stone broken over and over (the Garden grows it back) gives a diamond at the table's rate.
    #[test]
    fn a_lucky_cell_is_not_lucky_on_every_break() {
        let dark = blocks::REGISTRY.id_of("dark_stone").unwrap();
        let lucky = (0..)
            .map(|x| [x, 5, 9])
            .find(|&c| bonus_drop(dark, c, 0.0) == Some("orvale:diamond"))
            .unwrap();
        let mut nonce = 1u32;
        let diamonds = (0..8000)
            .filter(|_| {
                nonce = nonce.rotate_left(7).wrapping_add(0x9E37_79B9);
                bonus_drop(dark, salted(lucky, nonce), 0.0) == Some("orvale:diamond")
            })
            .count();
        // One in 80, less the one in 8 that rolls redspark first: about 87 of 8000.
        assert!((40..160).contains(&diamonds), "{diamonds}");
    }

    #[test]
    fn a_leaf_gives_a_sapling_about_one_time_in_ten_and_never_twice() {
        let n = (0..40)
            .flat_map(|x| (0..20).flat_map(move |y| (0..25).map(move |z| [x, y + 40, z - 9])))
            .filter(|&c| leaf_sapling(c).is_some())
            .count();
        assert!((1700..2300).contains(&n), "{n} saplings in 20000 leaves");
        for x in 0..500 {
            assert_eq!(bonus_drop(Block::Leaf as BlockId, [x, 7, 2], 0.0), None);
        }
    }
}
