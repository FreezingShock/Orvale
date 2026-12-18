//! The Garden's designer-authored rules (Farming Hold, `docs/plans`, GARDEN_PLAN sections 2 and 4): which blocks come
//! back the moment they are broken, and what each crop is worth. Data only: nothing here reads the world, so the same
//! answer comes out whatever order chunks load in. There is no player toggle; designers add rows here, one at a time.
//!
//! Respawn rule: only blocks the Garden's layout owns come back, and only while the cell is still as generated. A cell
//! the player has edited (their own field, a placed fence) never respawns, so a field can always be cleared
//! (`terrane_core::dimension::break_block`, tested there). Crops are not respawn rows: a ripe crop is replanted at stage 0.

use crate::crops::{Crop, RIPE};
use terrane_core::{
    block::BlockId,
    dimension::{Respawn, RespawnTable},
    registry::Registry,
};

/// Blocks that come back at once when the Garden's layout breaks them: the ground and structure of the plots, and the
/// wild props of the Wildmeadow (GARDEN_PLAN section 3). Names not in the registry yet are skipped, so a block can be
/// listed before the thread that adds it merges.
pub const INSTANT_BLOCKS: &[&str] = &[
    // The mountain: rock and ores come back (Nate, 18 Dec). Which tiers unlock them is decided later.
    "stone",
    "granite",
    "andesite",
    "coal_ore",
    "iron_ore",
    "gold_ore",
    "lapis_ore",
    "redspark_ore",
    "diamond_ore",
    "emerald_ore",
    "snow",
    // Ground and structure.
    "garden_turf",
    "garden_soil",
    "rich_soil",
    "terrace_stone",
    "plank_bridge",
    "trellis",
    "hedge",
    "compost_heap",
    // Wild props to clear (they come back, so the meadow is never used up).
    "tall_weeds",
    "thornbush",
    "stump",
    "boulder_moss",
    "bramble_patch",
    "old_trellis",
    "sunflower_stalk",
];

/// The Garden's respawn table over `reg`: every listed block that exists is `Instant`, everything else `Never`.
pub fn respawn_table(reg: &Registry) -> RespawnTable {
    let mut t = RespawnTable::default();
    for name in INSTANT_BLOCKS {
        if let Some(id) = reg.id_of(name) {
            t.set(id, Respawn::Instant);
        }
    }
    t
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

/// The ids of the listed blocks that exist in `reg` (for tests and the layout builder).
pub fn instant_ids(reg: &Registry) -> Vec<BlockId> {
    INSTANT_BLOCKS.iter().filter_map(|n| reg.id_of(n)).collect()
}

/// Which soil a crop grows in. `Any` is tilled dirt or garden soil; `Rich` only grows on rich soil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soil {
    Any,
    Rich,
}

/// Which tool a ripe crop breaks well with. Every crop can be broken by hand; the tool only adds to the drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolRule {
    /// No tool bonus.
    Hand,
    /// A hoe adds one extra drop on a ripe crop.
    Hoe,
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
    /// Farming XP for breaking one ripe crop. An unripe break gives none.
    pub xp: u32,
    pub tool: ToolRule,
    /// Whether Farming Fortune repeats the drop set (`loot::fortune_drops`).
    pub fortune: bool,
    /// A broken crop is replanted at stage 0 for free (Grower rule); false would leave the cell empty.
    pub replant: bool,
}

/// The rules of each crop, in `Crop::ALL` order. Wheat and barley are the baseline; roots pay a little more XP and grow
/// faster on rich soil.
pub const CROP_RULES: [CropRules; 5] = [
    CropRules {
        crop: Crop::Wheat,
        growth: 1.0,
        rich_growth: 1.5,
        soil: Soil::Any,
        xp: 2,
        tool: ToolRule::Hoe,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Barley,
        growth: 1.0,
        rich_growth: 1.5,
        soil: Soil::Any,
        xp: 2,
        tool: ToolRule::Hoe,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Carrot,
        growth: 1.0,
        rich_growth: 1.75,
        soil: Soil::Any,
        xp: 3,
        tool: ToolRule::Hoe,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Potato,
        growth: 1.0,
        rich_growth: 1.75,
        soil: Soil::Any,
        xp: 3,
        tool: ToolRule::Hoe,
        fortune: true,
        replant: true,
    },
    CropRules {
        crop: Crop::Rice,
        growth: 1.0,
        rich_growth: 1.5,
        soil: Soil::Any,
        xp: 2,
        tool: ToolRule::Hoe,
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

/// Farming XP for breaking `crop` at `stage`: only a ripe crop pays.
pub fn xp_for(crop: Crop, stage: u8) -> u32 {
    if stage >= RIPE {
        rules(crop).xp
    } else {
        0
    }
}

/// Ticks one stage of `crop` needs, on rich soil or plain.
pub fn ticks_per_stage(crop: Crop, rich_soil: bool) -> u64 {
    let r = rules(crop);
    let speed = if rich_soil { r.rich_growth } else { r.growth };
    (crate::crops::TICKS_PER_STAGE as f32 / speed.max(0.01)).round() as u64
}

/// The extra drops a tool adds to a ripe crop: one for a hoe where the rule says so, else none.
pub fn tool_bonus(crop: Crop, stage: u8, holding_hoe: bool) -> u8 {
    u8::from(stage >= RIPE && holding_hoe && rules(crop).tool == ToolRule::Hoe)
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn only_ripe_crops_pay_xp_and_tool_bonus() {
        for c in Crop::ALL {
            assert_eq!(xp_for(c, RIPE - 1), 0);
            assert!(xp_for(c, RIPE) > 0);
            assert_eq!(tool_bonus(c, RIPE - 1, true), 0);
            assert_eq!(tool_bonus(c, RIPE, false), 0);
            assert_eq!(tool_bonus(c, RIPE, true), 1);
        }
    }

    #[test]
    fn rich_soil_is_faster_and_plain_is_the_base() {
        for c in Crop::ALL {
            assert_eq!(ticks_per_stage(c, false), crate::crops::TICKS_PER_STAGE);
            assert!(ticks_per_stage(c, true) < ticks_per_stage(c, false));
        }
    }

    #[test]
    fn crops_never_respawn_and_listed_names_are_unique() {
        let t = respawn_table(&REGISTRY);
        for c in Crop::ALL {
            for b in c.stage_blocks() {
                let id = REGISTRY.id_of(b).expect(b);
                assert_eq!(t.get(id), Respawn::Never, "{b}");
            }
        }
        let mut names = INSTANT_BLOCKS.to_vec();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), INSTANT_BLOCKS.len());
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
