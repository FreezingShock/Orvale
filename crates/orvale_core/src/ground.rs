//! The game's ground plants, handed to the engine's mesher through `terrane_core::content::PlantContent`. The rules
//! themselves are in `placement`; this module only holds the sprite index they share and the entry point.
use crate::blocks::DEFS;
use crate::placement::{self, SpriteIndex};
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::{
    block::AIR, content::PlantContent, fine::Prop, plan::WorldPlan, seabed, terrain::Column,
    world::World, ChunkPos, CS,
};

/// The sprite ids, built once and shared by every mesher thread.
pub(crate) fn sprites() -> &'static SpriteIndex {
    static INDEX: OnceLock<SpriteIndex> = OnceLock::new();
    INDEX.get_or_init(SpriteIndex::new)
}

/// The game's plant rules, for the engine's mesher. A unit value: the rules hold no state.
pub struct GroundPlants;

/// The one value of `GroundPlants`, borrowed by the app's mesher.
pub static PLANTS: GroundPlants = GroundPlants;

/// The registry plant a placed sprite breaks as: the plant's own table entry (`blocks::DEFS`). Every sprite the rules
/// place has one. A sprite with no entry is drawn but cannot be broken.
pub fn plant_block(sprite: &str) -> Option<BlockId> {
    // Every model of a plant (`grass_tall_3`) breaks as its family.
    let sprite = crate::grass_models::family_of(sprite);
    let name = match sprite {
        "grass_tall" | "grass_tall_sparse" | "reeds" => "tall_grass",
        "grass_double" => "double_tall_grass",
        "fern" => "fern",
        "fern_maple" => "maple_fern",
        "bracken" => "bracken",
        "fern_double" => "tall_fern",
        "fern_maple_double" => "tall_maple_fern",
        "grass_short" | "grass_short_sparse" | "grass_seed" | "leaf_pile" => "grass_tuft",
        // Dry ground's tufts are their own block (17 Dec 2026), so a desert or beach tuft picks as Dry Grass.
        "grass_dry" => "dry_grass",
        "red_shrub" => "red_shrub",
        // Fallen blossom and leaf litter break as the carpet block they are drawn as.
        "petal_drift_1" => "cherry_petals",
        "petal_drift_2" => "cherry_petals_2",
        "litter_drift_1" => "maple_leaf_litter",
        "litter_drift_2" => "maple_leaf_litter_2",
        // Each flower is its own block, so a picked one is that flower (and makes its own dye).
        "buttercup" => "flower_yellow",
        "cornflower" => "flower_blue",
        "poppy_red" => "poppy",
        "daisy_white" | "daisy_pink" | "aster" | "poppy_orange" | "heather" | "marigold"
        | "sunflower" | "lavender" | "foxglove" | "clover" | "yarrow" | "bluebell" => sprite,
        "mushroom_red" | "mushroom_brown" => "mushroom",
        "pebbles" | "mossy_boulder" => "pebble",
        // The forest floor: a stump or a fallen log breaks like a bush (a walk-through prop), moss like its carpet.
        "stump" | "log_fallen" => "bush",
        "moss_mat" => "moss_carpet",
        "pumpkin" => "bush",
        "wheat" => "wheat_crop",
        "rose" => "rose",
        _ => return None,
    };
    DEFS.iter()
        .position(|d| d.name == name)
        .map(|i| i as BlockId)
}

/// The generated plant the player can meet in cell (x, y, z), as its registry id. It is the same rule the mesher
/// draws by (`ground_props`), read from the one column, so aiming meshes nothing: the plant must be the column's own
/// candidate, stand in air on something solid, and not have been removed.
pub fn plant_at(world: &mut World, x: i32, y: i32, z: i32) -> Option<BlockId> {
    let cs = CS as i32;
    let cols = world.gen.columns(0, x.div_euclid(cs), z.div_euclid(cs));
    let c = &cols[(x.rem_euclid(cs) + z.rem_euclid(cs) * cs) as usize];
    // A double-tall plant also stands in the cell above its own, so aiming at its upper half finds it too.
    if y != c.height + 1 && y != c.height + 2 {
        return None;
    }
    let p = placement::place(world.plan.seed, &world.plan, x, z, c)?;
    sprites().get(p.name, p.tint, p.step)?;
    if y == c.height + 2 && !crate::grass_models::is_double(p.name) {
        return None;
    }
    let y = c.height + 1;
    let block = plant_block(p.name)?;
    if world.get_block(x, y, z) != AIR || world.get_block(x, y - 1, z) == AIR {
        return None;
    }
    if world.plant_removed(x, y, z) {
        return None;
    }
    Some(block)
}

/// The cell a plant found at `cell` grows from: the cell itself, or the one below when `cell` is the upper half of a
/// double-tall plant (the plant is one prop anchored in the lower cell, so that is the cell edits address).
fn plant_base(world: &mut World, cell: [i32; 3]) -> [i32; 3] {
    let cs = CS as i32;
    let cols = world
        .gen
        .columns(0, cell[0].div_euclid(cs), cell[2].div_euclid(cs));
    let c = &cols[(cell[0].rem_euclid(cs) + cell[2].rem_euclid(cs) * cs) as usize];
    [cell[0], c.height + 1, cell[2]]
}

/// The anchor cell of the double-tall plant whose upper half is the cell `cell`, if one stands there and has not been
/// removed. A block placed in `cell` replaces that plant (the caller removes it), so the block does not clip through.
pub fn double_plant_above(world: &mut World, cell: [i32; 3]) -> Option<[i32; 3]> {
    let cs = CS as i32;
    let cols = world
        .gen
        .columns(0, cell[0].div_euclid(cs), cell[2].div_euclid(cs));
    let c = &cols[(cell[0].rem_euclid(cs) + cell[2].rem_euclid(cs) * cs) as usize];
    if cell[1] != c.height + 2 {
        return None;
    }
    plant_at(world, cell[0], cell[1], cell[2])?;
    Some([cell[0], c.height + 1, cell[2]])
}

/// The first plant the ray meets within `max` blocks, as its cell and registry id. The ray is sampled every 0.05
/// blocks, and each new cell is checked once. A plant fills its cell, so a sample cannot skip one.
pub fn plant_along(
    world: &mut World,
    eye: [f32; 3],
    dir: [f32; 3],
    max: f32,
) -> Option<([i32; 3], BlockId)> {
    const STEP: f32 = 0.05;
    let len = dir.iter().map(|v| v * v).sum::<f32>().sqrt();
    if !(len.is_finite() && len > 0.0 && max.is_finite()) {
        return None;
    }
    let d = dir.map(|v| v / len);
    let mut last: Option<[i32; 3]> = None;
    let mut t = 0.0f32;
    while t <= max {
        let cell = [0, 1, 2].map(|a| (eye[a] + d[a] * t).floor() as i32);
        if last != Some(cell) {
            last = Some(cell);
            if let Some(id) = plant_at(world, cell[0], cell[1], cell[2]) {
                // The plant's own cell, which is the lower one for a double-tall plant hit in its upper half.
                let base = plant_base(world, cell);
                return Some((base, id));
            }
        }
        t += STEP;
    }
    None
}

impl PlantContent for GroundPlants {
    fn candidates(
        &self,
        plan: &WorldPlan,
        p: ChunkPos,
        cols: &[Column],
        y0: i32,
        y1: i32,
    ) -> Vec<Prop> {
        placement::chunk_props(plan.seed, plan, p.x, p.z, cols, y0, y1, sprites())
    }

    fn seabed(&self, props: &[seabed::Prop]) -> Vec<Prop> {
        crate::sea_props::fine_props(props)
    }

    fn placed_more(
        &self,
        plan: &WorldPlan,
        x: i32,
        y: i32,
        z: i32,
        block: BlockId,
        near: &dyn Fn(i32, i32, i32) -> BlockId,
        out: &mut Vec<Prop>,
    ) {
        crate::carpentry::rail_props(block, x, y, z, near, out);
        // Iron bars: `placed` drew the post; the rods and links of each joined side follow.
        out.extend(
            crate::iron_bars::props(block, x, y, z, near)
                .into_iter()
                .skip(1),
        );
        // A lantern's turned knob or chain, and a lying chain's hook for what hangs under it.
        crate::chains::more_props(block, x, y, z, near, out);
        // A potted plant: the plant's own model, shrunk, in its pot (`flower_pots`).
        if let Some(plant) = crate::flower_pots::plant_prop(block, x, y, z, plan.seed) {
            out.push(plant);
        }
        // An enchanting table's book is drawn live; the registry says where the tables are (`enchant_table`).
        crate::enchant_table::Registry::note(block, [x, y, z]);
    }

    fn chunk_built(&self, lo: [i32; 3], chunk: &terrane_core::chunk::Chunk) {
        crate::villagers::sites::note_chunk(lo, chunk);
    }

    fn placed(
        &self,
        plan: &WorldPlan,
        x: i32,
        y: i32,
        z: i32,
        c: &Column,
        block: BlockId,
        near: &dyn Fn(i32, i32, i32) -> BlockId,
    ) -> Option<Prop> {
        if let Some(door) = crate::doors::prop(block, x, y, z, near(0, -1, 0)) {
            return Some(door);
        }
        if let Some(cactus) = crate::cactus::prop(block, x, y, z, near(0, 1, 0)) {
            return Some(cactus);
        }
        if let Some(banner) = crate::banners::prop(block, x, y, z, near(0, -1, 0)) {
            return Some(banner);
        }
        if let Some(cane) = crate::sugarcane::prop(block, x, y, z, near(0, 1, 0)) {
            return Some(cane);
        }
        if let Some(bush) = crate::cherry_bush::prop(block, x, y, z) {
            return Some(bush);
        }
        if let Some(sap) = crate::saplings::prop(block, x, y, z) {
            return Some(sap);
        }
        if let Some(sign) = crate::signs::prop(block, x, y, z) {
            return Some(sign);
        }
        if let Some(gate) = crate::fence_gates::prop(block, x, y, z) {
            return Some(gate);
        }
        if let Some(trap) = crate::trapdoors::prop(block, x, y, z) {
            return Some(trap);
        }
        if let Some(bed) = crate::beds::prop(block, x, y, z) {
            return Some(bed);
        }
        if let Some(post) = crate::carpentry::post_prop(block, x, y, z, near) {
            return Some(post);
        }
        if let Some(post) = crate::iron_bars::props(block, x, y, z, near)
            .into_iter()
            .next()
        {
            return Some(post);
        }
        let found = if crate::blocks::def(block)?.name == "grass_tuft" {
            // A placed tuft draws from the generated grass's own variants, tinted and stepped the same way.
            let p = placement::placed_grass(plan.seed, x, z, c);
            sprites().get(p.name, p.tint, p.step)?
        } else if let Some(model) = crate::models::sprite_of(block) {
            // A model block (a lantern state) is its own sprite, whole: no jitter, no tint.
            sprites().get(model, None, 1)?
        } else if let Some((crop, stage)) = crate::farming::crop_of(block) {
            // A crop shows one of its variants, picked by the cell, so a field does not repeat block by block.
            let v = crate::crop_models::variant([x, y, z]);
            sprites().get(crate::crop_models::sprite_name(crop, stage, v), None, 1)?
        } else {
            let name = crate::item_look::plant_sprite(block)?;
            // A placed plant shows one of its family's models, picked by the cell like a wild one (`grass_models`),
            // and a tinted one (grass, fern, double grass) takes the ground's colour like the wild ones do.
            let name = crate::grass_models::variant(name, plan.seed, x, z);
            let tint = placement::is_tinted(name).then(|| placement::plant_tint(c));
            sprites().get(name, tint, 1)?
        };
        let crop = crate::farming::crop_stage(block).is_some();
        let mut place = if let Some(chain) = crate::chains::place_of(block) {
            // A chain is turned 45 degrees (upright) or centred (lying): `chains`.
            chain
        } else if crate::models::sprite_of(block).is_some() || crop || crate::dyes::is_carpet(block)
        {
            // Carpets lie square on the grid too (Nate, 19 Dec 2026: a laid-out floor must line up). Models and crops stand square on the grid: no offset, no turn (Nate, 14 Dec 2026: crop rows line up
            // with the blocks, so a field reads as one even planting).
            terrane_core::fine::Place::IDENTITY
        } else {
            placement::jitter(plan.seed, x, z)
        };
        // Crops sink 1/16 into the tilled dirt under them (the tilled top is 15/16).
        if crop {
            place.dy = -1.0 / 16.0;
        }
        Some(Prop {
            place,
            ..Prop::at(x, y, z, found)
        })
    }
}

/// Tells the engine which blocks are plants drawn as sprites (every cross-shaped entry in `blocks::DEFS`), so a
/// placed plant is a sprite you walk through, not a green cube. Call once before the world is meshed.
pub fn mark_prop_blocks() {
    for (id, def) in DEFS.iter().enumerate() {
        if def.shape == terrane_core::registry::Shape::Cross {
            terrane_core::block::mark_prop_block(id as BlockId);
        }
    }
    // Every leaf block of the game's own table is drawn as foliage (the legacy ids are leaves in the engine already).
    for (id, def) in DEFS.iter().enumerate() {
        if def.material == terrane_core::registry::Material::Leaf {
            terrane_core::block::mark_leaf_block(id as BlockId);
        }
    }
    // The models (the lantern's states) are prop blocks too, with a box to aim at and light to give.
    crate::models::register();
    // Each tree species grows from its own log.
    crate::carpentry::register_woods();
    // The logs that lie along x or z (`logs`).
    crate::logs::register();
    // The desert grows cacti from the cactus block.
    crate::cactus::register();
    // Shores grow sugarcane from the sugarcane block.
    crate::sugarcane::register();
    // Spruce forests grow cherry bushes in scattered patches.
    crate::cherry_bush::register();
    // The snow layers are cut blocks of snow.
    crate::snow_layers::register();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placed_plants_are_walk_through_sprites() {
        mark_prop_blocks();
        let tuft = crate::blocks::REGISTRY.id_of("grass_tuft").unwrap();
        assert!(terrane_core::block::is_prop_block(tuft));
        assert!(!terrane_core::player::is_solid(tuft));
        let plan = WorldPlan::new(7);
        let c = Column {
            height: terrane_core::SEA + 10,
            water: terrane_core::SEA,
            fall: 0,
            low: terrane_core::SEA + 10,
            top: terrane_core::terrain::grass_for(terrane_core::terrain::Biome::Meadow),
            biome: terrane_core::terrain::Biome::Meadow,
            cover: 0,
            rock: 0,
            deep: 0,
            tree_density: 0.0,
            grass: [0; 3],
        };
        assert!(
            PLANTS
                .placed(&plan, 0, 0, 0, &c, tuft, &|_, _, _| 0)
                .is_some(),
            "a placed tuft draws a sprite"
        );
        // Cubes stay cubes.
        let stone = crate::blocks::REGISTRY.id_of("stone").unwrap();
        assert!(!terrane_core::block::is_prop_block(stone));
        assert!(PLANTS
            .placed(&plan, 0, 0, 0, &c, stone, &|_, _, _| 0)
            .is_none());
    }

    #[test]
    fn every_sprite_the_rules_place_breaks_as_an_instabreak_plant() {
        let names = [
            "grass_tall",
            "grass_tall_sparse",
            "grass_short",
            "grass_short_sparse",
            "fern",
            "bracken",
            "reeds",
            "grass_dry",
            "grass_dry_3",
            "red_shrub_2",
            "grass_tall_4",
            "fern_3",
            "grass_seed",
            "leaf_pile",
            "daisy_white",
            "daisy_pink",
            "aster",
            "buttercup",
            "clover",
            "cornflower",
            "foxglove",
            "heather",
            "lavender",
            "marigold",
            "sunflower",
            "yarrow",
            "poppy_red",
            "poppy_orange",
            "mushroom_red",
            "mushroom_brown",
            "pebbles",
            "pumpkin",
            "wheat",
        ];
        for name in names {
            let id = plant_block(name).unwrap_or_else(|| panic!("{name} has no plant entry"));
            assert!(
                DEFS[id as usize].instabreak,
                "{name} breaks as {}, which is not instabreak",
                DEFS[id as usize].name
            );
        }
        assert_eq!(plant_block("no_such_sprite"), None);
    }

    #[test]
    fn a_removed_plant_cannot_be_met_and_is_found_again_only_when_present() {
        use terrane_core::world::World;
        let mut world = World::new(7, 256 << 20, None);
        // The first plant in a block of chunk columns around the origin (the plaza has none, so this searches out).
        let mut found = None;
        'search: for cz in -6..6 {
            for cx in -6..6 {
                let cols = world.gen.columns(0, cx, cz);
                for k in 0..CS as i32 {
                    for i in 0..CS as i32 {
                        let (x, z) = (cx * CS as i32 + i, cz * CS as i32 + k);
                        let y = cols[(i + k * CS as i32) as usize].height + 1;
                        if let Some(id) = plant_at(&mut world, x, y, z) {
                            found = Some(([x, y, z], id));
                            break 'search;
                        }
                    }
                }
            }
        }
        let ([x, y, z], id) = found.expect("seed 7 has a plant near the origin");
        assert!(DEFS[id as usize].instabreak);
        // Met from above, it is the target of the ray.
        let eye = [x as f32 + 0.5, y as f32 + 2.5, z as f32 + 0.5];
        assert_eq!(
            plant_along(&mut world, eye, [0.0, -1.0, 0.0], 3.0),
            Some(([x, y, z], id))
        );
        world.remove_plant(x, y, z);
        assert_eq!(plant_at(&mut world, x, y, z), None);
        assert_eq!(plant_along(&mut world, eye, [0.0, -1.0, 0.0], 3.0), None);
    }
}
