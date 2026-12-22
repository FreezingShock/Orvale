//! Farming (the plan is `docs/plans/farming.md`): tilled dirt, whether it is wet, the buckets that carry water, and
//! the seeds and fertilizer that make a crop. The growth rules are in `crops`; this file names the blocks and items.
//!
//! Tilled dirt is a full cell with its top shaved to 15 sixteenths, so the mesher draws it as a cut block
//! (`terrane_core::block::mark_shaved_block`). It has two ids, dry and wet, so the look says which it is. Water within
//! `HYDRATION_RADIUS` blocks, in the same layer or one below, keeps it wet. The world thread re-checks it whenever water
//! or the tilled block changes near it (`terrane_app::worker`).
use crate::blocks;
use crate::crops::Crop;
use crate::gameplay::inventory::Stack;
use crate::gameplay::item::Layer;
use std::sync::OnceLock;
use terrane_core::block::is_water;
use terrane_core::block::BlockId;
use terrane_core::registry::Tool;

/// The dry tilled block. Its top is shaved to `SHAVED_TOP` sixteenths.
pub const TILLED: &str = "tilled_dirt";
/// The same cut block with water in reach: a darker colour, the same shape.
pub const WET_TILLED: &str = "wet_tilled_dirt";
/// The top of tilled dirt, in sixteenths of a block.
pub const SHAVED_TOP: u8 = 15;
/// Water within this many blocks, horizontally, keeps tilled dirt wet.
pub const HYDRATION_RADIUS: i32 = 4;
/// The empty bucket (one ingot-free bar of iron, see the recipe in `gameplay::data`).
pub const BUCKET: &str = "orvale:bucket";
/// A bucket of water. Right-click water with a bucket to fill it; right-click a block to pour it out.
pub const WATER_BUCKET: &str = "orvale:water_bucket";
/// Wheat seeds. Right-click tilled dirt to sow one: a sprout stands in the cell above.
pub const SEEDS: &str = "orvale:wheat_seeds";
/// Barley seeds: sown the same way, they grow barley.
pub const BARLEY_SEEDS: &str = "orvale:barley_seeds";
/// Fertilizer. Right-click tilled dirt with a crop in it to move the crop on by 1 to 3 stages.
pub const FERTILIZER: &str = "orvale:fertilizer";

/// Bone meal. Like fertilizer on a crop; on grass it coaxes a small patch of wild flowers (`bloom`).
pub const BONE_MEAL: &str = "orvale:bone_meal";

static IDS: OnceLock<(BlockId, BlockId)> = OnceLock::new();
static CROPS: OnceLock<Vec<(BlockId, Crop, u8)>> = OnceLock::new();

/// The block id of a wheat crop at `stage` (see `crops::stage_block`), or `None` past the last stage.
pub fn crop_id(stage: u8) -> Option<BlockId> {
    crop_block(Crop::Wheat, stage)
}

/// The block id of `crop` at `stage`, or `None` past the last stage.
pub fn crop_block(crop: Crop, stage: u8) -> Option<BlockId> {
    blocks::REGISTRY.id_of(crate::crops::block_of(crop, stage)?)
}

fn crop_table() -> &'static [(BlockId, Crop, u8)] {
    CROPS.get_or_init(|| {
        Crop::ALL
            .into_iter()
            .flat_map(|c| {
                (0..=crate::crops::RIPE).filter_map(move |s| Some((crop_block(c, s)?, c, s)))
            })
            .collect()
    })
}

/// The crop a Grower sows in a gap, from the crops on its four sides (east, west, south, north). Rows can alternate crops
/// (intercropping), so the gap takes its own row's crop: the pair of neighbours along one axis that agree. Only when no
/// axis agrees does the first neighbour decide, and with fewer than two crops beside it nothing is sown.
pub fn resow_crop(sides: [Option<Crop>; 4]) -> Option<Crop> {
    let [e, w, s, n] = sides;
    if sides.iter().flatten().count() < 2 {
        return None;
    }
    for (a, b) in [(e, w), (s, n)] {
        if let (Some(a), Some(b)) = (a, b) {
            if a == b {
                return Some(a);
            }
        }
    }
    sides.iter().flatten().next().copied()
}

/// The crop and stage a crop block stands for. `None` for any other block.
pub fn crop_of(id: BlockId) -> Option<(Crop, u8)> {
    crop_table()
        .iter()
        .find(|(b, _, _)| *b == id)
        .map(|&(_, c, s)| (c, s))
}

/// The stage a crop block stands for, whichever crop it is. `None` for any other block.
pub fn crop_stage(id: BlockId) -> Option<u8> {
    crop_of(id).map(|(_, s)| s)
}

/// The same crop as the block `id`, at `stage`: what a growing or fertilized crop becomes.
pub fn crop_at_stage(id: BlockId, stage: u8) -> Option<BlockId> {
    crop_block(crop_of(id)?.0, stage)
}

/// The ids of the dry and the wet tilled block, `(dry, wet)`.
pub fn ids() -> (BlockId, BlockId) {
    *IDS.get_or_init(|| {
        let id = |name: &str| {
            blocks::REGISTRY
                .id_of(name)
                .expect("tilled block is in the table")
        };
        (id(TILLED), id(WET_TILLED))
    })
}

/// Marks the two tilled blocks for the engine: a cut block topped at `SHAVED_TOP`. Called once at start, with the
/// other model and cut blocks (`models::register`).
///
/// Each one is its own base. The mesher draws a cut block with its base block's art (`look_of`), so a base of dirt
/// would give wet and dry tilled dirt the same look. Naming the block itself keeps its own art.
pub fn register() {
    let (dry, wet) = ids();
    terrane_core::block::mark_shaved_block(dry, dry, SHAVED_TOP);
    terrane_core::block::mark_shaved_block(wet, wet, SHAVED_TOP);
    terrane_core::block::mark_shaved_block(damp_id(), damp_id(), SHAVED_TOP);
}

/// Whether a block id is tilled dirt, dry or wet.
pub fn is_tilled(id: BlockId) -> bool {
    let (dry, wet) = ids();
    id == dry || id == wet || id == damp_id()
}

/// Tilled dirt that stays wet by itself.
pub const DAMP_TILLED: &str = "damp_tilled_dirt";

pub fn damp_id() -> BlockId {
    static ID: OnceLock<BlockId> = OnceLock::new();
    *ID.get_or_init(|| {
        blocks::REGISTRY
            .id_of(DAMP_TILLED)
            .expect("damp block is in the table")
    })
}

/// The tilled block for a cell: wet or dry.
pub fn tilled_for(wet: bool) -> BlockId {
    let (dry, wet_id) = ids();
    if wet {
        wet_id
    } else {
        dry
    }
}

/// Whether a block can be tilled: dirt and the grounds that are dirt under their turf. Forest floor and coarse dirt
/// are worldgen covers that replace grass in patches, so they till like the grass they stand in for.
pub fn tillable(name: &str) -> bool {
    matches!(
        name,
        "dirt"
            | "coarse_dirt"
            | "forest_floor"
            | "grass"
            | "forest_grass"
            | "forest_light"
            | "pine_grass"
            | "pine_light"
            | "worn_grass"
    )
}

/// Whether tilled dirt at `cell` has water in reach. `water_at` reads the world. Water counts in the same layer as the
/// tilled dirt or one below it, within `HYDRATION_RADIUS` blocks on each horizontal axis.
pub fn hydrated(cell: [i32; 3], mut water_at: impl FnMut([i32; 3]) -> bool) -> bool {
    let [x, y, z] = cell;
    let r = HYDRATION_RADIUS;
    for dy in [-1, 0] {
        for dz in -r..=r {
            for dx in -r..=r {
                if water_at([x + dx, y + dy, z + dz]) {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether a block id is water (the source or a flowing level). Used by the hydration check.
pub fn water(id: BlockId) -> bool {
    is_water(id)
}

/// Whether tilled dirt at `cell` is kept wet, reading block ids from `block_at`: water or the Garden's irrigation
/// channel (always full, never drains) in the same layer or one below, as `hydrated` does, or a sprinkler
/// (`garden_blocks`, 18 Dec 2026) in the same layer or one above, since it stands on the ground beside the field.
/// All three reach `HYDRATION_RADIUS` blocks on each horizontal axis.
pub fn hydrated_by(cell: [i32; 3], mut block_at: impl FnMut([i32; 3]) -> BlockId) -> bool {
    use std::sync::OnceLock;
    static FIXTURES: OnceLock<BlockId> = OnceLock::new();
    let sprinkler = *FIXTURES.get_or_init(|| {
        crate::blocks::REGISTRY
            .id_of("sprinkler")
            .expect("sprinkler")
    });
    let [x, y, z] = cell;
    let r = HYDRATION_RADIUS;
    for dy in [-1, 0, 1] {
        for dz in -r..=r {
            for dx in -r..=r {
                let id = block_at([x + dx, y + dy, z + dz]);
                let wet = if dy == 1 {
                    id == sprinkler
                } else {
                    is_water(id) || crate::irrigation::is_channel(id) || id == sprinkler && dy == 0
                };
                if wet {
                    return true;
                }
            }
        }
    }
    false
}

/// One draw in `0..1` for a use of tilled dirt at `cell`: `roll` tells one step or landing from the next. Used by
/// trampling; the wetness and drying rolls use `crops::unit` directly.
pub fn crop_draw(cell: [i32; 3], roll: u64) -> f32 {
    crate::crops::unit(cell[0], cell[1], cell[2], roll, 0x7A)
}

/// Whether a held item key sows a seed on tilled dirt.
pub fn is_seed(key: &str) -> bool {
    Crop::of_seeds(key).is_some()
}

/// Whether a held item key is fertilizer.
pub fn is_fertilizer(key: &str) -> bool {
    key == FERTILIZER
}

/// Whether a held item key is bone meal.
pub fn is_bone_meal(key: &str) -> bool {
    key == BONE_MEAL
}

/// Flowers bone meal can raise: the older four, then the twelve of `blocks::FLOWER_DEFS`.
pub fn bloom_flowers() -> impl Iterator<Item = &'static str> {
    ["flower_yellow", "flower_blue", "poppy"]
        .into_iter()
        .chain(blocks::FLOWER_DEFS.iter().map(|d| d.name))
}

/// Whether a ground block is turf that wild flowers grow from (bone meal's flower patch).
pub fn blooms_on(name: &str) -> bool {
    matches!(
        name,
        "grass" | "forest_grass" | "forest_light" | "pine_grass" | "pine_light" | "worn_grass"
    )
}

/// How many flowers one bone meal tries to raise on grass, and how far from the aimed block (in each direction).
pub const BLOOM_TRIES: usize = 6;
pub const BLOOM_REACH: i32 = 2;

/// Where bone meal used at `centre` tries to raise flowers, and which: `BLOOM_TRIES` offsets `(dx, dz)` within
/// `BLOOM_REACH` of the centre, each with a flower name. A patch leans to one flower (each try is that one three times
/// in four), so it reads as a clump. Depends on the centre, the tick and the nonce alone.
pub fn bloom(centre: [i32; 3], tick: u64, nonce: u64) -> Vec<([i32; 2], &'static str)> {
    let names: Vec<&'static str> = bloom_flowers().collect();
    let [x, y, z] = centre;
    let t = tick ^ nonce.rotate_left(17);
    let lead = crate::crops::hash(x, y, z, t, 0xB0) as usize % names.len();
    let span = (BLOOM_REACH * 2 + 1) as u64;
    (0..BLOOM_TRIES as u64)
        .map(|i| {
            let h = crate::crops::hash(x, y, z, t, 0xB1 + i);
            let dx = (h % span) as i32 - BLOOM_REACH;
            let dz = ((h >> 8) % span) as i32 - BLOOM_REACH;
            let pick = if (h >> 16).is_multiple_of(4) {
                (h >> 24) as usize % names.len()
            } else {
                lead
            };
            ([dx, dz], names[pick])
        })
        .collect()
}

/// The one place that says which held tools till: a hoe of any tier (`Tool::Hoe`, the forge's hoes, PR #609).
pub fn is_till_tool(stack: &Stack) -> bool {
    matches!(
        stack,
        Stack::Gear(gear) if matches!(
            gear.def().map(|d| d.layer),
            Some(Layer::Break(Tool::Hoe))
        )
    )
}

/// The farm lab (`TERRANE_FARM_LAB`): wet and dry tilled rows side by side, beside a water channel, so the two looks
/// can be captured without aiming. It is built into a world that never saves, on a platform of its own.
pub const LAB_BASE: [i32; 3] = [1536, 180, 1024];

/// The blocks of the farm lab, by world cell. A stone platform, a water channel of six cells, and tilled rows on the
/// top layer: wet on the rows beside the channel, dry on the rows six blocks away (outside the four-block reach).
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| blocks::REGISTRY.id_of(n).expect(n);
    let (stone, water) = (id("stone"), terrane_core::block::Block::Water as BlockId);
    let (dry, wet) = ids();
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -7..=14 {
        for z in -7..=7 {
            out.push((at(x, -1, z), stone));
        }
    }
    for x in -6..=-1 {
        out.push((at(x, 0, 0), water));
        for z in [-1, 1] {
            out.push((at(x, 0, z), wet));
        }
        for z in [-6, 6] {
            out.push((at(x, 0, z), dry));
        }
    }
    // A water source beside the dry rows: a pool one cell in from the dry row at z = -6, in reach of all six of its tiles.
    // Wetness spreads from it when the player first comes near the lab (see `terrane_app::worker`).
    out.push((at(-3, 0, -5), water));
    // The stage row: one crop per growth stage, 0 (sprout) to ripe, in a wet row at z = 3. Stage `s` stands at
    // x = -6 + s, so the seven growing stages and the ripe wheat read left to right.
    // The barley stage row the same way, two rows further on at z = 5.
    // The root crops' stage rows (17 Dec): carrots at z = -3 (between the channel and the bales), potatoes at z = 7.
    for (crop, z) in [
        (Crop::Wheat, 3),
        (Crop::Barley, 5),
        (Crop::Carrot, -3),
        (Crop::Potato, 7),
        (Crop::Rice, 9),
        (Crop::Corn, 11),
        (Crop::Onion, 13),
    ] {
        for stage in 0..=crate::crops::RIPE {
            let x = -6 + i32::from(stage);
            out.push((at(x, 0, z), wet));
            if let Some(id) = crop_block(crop, stage) {
                out.push((at(x, 1, z), id));
            }
        }
    }
    // A cherry bush field (18 Dec): turf on stone south of the rows, bushes three apart in rows, every stage, the way the
    // Garden's cherry plots stand (`garden_layout::fields`).
    let turf = id("grass");
    for x in -7..=10 {
        for z in 13..=25 {
            out.push((at(x, -1, z), stone));
            out.push((at(x, 0, z), turf));
        }
    }
    for (i, x) in (-6..=9).step_by(3).enumerate() {
        for (j, z) in (14..=24).step_by(3).enumerate() {
            let stage = [3, 3, 2, 3, 1, 3, 0, 2, 3, 3, 2, 1][(i * 4 + j) % 12];
            out.push((at(x, 1, z), crate::cherry_bush::stage_id(stage)));
        }
    }
    // Two ripe fields east of the rows, six by six each, so a capture shows whether neighbours close into one stand:
    // wheat at z -7 to -2, barley at z 2 to 7, a path of bare tilled dirt between them.
    for (crop, z0) in [(Crop::Wheat, -7), (Crop::Barley, 2)] {
        let ripe = crop_block(crop, crate::crops::RIPE).expect("ripe block");
        for x in 8..=13 {
            for z in z0..z0 + 6 {
                out.push((at(x, 0, z), wet));
                out.push((at(x, 1, z), ripe));
            }
        }
    }
    for x in 8..=13 {
        for z in -1..=1 {
            out.push((at(x, 0, z), dry));
        }
    }
    // Bales beside the fields: one of each standing, one of each lying along x and along z, and a short stack.
    let bale = |crop: Crop| {
        blocks::REGISTRY
            .id_of(crop.bale().expect("a cereal"))
            .expect("bale block")
    };
    let lying = |crop: Crop, axis: terrane_core::block::Axis| {
        terrane_core::block::axis_variant(bale(crop), axis).unwrap_or(bale(crop))
    };
    use terrane_core::block::Axis;
    for (crop, z) in [(Crop::Wheat, -4), (Crop::Barley, -2)] {
        out.push((at(1, 0, z), bale(crop)));
        out.push((at(3, 0, z), lying(crop, Axis::X)));
        out.push((at(5, 0, z), lying(crop, Axis::Z)));
    }
    out.push((at(1, 1, -4), bale(Crop::Wheat)));
    out.push((at(2, 0, -4), bale(Crop::Barley)));
    // A big ripe wheat field east of the rest, 20 by 20 (400 plants), for highlight and plant-cost benches (18 Dec).
    for x in BIG_FIELD_X0..BIG_FIELD_X0 + 20 {
        for z in -10..10 {
            out.push((at(x, -1, z), stone));
            out.push((at(x, 0, z), wet));
            out.push((
                at(x, 1, z),
                crop_block(Crop::Wheat, crate::crops::RIPE).expect("ripe wheat"),
            ));
        }
    }
    out
}

/// The west edge of the big wheat field, in blocks east of `LAB_BASE`.
const BIG_FIELD_X0: i32 = 17;

/// The lab's water source (its cell) as the wetness spreads from it.
pub fn lab_water() -> [i32; 3] {
    let [bx, by, bz] = LAB_BASE;
    [bx - 3, by, bz - 5]
}

/// The views of the farm lab for captures: name, eye (world position), yaw and pitch, as `capture` wants them.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("farm_lab_rows", [6.5, 3.5, -3.0], [-3.5, 0.0, 0.0]),
        look("farm_lab_channel", [0.5, 1.8, -0.5], [-3.5, 0.0, 0.0]),
        // The stage row at z = 3, seen from its front edge so all eight crops fit the frame.
        look("farm_lab_stages", [-2.0, 3.2, -4.5], [-2.0, 1.0, 3.0]),
        // Close views of the stage row, four crops each: stages 0 to 3, then 4 to 7 (ripe).
        look("farm_lab_stages_a", [-4.5, 2.3, 0.6], [-4.5, 1.1, 3.0]),
        look("farm_lab_stages_b", [-0.5, 2.3, 0.6], [-0.5, 1.1, 3.0]),
        // Both dry rows and the water pool from above, for every farming capture: 12 blocks up, looking down at the rows.
        look("farm_lab_wet_rows", [-3.5, 12.0, -3.0], [-3.5, 0.0, 0.0]),
        // Both stage rows, wheat (z = 3) in front of barley (z = 5), from low and close.
        look("farm_lab_both_stages", [-2.0, 2.6, -0.5], [-2.0, 1.2, 4.0]),
        look("farm_lab_barley_stages", [-2.5, 2.2, 2.0], [-2.5, 1.2, 5.5]),
        // The two ripe fields: from the path between them, from above, and low at eye height across the wheat.
        look("farm_lab_fields", [6.0, 3.2, 0.5], [11.0, 1.0, 0.5]),
        look("farm_lab_fields_high", [4.0, 9.0, 0.5], [11.0, 0.5, 0.5]),
        look("farm_lab_wheat_field", [6.0, 2.0, -4.5], [14.0, 1.4, -4.5]),
        // The big 20 x 20 wheat field: from its west edge at a stroll's height, and from above it.
        look("farm_lab_big_field", [14.5, 4.0, -0.5], [27.0, 1.0, -0.5]),
        look(
            "farm_lab_big_field_high",
            [13.0, 14.0, -0.5],
            [27.0, 0.0, -0.5],
        ),
        look(
            "farm_lab_big_field_close",
            [15.5, 2.4, -0.5],
            [19.0, 1.4, -0.5],
        ),
        // Ripe wheat at arm's length, for judging the ripe tell (`crop_fx::ripe_glint`) and the cut-crop burst.
        look("farm_lab_ripe_close", [15.5, 1.9, -0.5], [18.5, 1.1, -0.5]),
        look("farm_lab_barley_field", [6.0, 2.0, 4.5], [14.0, 1.4, 4.5]),
        look("farm_lab_barley_close", [7.0, 2.0, 1.2], [9.5, 1.5, 3.0]),
        // The root crops' stage rows, low and close: carrots from the channel side, potatoes from beyond the floor.
        look(
            "farm_lab_carrot_stages",
            [-2.0, 2.8, 1.4],
            [-2.0, 0.6, -3.0],
        ),
        look(
            "farm_lab_potato_stages",
            [-2.0, 3.4, 12.6],
            [-2.0, 0.6, 7.0],
        ),
        // The rice stage row, from beyond the floor like the potatoes.
        look("farm_lab_rice_stages", [-2.0, 2.0, 12.4], [-2.0, 0.9, 9.0]),
        look("farm_lab_rice_ripe", [1.6, 1.5, 11.0], [1.0, 1.0, 9.0]),
        look("farm_lab_corn_stages", [-2.0, 2.4, 14.4], [-2.0, 1.0, 11.0]),
        look("farm_lab_cherry_field", [-8.0, 3.0, 12.0], [0.0, 1.0, 19.0]),
        look("farm_lab_cherry_close", [-3.0, 2.0, 14.5], [0.0, 1.0, 17.0]),
        look(
            "farm_lab_onion_stages",
            [-2.0, 2.0, 16.4],
            [-2.0, 0.6, 13.0],
        ),
        look("farm_lab_onion_ripe", [1.6, 1.2, 15.0], [1.0, 0.6, 13.0]),
        look("farm_lab_corn_ripe", [1.6, 1.8, 13.0], [1.0, 1.2, 11.0]),
        // The bales from the front.
        look("farm_lab_bales", [3.0, 2.6, -7.5], [3.0, 0.5, -3.0]),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_gap_takes_its_own_rows_crop() {
        use Crop::*;
        // Rows run east-west: wheat along the row, carrots in the rows north and south.
        assert_eq!(
            resow_crop([Some(Wheat), Some(Wheat), Some(Carrot), Some(Carrot)]),
            Some(Wheat)
        );
        // A row end: one row neighbour only, and a different crop in the next row over: the first neighbour decides.
        assert_eq!(
            resow_crop([Some(Wheat), None, Some(Carrot), None]),
            Some(Wheat)
        );
        // Rows running north-south.
        assert_eq!(
            resow_crop([Some(Potato), Some(Barley), Some(Barley), Some(Barley)]),
            Some(Barley)
        );
        // Fewer than two crops beside: nothing.
        assert_eq!(resow_crop([Some(Wheat), None, None, None]), None);
    }

    use super::*;

    #[test]
    fn channel_and_sprinkler_water_like_water() {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).unwrap();
        let (channel, sprinkler) = (crate::irrigation::block(true, true), id("sprinkler"));
        let water = terrane_core::block::Block::Water as BlockId;
        let soil = [10, 20, 10];
        let with = |b: BlockId, at: [i32; 3]| move |p: [i32; 3]| if p == at { b } else { 0 };
        // A channel in the soil's layer or one below, four blocks over.
        assert!(hydrated_by(soil, with(channel, [14, 20, 10])));
        assert!(hydrated_by(soil, with(channel, [14, 19, 10])));
        assert!(!hydrated_by(soil, with(channel, [15, 20, 10])));
        assert!(!hydrated_by(soil, with(channel, [14, 21, 10])));
        // A sprinkler standing on the ground beside the field is one layer above the soil.
        assert!(hydrated_by(soil, with(sprinkler, [14, 21, 10])));
        assert!(hydrated_by(soil, with(sprinkler, [10, 20, 14])));
        assert!(!hydrated_by(soil, with(sprinkler, [15, 21, 10])));
        assert!(!hydrated_by(soil, with(sprinkler, [14, 19, 10])));
        assert!(hydrated_by(soil, with(water, [14, 19, 10])));
        assert!(!hydrated_by(soil, with(id("hedge"), [14, 20, 10])));
    }

    #[test]
    fn water_keeps_tilled_dirt_wet_within_four_blocks_in_its_layer_or_one_below() {
        let c = [10, 20, 10];
        let at = |w: [i32; 3]| move |p: [i32; 3]| p == w;
        assert!(hydrated(c, at([14, 20, 10])), "four east, same layer");
        assert!(hydrated(c, at([6, 20, 14])), "four west and four south");
        assert!(!hydrated(c, at([15, 20, 10])), "five east is too far");
        assert!(hydrated(c, at([10, 19, 10])), "water one layer below");
        assert!(
            !hydrated(c, at([10, 21, 10])),
            "water one layer above does not reach down"
        );
        assert!(
            !hydrated(c, at([10, 18, 10])),
            "two layers below is too far"
        );
    }

    #[test]
    fn only_dirt_and_its_turf_till() {
        assert!(tillable("dirt") && tillable("grass") && tillable("worn_grass"));
        assert!(tillable("pine_light"));
        assert!(tillable("forest_floor") && tillable("coarse_dirt"));
        assert!(
            !tillable("stone")
                && !tillable("sand")
                && !tillable("path")
                && !tillable("tilled_dirt")
        );
    }

    #[test]
    fn bone_meal_is_not_fertilizer_and_blooms_are_real_flower_blocks() {
        assert!(is_bone_meal(BONE_MEAL) && !is_bone_meal(FERTILIZER) && !is_fertilizer(BONE_MEAL));
        for name in bloom_flowers() {
            assert!(blocks::REGISTRY.id_of(name).is_some(), "{name}");
        }
        let a = bloom([5, 60, 9], 100, 1);
        assert_eq!(a.len(), BLOOM_TRIES);
        assert_eq!(a, bloom([5, 60, 9], 100, 1), "deterministic");
        assert_ne!(a, bloom([5, 60, 9], 100, 2), "a second use differs");
        for ([dx, dz], _) in a {
            assert!(dx.abs() <= BLOOM_REACH && dz.abs() <= BLOOM_REACH);
        }
        assert!(blooms_on("grass") && !blooms_on("sand") && !blooms_on("dirt"));
    }

    #[test]
    fn only_a_hoe_tills() {
        use crate::gameplay::item::Gear;
        let gear = |item: &'static str| Stack::Gear(Gear::new(item));
        assert!(is_till_tool(&gear("orvale:iron_hoe")));
        assert!(!is_till_tool(&gear("orvale:iron_shovel")));
        assert!(!is_till_tool(&gear("orvale:iron_pickaxe")));
        assert!(!is_till_tool(&Stack::Material {
            key: BUCKET,
            count: 1
        }));
    }

    #[test]
    fn every_crop_stage_is_a_crop_block_and_back() {
        for stage in 0..=crate::crops::RIPE {
            let id = crop_id(stage).expect("a block per stage");
            assert_eq!(crop_stage(id), Some(stage));
        }
        assert_eq!(
            crop_stage(blocks::REGISTRY.id_of("grass_tuft").unwrap()),
            None
        );
        assert!(is_seed(SEEDS) && is_seed(BARLEY_SEEDS) && !is_seed(FERTILIZER));
        for crop in Crop::ALL {
            for stage in 0..=crate::crops::RIPE {
                let id = crop_block(crop, stage).expect("a block per stage");
                assert_eq!(crop_of(id), Some((crop, stage)));
                let next = crop_at_stage(id, crate::crops::RIPE).unwrap();
                assert_eq!(
                    crop_of(next),
                    Some((crop, crate::crops::RIPE)),
                    "grows into the same crop"
                );
            }
        }
        assert!(is_fertilizer(FERTILIZER) && !is_fertilizer(BUCKET));
    }

    #[test]
    fn the_farm_lab_has_wet_rows_beside_the_channel_and_dry_rows_out_of_reach() {
        let (dry, wet) = ids();
        let cells = lab_cells();
        let at = |x: i32, z: i32| {
            let c = [LAB_BASE[0] + x, LAB_BASE[1], LAB_BASE[2] + z];
            cells.iter().find(|(p, _)| *p == c).map(|(_, id)| *id)
        };
        assert_eq!(at(-3, -1), Some(wet), "a wet row beside the channel");
        assert_eq!(
            at(-3, -6),
            Some(dry),
            "a dry row six blocks from the channel"
        );
        assert_eq!(
            at(-3, 0),
            Some(terrane_core::block::Block::Water as BlockId)
        );
    }

    #[test]
    fn the_tilled_blocks_are_in_the_table_and_marked_as_cut_blocks() {
        register();
        let (dry, wet) = ids();
        assert_eq!(blocks::REGISTRY.id_of(TILLED), Some(dry));
        assert_eq!(blocks::REGISTRY.id_of(WET_TILLED), Some(wet));
        let info = terrane_core::block::slab_info(dry).expect("dry tilled is cut");
        assert_eq!((info.lo, info.hi), (0, SHAVED_TOP));
        assert!(is_tilled(wet) && !is_tilled(blocks::REGISTRY.id_of("dirt").unwrap()));
    }

    #[test]
    fn bloom_is_deterministic_and_stays_within_reach() {
        let a = bloom([5, 60, -9], 7, 99);
        assert_eq!(a, bloom([5, 60, -9], 7, 99), "same inputs, same patch");
        assert_eq!(a.len(), BLOOM_TRIES);
        let names: Vec<_> = bloom_flowers().collect();
        for ([dx, dz], n) in &a {
            assert!(dx.abs() <= BLOOM_REACH && dz.abs() <= BLOOM_REACH);
            assert!(names.contains(n), "{n} is a bloomable flower");
        }
    }

    #[test]
    fn bloom_varies_with_tick_and_only_grass_blooms() {
        let all: std::collections::HashSet<_> = (0..40)
            .map(|t| format!("{:?}", bloom([0, 50, 0], t, 1)))
            .collect();
        assert!(all.len() > 1, "different ticks give different patches");
        assert!(blooms_on("grass") && blooms_on("pine_grass"));
        assert!(!blooms_on("sand") && !blooms_on("stone"));
    }
}
