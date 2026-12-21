//! The Garden's designer-authored rules (Farming Hold, `docs/plans`, GARDEN_PLAN sections 2 and 4): which blocks come
//! back the moment they are broken, and what each crop is worth. Data only: nothing here reads the world, so the same
//! answer comes out whatever order chunks load in. There is no player toggle; designers add rows here, one at a time.
//!
//! Respawn rule: every block the Garden's layout owns comes back, and only while the cell is still as generated. A cell
//! the player has edited (their own field, a placed fence) never respawns, so a field can always be cleared
//! (`terrane_core::dimension::break_block`, tested there). Crops are not respawn rows: a ripe crop is replanted at stage 0.

use crate::crops::{Crop, RIPE};
use terrane_core::{
    block::BlockId,
    dimension::{Respawn, RespawnTable},
    registry::Registry,
};

/// Whether breaking `block` where the Garden grows it back gives anything (Nate, 21 Dec 2026). Crops, cherry bushes,
/// fruit, Mining blocks, logs, leaves and whatever drops an item with a Collection do; all the rest (ferns, planks,
/// glass) only breaks and comes back: no drop, no lucky drop, no XP. A new block falls on the right side by itself.
/// Blocks the player placed do not grow back, so they drop as everywhere else.
pub fn gives_when_regrown(block: BlockId) -> bool {
    use crate::gameplay::{collection, loot};
    let leaf = crate::blocks::def(block)
        .is_some_and(|d| d.material == terrane_core::registry::Material::Leaf);
    crate::farming::crop_of(block).is_some()
        || crate::cherry_bush::is_bush(block)
        || crate::orchard::is_fruiting(block)
        || loot::break_xp_skill(block).is_some()
        || leaf
        || loot::material_for_block(block, [0; 3])
            .is_some_and(|key| collection::ladder_for(key).is_some())
}

/// The Garden's respawn table (Nate, 18 Dec: the whole map is breakable and replaces itself): every block comes back the
/// moment it is broken, while its cell is still as generated. Two kinds are left out because they have rules of their
/// own: a crop is replanted at stage 0, and a tree log leaves a sapling that regrows (`regrow_sapling`). A cell the player
/// placed or changed is an edit and never comes back, whatever the table says.
pub fn respawn_table(reg: &Registry) -> RespawnTable {
    let mut t = RespawnTable::with_fallback(Respawn::Instant);
    for id in 0..reg.len() as BlockId {
        if crate::farming::crop_of(id).is_some()
            || crate::cherry_bush::is_bush(id)
            || crate::orchard::is_fruiting(id)
            || crate::orchard::is_stem(id)
            || is_log(id)
        {
            t.set(id, Respawn::Never);
        }
    }
    t
}

/// A tree's wood (a log in any lying state), not its leaves.
fn is_log(id: BlockId) -> bool {
    let b = terrane_core::block::unvariant(id);
    terrane_core::block::is_tree(b) && !terrane_core::block::is_leaf(b)
}

/// The sapling a felled layout tree leaves (Nate, 18 Dec: trees leave a sapling that regrows after a while). `log` is the
/// block that was broken, `ground` the block under it; only the log standing on soil a sapling may stand on leaves one, so
/// the upper logs of a tree leave nothing. The sapling then grows by the normal sapling rules (`saplings::grow`).
pub fn regrow_sapling(log: BlockId, ground: BlockId) -> Option<BlockId> {
    let log = terrane_core::block::unvariant(log);
    let k = crate::saplings::KINDS
        .iter()
        .position(|sp| sp.wood_id() == log)?;
    crate::saplings::may_stand_on(k, ground)
        .then(|| crate::saplings::stage_id(k, crate::saplings::SPROUT))
}

/// Which soil a crop grows in. `Any` is tilled dirt or garden soil; `Rich` only grows on rich soil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soil {
    Any,
    Rich,
}

/// One crop's Garden properties. The numbers are starting guesses (Nathan tunes them); the rules are the point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropRules {
    pub crop: Crop,
    /// Growth speed on plain soil, 1.0 = the base `crops::TICKS_PER_STAGE`.
    pub growth: f32,
    /// Growth speed on rich soil (always at least `growth`).
    pub rich_growth: f32,
    pub soil: Soil,
    /// Whether Farming Fortune repeats the drop set (`loot::fortune_drops`).
    pub fortune: bool,
    /// A broken crop is replanted at stage 0 for free (Grower rule); false would leave the cell empty.
    pub replant: bool,
}

/// The rules of each crop, in `Crop::ALL` order. Wheat and barley are the baseline; roots pay a little more XP and grow
/// faster on rich soil.
pub const CROP_RULES: [CropRules; 7] = [
    CropRules {
        crop: Crop::Wheat,
        growth: 1.0,
        rich_growth: 1.5,
        soil: Soil::Any,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Barley,
        growth: 1.0,
        rich_growth: 1.5,
        soil: Soil::Any,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Carrot,
        growth: 1.0,
        rich_growth: 1.75,
        soil: Soil::Any,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Potato,
        growth: 1.0,
        rich_growth: 1.75,
        soil: Soil::Any,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Rice,
        growth: 1.0,
        rich_growth: 1.5,
        soil: Soil::Any,
        fortune: true,
        replant: true,
    },
    // Corn is tall and slow: it needs a little longer than the grains, and rich soil helps it most.
    CropRules {
        crop: Crop::Corn,
        growth: 0.8,
        rich_growth: 1.4,
        soil: Soil::Any,
        fortune: true,
        replant: true,
    },
    // Onions are quick and steady: a touch faster than the grains, and they like rich soil.
    CropRules {
        crop: Crop::Onion,
        growth: 1.1,
        rich_growth: 1.4,
        soil: Soil::Any,
        fortune: true,
        replant: true,
    },
];

/// The rules of `crop`.
pub fn rules(crop: Crop) -> &'static CropRules {
    &CROP_RULES[usize::from(crop.index())]
}

/// The Garden's dimension id (`thinway::dimension`).
pub const GARDEN_DIM: u32 = 1;

/// Whether a broken crop gives seeds in the dimension the player is in (`None` = the main world). The Garden gives
/// none (Nate, 18 Dec): its seed bin hands out seeds, so seeds are never a drop there.
pub fn drops_seeds(dim: Option<u32>) -> bool {
    dim != Some(GARDEN_DIM)
}

/// Whether a paddy crop at `cell` stands beside standing water: water in any of the four cells next to it, at the soil's
/// level or its own. Rice (and any later paddy crop) grows only then, on top of the usual hydration; the other crops
/// ignore it. `is_water` answers for one cell.
pub fn paddy_wet(cell: [i32; 3], mut is_water: impl FnMut([i32; 3]) -> bool) -> bool {
    let [x, y, z] = cell;
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .any(|(dx, dz)| is_water([x + dx, y - 1, z + dz]) || is_water([x + dx, y, z + dz]))
}

/// Whether `crop` needs standing water beside it (`paddy_wet`).
pub fn needs_paddy(crop: Crop) -> bool {
    crop == Crop::Rice
}

/// Farming XP for one rung of Nate's ladder. Doubled on 21 Dec 2026 so Lv 10 is about an hour of harvesting; the
/// 4 : 3 : 2 : 1 ratio is his.
pub const FARMING_XP_PER_RUNG: u32 = 2;

/// Farming XP for breaking a crop at `stage` (Nate, 18 Dec): ripe 4 rungs, the stage before 3, the one before that 2,
/// any younger stage 1. The same for every crop. A crop that has not grown at all (stage 0) pays nothing, so clicking a
/// replanted one again and again earns nothing.
pub fn xp_for(_crop: Crop, stage: u8) -> u32 {
    if stage == 0 {
        return 0;
    }
    ladder(RIPE.saturating_sub(stage.min(RIPE)))
}

/// Farming XP for breaking a cherry bush at `stage` (0 young to 3 ripe): the same ladder as the crops.
pub fn bush_xp(stage: u8) -> u32 {
    if stage == 0 {
        return 0;
    }
    ladder(crate::cherry_bush::RIPE.saturating_sub(stage.min(crate::cherry_bush::RIPE)))
}

/// The XP for a plant `below` stages short of ripe.
fn ladder(below: u8) -> u32 {
    FARMING_XP_PER_RUNG
        * match below {
            0 => 4,
            1 => 3,
            2 => 2,
            _ => 1,
        }
}

/// Whether the Garden replants `block` where it is broken: every crop stage and every cherry bush. Only these lose a
/// drop to the replant (`after_replant`).
pub fn replanted_on_break(block: BlockId) -> bool {
    crate::farming::crop_of(block).is_some() || crate::cherry_bush::is_bush(block)
}

/// What a break drops once the Garden has replanted the crop for the player: the replant takes one of the dropped
/// crop, so one drop becomes none and five become four (Nate, 18 Dec).
pub const fn after_replant(drop: u32, replanted: bool) -> u32 {
    drop.saturating_sub(replanted as u32)
}

static SHOWERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The app tells the rules whether the Garden's rain is falling (`Weather::realm_showers`).
pub fn set_showers(on: bool) {
    SHOWERS.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Rain speeds growth on rich soil: a stage takes this share of its usual ticks while it showers.
pub const SHOWER_TICK_SHARE: f32 = 0.6;

/// `ticks_per_stage` for rich soil, shortened while the Garden's rain falls.
pub fn ticks_per_stage_now(crop: Crop) -> u64 {
    let t = ticks_per_stage(crop, true);
    if SHOWERS.load(std::sync::atomic::Ordering::Relaxed) {
        ((t as f32 * SHOWER_TICK_SHARE).round() as u64).max(1)
    } else {
        t
    }
}

/// Ticks one stage of `crop` needs, on rich soil or plain.
pub fn ticks_per_stage(crop: Crop, rich_soil: bool) -> u64 {
    let r = rules(crop);
    let speed = if rich_soil { r.rich_growth } else { r.growth };
    (crate::crops::TICKS_PER_STAGE as f32 / speed.max(0.01)).round() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nate, 18 Dec: corn is a full citizen like the other crops: seeds sow it, it is replanted at stage 0, it counts in
    /// the collections and it goes in the Farming Sack.
    #[test]
    fn only_resources_give_anything_where_the_garden_grows_them_back() {
        let id = |n: &str| REGISTRY.id_of(n).unwrap_or_else(|| panic!("{n}"));
        for n in [
            "stone",
            "dark_stone",
            "gravel",
            "coal_ore",
            "dirt",
            "cactus",
            "poppy",
            "sunflower",
        ] {
            assert!(gives_when_regrown(id(n)), "{n} gives");
        }
        for n in ["fern", "tall_grass", "plank", "glass", "path"] {
            assert!(!gives_when_regrown(id(n)), "{n} gives nothing");
        }
        use terrane_core::block::Block;
        for b in [Block::Trunk, Block::Wheat, Block::AutumnLeaf] {
            assert!(gives_when_regrown(b as BlockId), "{b:?} gives");
        }
    }

    #[test]
    fn showers_shorten_a_stage() {
        let dry = ticks_per_stage_now(Crop::Corn);
        set_showers(true);
        let wet = ticks_per_stage_now(Crop::Corn);
        set_showers(false);
        assert!(wet < dry);
    }

    #[test]
    fn corn_is_wired_like_the_other_crops() {
        use crate::gameplay::{collection, sack};
        assert_eq!(Crop::of_seeds("orvale:corn_seeds"), Some(Crop::Corn));
        assert!(crate::farming::is_seed("orvale:corn_seeds"));
        let sprout = crate::farming::crop_block(Crop::Corn, 0).expect("corn sprout");
        assert_eq!(REGISTRY.id_of("corn_sprout"), Some(sprout));
        let ripe = crate::farming::crop_block(Crop::Corn, RIPE).expect("corn crop");
        assert_eq!(
            crate::farming::crop_at_stage(ripe, 0),
            Some(sprout),
            "replants at stage 0"
        );
        assert_eq!(
            respawn_table(&REGISTRY).get(ripe),
            Respawn::Never,
            "a crop is replanted, not restored"
        );
        assert_eq!(Crop::Corn.item(), "orvale:corn");
        assert_eq!(sack::kind_of("orvale:corn"), Some(sack::SackKind::Farming));
        assert!(collection::SKILL_ITEMS
            .iter()
            .any(|i| i.key == "orvale:corn" && i.skill == "farming"));
        assert_eq!(
            collection::tiers_for("orvale:corn"),
            collection::tiers_for("orvale:wheat")
        );
        assert_eq!(collection::hearth_xp_for("orvale:corn"), 4);
        let mut c = collection::Collections::default();
        let first = c.record(
            "orvale:corn",
            *collection::tiers_for("orvale:corn").first().unwrap(),
        );
        assert_eq!(first.len(), 1, "the first tier is claimed");
    }

    /// Onions are wired like corn: seeds sow them, replant at stage 0, collection, Uncommon, Farming Sack.
    #[test]
    fn onion_is_wired_like_the_other_crops() {
        use crate::gameplay::{collection, rarity, sack};
        assert_eq!(Crop::of_seeds("orvale:onion_seeds"), Some(Crop::Onion));
        let sprout = crate::farming::crop_block(Crop::Onion, 0).expect("onion sprout");
        let ripe = crate::farming::crop_block(Crop::Onion, RIPE).expect("onion crop");
        assert_eq!(crate::farming::crop_at_stage(ripe, 0), Some(sprout));
        assert_eq!(Crop::Onion.item(), "orvale:onion");
        assert_eq!(sack::kind_of("orvale:onion"), Some(sack::SackKind::Farming));
        assert!(collection::SKILL_ITEMS
            .iter()
            .any(|i| i.key == "orvale:onion"));
        assert_eq!(
            rarity::MATERIAL_RARITY
                .iter()
                .find(|(k, _)| *k == "orvale:onion")
                .map(|e| e.1),
            Some(rarity::Rarity::Uncommon)
        );
    }

    #[test]
    fn cherry_bushes_pay_xp_by_stage_and_are_replanted() {
        let xp: Vec<u32> = (0..=crate::cherry_bush::RIPE).map(bush_xp).collect();
        assert_eq!(xp, [0, 4, 6, 8]);
        for s in 0..=crate::cherry_bush::RIPE {
            let id = crate::cherry_bush::stage_id(s);
            assert!(replanted_on_break(id));
            assert_eq!(respawn_table(&REGISTRY).get(id), Respawn::Never);
        }
        assert!(!replanted_on_break(REGISTRY.id_of("stone").unwrap()));
    }

    #[test]
    fn a_replant_takes_one_drop() {
        assert_eq!(after_replant(1, true), 0);
        assert_eq!(after_replant(5, true), 4);
        assert_eq!(after_replant(0, true), 0);
        assert_eq!(after_replant(5, false), 5);
    }
    use crate::blocks::REGISTRY;
    use terrane_core::{
        block::AIR,
        bounds::Limit,
        dimension::{break_block, DimensionSpec},
        plan::WorldPlan,
    };

    #[test]
    fn a_felled_base_log_leaves_its_kinds_sapling_and_upper_logs_leave_none() {
        let oak = terrane_core::tree::Species::Oak.wood_id();
        let grass = REGISTRY.id_of("grass").unwrap();
        let stone = REGISTRY.id_of("stone").unwrap();
        let s = regrow_sapling(oak, grass).expect("sapling");
        assert_eq!(
            crate::saplings::kind_of(s).map(|k| k.1),
            Some(crate::saplings::SPROUT)
        );
        assert!(regrow_sapling(oak, oak).is_none());
        assert!(regrow_sapling(oak, stone).is_none());
        assert!(regrow_sapling(grass, grass).is_none());
    }

    #[test]
    fn rules_follow_crop_all_order() {
        for (i, c) in Crop::ALL.into_iter().enumerate() {
            assert_eq!(CROP_RULES[i].crop, c);
            let r = rules(c);
            assert!(r.rich_growth >= r.growth && r.growth > 0.0);
            assert!(r.replant);
        }
    }

    #[test]
    fn the_garden_drops_no_seeds_and_the_main_world_does() {
        assert!(drops_seeds(None) && drops_seeds(Some(2)));
        assert!(!drops_seeds(Some(GARDEN_DIM)));
    }

    #[test]
    fn paddy_needs_water_beside_it_and_only_rice_asks() {
        let c = [5, 10, 5];
        assert!(!paddy_wet(c, |_| false));
        assert!(paddy_wet(c, |p| p == [6, 9, 5]));
        assert!(paddy_wet(c, |p| p == [5, 10, 4]));
        // Diagonal or two away is not beside it.
        assert!(!paddy_wet(c, |p| p == [6, 9, 6] || p == [7, 9, 5]));
        assert!(needs_paddy(Crop::Rice));
        assert!(Crop::ALL.into_iter().filter(|&c| needs_paddy(c)).count() == 1);
    }

    #[test]
    fn xp_follows_the_stage() {
        for c in Crop::ALL {
            let xp: Vec<u32> = (0..=RIPE).map(|s| xp_for(c, s)).collect();
            assert_eq!(xp, [0, 2, 2, 2, 2, 4, 6, 8]);
        }
    }

    #[test]
    fn rich_soil_is_faster_and_plain_is_the_base() {
        for c in Crop::ALL {
            let base = (crate::crops::TICKS_PER_STAGE as f32 / rules(c).growth).round() as u64;
            assert_eq!(ticks_per_stage(c, false), base);
            assert!(ticks_per_stage(c, true) < ticks_per_stage(c, false));
        }
    }

    #[test]
    fn crops_use_the_replant_rule_not_a_respawn_row() {
        let t = respawn_table(&REGISTRY);
        for c in Crop::ALL {
            for b in c.stage_blocks() {
                let id = REGISTRY.id_of(b).expect(b);
                assert_eq!(t.get(id), Respawn::Never, "{b}");
            }
        }
        let stone = REGISTRY.id_of("stone").unwrap();
        assert_eq!(t.get(stone), Respawn::Instant);
    }

    #[test]
    fn instant_blocks_come_back_unless_the_player_edited_the_cell() {
        let spec = DimensionSpec {
            id: 9,
            seed: 7,
            budget: 64 << 20,
            limit: Some(Limit::square(32)),
            save_dir: String::new(),
        };
        let mut w = spec
            .open(std::sync::Arc::new(WorldPlan::new(7)), None)
            .unwrap();
        let y = (0..200)
            .rev()
            .find(|&y| w.get_block(0, y, 0) != AIR)
            .unwrap();
        let ground = w.get_block(0, y, 0);
        let mut t2 = RespawnTable::default();
        t2.set(ground, Respawn::Instant);
        // Generated cell: breaks, comes back, records no edit.
        assert!(break_block(&mut w, &t2, 0, y, 0, AIR));
        assert_eq!(w.get_block(0, y, 0), ground);
        assert!(!w.is_edited(0, y, 0));
        // Player places it: now edited, so a break clears it for good.
        w.set_block(0, y, 0, ground);
        assert!(w.is_edited(0, y, 0));
        assert!(!break_block(&mut w, &t2, 0, y, 0, AIR));
        assert_eq!(w.get_block(0, y, 0), AIR);
    }
}
