//! Orvale's block table: every block's name, colour, hardness, break power and light, by id.
//!
//! The engine defines what a definition holds (`terrane_core::registry`). This file is the game's list. A block's
//! id is its index here, so ids 0 to 41 are the blocks the world already uses (the same bytes as
//! `terrane_core::block::Block`), and new blocks are added at the end. Never reorder or remove an entry: ids are
//! stored in saves and in the chunk cache.
//!
//! Hardness is in seconds by hand, as the break rules have always been: stone 2.0, wood 1.2, soft ground 0.6.
//! `None` means the block cannot be broken (marble, water, air).
use terrane_core::block::BlockId;
use terrane_core::registry::{BlockDef, Material, Registry, Shape, Tool};

/// The first id of a block that is not in the world's original palette. Ids below this are the legacy blocks.
pub const FIRST_NEW_ID: BlockId = 42;

/// The hand-written blocks, ids 0 to 84. `DEFS` is these, then the carpentry set built from them (`SLABS`, `FENCES`).
const BASE_DEFS: [BlockDef; 85] = [
    // Legacy blocks 0 to 41: the names and colours the world has always used. Hardness matches the old rules.
    BlockDef {
        solid: false,
        hardness: None,
        ..BlockDef::cube("air", [0, 0, 0], 0.0, Material::Stone)
    }, // 0
    BlockDef::cube("grass", [75, 179, 58], 0.6, Material::Earth),
    BlockDef::cube("dirt", [107, 84, 64], 0.6, Material::Earth),
    BlockDef::cube("sand", [214, 201, 140], 0.6, Material::Sand),
    BlockDef::cube("stone", [128, 131, 140], 2.0, Material::Stone),
    BlockDef::cube("dark_stone", [92, 95, 107], 2.0, Material::Stone),
    BlockDef::cube("snow", [238, 243, 251], 0.6, Material::Earth),
    BlockDef::cube("path", [140, 123, 102], 0.6, Material::Earth),
    BlockDef::cube("cobble", [150, 150, 158], 2.0, Material::Stone),
    BlockDef::cube("plank", [168, 120, 63], 1.2, Material::Wood),
    BlockDef::cube("trunk", [74, 47, 34], 1.2, Material::Wood),
    BlockDef::cube("leaf", [63, 154, 52], 0.6, Material::Leaf),
    BlockDef::cube("light_leaf", [111, 191, 74], 0.6, Material::Leaf),
    BlockDef::cube("pine_leaf", [31, 90, 51], 0.6, Material::Leaf),
    BlockDef::cube("autumn_leaf", [217, 112, 42], 0.6, Material::Leaf),
    BlockDef::cube("gold_leaf", [201, 161, 58], 0.6, Material::Leaf),
    // The lantern is a model block (`models`): this id is its floor state, the one the item places. The other states
    // (hanging, four wall facings) are ids 80 to 84, at the end of the table.
    lantern("lantern"),
    BlockDef {
        solid: false,
        hardness: None,
        material: Material::Water,
        ..BlockDef::cube("water", [60, 140, 190], 0.0, Material::Water)
    },
    BlockDef {
        hardness: None,
        ..BlockDef::cube("marble", [226, 224, 214], 0.0, Material::Stone)
    },
    BlockDef::cube("birch", [236, 231, 216], 1.2, Material::Wood),
    BlockDef::cube("forest_grass", [52, 130, 60], 0.6, Material::Earth),
    BlockDef::cube("forest_light", [74, 150, 72], 0.6, Material::Earth),
    // Retired 8 Dec 2026 (see `ids::RETIRED_BLOCKS`): kept for the numbers, never generated or offered.
    BlockDef::cube("olive_grass", [166, 150, 62], 0.6, Material::Earth),
    BlockDef::cube("olive_light", [188, 172, 84], 0.6, Material::Earth),
    BlockDef::cube("pine_grass", [34, 84, 64], 0.6, Material::Earth),
    BlockDef::cube("pine_light", [52, 112, 84], 0.6, Material::Earth),
    BlockDef::cube("thatch", [196, 152, 84], 1.2, Material::Plant),
    BlockDef::cube("tile", [168, 84, 58], 2.0, Material::Stone),
    // Rose and wheat are walk-through plant sprites (Nathan, 7 Dec 2026): never cubes. Wheat is a crop for later.
    plant("rose", [186, 66, 98]),
    plant("wheat_crop", [226, 186, 92]),
    BlockDef::cube("worn_grass", [120, 150, 70], 0.6, Material::Earth),
    BlockDef::cube("clay", [158, 142, 126], 0.6, Material::Earth),
    BlockDef::cube("gravel", [136, 128, 120], 0.6, Material::Earth),
    BlockDef::cube("glass", [184, 206, 224], 0.3, Material::Glass),
    BlockDef::cube("palm", [47, 143, 58], 0.6, Material::Leaf),
    BlockDef::cube("leaf_meadow", [75, 179, 58], 0.6, Material::Leaf),
    BlockDef::cube("leaf_forest", [52, 130, 60], 0.6, Material::Leaf),
    BlockDef::cube("leaf_forest_light", [74, 150, 72], 0.6, Material::Leaf),
    BlockDef::cube("leaf_olive", [166, 150, 62], 0.6, Material::Leaf),
    BlockDef::cube("leaf_olive_light", [188, 172, 84], 0.6, Material::Leaf),
    BlockDef::cube("leaf_pine", [34, 84, 64], 0.6, Material::Leaf),
    BlockDef::cube("leaf_pine_light", [52, 112, 84], 0.6, Material::Leaf),
    // New blocks, ids 42 and up. Each is a whole cube for now; shapes, glow and tools come in later passes.
    BlockDef::cube("mossy_cobble", [118, 130, 108], 2.0, Material::Stone), // 42
    BlockDef::cube("brick", [158, 86, 64], 2.0, Material::Stone),          // 43
    BlockDef::cube("whitewash", [236, 230, 216], 1.0, Material::Stone),    // 44
    BlockDef::cube("sandstone", [206, 176, 116], 1.6, Material::Stone),    // 45
    BlockDef::cube("chiselled_stone", [162, 160, 166], 2.2, Material::Stone), // 46
    BlockDef::cube("dark_brick", [104, 68, 58], 2.0, Material::Stone),     // 47
    BlockDef::cube("dark_plank", [92, 60, 40], 1.2, Material::Wood),       // 48
    BlockDef::cube("timber_frame", [70, 52, 40], 1.4, Material::Wood),     // 49
    BlockDef::cube("birch_plank", [222, 206, 168], 1.2, Material::Wood),   // 50
    BlockDef::cube("stripped_trunk", [150, 110, 76], 1.2, Material::Wood), // 51
    BlockDef::cube("packed_earth", [122, 96, 70], 0.8, Material::Earth),   // 52
    BlockDef::cube("peat", [70, 54, 44], 0.6, Material::Earth),            // 53
    // Ores need a tool of a given tier. Power is the tier: 1 wood, 2 stone, 3 iron. Bare hands (power 0) cannot
    // break them until tools exist.
    BlockDef {
        power: 1,
        tool: Tool::Pick,
        ..BlockDef::cube("coal_ore", [64, 64, 70], 2.4, Material::Stone)
    }, // 54
    BlockDef {
        power: 2,
        tool: Tool::Pick,
        ..BlockDef::cube("iron_ore", [150, 124, 110], 3.0, Material::Stone)
    }, // 55
    BlockDef {
        power: 3,
        tool: Tool::Pick,
        ..BlockDef::cube("gold_ore", [204, 176, 70], 3.6, Material::Stone)
    }, // 56
    BlockDef {
        light: 15,
        ..BlockDef::cube("glow_stone", [255, 196, 110], 1.2, Material::Stone)
    }, // 57
    // Plants and light props, ids 58 and up: walk-through, one hit to break. They are table entries only until the
    // shapes stage draws them and the world places them; nothing places them yet.
    plant("grass_tuft", [96, 160, 70]),     // 58
    plant("tall_grass", [84, 150, 64]),     // 59
    plant("flower_yellow", [240, 200, 70]), // 60
    plant("flower_blue", [90, 120, 210]),   // 61
    plant("poppy", [200, 50, 50]),          // 62
    plant("bush", [60, 110, 50]),           // 63
    plant("mushroom", [200, 180, 160]),     // 64
    plant("pebble", [140, 136, 128]),       // 65
    // Menu blocks (ids 66 and 67): opened by right-click, contents kept in `containers.dat`.
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube("chest", [150, 102, 56], 1.2, Material::Wood)
    }, // 66
    BlockDef::cube("furnace", [98, 94, 92], 2.0, Material::Stone), // 67
    // The chain ores (ids 68 to 71, docs/plans/ore-progression.md). Power is the pick tier that breaks them. Nothing
    // places them in the world yet: worldgen waits on the caves.
    ore("lapis_ore", [58, 84, 196], 3.6, 4),    // 68
    ore("redspark_ore", [214, 52, 64], 3.4, 3), // 69
    ore("diamond_ore", [96, 214, 214], 4.5, 6), // 70
    ore("emerald_ore", [48, 186, 108], 5.0, 7), // 71
    // Flowing water, amounts 1 to 8 (ids 72 to 79, `terrane_core::block::FLOW_BASE`). Amount 8 fills a block.
    flowing("flowing_water_1"), // 72
    flowing("flowing_water_2"), // 73
    flowing("flowing_water_3"), // 74
    flowing("flowing_water_4"), // 75
    flowing("flowing_water_5"), // 76
    flowing("flowing_water_6"), // 77
    flowing("flowing_water_7"), // 78
    flowing("flowing_water_8"), // 79
    // The other states of the lantern model (`models::LANTERN`). Never placed from an item: a placement picks the
    // state from the face that was clicked (`terrane_core::model::choose`) and breaking one drops the base item.
    lantern("lantern_hanging"), // 80
    lantern("lantern_wall_e"),  // 81
    lantern("lantern_wall_w"),  // 82
    lantern("lantern_wall_s"),  // 83
    lantern("lantern_wall_n"),  // 84
];

/// The blocks that come as slabs: the block, its bottom slab name and its top slab name. A slab is cut from its base:
/// same colour, hardness, tool and material, and the same art (`block_art`, looked up by the base). Ground slabs
/// (turf, soil, sand, snow, trails, rock) pave paths; the wood ones follow the planks. A bottom slab is the item: it
/// is what the bag holds, what a break drops and what the creative menu lists. The top slab is its other state.
pub const SLABS: [(&str, &str, &str); 28] = [
    ("plank", "plank_slab", "plank_slab_top"),
    ("birch_plank", "birch_plank_slab", "birch_plank_slab_top"),
    ("dark_plank", "dark_plank_slab", "dark_plank_slab_top"),
    ("grass", "grass_slab", "grass_slab_top"),
    ("forest_grass", "forest_grass_slab", "forest_grass_slab_top"),
    ("olive_grass", "olive_grass_slab", "olive_grass_slab_top"),
    ("pine_grass", "pine_grass_slab", "pine_grass_slab_top"),
    ("dirt", "dirt_slab", "dirt_slab_top"),
    ("sand", "sand_slab", "sand_slab_top"),
    ("snow", "snow_slab", "snow_slab_top"),
    ("path", "path_slab", "path_slab_top"),
    ("gravel", "gravel_slab", "gravel_slab_top"),
    ("clay", "clay_slab", "clay_slab_top"),
    ("packed_earth", "packed_earth_slab", "packed_earth_slab_top"),
    ("peat", "peat_slab", "peat_slab_top"),
    ("stone", "stone_slab", "stone_slab_top"),
    ("cobble", "cobble_slab", "cobble_slab_top"),
    ("mossy_cobble", "mossy_cobble_slab", "mossy_cobble_slab_top"),
    ("dark_stone", "dark_stone_slab", "dark_stone_slab_top"),
    ("sandstone", "sandstone_slab", "sandstone_slab_top"),
    // The species woods (appended after the first carpentry set: see `build`).
    ("spruce_plank", "spruce_plank_slab", "spruce_plank_slab_top"),
    ("maple_plank", "maple_plank_slab", "maple_plank_slab_top"),
    ("acacia_plank", "acacia_plank_slab", "acacia_plank_slab_top"),
    ("willow_plank", "willow_plank_slab", "willow_plank_slab_top"),
    ("palm_plank", "palm_plank_slab", "palm_plank_slab_top"),
    ("cherry_plank", "cherry_plank_slab", "cherry_plank_slab_top"),
    ("tile", "tile_slab", "tile_slab_top"),
    ("thatch", "thatch_slab", "thatch_slab_top"),
];

/// The fences: the plank each is made of, and the fence's name. A fence is one block id; the posts and rails it draws
/// follow its neighbours (`carpentry`), so there is no id per connection.
pub const FENCES: [(&str, &str); 9] = [
    ("plank", "plank_fence"),
    ("birch_plank", "birch_plank_fence"),
    ("dark_plank", "dark_plank_fence"),
    ("spruce_plank", "spruce_plank_fence"),
    ("maple_plank", "maple_plank_fence"),
    ("acacia_plank", "acacia_plank_fence"),
    ("willow_plank", "willow_plank_fence"),
    ("palm_plank", "palm_plank_fence"),
    ("cherry_plank", "cherry_plank_fence"),
];

/// How many slabs and fences the first carpentry set had. They keep their ids; the species woods come after them.
const FIRST_SLABS: usize = 20;
const FIRST_FENCES: usize = 3;

/// The woods of the other tree species: a log each (what the world grows, `tree::set_wood_id`) and its planks. Oak is
/// `trunk` and `plank`, birch is `birch` and `birch_plank`, and dark oak is the village's `dark_plank`.
pub const WOODS: [(&str, &str, [u8; 3], [u8; 3]); 6] = [
    ("spruce_log", "spruce_plank", [78, 58, 46], [150, 118, 82]),
    ("maple_log", "maple_plank", [112, 66, 50], [190, 112, 72]),
    (
        "acacia_log",
        "acacia_plank",
        [122, 112, 104],
        [196, 120, 78],
    ),
    ("willow_log", "willow_plank", [92, 90, 66], [186, 168, 112]),
    ("palm_log", "palm_plank", [136, 110, 78], [216, 178, 110]),
    ("cherry_log", "cherry_plank", [100, 66, 84], [238, 172, 156]),
];

/// The logs that lie along an axis: each log's base, then its `x` and `z` variants (`terrane_core::block::mark_axis_block`).
/// The variants are new ids, after the carpentry set, so no existing id moves. A variant is the base block in every
/// way but its grain, the one a log shows on its cut ends, and a break drops the base log (`terrane_core::block::unvariant`).
pub const AXIS_LOGS: [(&str, &str, &str); 9] = [
    ("trunk", "trunk_x", "trunk_z"),
    ("birch", "birch_x", "birch_z"),
    ("stripped_trunk", "stripped_trunk_x", "stripped_trunk_z"),
    ("spruce_log", "spruce_log_x", "spruce_log_z"),
    ("maple_log", "maple_log_x", "maple_log_z"),
    ("acacia_log", "acacia_log_x", "acacia_log_z"),
    ("willow_log", "willow_log_x", "willow_log_z"),
    ("palm_log", "palm_log_x", "palm_log_z"),
    ("cherry_log", "cherry_log_x", "cherry_log_z"),
];

const WOOD_DEFS: [BlockDef; 12] = {
    let mut out = [BlockDef::cube("spruce_log", [0; 3], 1.2, Material::Wood); 12];
    let mut i = 0;
    while i < WOODS.len() {
        out[i] = BlockDef::cube(WOODS[i].0, WOODS[i].2, 1.2, Material::Wood);
        out[WOODS.len() + i] = BlockDef::cube(WOODS[i].1, WOODS[i].3, 1.2, Material::Wood);
        i += 1;
    }
    out
};

/// The first id of the carpentry set: the slabs (bottom, top, in `SLABS` order), then the fences.
pub const FIRST_CARPENTRY_ID: usize = BASE_DEFS.len();
/// The farming blocks, last of all: dry and wet tilled dirt (`farming`). Their ids are the final two.
/// Tilled dirt that stays wet by itself (the Damp Soil perk). Appended last of all, so no older id moves.
pub const DAMP_DEFS: [BlockDef; 1] = [BlockDef::cube(
    "damp_tilled_dirt",
    [36, 20, 26],
    0.6,
    Material::Earth,
)];
const FARM_DEFS: [BlockDef; 2] = [
    BlockDef::cube("tilled_dirt", [122, 92, 66], 0.6, Material::Earth),
    BlockDef::cube("wet_tilled_dirt", [34, 18, 22], 0.6, Material::Earth),
];
/// The growing stages of a planted seed, 0 (just sown) to 6. Stage 7 is the `wheat` plant block itself: the last
/// stage of a crop is wheat (`crops::RIPE`). Plants: walk-through, one hit, drawn as crossed quads.
const CROP_DEFS: [BlockDef; 7] = [
    plant("wheat_sprout", [120, 150, 70]),
    plant("wheat_seedling", [128, 156, 72]),
    plant("wheat_shoot", [136, 162, 74]),
    plant("wheat_stalk", [150, 166, 76]),
    plant("wheat_joint", [176, 172, 80]),
    plant("wheat_boot", [200, 178, 84]),
    plant("wheat_flower", [218, 184, 88]),
];
/// The first terrain set (ground and rock): coarse dirt, forest floor, granite, andesite and slate. Added last, after
/// the crops, so no id above moves. Their slabs follow them, bottom then top, in `TERRAIN_SLABS` order.
const TERRAIN_DEFS: [BlockDef; 5] = [
    BlockDef::cube("coarse_dirt", [136, 104, 76], 0.6, Material::Earth),
    BlockDef::cube("forest_floor", [84, 60, 48], 0.6, Material::Earth),
    BlockDef::cube("granite", [176, 150, 146], 2.0, Material::Stone),
    BlockDef::cube("andesite", [120, 118, 124], 2.0, Material::Stone),
    BlockDef::cube("slate", [96, 102, 118], 2.0, Material::Stone),
];
/// The terrain blocks' slabs: the block, its bottom slab name and its top slab name, in `TERRAIN_DEFS` order.
pub const TERRAIN_SLABS: [(&str, &str, &str); 5] = [
    ("coarse_dirt", "coarse_dirt_slab", "coarse_dirt_slab_top"),
    ("forest_floor", "forest_floor_slab", "forest_floor_slab_top"),
    ("granite", "granite_slab", "granite_slab_top"),
    ("andesite", "andesite_slab", "andesite_slab_top"),
    ("slate", "slate_slab", "slate_slab_top"),
];
const TOTAL_BEFORE_STAIRS: usize = BASE_DEFS.len()
    + SLABS.len() * 2
    + FENCES.len()
    + WOOD_DEFS.len()
    + AXIS_LOGS.len() * 2
    + FARM_DEFS.len()
    + CROP_DEFS.len()
    + TERRAIN_DEFS.len()
    + TERRAIN_SLABS.len() * 2
    + DOORS.len() * 8;
/// The second terrain set: diorite (salt-and-pepper speckle) and calcite (pale, veined). Their ids come last of all,
/// after the stairs, so no id above moves. Their slabs follow, bottom then top, in `TERRAIN2_SLABS` order.
const TERRAIN2_DEFS: [BlockDef; 2] = [
    BlockDef::cube("diorite", [196, 192, 198], 2.0, Material::Stone),
    BlockDef::cube("calcite", [226, 220, 206], 1.6, Material::Stone),
];
pub const TERRAIN2_SLABS: [(&str, &str, &str); 2] = [
    ("diorite", "diorite_slab", "diorite_slab_top"),
    ("calcite", "calcite_slab", "calcite_slab_top"),
];
/// The station blocks (12 Dec 2026): a right-click opens a block menu (`gameplay::station`). They come after
/// the second terrain set and its slabs (wool and beds follow them), so no id above moves.
pub const STATION_DEFS: [BlockDef; 3] = [
    BlockDef::cube("crafting_table", [168, 122, 74], 1.4, Material::Wood),
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube("anvil", [78, 82, 98], 3.0, Material::Stone)
    },
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube("enchanting_table", [92, 64, 124], 3.0, Material::Stone)
    },
];

/// The anvil's second orientation: a fine-voxel model (`models::anvil`), `anvil` having its long axis along x and
/// this one along z. It comes after the beds so no id above moves.
pub const ANVIL_Z_DEF: BlockDef = BlockDef {
    name: "anvil_z",
    shape: Shape::Model,
    solid: false,
    ..BlockDef::cube("anvil", [78, 82, 98], 3.0, Material::Stone)
};

/// States the app swaps in while a container is busy (`container_states`): a furnace burning gives light and shows fire in its
/// mouths, a chest with its lid up is the body alone (the lid is drawn live, `chest_lid`). Neither is an item: a break gives
/// the plain block (`loot::material_for_block`). They come last of all, so no id above moves.
pub const STATE_DEFS: [BlockDef; 8] = [
    BlockDef {
        light: 13,
        ..BlockDef::cube("furnace_lit", [98, 94, 92], 2.0, Material::Stone)
    },
    chest_state_def("chest_open"),
    // The chest turned to face west, north and east (`chest` and `chest_open` face south), shut then open.
    chest_state_def("chest_w"),
    chest_state_def("chest_n"),
    chest_state_def("chest_e"),
    chest_state_def("chest_open_w"),
    chest_state_def("chest_open_n"),
    chest_state_def("chest_open_e"),
];

/// One state of the chest: a model block, the colour and hardness of the chest.
const fn chest_state_def(name: &'static str) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(name, [150, 102, 56], 1.2, Material::Wood)
    }
}

/// Wool and beds, after everything above (11 Dec 2026). Sixteen wool cubes in `COLOURS` order, then each colour's
/// bed: eight states, facing (east, west, south, north, as `Dir::ALL`) times half (foot, then head). State 0 is the item
/// and what a broken bed drops (`beds`).
pub const WOOL_DEFS: [BlockDef; 16] = [
    BlockDef::cube("white_wool", [232, 226, 214], 0.8, Material::Plant),
    BlockDef::cube("light_gray_wool", [176, 172, 180], 0.8, Material::Plant),
    BlockDef::cube("gray_wool", [116, 112, 128], 0.8, Material::Plant),
    BlockDef::cube("black_wool", [48, 42, 62], 0.8, Material::Plant),
    BlockDef::cube("brown_wool", [124, 84, 58], 0.8, Material::Plant),
    BlockDef::cube("red_wool", [178, 58, 60], 0.8, Material::Plant),
    BlockDef::cube("orange_wool", [220, 124, 54], 0.8, Material::Plant),
    BlockDef::cube("yellow_wool", [230, 190, 72], 0.8, Material::Plant),
    BlockDef::cube("lime_wool", [146, 188, 74], 0.8, Material::Plant),
    BlockDef::cube("green_wool", [80, 124, 60], 0.8, Material::Plant),
    BlockDef::cube("cyan_wool", [58, 144, 150], 0.8, Material::Plant),
    BlockDef::cube("light_blue_wool", [120, 170, 212], 0.8, Material::Plant),
    BlockDef::cube("blue_wool", [64, 86, 168], 0.8, Material::Plant),
    BlockDef::cube("purple_wool", [118, 72, 160], 0.8, Material::Plant),
    BlockDef::cube("magenta_wool", [180, 74, 158], 0.8, Material::Plant),
    BlockDef::cube("pink_wool", [224, 140, 162], 0.8, Material::Plant),
];
pub const BEDS: [(&str, [&str; 8]); 16] = [
    (
        "white_wool",
        [
            "white_bed",
            "white_bed_1",
            "white_bed_2",
            "white_bed_3",
            "white_bed_4",
            "white_bed_5",
            "white_bed_6",
            "white_bed_7",
        ],
    ),
    (
        "light_gray_wool",
        [
            "light_gray_bed",
            "light_gray_bed_1",
            "light_gray_bed_2",
            "light_gray_bed_3",
            "light_gray_bed_4",
            "light_gray_bed_5",
            "light_gray_bed_6",
            "light_gray_bed_7",
        ],
    ),
    (
        "gray_wool",
        [
            "gray_bed",
            "gray_bed_1",
            "gray_bed_2",
            "gray_bed_3",
            "gray_bed_4",
            "gray_bed_5",
            "gray_bed_6",
            "gray_bed_7",
        ],
    ),
    (
        "black_wool",
        [
            "black_bed",
            "black_bed_1",
            "black_bed_2",
            "black_bed_3",
            "black_bed_4",
            "black_bed_5",
            "black_bed_6",
            "black_bed_7",
        ],
    ),
    (
        "brown_wool",
        [
            "brown_bed",
            "brown_bed_1",
            "brown_bed_2",
            "brown_bed_3",
            "brown_bed_4",
            "brown_bed_5",
            "brown_bed_6",
            "brown_bed_7",
        ],
    ),
    (
        "red_wool",
        [
            "red_bed",
            "red_bed_1",
            "red_bed_2",
            "red_bed_3",
            "red_bed_4",
            "red_bed_5",
            "red_bed_6",
            "red_bed_7",
        ],
    ),
    (
        "orange_wool",
        [
            "orange_bed",
            "orange_bed_1",
            "orange_bed_2",
            "orange_bed_3",
            "orange_bed_4",
            "orange_bed_5",
            "orange_bed_6",
            "orange_bed_7",
        ],
    ),
    (
        "yellow_wool",
        [
            "yellow_bed",
            "yellow_bed_1",
            "yellow_bed_2",
            "yellow_bed_3",
            "yellow_bed_4",
            "yellow_bed_5",
            "yellow_bed_6",
            "yellow_bed_7",
        ],
    ),
    (
        "lime_wool",
        [
            "lime_bed",
            "lime_bed_1",
            "lime_bed_2",
            "lime_bed_3",
            "lime_bed_4",
            "lime_bed_5",
            "lime_bed_6",
            "lime_bed_7",
        ],
    ),
    (
        "green_wool",
        [
            "green_bed",
            "green_bed_1",
            "green_bed_2",
            "green_bed_3",
            "green_bed_4",
            "green_bed_5",
            "green_bed_6",
            "green_bed_7",
        ],
    ),
    (
        "cyan_wool",
        [
            "cyan_bed",
            "cyan_bed_1",
            "cyan_bed_2",
            "cyan_bed_3",
            "cyan_bed_4",
            "cyan_bed_5",
            "cyan_bed_6",
            "cyan_bed_7",
        ],
    ),
    (
        "light_blue_wool",
        [
            "light_blue_bed",
            "light_blue_bed_1",
            "light_blue_bed_2",
            "light_blue_bed_3",
            "light_blue_bed_4",
            "light_blue_bed_5",
            "light_blue_bed_6",
            "light_blue_bed_7",
        ],
    ),
    (
        "blue_wool",
        [
            "blue_bed",
            "blue_bed_1",
            "blue_bed_2",
            "blue_bed_3",
            "blue_bed_4",
            "blue_bed_5",
            "blue_bed_6",
            "blue_bed_7",
        ],
    ),
    (
        "purple_wool",
        [
            "purple_bed",
            "purple_bed_1",
            "purple_bed_2",
            "purple_bed_3",
            "purple_bed_4",
            "purple_bed_5",
            "purple_bed_6",
            "purple_bed_7",
        ],
    ),
    (
        "magenta_wool",
        [
            "magenta_bed",
            "magenta_bed_1",
            "magenta_bed_2",
            "magenta_bed_3",
            "magenta_bed_4",
            "magenta_bed_5",
            "magenta_bed_6",
            "magenta_bed_7",
        ],
    ),
    (
        "pink_wool",
        [
            "pink_bed",
            "pink_bed_1",
            "pink_bed_2",
            "pink_bed_3",
            "pink_bed_4",
            "pink_bed_5",
            "pink_bed_6",
            "pink_bed_7",
        ],
    ),
];

/// The stairs: 20 materials (`STAIR_BASES`), each with 8 states: facing (south, north, east, west, in that order)
/// times half (bottom, then top = upside down). The first state of each material is the item: a bag holds the south
/// bottom stair, and a break drops it. The corner shape is not an id: it comes from the neighbours (`stairs`).
pub const STAIR_BASES: [&str; 44] = [
    "plank",
    "birch_plank",
    "dark_plank",
    "spruce_plank",
    "maple_plank",
    "acacia_plank",
    "willow_plank",
    "palm_plank",
    "cherry_plank",
    "cobble",
    "stone",
    "tile",
    "thatch",
    "dark_stone",
    "granite",
    "andesite",
    "slate",
    "diorite",
    "calcite",
    "path",
    "gravel",
    "polished_andesite",
    "polished_granite",
    "polished_diorite",
    "stone_brick",
    "sandstone",
    "basalt",
    "smooth_basalt",
    "deepslate",
    "smooth_deepslate",
    "deepslate_tiles",
    "deepslate_bricks",
    "tuff",
    "polished_tuff",
    "tuff_bricks",
    "gravel_bricks",
    "smooth_sandstone",
    "sandstone_tiles",
    "sandstone_bricks",
    "mossy_stone_brick",
    "red_sandstone",
    "smooth_red_sandstone",
    "red_sandstone_tiles",
    "red_sandstone_bricks",
];
/// Stair block names, `STAIR_STATES` per material in the order of `STAIR_BASES`.
pub(crate) const STAIR_NAMES: [&str; 352] = [
    "plank_stair_south",
    "plank_stair_south_top",
    "plank_stair_north",
    "plank_stair_north_top",
    "plank_stair_east",
    "plank_stair_east_top",
    "plank_stair_west",
    "plank_stair_west_top",
    "birch_plank_stair_south",
    "birch_plank_stair_south_top",
    "birch_plank_stair_north",
    "birch_plank_stair_north_top",
    "birch_plank_stair_east",
    "birch_plank_stair_east_top",
    "birch_plank_stair_west",
    "birch_plank_stair_west_top",
    "dark_plank_stair_south",
    "dark_plank_stair_south_top",
    "dark_plank_stair_north",
    "dark_plank_stair_north_top",
    "dark_plank_stair_east",
    "dark_plank_stair_east_top",
    "dark_plank_stair_west",
    "dark_plank_stair_west_top",
    "spruce_plank_stair_south",
    "spruce_plank_stair_south_top",
    "spruce_plank_stair_north",
    "spruce_plank_stair_north_top",
    "spruce_plank_stair_east",
    "spruce_plank_stair_east_top",
    "spruce_plank_stair_west",
    "spruce_plank_stair_west_top",
    "maple_plank_stair_south",
    "maple_plank_stair_south_top",
    "maple_plank_stair_north",
    "maple_plank_stair_north_top",
    "maple_plank_stair_east",
    "maple_plank_stair_east_top",
    "maple_plank_stair_west",
    "maple_plank_stair_west_top",
    "acacia_plank_stair_south",
    "acacia_plank_stair_south_top",
    "acacia_plank_stair_north",
    "acacia_plank_stair_north_top",
    "acacia_plank_stair_east",
    "acacia_plank_stair_east_top",
    "acacia_plank_stair_west",
    "acacia_plank_stair_west_top",
    "willow_plank_stair_south",
    "willow_plank_stair_south_top",
    "willow_plank_stair_north",
    "willow_plank_stair_north_top",
    "willow_plank_stair_east",
    "willow_plank_stair_east_top",
    "willow_plank_stair_west",
    "willow_plank_stair_west_top",
    "palm_plank_stair_south",
    "palm_plank_stair_south_top",
    "palm_plank_stair_north",
    "palm_plank_stair_north_top",
    "palm_plank_stair_east",
    "palm_plank_stair_east_top",
    "palm_plank_stair_west",
    "palm_plank_stair_west_top",
    "cherry_plank_stair_south",
    "cherry_plank_stair_south_top",
    "cherry_plank_stair_north",
    "cherry_plank_stair_north_top",
    "cherry_plank_stair_east",
    "cherry_plank_stair_east_top",
    "cherry_plank_stair_west",
    "cherry_plank_stair_west_top",
    "cobble_stair_south",
    "cobble_stair_south_top",
    "cobble_stair_north",
    "cobble_stair_north_top",
    "cobble_stair_east",
    "cobble_stair_east_top",
    "cobble_stair_west",
    "cobble_stair_west_top",
    "stone_stair_south",
    "stone_stair_south_top",
    "stone_stair_north",
    "stone_stair_north_top",
    "stone_stair_east",
    "stone_stair_east_top",
    "stone_stair_west",
    "stone_stair_west_top",
    "tile_stair_south",
    "tile_stair_south_top",
    "tile_stair_north",
    "tile_stair_north_top",
    "tile_stair_east",
    "tile_stair_east_top",
    "tile_stair_west",
    "tile_stair_west_top",
    "thatch_stair_south",
    "thatch_stair_south_top",
    "thatch_stair_north",
    "thatch_stair_north_top",
    "thatch_stair_east",
    "thatch_stair_east_top",
    "thatch_stair_west",
    "thatch_stair_west_top",
    "dark_stone_stair_south",
    "dark_stone_stair_south_top",
    "dark_stone_stair_north",
    "dark_stone_stair_north_top",
    "dark_stone_stair_east",
    "dark_stone_stair_east_top",
    "dark_stone_stair_west",
    "dark_stone_stair_west_top",
    "granite_stair_south",
    "granite_stair_south_top",
    "granite_stair_north",
    "granite_stair_north_top",
    "granite_stair_east",
    "granite_stair_east_top",
    "granite_stair_west",
    "granite_stair_west_top",
    "andesite_stair_south",
    "andesite_stair_south_top",
    "andesite_stair_north",
    "andesite_stair_north_top",
    "andesite_stair_east",
    "andesite_stair_east_top",
    "andesite_stair_west",
    "andesite_stair_west_top",
    "slate_stair_south",
    "slate_stair_south_top",
    "slate_stair_north",
    "slate_stair_north_top",
    "slate_stair_east",
    "slate_stair_east_top",
    "slate_stair_west",
    "slate_stair_west_top",
    "diorite_stair_south",
    "diorite_stair_south_top",
    "diorite_stair_north",
    "diorite_stair_north_top",
    "diorite_stair_east",
    "diorite_stair_east_top",
    "diorite_stair_west",
    "diorite_stair_west_top",
    "calcite_stair_south",
    "calcite_stair_south_top",
    "calcite_stair_north",
    "calcite_stair_north_top",
    "calcite_stair_east",
    "calcite_stair_east_top",
    "calcite_stair_west",
    "calcite_stair_west_top",
    "path_stair_south",
    "path_stair_south_top",
    "path_stair_north",
    "path_stair_north_top",
    "path_stair_east",
    "path_stair_east_top",
    "path_stair_west",
    "path_stair_west_top",
    "gravel_stair_south",
    "gravel_stair_south_top",
    "gravel_stair_north",
    "gravel_stair_north_top",
    "gravel_stair_east",
    "gravel_stair_east_top",
    "gravel_stair_west",
    "gravel_stair_west_top",
    "polished_andesite_stair_south",
    "polished_andesite_stair_south_top",
    "polished_andesite_stair_north",
    "polished_andesite_stair_north_top",
    "polished_andesite_stair_east",
    "polished_andesite_stair_east_top",
    "polished_andesite_stair_west",
    "polished_andesite_stair_west_top",
    "polished_granite_stair_south",
    "polished_granite_stair_south_top",
    "polished_granite_stair_north",
    "polished_granite_stair_north_top",
    "polished_granite_stair_east",
    "polished_granite_stair_east_top",
    "polished_granite_stair_west",
    "polished_granite_stair_west_top",
    "polished_diorite_stair_south",
    "polished_diorite_stair_south_top",
    "polished_diorite_stair_north",
    "polished_diorite_stair_north_top",
    "polished_diorite_stair_east",
    "polished_diorite_stair_east_top",
    "polished_diorite_stair_west",
    "polished_diorite_stair_west_top",
    "stone_brick_stair_south",
    "stone_brick_stair_south_top",
    "stone_brick_stair_north",
    "stone_brick_stair_north_top",
    "stone_brick_stair_east",
    "stone_brick_stair_east_top",
    "stone_brick_stair_west",
    "stone_brick_stair_west_top",
    "sandstone_stair_south",
    "sandstone_stair_south_top",
    "sandstone_stair_north",
    "sandstone_stair_north_top",
    "sandstone_stair_east",
    "sandstone_stair_east_top",
    "sandstone_stair_west",
    "sandstone_stair_west_top",
    "basalt_stair_south",
    "basalt_stair_south_top",
    "basalt_stair_north",
    "basalt_stair_north_top",
    "basalt_stair_east",
    "basalt_stair_east_top",
    "basalt_stair_west",
    "basalt_stair_west_top",
    "smooth_basalt_stair_south",
    "smooth_basalt_stair_south_top",
    "smooth_basalt_stair_north",
    "smooth_basalt_stair_north_top",
    "smooth_basalt_stair_east",
    "smooth_basalt_stair_east_top",
    "smooth_basalt_stair_west",
    "smooth_basalt_stair_west_top",
    "deepslate_stair_south",
    "deepslate_stair_south_top",
    "deepslate_stair_north",
    "deepslate_stair_north_top",
    "deepslate_stair_east",
    "deepslate_stair_east_top",
    "deepslate_stair_west",
    "deepslate_stair_west_top",
    "smooth_deepslate_stair_south",
    "smooth_deepslate_stair_south_top",
    "smooth_deepslate_stair_north",
    "smooth_deepslate_stair_north_top",
    "smooth_deepslate_stair_east",
    "smooth_deepslate_stair_east_top",
    "smooth_deepslate_stair_west",
    "smooth_deepslate_stair_west_top",
    "deepslate_tiles_stair_south",
    "deepslate_tiles_stair_south_top",
    "deepslate_tiles_stair_north",
    "deepslate_tiles_stair_north_top",
    "deepslate_tiles_stair_east",
    "deepslate_tiles_stair_east_top",
    "deepslate_tiles_stair_west",
    "deepslate_tiles_stair_west_top",
    "deepslate_bricks_stair_south",
    "deepslate_bricks_stair_south_top",
    "deepslate_bricks_stair_north",
    "deepslate_bricks_stair_north_top",
    "deepslate_bricks_stair_east",
    "deepslate_bricks_stair_east_top",
    "deepslate_bricks_stair_west",
    "deepslate_bricks_stair_west_top",
    "tuff_stair_south",
    "tuff_stair_south_top",
    "tuff_stair_north",
    "tuff_stair_north_top",
    "tuff_stair_east",
    "tuff_stair_east_top",
    "tuff_stair_west",
    "tuff_stair_west_top",
    "polished_tuff_stair_south",
    "polished_tuff_stair_south_top",
    "polished_tuff_stair_north",
    "polished_tuff_stair_north_top",
    "polished_tuff_stair_east",
    "polished_tuff_stair_east_top",
    "polished_tuff_stair_west",
    "polished_tuff_stair_west_top",
    "tuff_bricks_stair_south",
    "tuff_bricks_stair_south_top",
    "tuff_bricks_stair_north",
    "tuff_bricks_stair_north_top",
    "tuff_bricks_stair_east",
    "tuff_bricks_stair_east_top",
    "tuff_bricks_stair_west",
    "tuff_bricks_stair_west_top",
    "gravel_bricks_stair_south",
    "gravel_bricks_stair_south_top",
    "gravel_bricks_stair_north",
    "gravel_bricks_stair_north_top",
    "gravel_bricks_stair_east",
    "gravel_bricks_stair_east_top",
    "gravel_bricks_stair_west",
    "gravel_bricks_stair_west_top",
    "smooth_sandstone_stair_south",
    "smooth_sandstone_stair_south_top",
    "smooth_sandstone_stair_north",
    "smooth_sandstone_stair_north_top",
    "smooth_sandstone_stair_east",
    "smooth_sandstone_stair_east_top",
    "smooth_sandstone_stair_west",
    "smooth_sandstone_stair_west_top",
    "sandstone_tiles_stair_south",
    "sandstone_tiles_stair_south_top",
    "sandstone_tiles_stair_north",
    "sandstone_tiles_stair_north_top",
    "sandstone_tiles_stair_east",
    "sandstone_tiles_stair_east_top",
    "sandstone_tiles_stair_west",
    "sandstone_tiles_stair_west_top",
    "sandstone_bricks_stair_south",
    "sandstone_bricks_stair_south_top",
    "sandstone_bricks_stair_north",
    "sandstone_bricks_stair_north_top",
    "sandstone_bricks_stair_east",
    "sandstone_bricks_stair_east_top",
    "sandstone_bricks_stair_west",
    "sandstone_bricks_stair_west_top",
    "mossy_stone_brick_stair_south",
    "mossy_stone_brick_stair_south_top",
    "mossy_stone_brick_stair_north",
    "mossy_stone_brick_stair_north_top",
    "mossy_stone_brick_stair_east",
    "mossy_stone_brick_stair_east_top",
    "mossy_stone_brick_stair_west",
    "mossy_stone_brick_stair_west_top",
    "red_sandstone_stair_south",
    "red_sandstone_stair_south_top",
    "red_sandstone_stair_north",
    "red_sandstone_stair_north_top",
    "red_sandstone_stair_east",
    "red_sandstone_stair_east_top",
    "red_sandstone_stair_west",
    "red_sandstone_stair_west_top",
    "smooth_red_sandstone_stair_south",
    "smooth_red_sandstone_stair_south_top",
    "smooth_red_sandstone_stair_north",
    "smooth_red_sandstone_stair_north_top",
    "smooth_red_sandstone_stair_east",
    "smooth_red_sandstone_stair_east_top",
    "smooth_red_sandstone_stair_west",
    "smooth_red_sandstone_stair_west_top",
    "red_sandstone_tiles_stair_south",
    "red_sandstone_tiles_stair_south_top",
    "red_sandstone_tiles_stair_north",
    "red_sandstone_tiles_stair_north_top",
    "red_sandstone_tiles_stair_east",
    "red_sandstone_tiles_stair_east_top",
    "red_sandstone_tiles_stair_west",
    "red_sandstone_tiles_stair_west_top",
    "red_sandstone_bricks_stair_south",
    "red_sandstone_bricks_stair_south_top",
    "red_sandstone_bricks_stair_north",
    "red_sandstone_bricks_stair_north_top",
    "red_sandstone_bricks_stair_east",
    "red_sandstone_bricks_stair_east_top",
    "red_sandstone_bricks_stair_west",
    "red_sandstone_bricks_stair_west_top",
];
/// How many states a material's stairs have.
pub const STAIR_STATES: usize = 8;
/// The first stair id: the stairs are the last block ids (`build` appends them after the crops).
pub const FIRST_STAIR_ID: usize = TOTAL_BEFORE_STAIRS;
/// The glass pane, last of all (`panes`): one id.
pub const PANE: &str = "glass_pane";

/// Trapdoors: one row per wood (the same eight as `DOORS`, in the same order), sixteen states each: open or closed
/// times bottom or top half times the side the hinge is on (`trapdoors`). State 0 is the item and what a break drops.
/// They come after the container states, so no id above moves. A new wood adds a row here and one to `DOORS`.
macro_rules! trapdoor_names {
    ($w:literal) => {
        [
            concat!($w, "_trapdoor"),
            concat!($w, "_trapdoor_1"),
            concat!($w, "_trapdoor_2"),
            concat!($w, "_trapdoor_3"),
            concat!($w, "_trapdoor_4"),
            concat!($w, "_trapdoor_5"),
            concat!($w, "_trapdoor_6"),
            concat!($w, "_trapdoor_7"),
            concat!($w, "_trapdoor_8"),
            concat!($w, "_trapdoor_9"),
            concat!($w, "_trapdoor_10"),
            concat!($w, "_trapdoor_11"),
            concat!($w, "_trapdoor_12"),
            concat!($w, "_trapdoor_13"),
            concat!($w, "_trapdoor_14"),
            concat!($w, "_trapdoor_15"),
        ]
    };
}
pub const TRAPDOORS: [(&str, [&str; 16]); 9] = [
    ("plank", trapdoor_names!("oak")),
    ("birch_plank", trapdoor_names!("birch")),
    ("dark_plank", trapdoor_names!("dark_oak")),
    ("spruce_plank", trapdoor_names!("spruce")),
    ("maple_plank", trapdoor_names!("maple")),
    ("acacia_plank", trapdoor_names!("acacia")),
    ("willow_plank", trapdoor_names!("willow")),
    ("palm_plank", trapdoor_names!("palm")),
    ("cherry_plank", trapdoor_names!("cherry")),
];

/// Signs: one row per wood, eight states each: standing or on a wall, times the side (`signs`). State 0 is the item.
macro_rules! sign_names {
    ($w:literal) => {
        [
            concat!($w, "_sign"),
            concat!($w, "_sign_1"),
            concat!($w, "_sign_2"),
            concat!($w, "_sign_3"),
            concat!($w, "_sign_4"),
            concat!($w, "_sign_5"),
            concat!($w, "_sign_6"),
            concat!($w, "_sign_7"),
        ]
    };
}
pub const SIGNS: [(&str, [&str; 8]); 9] = [
    ("plank", sign_names!("oak")),
    ("birch_plank", sign_names!("birch")),
    ("dark_plank", sign_names!("dark_oak")),
    ("spruce_plank", sign_names!("spruce")),
    ("maple_plank", sign_names!("maple")),
    ("acacia_plank", sign_names!("acacia")),
    ("willow_plank", sign_names!("willow")),
    ("palm_plank", sign_names!("palm")),
    ("cherry_plank", sign_names!("cherry")),
];

const fn sign_def(w: usize, i: usize) -> BlockDef {
    BlockDef {
        name: SIGNS[w].1[i],
        shape: Shape::Model,
        solid: false,
        hardness: Some(0.6),
        ..base_def(SIGNS[w].0)
    }
}

macro_rules! banner_names {
    ($c:literal) => {
        [
            concat!($c, "_banner"),
            concat!($c, "_banner_1"),
            concat!($c, "_banner_2"),
            concat!($c, "_banner_3"),
            concat!($c, "_banner_4"),
            concat!($c, "_banner_5"),
            concat!($c, "_banner_6"),
            concat!($c, "_banner_7"),
        ]
    };
}
/// The banners (13 Dec 2026), last of all after the carpets: sixteen cloth colours in `WOOL_DEFS` order, eight states
/// each (`banners::Banner`: standing or on a wall, four facings). State 0 is the item. Both cells of a banner hold the
/// same state; the upper one is the cell whose block below is the same banner (as doors do it).
pub const BANNERS: [(usize, [&str; 8]); 16] = [
    (0, banner_names!("white")),
    (1, banner_names!("light_gray")),
    (2, banner_names!("gray")),
    (3, banner_names!("black")),
    (4, banner_names!("brown")),
    (5, banner_names!("red")),
    (6, banner_names!("orange")),
    (7, banner_names!("yellow")),
    (8, banner_names!("lime")),
    (9, banner_names!("green")),
    (10, banner_names!("cyan")),
    (11, banner_names!("light_blue")),
    (12, banner_names!("blue")),
    (13, banner_names!("purple")),
    (14, banner_names!("magenta")),
    (15, banner_names!("pink")),
];

const fn banner_def(c: usize, i: usize) -> BlockDef {
    BlockDef {
        name: BANNERS[c].1[i],
        shape: Shape::Model,
        solid: false,
        hardness: Some(0.4),
        ..WOOL_DEFS[BANNERS[c].0]
    }
}

const fn trapdoor_def(w: usize, i: usize) -> BlockDef {
    BlockDef {
        name: TRAPDOORS[w].1[i],
        shape: Shape::Model,
        solid: false,
        ..base_def(TRAPDOORS[w].0)
    }
}

/// Fence gates: one row per wood, six states each (`fence_gates`): two shut, four open. State 0 is the item.
macro_rules! gate_names {
    ($w:literal) => {
        [
            concat!($w, "_fence_gate"),
            concat!($w, "_fence_gate_1"),
            concat!($w, "_fence_gate_2"),
            concat!($w, "_fence_gate_3"),
            concat!($w, "_fence_gate_4"),
            concat!($w, "_fence_gate_5"),
        ]
    };
}
pub const FENCE_GATES: [(&str, [&str; 6]); 9] = [
    ("plank", gate_names!("oak")),
    ("birch_plank", gate_names!("birch")),
    ("dark_plank", gate_names!("dark_oak")),
    ("spruce_plank", gate_names!("spruce")),
    ("maple_plank", gate_names!("maple")),
    ("acacia_plank", gate_names!("acacia")),
    ("willow_plank", gate_names!("willow")),
    ("palm_plank", gate_names!("palm")),
    ("cherry_plank", gate_names!("cherry")),
];

const fn fence_gate_def(w: usize, i: usize) -> BlockDef {
    BlockDef {
        name: FENCE_GATES[w].1[i],
        shape: Shape::Model,
        solid: false,
        ..base_def(FENCE_GATES[w].0)
    }
}

const TOTAL: usize = TOTAL_BEFORE_STAIRS
    + STAIR_BASES.len() * STAIR_STATES
    + 1
    + TERRAIN2_DEFS.len()
    + TERRAIN2_SLABS.len() * 2
    + STATION_DEFS.len()
    + WOOL_DEFS.len()
    + BEDS.len() * 8
    + 1 // anvil_z
    + STATE_DEFS.len() // the container states
    + NATURE_DEFS.len() // the new leaves, ground carpets and moss
    + TRAPDOORS.len() * 16 // the trapdoors
    + SIGNS.len() * 8 // the signs
    + POLISH_DEFS.len() // polished stones and stone bricks
    + POLISH_SLABS.len() * 2
    + WALLS.len() // the stone walls
    + CACTUS_DEFS.len() // the cactus
    + CANE_DEFS.len() // the sugarcane
    + FLOWER_DEFS.len() // the flowers that are their own block
    + FERN_DEFS.len() // the ferns and the double-tall plants
    + CARPET_DEFS.len() // the wool carpets
    + BONE_DEFS.len() // the bone block
    + BANNERS.len() * 8 // the banners
    + SNOW_LAYERS.len() // the snow layers
    + BUSH_DEFS.len() // the cherry bush stages
    + SAPLING_DEFS.len() // the saplings
    + LEAF_DEFS.len() // the birch, acacia and willow leaves
    + HARVEST_DEFS.len() // barley and the bales
    + STORAGE.len() // the ore and ingot storage blocks
    + FURNACE_FACE_NAMES.len() // the furnace turned to face each way
    + crate::barrel::BARREL.len() // the barrel and its open states
    + crate::ladder::LADDER.len() // the ladder on each wall
    + crate::cooking::FACING_NAMES.len() // the cooking stations in four facings
    + crate::villagers::stations::FACING_NAMES.len() // the villager job blocks in four facings
    + FENCE_GATES.len() * 6 // the fence gates
    + crate::chains::CHAIN.len() // the chain in six states
    + crate::candles::CANDLES.len() * 8 // the candles: 17 waxes, one to four, unlit and lit
    + ROOT_CROP_DEFS.len() // the carrot and potato stages
    + crate::cake::NAMES.len() // the carrot cake's and the cherry pie's four states each
    + WILD_DEFS.len() // dry grass and the red shrub
    + crate::plates::COUNT // the pressure plates
    + crate::garden_blocks::COUNT // the Garden's models and rich soil
    + crate::flower_pots::COUNT // the flower pots: the empty pot and each potted plant
    + TORCH_DEFS.len() // the torch
    + STAINED_GLASS.len() * 2
    + DAMP_DEFS.len(); // the stained glass and panes, last of all

const fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The hand-written block called `name`. Panics at build time if there is none, so a typo in a table above fails to
/// compile.
const fn base_def(name: &str) -> BlockDef {
    let mut i = 0;
    while i < BASE_DEFS.len() {
        if same_name(BASE_DEFS[i].name, name) {
            return BASE_DEFS[i];
        }
        i += 1;
    }
    let mut i = 0;
    while i < WOOD_DEFS.len() {
        if same_name(WOOD_DEFS[i].name, name) {
            return WOOD_DEFS[i];
        }
        i += 1;
    }
    let mut i = 0;
    while i < TERRAIN_DEFS.len() {
        if same_name(TERRAIN_DEFS[i].name, name) {
            return TERRAIN_DEFS[i];
        }
        i += 1;
    }
    let mut i = 0;
    while i < TERRAIN2_DEFS.len() {
        if same_name(TERRAIN2_DEFS[i].name, name) {
            return TERRAIN2_DEFS[i];
        }
        i += 1;
    }
    let mut i = 0;
    while i < POLISH_DEFS.len() {
        if same_name(POLISH_DEFS[i].name, name) {
            return POLISH_DEFS[i];
        }
        i += 1;
    }
    panic!("a slab, fence or stair names a block that is not in the table")
}

/// The table's layout (ids only ever grow at the end): the base blocks, the first set's slabs and fences, the
/// species logs and planks, then the slabs and fences of those woods.
const fn build() -> [BlockDef; TOTAL] {
    let mut out = [BASE_DEFS[0]; TOTAL];
    let mut at = 0;
    while at < BASE_DEFS.len() {
        out[at] = BASE_DEFS[at];
        at += 1;
    }
    let mut n = 0;
    while n < SLABS.len() {
        if n == FIRST_SLABS {
            // The first set's fences, then the woods, come before the new slabs.
            let mut f = 0;
            while f < FIRST_FENCES {
                out[at] = fence_def(f);
                at += 1;
                f += 1;
            }
            let mut w = 0;
            while w < WOOD_DEFS.len() {
                out[at] = WOOD_DEFS[w];
                at += 1;
                w += 1;
            }
        }
        let base = base_def(SLABS[n].0);
        out[at] = BlockDef {
            name: SLABS[n].1,
            shape: Shape::Slab { top: false },
            ..base
        };
        out[at + 1] = BlockDef {
            name: SLABS[n].2,
            shape: Shape::Slab { top: true },
            ..base
        };
        at += 2;
        n += 1;
    }
    let mut f = FIRST_FENCES;
    while f < FENCES.len() {
        out[at] = fence_def(f);
        at += 1;
        f += 1;
    }
    // The axis variants of the logs, last, so every id above keeps its number.
    let mut g = 0;
    while g < AXIS_LOGS.len() {
        let base = base_def(AXIS_LOGS[g].0);
        out[at] = BlockDef {
            name: AXIS_LOGS[g].1,
            ..base
        };
        out[at + 1] = BlockDef {
            name: AXIS_LOGS[g].2,
            ..base
        };
        at += 2;
        g += 1;
    }
    let mut h = 0;
    while h < FARM_DEFS.len() {
        out[at] = FARM_DEFS[h];
        at += 1;
        h += 1;
    }
    let mut c = 0;
    while c < CROP_DEFS.len() {
        out[at] = CROP_DEFS[c];
        at += 1;
        c += 1;
    }
    let mut t = 0;
    while t < TERRAIN_DEFS.len() {
        out[at] = TERRAIN_DEFS[t];
        at += 1;
        t += 1;
    }
    let mut ts = 0;
    while ts < TERRAIN_SLABS.len() {
        out[at] = BlockDef {
            name: TERRAIN_SLABS[ts].1,
            shape: Shape::Slab { top: false },
            ..TERRAIN_DEFS[ts]
        };
        out[at + 1] = BlockDef {
            name: TERRAIN_SLABS[ts].2,
            shape: Shape::Slab { top: true },
            ..TERRAIN_DEFS[ts]
        };
        at += 2;
        ts += 1;
    }
    let mut w = 0;
    while w < DOORS.len() {
        let mut i = 0;
        while i < 8 {
            out[at] = door_def(w, i);
            at += 1;
            i += 1;
        }
        w += 1;
    }
    // The stairs, last: a model the body walks through, drawn by the prop layer, solid for nothing.
    let mut k = 0;
    while k < STAIR_NAMES.len() {
        out[at] = BlockDef {
            name: STAIR_NAMES[k],
            shape: Shape::Model,
            solid: false,
            ..base_def(STAIR_BASES[k / STAIR_STATES])
        };
        at += 1;
        k += 1;
    }
    out[at] = pane_def();
    at += 1;
    let mut t = 0;
    while t < TERRAIN2_DEFS.len() {
        out[at] = TERRAIN2_DEFS[t];
        at += 1;
        t += 1;
    }
    let mut ts = 0;
    while ts < TERRAIN2_SLABS.len() {
        out[at] = BlockDef {
            name: TERRAIN2_SLABS[ts].1,
            shape: Shape::Slab { top: false },
            ..TERRAIN2_DEFS[ts]
        };
        out[at + 1] = BlockDef {
            name: TERRAIN2_SLABS[ts].2,
            shape: Shape::Slab { top: true },
            ..TERRAIN2_DEFS[ts]
        };
        at += 2;
        ts += 1;
    }
    let mut st = 0;
    while st < STATION_DEFS.len() {
        out[at] = STATION_DEFS[st];
        at += 1;
        st += 1;
    }
    // Wool, then the beds, last of all.
    let mut c = 0;
    while c < WOOL_DEFS.len() {
        out[at] = WOOL_DEFS[c];
        at += 1;
        c += 1;
    }
    let mut c = 0;
    while c < BEDS.len() {
        let mut i = 0;
        while i < 8 {
            out[at] = bed_def(c, i);
            at += 1;
            i += 1;
        }
        c += 1;
    }
    out[at] = ANVIL_Z_DEF;
    at += 1;
    let mut st = 0;
    while st < STATE_DEFS.len() {
        out[at] = STATE_DEFS[st];
        at += 1;
        st += 1;
    }
    let mut n = 0;
    while n < NATURE_DEFS.len() {
        out[at] = NATURE_DEFS[n];
        at += 1;
        n += 1;
    }
    let mut w = 0;
    while w < TRAPDOORS.len() {
        let mut i = 0;
        while i < 16 {
            out[at] = trapdoor_def(w, i);
            at += 1;
            i += 1;
        }
        w += 1;
    }
    let mut w = 0;
    while w < SIGNS.len() {
        let mut i = 0;
        while i < 8 {
            out[at] = sign_def(w, i);
            at += 1;
            i += 1;
        }
        w += 1;
    }
    let mut p = 0;
    while p < POLISH_DEFS.len() {
        out[at] = POLISH_DEFS[p];
        at += 1;
        p += 1;
    }
    let mut ps = 0;
    while ps < POLISH_SLABS.len() {
        out[at] = BlockDef {
            name: POLISH_SLABS[ps].1,
            shape: Shape::Slab { top: false },
            ..POLISH_DEFS[ps]
        };
        out[at + 1] = BlockDef {
            name: POLISH_SLABS[ps].2,
            shape: Shape::Slab { top: true },
            ..POLISH_DEFS[ps]
        };
        at += 2;
        ps += 1;
    }
    let mut w = 0;
    while w < WALLS.len() {
        out[at] = wall_def(w);
        at += 1;
        w += 1;
    }
    let mut c = 0;
    while c < CACTUS_DEFS.len() {
        out[at] = CACTUS_DEFS[c];
        at += 1;
        c += 1;
    }
    let mut sc = 0;
    while sc < CANE_DEFS.len() {
        out[at] = CANE_DEFS[sc];
        at += 1;
        sc += 1;
    }
    let mut f = 0;
    while f < FLOWER_DEFS.len() {
        out[at] = FLOWER_DEFS[f];
        at += 1;
        f += 1;
    }
    let mut fe = 0;
    while fe < FERN_DEFS.len() {
        out[at] = FERN_DEFS[fe];
        at += 1;
        fe += 1;
    }
    let mut k = 0;
    while k < CARPET_DEFS.len() {
        out[at] = CARPET_DEFS[k];
        at += 1;
        k += 1;
    }
    let mut b = 0;
    while b < BONE_DEFS.len() {
        out[at] = BONE_DEFS[b];
        at += 1;
        b += 1;
    }
    let mut c = 0;
    while c < BANNERS.len() {
        let mut i = 0;
        while i < 8 {
            out[at] = banner_def(c, i);
            at += 1;
            i += 1;
        }
        c += 1;
    }
    let mut l = 0;
    while l < SNOW_LAYERS.len() {
        out[at] = snow_layer_def(l);
        at += 1;
        l += 1;
    }
    let mut cb = 0;
    while cb < BUSH_DEFS.len() {
        out[at] = BUSH_DEFS[cb];
        at += 1;
        cb += 1;
    }
    let mut sp = 0;
    while sp < SAPLING_DEFS.len() {
        out[at] = SAPLING_DEFS[sp];
        at += 1;
        sp += 1;
    }
    let mut lf = 0;
    while lf < LEAF_DEFS.len() {
        out[at] = LEAF_DEFS[lf];
        at += 1;
        lf += 1;
    }
    let mut hv = 0;
    while hv < HARVEST_DEFS.len() {
        out[at] = HARVEST_DEFS[hv];
        at += 1;
        hv += 1;
    }
    let mut st = 0;
    while st < STORAGE.len() {
        out[at] = storage_def(st);
        at += 1;
        st += 1;
    }
    let mut ff = 0;
    while ff < FURNACE_FACE_NAMES.len() {
        out[at] = furnace_face_def(ff);
        at += 1;
        ff += 1;
    }
    let mut bs = 0;
    while bs < crate::barrel::BARREL.len() {
        out[at] = barrel_state_def(bs);
        at += 1;
        bs += 1;
    }
    let mut ls = 0;
    while ls < crate::ladder::LADDER.len() {
        out[at] = ladder_state_def(ls);
        at += 1;
        ls += 1;
    }
    let mut cs = 0;
    while cs < crate::cooking::FACING_NAMES.len() {
        out[at] = cooking_def(cs);
        at += 1;
        cs += 1;
    }
    let mut js = 0;
    while js < crate::villagers::stations::FACING_NAMES.len() {
        out[at] = job_station_def(js);
        at += 1;
        js += 1;
    }
    let mut gw = 0;
    while gw < FENCE_GATES.len() {
        let mut i = 0;
        while i < 6 {
            out[at] = fence_gate_def(gw, i);
            at += 1;
            i += 1;
        }
        gw += 1;
    }
    let mut ch = 0;
    while ch < crate::chains::CHAIN.len() {
        out[at] = chain_state_def(ch);
        at += 1;
        ch += 1;
    }
    let mut cw = 0;
    while cw < crate::candles::CANDLES.len() {
        let mut i = 0;
        while i < 8 {
            out[at] = candle_def(cw, i);
            at += 1;
            i += 1;
        }
        cw += 1;
    }
    let mut rc = 0;
    while rc < ROOT_CROP_DEFS.len() {
        out[at] = ROOT_CROP_DEFS[rc];
        at += 1;
        rc += 1;
    }
    let mut ck = 0;
    while ck < crate::cake::NAMES.len() {
        out[at] = cake_def(ck);
        at += 1;
        ck += 1;
    }
    let mut wd = 0;
    while wd < WILD_DEFS.len() {
        out[at] = WILD_DEFS[wd];
        at += 1;
        wd += 1;
    }
    let mut pl = 0;
    while pl < crate::plates::COUNT {
        out[at] = plate_def(pl);
        at += 1;
        pl += 1;
    }
    let mut gb = 0;
    while gb < crate::garden_blocks::COUNT {
        out[at] = garden_def(gb);
        at += 1;
        gb += 1;
    }
    let mut fp = 0;
    while fp < crate::flower_pots::COUNT {
        out[at] = pot_def(fp);
        at += 1;
        fp += 1;
    }
    let mut t = 0;
    while t < TORCH_DEFS.len() {
        out[at] = TORCH_DEFS[t];
        at += 1;
        t += 1;
    }
    let mut g = 0;
    while g < STAINED_GLASS.len() {
        out[at] = stained_glass_def(g);
        out[at + 1] = stained_pane_def(g);
        at += 2;
        g += 1;
    }
    out[at] = DAMP_DEFS[0];
    out
}

/// Stained glass (13 Dec 2026), last of all so no id above moves: sixteen glass cubes and sixteen glass panes, one pair
/// per wool colour in `WOOL_DEFS` order. A stained cube is a glass cube (the mesher marks it, `panes::register_shapes`)
/// in the wool's colour; a stained pane is a pane of that colour (`panes`).
pub const STAINED_GLASS: [&str; 16] = [
    "white_glass",
    "light_gray_glass",
    "gray_glass",
    "black_glass",
    "brown_glass",
    "red_glass",
    "orange_glass",
    "yellow_glass",
    "lime_glass",
    "green_glass",
    "cyan_glass",
    "light_blue_glass",
    "blue_glass",
    "purple_glass",
    "magenta_glass",
    "pink_glass",
];
pub const STAINED_PANES: [&str; 16] = [
    "white_glass_pane",
    "light_gray_glass_pane",
    "gray_glass_pane",
    "black_glass_pane",
    "brown_glass_pane",
    "red_glass_pane",
    "orange_glass_pane",
    "yellow_glass_pane",
    "lime_glass_pane",
    "green_glass_pane",
    "cyan_glass_pane",
    "light_blue_glass_pane",
    "blue_glass_pane",
    "purple_glass_pane",
    "magenta_glass_pane",
    "pink_glass_pane",
];

const fn stained_glass_def(c: usize) -> BlockDef {
    BlockDef {
        name: STAINED_GLASS[c],
        ..BlockDef::cube(STAINED_GLASS[c], WOOL_DEFS[c].color, 0.3, Material::Glass)
    }
}

const fn stained_pane_def(c: usize) -> BlockDef {
    BlockDef {
        name: STAINED_PANES[c],
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(STAINED_PANES[c], WOOL_DEFS[c].color, 0.3, Material::Glass)
    }
}

/// The torch (13 Dec 2026), last of all: a floor state (the item) and four wall states, `torch::TORCH`. A model the body
/// walks through; a plant by material, so it breaks by hand at once. The colour is what the far map and particles use.
const fn torch(name: &'static str) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        light: 12,
        ..BlockDef::cube(name, [244, 172, 86], 0.05, Material::Plant)
    }
}

pub const TORCH_DEFS: [BlockDef; 5] = [
    torch("torch"),
    torch("torch_wall_e"),
    torch("torch_wall_w"),
    torch("torch_wall_s"),
    torch("torch_wall_n"),
];

/// The flower pots (21 Dec 2026), last of all: the empty pot and one block for each potted plant (`flower_pots.rs`).
/// Fine-voxel floor models that are not solid to the mesher (the pot collides with its own box); the empty pot is the item.
const fn pot_def(i: usize) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(
            crate::flower_pots::NAMES[i],
            [190, 106, 74],
            0.4,
            Material::Stone,
        )
    }
}

/// The Garden's blocks (18 Dec 2026), last of all: nine fine-voxel models that are not solid to the mesher (their boxes
/// collide, `garden_blocks::groups`), then the rich soil cube (`garden_blocks.rs`).
const fn garden_def(i: usize) -> BlockDef {
    let c = crate::garden_blocks::COLORS[i];
    if i == crate::garden_blocks::NAMES.len() {
        return BlockDef::cube(crate::garden_blocks::RICH_SOIL, c, 0.6, Material::Earth);
    }
    BlockDef {
        shape: Shape::Model,
        solid: false,
        // The bloom lamp (index 13) is a light source.
        light: if i == 13 { 12 } else { 0 },
        ..BlockDef::cube(
            crate::garden_blocks::NAMES[i],
            c,
            if i == 14 || i == 12 {
                1.5
            } else if i == 3 {
                0.4
            } else {
                0.6
            },
            // Hedge, weeds, thornbush, bramble and sunflower are plants; boulder, sundial, channel stone.
            match i {
                3 | 7 | 8 | 16 | 18 => Material::Plant,
                10 | 12 | 14 | 19..=21 | 30..=33 => Material::Stone,
                22..=29 => Material::Plant,
                _ => Material::Wood,
            },
        )
    }
}

/// The pressure plates (17 Dec 2026), last of all: an up and a pressed state for each of nine woods, the stones of the
/// walls, gold and iron (`plates.rs`). Fine-voxel floor models that are not solid; the up state is the item.
const fn plate_def(i: usize) -> BlockDef {
    let (_, up, down) = crate::plates::PLATES[i / 2];
    let plate = i / 2;
    let (color, material) = if plate >= crate::plates::GOLD {
        ([226, 198, 96], Material::Metal)
    } else if plate < crate::plates::WOODS {
        ([176, 138, 84], Material::Wood)
    } else {
        ([150, 150, 160], Material::Stone)
    };
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(if i % 2 == 0 { up } else { down }, color, 0.5, material)
    }
}

/// The carrot cake's and the cherry pie's four states each (17 Dec 2026), after the root crops: fine-voxel models that are not solid (`cake.rs`). The
/// first state of each is the item.
const fn cake_def(i: usize) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(
            crate::cake::NAMES[i],
            if i < 4 { [220, 138, 66] } else { [158, 48, 74] },
            0.5,
            Material::Plant,
        )
    }
}

/// The root crops (17 Dec 2026), after the candles: the carrot's eight stages, then the potato's (`crops::Crop::Carrot`,
/// `crops::Crop::Potato`). Walk-through crops like wheat's, drawn as fine-voxel models (`crop_models`).
pub const ROOT_CROP_DEFS: [BlockDef; 40] = [
    plant("carrot_sprout", [96, 150, 70]),
    plant("carrot_seedling", [100, 154, 72]),
    plant("carrot_shoot", [104, 158, 72]),
    plant("carrot_leafy", [108, 160, 74]),
    plant("carrot_bushy", [112, 160, 74]),
    plant("carrot_shoulder", [180, 140, 70]),
    plant("carrot_swelling", [200, 130, 60]),
    plant("carrot_crop", [226, 124, 48]),
    plant("potato_sprout", [92, 140, 72]),
    plant("potato_seedling", [94, 142, 72]),
    plant("potato_shoot", [96, 144, 74]),
    plant("potato_vine", [98, 146, 74]),
    plant("potato_bushy", [100, 146, 76]),
    plant("potato_bud", [120, 150, 84]),
    plant("potato_flower", [150, 150, 130]),
    plant("potato_crop", [196, 166, 104]),
    // Rice (18 Dec 2026): the paddy crop's eight stages, after the roots (`crops::Crop::Rice`, `rice_models`).
    plant("rice_sprout", [150, 196, 108]),
    plant("rice_seedling", [128, 190, 90]),
    plant("rice_shoot", [104, 172, 78]),
    plant("rice_tillering", [92, 164, 68]),
    plant("rice_hill", [88, 158, 66]),
    plant("rice_heading", [128, 170, 84]),
    plant("rice_milk", [170, 176, 96]),
    plant("rice_crop", [214, 182, 84]),
    // Corn (18 Dec 2026): the tall casual crop's eight stages, after the rice (`crops::Crop::Corn`, `corn_models`).
    plant("corn_sprout", [150, 196, 90]),
    plant("corn_seedling", [120, 184, 70]),
    plant("corn_shoot", [96, 170, 62]),
    plant("corn_knee", [80, 160, 56]),
    plant("corn_tall", [74, 152, 52]),
    plant("corn_tassel", [96, 156, 60]),
    plant("corn_silk", [146, 170, 70]),
    plant("corn_crop", [214, 184, 72]),
    // Onion (18 Dec 2026): the low row crop's eight stages, after the corn (`crops::Crop::Onion`, `onion_models`).
    plant("onion_sprout", [164, 208, 104]),
    plant("onion_seedling", [140, 196, 88]),
    plant("onion_shoot", [116, 184, 76]),
    plant("onion_quills", [108, 174, 72]),
    plant("onion_bulbing", [108, 174, 72]),
    plant("onion_swelling", [108, 170, 72]),
    plant("onion_full", [120, 170, 76]),
    plant("onion_crop", [204, 150, 70]),
];

/// The plants of dry ground (17 Dec 2026), last of all: dry grass (deserts, beaches, dry steppe and highland tufts)
/// and the red shrub (deserts and steppe). Each is drawn in four model variants (`grass_models`).
pub const WILD_DEFS: [BlockDef; 2] = [
    plant("dry_grass", [214, 182, 98]),
    plant("red_shrub", [168, 52, 50]),
];

/// The candles (17 Dec 2026), last of all: natural wax then the sixteen dye colours, each one to four candles unlit
/// then lit (`candles.rs`). Fine-voxel models, walk-through, quick to break. The table colour is the wax.
const fn candle_def(w: usize, i: usize) -> BlockDef {
    let color = if w == 0 {
        [230, 211, 166]
    } else {
        WOOL_DEFS[w - 1].color
    };
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(crate::candles::CANDLES[w].1[i], color, 0.1, Material::Plant)
    }
}

/// The chain's six states (16 Dec 2026), last of all: a fine-voxel model block, not solid (`chains.rs`). The first
/// state is the item.
const fn chain_state_def(i: usize) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(
            crate::chains::CHAIN[i].0,
            [74, 87, 130],
            1.5,
            Material::Metal,
        )
    }
}

/// The cooking stations (15 Dec 2026), twelve ids last of all: the blast furnace and the smoker are cubes, the cutting
/// board is a fine-voxel model (`cooking.rs`).
const fn cooking_def(i: usize) -> BlockDef {
    let s = &crate::cooking::STATIONS[i / 4];
    let name = crate::cooking::FACING_NAMES[i];
    match s.shape {
        crate::cooking::Shape::Cube => BlockDef::cube(name, s.color, 3.0, Material::Stone),
        crate::cooking::Shape::Model => BlockDef {
            shape: Shape::Model,
            solid: false,
            ..BlockDef::cube(name, s.color, 0.8, Material::Wood)
        },
    }
}

/// The villager job blocks (15 Dec 2026), 28 ids last of all: seven fine-voxel models in four facings
/// (`villagers::stations`).
const fn job_station_def(i: usize) -> BlockDef {
    let s = &crate::villagers::stations::STATIONS[i / 4];
    let name = crate::villagers::stations::FACING_NAMES[i];
    let mat = if s.stone {
        Material::Stone
    } else {
        Material::Wood
    };
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(name, s.color, s.hardness, mat)
    }
}

/// Storage blocks for the ores and ingots (15 Dec 2026), appended after the bales: nine of an item pack into one block
/// and a block breaks back into nine (`gameplay/data.rs`). Each is a cube in its metal or stone colour; the art
/// (`block_art`) draws stacked bars for the metals and facets for the gems.
pub const STORAGE: [(&str, [u8; 3]); 14] = [
    ("iron_bars_block", [168, 170, 182]),
    ("iron_block", [200, 202, 212]),
    ("gold_bars_block", [212, 166, 60]),
    ("gold_block", [240, 196, 70]),
    ("coal_block", [36, 36, 42]),
    ("lapis_block", [58, 84, 196]),
    ("redspark_block", [214, 52, 64]),
    ("diamond_block", [96, 214, 214]),
    ("emerald_block", [48, 186, 108]),
    ("sunbrass_block", [222, 160, 70]),
    ("azure_steel_block", [70, 130, 210]),
    ("glow_steel_block", [120, 224, 200]),
    ("rime_diamond_block", [200, 240, 250]),
    ("verdant_block", [90, 170, 80]),
];

/// The furnace turned to face west, north and east (15 Dec 2026), after the storage blocks: shut, then lit. The base
/// `furnace` faces south and `furnace_lit` likewise (`STATE_DEFS`). The mouth is on the front face only
/// (`furnace_face`), so these are cubes like the base.
pub const FURNACE_FACE_NAMES: [&str; 6] = [
    "furnace_w",
    "furnace_n",
    "furnace_e",
    "furnace_lit_w",
    "furnace_lit_n",
    "furnace_lit_e",
];

const fn furnace_face_def(i: usize) -> BlockDef {
    if i < 3 {
        BlockDef::cube(FURNACE_FACE_NAMES[i], [98, 94, 92], 2.0, Material::Stone)
    } else {
        BlockDef {
            light: 13,
            ..BlockDef::cube(FURNACE_FACE_NAMES[i], [98, 94, 92], 2.0, Material::Stone)
        }
    }
}

/// The barrel's eight states and the ladder's four (15 Dec 2026), last of all: fine-voxel model blocks, so they are not
/// solid (`barrel`, `ladder`). The first barrel state is the item; the first ladder state is the item too (`ladder`,
/// on the north wall). Their models are in `barrel.rs` and `ladder.rs`.
const fn barrel_state_def(i: usize) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(
            crate::barrel::BARREL[i].0,
            [168, 118, 70],
            1.2,
            Material::Wood,
        )
    }
}

const fn ladder_state_def(i: usize) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(
            crate::ladder::LADDER[i].0,
            [150, 100, 58],
            0.6,
            Material::Wood,
        )
    }
}

/// One storage block (`STORAGE`): a cube, pick-broken like the ore it came from.
const fn storage_def(i: usize) -> BlockDef {
    let cube = BlockDef::cube(STORAGE[i].0, STORAGE[i].1, 3.0, Material::Metal);
    if i == 0 {
        // Iron bars (17 Dec 2026): a grate of rods that joins its neighbours, drawn by the prop layer (`iron_bars`).
        BlockDef {
            shape: Shape::Model,
            solid: false,
            ..cube
        }
    } else {
        cube
    }
}

/// The saplings (14 Dec 2026), last of all: a sprout and a young sapling for each tree kind (`saplings`). The sprout
/// is the item.
pub const SAPLING_NAMES: [&str; 18] = [
    "oak_sapling",
    "oak_sapling_grown",
    "birch_sapling",
    "birch_sapling_grown",
    "spruce_sapling",
    "spruce_sapling_grown",
    "giant_spruce_sapling",
    "giant_spruce_sapling_grown",
    "maple_sapling",
    "maple_sapling_grown",
    "cherry_sapling",
    "cherry_sapling_grown",
    "acacia_sapling",
    "acacia_sapling_grown",
    "willow_sapling",
    "willow_sapling_grown",
    "palm_sapling",
    "palm_sapling_grown",
];
pub const SAPLING_DEFS: [BlockDef; 18] = {
    let mut out = [bush_def("x"); 18];
    let mut i = 0;
    while i < 18 {
        out[i] = bush_def(SAPLING_NAMES[i]);
        i += 1;
    }
    out
};

/// The leaves of the birch, the acacia and the willow (14 Dec 2026), last of all: each has its own base and a lighter
/// shade, as the oak has. Every leaf item places one of its two at random (`leaf_types`).
pub const LEAF_DEFS: [BlockDef; 6] = [
    BlockDef::cube("birch_leaf", [146, 184, 68], 0.6, Material::Leaf),
    BlockDef::cube("birch_leaf_light", [172, 206, 90], 0.6, Material::Leaf),
    BlockDef::cube("acacia_leaf", [112, 146, 58], 0.6, Material::Leaf),
    BlockDef::cube("acacia_leaf_light", [136, 168, 74], 0.6, Material::Leaf),
    BlockDef::cube("willow_leaf", [104, 160, 98], 0.6, Material::Leaf),
    BlockDef::cube("willow_leaf_light", [128, 184, 118], 0.6, Material::Leaf),
];

/// A bale of straw: a full cube that lies along an axis like a log, quick to break, any tool.
const fn bale_def(name: &'static str, color: [u8; 3]) -> BlockDef {
    BlockDef::cube(name, color, 0.5, Material::Plant)
}

/// The bales and their lying variants, as `AXIS_LOGS` names the logs': upright, along x, along z (`logs::register`).
pub const BALES: [(&str, &str, &str); 2] = [
    ("hay_bale", "hay_bale_x", "hay_bale_z"),
    ("barley_bale", "barley_bale_x", "barley_bale_z"),
];

/// Barley and the bales (14 Dec 2026), last of all: barley's eight stages (walk-through crops like wheat's,
/// `crops::Crop::Barley`), then the hay bale and the barley bale, upright and lying along x and z.
pub const HARVEST_DEFS: [BlockDef; 14] = [
    plant("barley_sprout", [118, 150, 84]),
    plant("barley_seedling", [124, 156, 86]),
    plant("barley_shoot", [132, 160, 88]),
    plant("barley_stalk", [146, 164, 92]),
    plant("barley_joint", [168, 170, 104]),
    plant("barley_boot", [190, 180, 120]),
    plant("barley_flower", [206, 188, 132]),
    plant("barley_crop", [218, 198, 140]),
    bale_def("hay_bale", [222, 178, 86]),
    bale_def("barley_bale", [212, 192, 132]),
    bale_def("hay_bale_x", [222, 178, 86]),
    bale_def("hay_bale_z", [222, 178, 86]),
    bale_def("barley_bale_x", [212, 192, 132]),
    bale_def("barley_bale_z", [212, 192, 132]),
];

/// The cherry bush (14 Dec 2026), last of all: four stages, young to double cherries (`cherry_bush`). Models of fine
/// voxels, walked through, broken by hand at once.
pub const BUSH_DEFS: [BlockDef; 4] = [
    bush_def("cherry_bush_young"),
    bush_def("cherry_bush"),
    bush_def("cherry_bush_fruit"),
    bush_def("cherry_bush_ripe"),
];

const fn bush_def(name: &'static str) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        ..BlockDef::cube(name, [70, 128, 80], 0.2, Material::Plant)
    }
}

/// The snow layers (14 Dec 2026), last of all: one to seven eighths of a snow block, in thickness order. Each is cut
/// from the snow block (`terrane_core::block::mark_span_block`, `snow_layers`), so it wears the snow's art; eight make
/// the snow block itself. The first is the item.
pub const SNOW_LAYERS: [&str; 7] = [
    "snow_layer",
    "snow_layer_two",
    "snow_layer_three",
    "snow_layer_four",
    "snow_layer_five",
    "snow_layer_six",
    "snow_layer_seven",
];

const fn snow_layer_def(i: usize) -> BlockDef {
    BlockDef {
        name: SNOW_LAYERS[i],
        hardness: Some(0.15),
        ..base_def("snow")
    }
}

/// The bone block, last of all (14 Dec 2026): nine bone meal pressed together. Ridged strands up its sides and rings
/// on its ends (`block_art`). Nine bone meal come back out of it.
pub const BONE_DEFS: [BlockDef; 1] = [BlockDef::cube(
    "bone_block",
    [226, 218, 196],
    2.0,
    Material::Stone,
)];

/// The flowers that are a block of their own (13 Dec 2026), after the cactus so no id moves. Each wild flower is its own
/// item now, and breaking one gives that flower (`ground::plant_block`); each makes a dye (`dyes`). The older
/// `flower_yellow` (buttercup), `flower_blue` (cornflower), `poppy` and `rose` keep their ids. A flower's block is
/// drawn with the sprite of the same name (`item_look::plant_sprite`).
pub const FLOWER_DEFS: [BlockDef; 12] = [
    plant("daisy_white", [244, 235, 208]),
    plant("daisy_pink", [224, 143, 168]),
    plant("aster", [138, 112, 200]),
    plant("poppy_orange", [224, 122, 44]),
    plant("heather", [176, 112, 168]),
    plant("marigold", [242, 184, 60]),
    plant("sunflower", [242, 190, 60]),
    plant("lavender", [160, 130, 214]),
    plant("foxglove", [214, 130, 170]),
    plant("clover", [150, 190, 110]),
    plant("yarrow", [232, 217, 168]),
    plant("bluebell", [120, 168, 224]),
];

/// The ferns and the double-tall plants, each its own block so a picked one is what it looks like (the hover name and
/// the creative menu read the block's name). Drawn with the sprite named in `item_look::plant_sprite`. The three
/// tall ones are two blocks high: their prop reaches into the cell above (`DOUBLE_BLOCKS`).
pub const FERN_DEFS: [BlockDef; 6] = [
    plant("fern", [100, 140, 64]),
    plant("maple_fern", [155, 100, 62]),
    plant("bracken", [201, 106, 48]),
    plant("tall_fern", [100, 140, 64]),
    plant("tall_maple_fern", [155, 100, 62]),
    plant("double_tall_grass", [84, 150, 64]),
];

/// The plant blocks whose prop stands two blocks high, so the cell above must stay free.
pub const DOUBLE_BLOCKS: [&str; 3] = ["tall_fern", "tall_maple_fern", "double_tall_grass"];

/// The wool carpets, last of all: a walk-through plant drawn as a flat woven mat in the wool's colour
/// (`dyes::carpet_sprite`). The sixteen colours of `WOOL_DEFS`, in its order.
pub const CARPET_DEFS: [BlockDef; 16] = [
    plant("white_carpet", [232, 226, 214]),
    plant("light_gray_carpet", [176, 172, 180]),
    plant("gray_carpet", [116, 112, 128]),
    plant("black_carpet", [48, 42, 62]),
    plant("brown_carpet", [124, 84, 58]),
    plant("red_carpet", [178, 58, 60]),
    plant("orange_carpet", [220, 124, 54]),
    plant("yellow_carpet", [230, 190, 72]),
    plant("lime_carpet", [146, 188, 74]),
    plant("green_carpet", [80, 124, 60]),
    plant("cyan_carpet", [58, 144, 150]),
    plant("light_blue_carpet", [120, 170, 212]),
    plant("blue_carpet", [64, 86, 168]),
    plant("purple_carpet", [118, 72, 160]),
    plant("magenta_carpet", [180, 74, 158]),
    plant("pink_carpet", [224, 140, 162]),
];

/// The cactus (13 Dec 2026), last of all so no id above moves. A model 14/16 across and a block tall (`cactus`) that grows in desert sand
/// (`cactus::plant`, the world's own rule) and pricks whoever stands against it (`cactus::touching`). A plant by
/// material, so it breaks by hand in under a second, and it drops itself.
pub const CACTUS_DEFS: [BlockDef; 1] = [BlockDef {
    shape: Shape::Model,
    solid: false,
    ..BlockDef::cube("cactus", [74, 140, 82], 0.4, Material::Plant)
}];

/// The sugarcane (13 Dec 2026), after the cactus so no id above moves. A model of slim stalks a block tall
/// (`sugarcane`) that grows on shores (`terrane_core::reeds`) and is placed on sand, dirt or grass beside water. A plant
/// by material: it breaks by hand in under a second, and it drops itself.
pub const CANE_DEFS: [BlockDef; 1] = [BlockDef {
    shape: Shape::Model,
    solid: false,
    ..BlockDef::cube("sugarcane", [130, 190, 98], 0.3, Material::Plant)
}];

/// The dressed stones (Nate, 13 Dec 2026): the three polished rocks and stone bricks. They come before the walls, so no
/// id above moves; each can be a wall's material.
pub const POLISH_DEFS: [BlockDef; 23] = [
    BlockDef::cube("polished_andesite", [132, 130, 136], 2.0, Material::Stone),
    BlockDef::cube("polished_granite", [186, 158, 152], 2.0, Material::Stone),
    BlockDef::cube("polished_diorite", [208, 205, 210], 2.0, Material::Stone),
    BlockDef::cube("stone_brick", [134, 136, 146], 2.0, Material::Stone),
    BlockDef::cube("basalt", [74, 74, 88], 2.4, Material::Stone),
    BlockDef::cube("smooth_basalt", [84, 84, 98], 2.4, Material::Stone),
    BlockDef::cube("deepslate", [66, 68, 86], 3.0, Material::Stone),
    BlockDef::cube("smooth_deepslate", [76, 78, 98], 3.0, Material::Stone),
    BlockDef::cube("deepslate_tiles", [70, 72, 92], 3.0, Material::Stone),
    BlockDef::cube("deepslate_bricks", [72, 74, 94], 3.0, Material::Stone),
    BlockDef::cube("tuff", [112, 114, 104], 1.8, Material::Stone),
    BlockDef::cube("polished_tuff", [122, 124, 114], 1.8, Material::Stone),
    BlockDef::cube("tuff_bricks", [116, 118, 108], 1.8, Material::Stone),
    BlockDef::cube("gravel_bricks", [140, 135, 132], 1.6, Material::Stone),
    BlockDef::cube("smooth_sandstone", [222, 196, 144], 1.6, Material::Stone),
    BlockDef::cube("sandstone_tiles", [218, 190, 136], 1.6, Material::Stone),
    BlockDef::cube("sandstone_bricks", [220, 192, 138], 1.6, Material::Stone),
    BlockDef::cube("mossy_stone_brick", [128, 138, 132], 2.0, Material::Stone),
    BlockDef::cube("red_sandstone", [198, 112, 72], 1.6, Material::Stone),
    BlockDef::cube("smooth_red_sandstone", [206, 122, 80], 1.6, Material::Stone),
    BlockDef::cube("red_sandstone_tiles", [200, 114, 74], 1.6, Material::Stone),
    BlockDef::cube("red_sandstone_bricks", [202, 116, 76], 1.6, Material::Stone),
    BlockDef::cube("red_sand", [200, 116, 72], 0.6, Material::Sand),
];

/// The slabs of the dressed stones, after them: a real slab each (`carpentry` reads this list with `SLABS`).
pub const POLISH_SLABS: [(&str, &str, &str); 23] = [
    (
        "polished_andesite",
        "polished_andesite_slab",
        "polished_andesite_slab_top",
    ),
    (
        "polished_granite",
        "polished_granite_slab",
        "polished_granite_slab_top",
    ),
    (
        "polished_diorite",
        "polished_diorite_slab",
        "polished_diorite_slab_top",
    ),
    ("stone_brick", "stone_brick_slab", "stone_brick_slab_top"),
    ("basalt", "basalt_slab", "basalt_slab_top"),
    (
        "smooth_basalt",
        "smooth_basalt_slab",
        "smooth_basalt_slab_top",
    ),
    ("deepslate", "deepslate_slab", "deepslate_slab_top"),
    (
        "smooth_deepslate",
        "smooth_deepslate_slab",
        "smooth_deepslate_slab_top",
    ),
    (
        "deepslate_tiles",
        "deepslate_tiles_slab",
        "deepslate_tiles_slab_top",
    ),
    (
        "deepslate_bricks",
        "deepslate_bricks_slab",
        "deepslate_bricks_slab_top",
    ),
    ("tuff", "tuff_slab", "tuff_slab_top"),
    (
        "polished_tuff",
        "polished_tuff_slab",
        "polished_tuff_slab_top",
    ),
    ("tuff_bricks", "tuff_bricks_slab", "tuff_bricks_slab_top"),
    (
        "gravel_bricks",
        "gravel_bricks_slab",
        "gravel_bricks_slab_top",
    ),
    (
        "smooth_sandstone",
        "smooth_sandstone_slab",
        "smooth_sandstone_slab_top",
    ),
    (
        "sandstone_tiles",
        "sandstone_tiles_slab",
        "sandstone_tiles_slab_top",
    ),
    (
        "sandstone_bricks",
        "sandstone_bricks_slab",
        "sandstone_bricks_slab_top",
    ),
    (
        "mossy_stone_brick",
        "mossy_stone_brick_slab",
        "mossy_stone_brick_slab_top",
    ),
    (
        "red_sandstone",
        "red_sandstone_slab",
        "red_sandstone_slab_top",
    ),
    (
        "smooth_red_sandstone",
        "smooth_red_sandstone_slab",
        "smooth_red_sandstone_slab_top",
    ),
    (
        "red_sandstone_tiles",
        "red_sandstone_tiles_slab",
        "red_sandstone_tiles_slab_top",
    ),
    (
        "red_sandstone_bricks",
        "red_sandstone_bricks_slab",
        "red_sandstone_bricks_slab_top",
    ),
    ("red_sand", "red_sand_slab", "red_sand_slab_top"),
];

/// The stone walls, last of all: the block each is cut from (it gives the colour, the art and the hardness) and the
/// wall's name. Like a fence, a wall is one block id; the post and arms it draws follow its neighbours (`carpentry`).
pub const WALLS: [(&str, &str); 33] = [
    ("cobble", "cobble_wall"),
    ("mossy_cobble", "mossy_cobble_wall"),
    ("stone", "stone_wall"),
    ("dark_stone", "dark_stone_wall"),
    ("granite", "granite_wall"),
    ("andesite", "andesite_wall"),
    ("slate", "slate_wall"),
    ("diorite", "diorite_wall"),
    ("calcite", "calcite_wall"),
    ("sandstone", "sandstone_wall"),
    ("brick", "brick_wall"),
    ("stone_brick", "stone_brick_wall"),
    ("polished_andesite", "polished_andesite_wall"),
    ("polished_granite", "polished_granite_wall"),
    ("polished_diorite", "polished_diorite_wall"),
    ("basalt", "basalt_wall"),
    ("smooth_basalt", "smooth_basalt_wall"),
    ("deepslate", "deepslate_wall"),
    ("smooth_deepslate", "smooth_deepslate_wall"),
    ("deepslate_tiles", "deepslate_tiles_wall"),
    ("deepslate_bricks", "deepslate_bricks_wall"),
    ("tuff", "tuff_wall"),
    ("polished_tuff", "polished_tuff_wall"),
    ("tuff_bricks", "tuff_bricks_wall"),
    ("gravel_bricks", "gravel_bricks_wall"),
    ("smooth_sandstone", "smooth_sandstone_wall"),
    ("sandstone_tiles", "sandstone_tiles_wall"),
    ("sandstone_bricks", "sandstone_bricks_wall"),
    ("mossy_stone_brick", "mossy_stone_brick_wall"),
    ("red_sandstone", "red_sandstone_wall"),
    ("smooth_red_sandstone", "smooth_red_sandstone_wall"),
    ("red_sandstone_tiles", "red_sandstone_tiles_wall"),
    ("red_sandstone_bricks", "red_sandstone_bricks_wall"),
];

const fn wall_def(w: usize) -> BlockDef {
    BlockDef {
        name: WALLS[w].1,
        shape: Shape::Model,
        solid: false,
        ..base_def(WALLS[w].0)
    }
}

/// The nature blocks, last of all: the leaves of the red maple and the cherry (leaf blocks the game marks as leaves for
/// the engine, `ground::mark_prop_blocks`), the moss block, and the ground carpets. A carpet is a walk-through plant
/// drawn as a flat fine-voxel sprite; Cherry Petals and Maple Leaf Litter come in four stages (more of them on the
/// ground), and placing one on a carpet of its kind adds a stage (`carpets`). Moss carpet has one.
pub const NATURE_DEFS: [BlockDef; 16] = [
    BlockDef::cube("maple_leaf", [210, 72, 54], 0.6, Material::Leaf),
    BlockDef::cube("cherry_leaf", [252, 166, 184], 0.6, Material::Leaf),
    BlockDef::cube("moss_block", [96, 132, 70], 0.6, Material::Earth),
    plant("moss_carpet", [104, 140, 74]),
    plant("cherry_petals", [244, 176, 196]),
    plant("cherry_petals_2", [244, 176, 196]),
    plant("cherry_petals_3", [244, 176, 196]),
    plant("cherry_petals_4", [244, 176, 196]),
    plant("maple_leaf_litter", [208, 74, 52]),
    plant("maple_leaf_litter_2", [208, 74, 52]),
    plant("maple_leaf_litter_3", [208, 74, 52]),
    plant("maple_leaf_litter_4", [208, 74, 52]),
    // The orchard's fruit (`orchard.rs`): a fruit hanging under the crown, and the bare stalk it leaves when picked.
    bush_def("apple_hang"),
    bush_def("pear_hang"),
    bush_def("apple_stem"),
    bush_def("pear_stem"),
];

/// One state of a bed: a model the body stands on (its box is `beds::HEIGHT` tall), coloured as its wool, quick to break.
const fn bed_def(c: usize, i: usize) -> BlockDef {
    BlockDef {
        name: BEDS[c].1[i],
        shape: Shape::Model,
        solid: false,
        hardness: Some(0.3),
        ..WOOL_DEFS[c]
    }
}

/// The glass pane: a model the body walks through; it joins its neighbours in the prop layer (`panes`).
const fn pane_def() -> BlockDef {
    BlockDef {
        name: PANE,
        shape: Shape::Model,
        solid: false,
        ..base_def("glass")
    }
}

const fn fence_def(f: usize) -> BlockDef {
    BlockDef {
        name: FENCES[f].1,
        shape: Shape::Model,
        solid: false,
        ..base_def(FENCES[f].0)
    }
}

/// Doors: one row per wood, the plank whose colour it takes and the eight shapes of a door (`terrane_core::door`). Shape 0
/// is the base: the item, and what a broken door drops. Each shape is a block of its own, last of all.
pub const DOORS: [(&str, [&str; 8]); 9] = [
    (
        "plank",
        [
            "oak_door",
            "oak_door_1",
            "oak_door_2",
            "oak_door_3",
            "oak_door_4",
            "oak_door_5",
            "oak_door_6",
            "oak_door_7",
        ],
    ),
    (
        "birch_plank",
        [
            "birch_door",
            "birch_door_1",
            "birch_door_2",
            "birch_door_3",
            "birch_door_4",
            "birch_door_5",
            "birch_door_6",
            "birch_door_7",
        ],
    ),
    (
        "dark_plank",
        [
            "dark_oak_door",
            "dark_oak_door_1",
            "dark_oak_door_2",
            "dark_oak_door_3",
            "dark_oak_door_4",
            "dark_oak_door_5",
            "dark_oak_door_6",
            "dark_oak_door_7",
        ],
    ),
    (
        "spruce_plank",
        [
            "spruce_door",
            "spruce_door_1",
            "spruce_door_2",
            "spruce_door_3",
            "spruce_door_4",
            "spruce_door_5",
            "spruce_door_6",
            "spruce_door_7",
        ],
    ),
    (
        "maple_plank",
        [
            "maple_door",
            "maple_door_1",
            "maple_door_2",
            "maple_door_3",
            "maple_door_4",
            "maple_door_5",
            "maple_door_6",
            "maple_door_7",
        ],
    ),
    (
        "acacia_plank",
        [
            "acacia_door",
            "acacia_door_1",
            "acacia_door_2",
            "acacia_door_3",
            "acacia_door_4",
            "acacia_door_5",
            "acacia_door_6",
            "acacia_door_7",
        ],
    ),
    (
        "willow_plank",
        [
            "willow_door",
            "willow_door_1",
            "willow_door_2",
            "willow_door_3",
            "willow_door_4",
            "willow_door_5",
            "willow_door_6",
            "willow_door_7",
        ],
    ),
    (
        "palm_plank",
        [
            "palm_door",
            "palm_door_1",
            "palm_door_2",
            "palm_door_3",
            "palm_door_4",
            "palm_door_5",
            "palm_door_6",
            "palm_door_7",
        ],
    ),
    (
        "cherry_plank",
        [
            "cherry_door",
            "cherry_door_1",
            "cherry_door_2",
            "cherry_door_3",
            "cherry_door_4",
            "cherry_door_5",
            "cherry_door_6",
            "cherry_door_7",
        ],
    ),
];

const fn door_def(w: usize, i: usize) -> BlockDef {
    BlockDef {
        name: DOORS[w].1[i],
        shape: Shape::Model,
        solid: false,
        ..base_def(DOORS[w].0)
    }
}

pub const DEFS: [BlockDef; TOTAL] = build();

/// One state of the lantern model: a small glowing model that the body walks through, drawn by the prop layer. The
/// colour is only what the far map and the particles use.
const fn lantern(name: &'static str) -> BlockDef {
    BlockDef {
        shape: Shape::Model,
        solid: false,
        light: 14,
        ..BlockDef::cube(name, [247, 180, 90], 0.6, Material::Metal)
    }
}

/// Flowing water: not solid, cannot be broken, drawn as the water colour. Its level is its id, not its table entry.
const fn flowing(name: &'static str) -> BlockDef {
    BlockDef {
        solid: false,
        hardness: None,
        material: Material::Water,
        ..BlockDef::cube(name, [60, 140, 190], 0.0, Material::Water)
    }
}

/// An ore: a stone cube that needs a pick of tier `power`.
const fn ore(name: &'static str, color: [u8; 3], hardness: f32, power: u8) -> BlockDef {
    BlockDef {
        power,
        tool: Tool::Pick,
        ..BlockDef::cube(name, color, hardness, Material::Stone)
    }
}

/// A walk-through plant or prop: a cross of quads, no collision, broken in one hit.
const fn plant(name: &'static str, color: [u8; 3]) -> BlockDef {
    BlockDef {
        shape: Shape::Cross,
        solid: false,
        instabreak: true,
        ..BlockDef::cube(name, color, 0.0, Material::Plant)
    }
}

/// The table as a registry.
pub const REGISTRY: Registry = Registry::new(&DEFS);

/// The definition for a block id, or `None` past the table.
pub fn def(id: BlockId) -> Option<&'static BlockDef> {
    REGISTRY.get(id)
}

/// The flat colour a block is drawn in. An id past the table draws magenta, so a missing block is easy to spot.
pub fn color(id: BlockId) -> [u8; 3] {
    def(id).map_or([255, 0, 255], |d| d.color)
}

/// The shape a block fills its cell with. Only cubes are drawn so far.
pub fn shape(id: BlockId) -> Shape {
    def(id).map_or(Shape::Cube, |d| d.shape)
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::block::{Block, COLORS};

    #[test]
    fn the_table_is_valid() {
        REGISTRY.validate().expect("block table");
        assert_eq!(REGISTRY.len(), DEFS.len());
    }

    #[test]
    fn legacy_ids_keep_their_colours() {
        for (i, c) in COLORS.iter().enumerate() {
            assert_eq!(
                DEFS[i].color, *c,
                "colour of id {i} ({}) changed",
                DEFS[i].name
            );
        }
        assert_eq!(FIRST_NEW_ID as usize, COLORS.len());
    }

    #[test]
    fn legacy_names_match_the_block_enum() {
        assert_eq!(DEFS[Block::Grass as usize].name, "grass");
        assert_eq!(DEFS[Block::Marble as usize].name, "marble");
        assert_eq!(DEFS[Block::Water as usize].name, "water");
        assert_eq!(DEFS[Block::LeafPineLight as usize].name, "leaf_pine_light");
        assert_eq!(DEFS[Block::Glass as usize].name, "glass");
    }

    #[test]
    fn air_and_water_are_not_solid_and_cannot_be_broken() {
        assert!(!DEFS[Block::Air as usize].solid);
        assert!(!DEFS[Block::Water as usize].solid);
        assert_eq!(DEFS[Block::Air as usize].hardness, None);
        assert_eq!(DEFS[Block::Water as usize].hardness, None);
        assert_eq!(DEFS[Block::Marble as usize].hardness, None);
    }

    #[test]
    fn legacy_hardness_matches_the_old_rules() {
        let h = |b: Block| DEFS[b as usize].hardness;
        assert_eq!(h(Block::Glass), Some(0.3));
        assert_eq!(h(Block::Stone), Some(2.0));
        assert_eq!(h(Block::Cobble), Some(2.0));
        assert_eq!(h(Block::Plank), Some(1.2));
        assert_eq!(h(Block::Thatch), Some(1.2));
        assert_eq!(h(Block::Grass), Some(0.6));
        assert_eq!(h(Block::Leaf), Some(0.6));
    }

    #[test]
    fn new_blocks_start_at_the_first_new_id_and_have_unique_names() {
        // The nature blocks (new leaves, ground carpets, moss) are last of all; the rest are counted from before them.
        // The storage blocks and the furnace facings (15 Dec) are last of all, after the bales.
        const NEW_TAIL: usize = STORAGE.len()
            + FURNACE_FACE_NAMES.len()
            + crate::barrel::BARREL.len()
            + crate::ladder::LADDER.len()
            + crate::cooking::FACING_NAMES.len()
            + crate::villagers::stations::FACING_NAMES.len()
            + FENCE_GATES.len() * 6
            + crate::chains::CHAIN.len()
            + crate::candles::CANDLES.len() * 8
            + ROOT_CROP_DEFS.len()
            + crate::cake::NAMES.len()
            + WILD_DEFS.len()
            + crate::plates::COUNT
            + crate::garden_blocks::COUNT
            + crate::flower_pots::COUNT
            + TORCH_DEFS.len();
        // Stained glass and its panes are last of all; the checks below look at the table without them.
        // The damp tilled block came after those.
        let stained = DEFS.len() - DAMP_DEFS.len();
        assert_eq!(DEFS[stained].name, DAMP_DEFS[0].name);
        assert_eq!(DEFS[stained - 1].name, STAINED_PANES[15]);
        let old = &DEFS[..stained - STAINED_GLASS.len() * 2];
        let end = old.len()
            - NEW_TAIL
            - NATURE_DEFS.len()
            - TRAPDOORS.len() * 16
            - SIGNS.len() * 8
            - POLISH_DEFS.len()
            - POLISH_SLABS.len() * 2
            - WALLS.len()
            - CACTUS_DEFS.len()
            - CANE_DEFS.len()
            - FLOWER_DEFS.len()
            - FERN_DEFS.len()
            - CARPET_DEFS.len()
            - BONE_DEFS.len()
            - BANNERS.len() * 8
            - SNOW_LAYERS.len()
            - BUSH_DEFS.len()
            - SAPLING_DEFS.len()
            - LEAF_DEFS.len()
            - HARVEST_DEFS.len();
        assert_eq!(old[end].name, NATURE_DEFS[0].name);
        let tail = SAPLING_DEFS.len() + LEAF_DEFS.len() + HARVEST_DEFS.len();
        assert_eq!(
            old[old.len() - NEW_TAIL - 1 - BUSH_DEFS.len() - tail].name,
            SNOW_LAYERS[6]
        );
        assert_eq!(
            old[old.len() - NEW_TAIL - 1 - tail].name,
            BUSH_DEFS[3].name
        );
        let h = HARVEST_DEFS.len();
        assert_eq!(
            old[old.len() - NEW_TAIL - 1 - LEAF_DEFS.len() - h].name,
            SAPLING_DEFS[17].name
        );
        assert_eq!(old[old.len() - NEW_TAIL - 1 - h].name, LEAF_DEFS[5].name);
        assert_eq!(
            old[old.len() - NEW_TAIL - 1].name,
            HARVEST_DEFS[h - 1].name
        );
        // The pressure plates are last of all (17 Dec, `plates.rs`), the dry grass and the red shrub just before them.
        // The flower pots (21 Dec) are last of all, after the Garden's blocks.
        let pots = crate::flower_pots::COUNT + TORCH_DEFS.len();
        assert_eq!(old[old.len() - TORCH_DEFS.len() - 1].name, "potted_palm_sapling");
        assert_eq!(old[old.len() - pots].name, "flower_pot");
        assert_eq!(old[old.len() - pots - 1].name, "rich_soil");
        assert_eq!(
            old[old.len() - pots - crate::garden_blocks::COUNT].name,
            "sprinkler"
        );
        let garden = crate::garden_blocks::COUNT + pots;
        assert_eq!(
            old[old.len() - garden - 1].name,
            "iron_pressure_plate_down"
        );
        let before_plates = old.len() - garden - crate::plates::COUNT;
        assert_eq!(old[before_plates - 1].name, "red_shrub");
        assert_eq!(old[before_plates - 2].name, "dry_grass");
        let before_wild = before_plates - WILD_DEFS.len();
        // Before them the carrot cake's and cherry pie's states, after the root crops, after the candles (17 Dec).
        let roots = ROOT_CROP_DEFS.len() + crate::cake::NAMES.len();
        assert_eq!(old[before_wild - 1].name, "cherry_pie_1");
        assert_eq!(old[before_wild - 9].name, "onion_crop");
        assert_eq!(old[before_wild - roots - 1].name, "pink_candle_4_lit");
        let candles = crate::candles::CANDLES.len() * 8 + roots;
        let gates = FENCE_GATES.len() * 6 + crate::chains::CHAIN.len() + candles;
        assert_eq!(
            old[before_wild - candles - 1].name,
            crate::chains::CHAIN[5].0
        );
        assert_eq!(
            old[before_wild - candles - crate::chains::CHAIN.len() - 1].name,
            "cherry_fence_gate_5"
        );
        let j = crate::villagers::stations::FACING_NAMES.len();
        assert_eq!(old[before_wild - gates - 1].name, "map_table_e");
        assert_eq!(old[before_wild - gates - j - 1].name, "cutting_board_e");
        let c = crate::cooking::FACING_NAMES.len() + j;
        assert_eq!(
            old[before_wild - gates - c - 1].name,
            crate::ladder::LADDER[3].0
        );
        assert_eq!(
            old[before_wild - gates - c - crate::ladder::LADDER.len() - 1].name,
            crate::barrel::BARREL[7].0
        );
        assert_eq!(
            old[old.len() - NEW_TAIL + STORAGE.len() - 1].name,
            STORAGE[13].0
        );
        assert_eq!(
            old[old.len() - NEW_TAIL - 8 - BUSH_DEFS.len() - tail].name,
            BANNERS[15].1[7]
        );
        assert_eq!(old[FIRST_NEW_ID as usize].name, "mossy_cobble");
        // The 72 table blocks, then the eight flowing-water levels (`terrane_core::block::FLOW_BASE`).
        assert_eq!(
            old.len(),
            NATURE_DEFS.len() + POLISH_DEFS.len() + POLISH_SLABS.len() * 2 + WALLS.len() + CACTUS_DEFS.len() + CANE_DEFS.len() + FLOWER_DEFS.len() + FERN_DEFS.len() + CARPET_DEFS.len() + BONE_DEFS.len() + BANNERS.len() * 8 + SNOW_LAYERS.len() + BUSH_DEFS.len() + SAPLING_DEFS.len() + LEAF_DEFS.len() + HARVEST_DEFS.len() + STORAGE.len() + FURNACE_FACE_NAMES.len() + crate::barrel::BARREL.len() + crate::ladder::LADDER.len() + crate::cooking::FACING_NAMES.len() + crate::villagers::stations::FACING_NAMES.len() + FENCE_GATES.len() * 6 + crate::chains::CHAIN.len() + crate::candles::CANDLES.len() * 8 + ROOT_CROP_DEFS.len() + crate::cake::NAMES.len() + WILD_DEFS.len() + crate::plates::COUNT + crate::garden_blocks::COUNT + crate::flower_pots::COUNT + TORCH_DEFS.len() + 85 + SLABS.len() * 2
                + FENCES.len()
                + WOODS.len() * 2
                + AXIS_LOGS.len() * 2
                + FARM_DEFS.len()
                + CROP_DEFS.len()
                + TERRAIN_DEFS.len()
                + TERRAIN_SLABS.len() * 2
                + DOORS.len() * 8
                + STAIR_BASES.len() * STAIR_STATES
                + 1 // the glass pane, after the stairs
                + TERRAIN2_DEFS.len()
                + TERRAIN2_SLABS.len() * 2
                + STATION_DEFS.len()
                + WOOL_DEFS.len()
                + BEDS.len() * 8 // eight states per bed colour
                + 1 // anvil_z
                + STATE_DEFS.len() // the container states
                + TRAPDOORS.len() * 16 // the trapdoors
                + SIGNS.len() * 8 // the signs, last of all
        );
        // The terrain set, the doors, the stairs, then the second terrain set (diorite and calcite) last of all.
        let stairs = STAIR_BASES.len() * STAIR_STATES;
        let doors = DOORS.len() * 8;
        // The glass pane comes after the stairs; the second terrain set is last of all.
        let pane = 1;
        // The station blocks, then wool and the beds, come after the second terrain set, last of all.
        let beds = WOOL_DEFS.len() + BEDS.len() * 8 + 1 + STATE_DEFS.len(); // anvil_z, then the states
        let st = STATION_DEFS.len() + beds;
        let t2 = TERRAIN2_DEFS.len() + TERRAIN2_SLABS.len() * 2;
        let tail = TERRAIN_DEFS.len() + TERRAIN_SLABS.len() * 2 + doors + stairs + pane + t2 + st;
        assert_eq!(old[end - tail].name, "coarse_dirt");
        assert_eq!(
            old[end - st - t2 - pane - stairs - doors - 1].name,
            "slate_slab_top"
        );
        assert_eq!(old[end - st - t2 - 1].name, "glass_pane");
        assert_eq!(
            old[end - st - t2 - 2].name,
            "red_sandstone_bricks_stair_west_top"
        );
        assert_eq!(old[end - st - 1].name, "calcite_slab_top");
        assert_eq!(old[end - beds - 1].name, "enchanting_table");
        assert_eq!(old[end - beds].name, "white_wool");
        assert_eq!(old[end - 2 - STATE_DEFS.len()].name, "pink_bed_7");
        assert_eq!(old[end - 1 - STATE_DEFS.len()].name, "anvil_z");
        assert_eq!(old[end - STATE_DEFS.len()].name, "furnace_lit");
        assert_eq!(old[end - STATE_DEFS.len() + 1].name, "chest_open");
        assert_eq!(old[end - 1].name, "chest_open_e");
        assert_eq!(old[end - tail - 1].name, "wheat_flower");
        // The farming blocks come after the logs, and the crop stages after them.
        assert_eq!(old[end - tail - CROP_DEFS.len() - 2].name, "tilled_dirt");
        assert_eq!(
            old[end - tail - CROP_DEFS.len() - 1].name,
            "wet_tilled_dirt"
        );
        // The log variants come before the farming blocks: `trunk_x` is the first of them.
        assert_eq!(
            old[end - tail - CROP_DEFS.len() - FARM_DEFS.len() - AXIS_LOGS.len() * 2].name,
            "trunk_x"
        );
        // The first carpentry set keeps its ids: 20 slab pairs, then 3 fences, then the species woods, then the rest.
        assert_eq!(old[85].name, "plank_slab");
        assert_eq!(old[85 + FIRST_SLABS * 2].name, "plank_fence");
        assert_eq!(old[85 + FIRST_SLABS * 2 + FIRST_FENCES].name, "spruce_log");
        assert_eq!(
            old[85 + FIRST_SLABS * 2 + FIRST_FENCES + WOODS.len() * 2].name,
            "spruce_plank_slab"
        );
        assert_eq!(REGISTRY.id_of("chest"), Some(66));
        assert_eq!(REGISTRY.id_of("furnace"), Some(67));
        let mut names: Vec<&str> = DEFS.iter().map(|d| d.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), DEFS.len());
    }

    #[test]
    fn ores_need_a_tool_tier() {
        let coal = def(REGISTRY.id_of("coal_ore").unwrap()).unwrap();
        assert_eq!((coal.power, coal.tool), (1, Tool::Pick));
        assert!(coal.hardness.is_some());
        assert_eq!(color(0), [0, 0, 0]);
        assert_eq!(color(u16::MAX), [255, 0, 255]);
    }
}

#[cfg(test)]
mod flow_tests {
    use super::*;
    use terrane_core::block::{flow_amount, is_flow, FLOW_BASE, FLOW_LEVELS};

    #[test]
    fn every_flow_id_has_its_amount_name_and_water_rules() {
        for a in 1..=FLOW_LEVELS {
            let id = FLOW_BASE + BlockId::from(a) - 1;
            let d = &DEFS[id as usize];
            assert_eq!(d.name, format!("flowing_water_{a}"));
            assert!(!d.solid && d.hardness.is_none(), "{}", d.name);
            assert_eq!(flow_amount(id), Some(a));
        }
        assert!(is_flow(FLOW_BASE) && !is_flow(FLOW_BASE + BlockId::from(FLOW_LEVELS)));
        assert_eq!(REGISTRY.len(), DEFS.len());
    }
}

/// Connected ground (see `terrane_core::blend`): one rank per block id, higher spills over lower. Grass tops the list,
/// then the forest and olive and pine floors, worn grass (coarse ground), dirt, sand, path, gravel and stone. Blocks not
/// listed are 0 and never blend. This is the Orvale look's order, from Nate's list of 9 Dec.
pub fn blend_ranks() -> Vec<u8> {
    let mut r = vec![0u8; terrane_core::block::ID_SPACE];
    for (name, rank) in BLEND_GROUND {
        let id = crate::ids::BLOCK_NAMES
            .iter()
            .position(|n| n == name)
            .unwrap_or_else(|| panic!("blend ground block {name} is not in blocks::DEFS"));
        r[id] = *rank;
    }
    // A slab or a stair-free half block wears its base block's rank, so a flat slab top blends like the block it is cut
    // from (the engine only lets level tops meet, see `terrane_core::blend`).
    // TERRANE_SLAB_BLEND=0 turns this off, so a capture can compare.
    let slabs = std::env::var("TERRANE_SLAB_BLEND").map_or(true, |v| v.trim() != "0");
    for (id, name) in crate::ids::BLOCK_NAMES.iter().enumerate().filter(|_| slabs) {
        // A stair name is `<base>_stair_<facing>` with an optional `_top`.
        let stairs_on = std::env::var("TERRANE_STAIR_BLEND").map_or(true, |v| v.trim() != "0");
        let stair = name
            .find("_stair_")
            .filter(|_| stairs_on)
            .map(|i| &name[..i]);
        let base = name
            .strip_suffix("_slab_top")
            .or_else(|| name.strip_suffix("_slab"))
            .or(stair);
        if let Some(b) = base {
            if let Some(bid) = crate::ids::BLOCK_NAMES.iter().position(|n| *n == b) {
                r[id] = r[bid];
            }
        }
    }
    r
}

/// Every block that reads as ground and so takes part in connected ground, with its rank: higher spills onto lower, and
/// no two ground blocks share a rank, so any two that meet at one height blend one way. Grass tops first, then the
/// soils with path just under dirt, then the stones and paved blocks. Snow tops the list: its edge is the snow line, melting
/// into whatever it meets. Farmland (`tilled_dirt`, `wet_tilled_dirt`) is missing on purpose (rank 0): a field keeps a crisp edge.
pub const BLEND_GROUND: &[(&str, u8)] = &[
    ("snow", 41),
    ("grass", 40),
    ("forest_grass", 39),
    ("olive_grass", 38),
    ("pine_grass", 37),
    ("worn_grass", 36),
    ("moss_block", 35),
    ("forest_floor", 34),
    ("dirt", 33),
    ("coarse_dirt", 32),
    ("peat", 31),
    ("packed_earth", 30),
    ("path", 29),
    ("clay", 28),
    ("sand", 27),
    ("gravel", 26),
    ("sandstone", 25),
    ("marble", 24),
    ("whitewash", 23),
    ("calcite", 22),
    ("diorite", 21),
    ("granite", 20),
    ("cobble", 19),
    ("mossy_cobble", 18),
    ("andesite", 17),
    ("chiselled_stone", 16),
    ("stone", 15),
    ("slate", 14),
    ("dark_stone", 13),
    ("tile", 12),
    ("brick", 11),
    ("dark_brick", 10),
];

#[cfg(test)]
mod blend_rank_tests {
    use super::*;
    use terrane_core::block::Block;

    #[test]
    fn every_ground_block_has_its_own_rank() {
        let mut seen = std::collections::HashSet::new();
        for (name, rank) in BLEND_GROUND {
            assert!(
                seen.insert(*rank),
                "rank {rank} is shared, {name} must have its own"
            );
        }
        let r = blend_ranks();
        for (name, _) in BLEND_GROUND {
            let id = crate::ids::BLOCK_NAMES
                .iter()
                .position(|n| n == name)
                .unwrap();
            assert!(r[id] > 0, "{name} does not blend");
        }
    }

    #[test]
    fn snow_then_grass_top_the_ground_order() {
        let r = blend_ranks();
        assert!(r[Block::Grass as usize] > r[Block::ForestGrass as usize]);
        assert!(r[Block::ForestGrass as usize] > r[Block::OliveGrass as usize]);
        assert!(r[Block::OliveGrass as usize] > r[Block::PineGrass as usize]);
        assert!(r[Block::PineGrass as usize] > r[Block::WornGrass as usize]);
        assert!(r[Block::WornGrass as usize] > r[Block::Dirt as usize]);
        assert!(r[Block::Dirt as usize] > r[Block::Path as usize]);
        assert!(r[Block::Path as usize] > r[Block::Sand as usize]);
        assert!(r[Block::Sand as usize] > r[Block::Gravel as usize]);
        assert!(r[Block::Gravel as usize] > r[Block::Stone as usize]);
        assert!(r[Block::Stone as usize] > 0);
        assert!(r[Block::Snow as usize] > r[Block::Grass as usize]);
        assert_eq!(r[Block::Air as usize], 0);
    }
}

/// Where the blend lab stands: a stone floor with a strip of each ground block, for the connected-ground captures
/// (`TERRANE_BLEND_LAB=1`, preset `blend_lab`). Away from the terrain lab.
pub const BLEND_LAB_AT: [i32; 3] = [1200, 180, 1100];

/// The blend lab's blocks, relative to `BLEND_LAB_AT`: grass on the left, a forest floor patch inside it, then sand,
/// dirt, path and stone strips running on to the right, each 4 blocks wide.
pub fn blend_lab_cells() -> Vec<([i32; 3], BlockId)> {
    use terrane_core::block::Block;
    let [x0, y0, z0] = BLEND_LAB_AT;
    let at = |x: i32, y: i32, z: i32| [x0 + x, y0 + y, z0 + z];
    let mut out = Vec::new();
    // Under each strip a layer of the block that sits beside it, over the same span as the top. Their front faces
    // (z = 0) are exposed, and the top strip above them is the in-plane neighbour that spills onto those side faces.
    for x in 0..=23 {
        for z in 0..=11 {
            let under = match x {
                0..=7 => Block::Dirt,
                16..=19 => Block::Dirt,
                _ => Block::Stone,
            };
            out.push((at(x, -1, z), under as BlockId));
        }
    }
    for x in 0..=23 {
        for z in 0..=11 {
            let id = match x {
                0..=7 => Block::Grass,
                8..=11 => Block::Sand,
                12..=15 => Block::Dirt,
                16..=19 => Block::Path,
                _ => Block::Stone,
            };
            let id = if (2..=5).contains(&x) && (6..=9).contains(&z) {
                Block::ForestGrass
            } else {
                id
            };
            out.push((at(x, 0, z), id as BlockId));
        }
    }
    out
}

/// Camera views of the blend lab: (preset name, eye, yaw, pitch), as `block_art::terrain_lab_views`.
pub fn blend_lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = BLEND_LAB_AT;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("blend_lab_front", [11.0, 6.0, -7.0], [11.0, 0.5, 5.0]),
        look("blend_lab_close", [5.0, 2.4, -3.0], [8.5, 0.5, 3.0]),
    ]
}

/// Close top-down views of the blend lab's two edges that matter most on real ground: the forest floor patch
/// against the grass (`blend_forest_close`), and the path strip against the dirt (`blend_path_close`). Run with the
/// `blend_top` preset.
pub fn blend_lab_top_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = BLEND_LAB_AT;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("blend_forest_close", [3.5, 3.5, 2.5], [3.5, 0.5, 6.0]),
        look("blend_path_close", [17.5, 3.5, -1.5], [17.5, 0.5, 4.0]),
    ]
}

/// Side-face views of the blend lab, about 4 blocks out and level with the top layer's underside, so the front faces
/// of the dirt and stone layers fill the frame. `blend_lab_side_grass` looks at the grass strip over dirt,
/// `blend_lab_side_path` at the path strip over dirt. Run with the `blend_side` preset.
pub fn blend_lab_side_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = BLEND_LAB_AT;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("blend_lab_side_grass", [4.0, 0.0, -4.0], [4.0, -0.5, 0.0]),
        look("blend_lab_side_path", [17.5, 0.0, -4.0], [17.5, -0.5, 0.0]),
    ]
}

/// The ground blend audit lab (`TERRANE_BLEND_LAB=1`, preset `blend_audit`): three rows of strips, each 3 blocks wide,
/// so every neighbouring pair of strips shows one edge. Row A (z 0..=5) holds the full ground cubes, row B (z 16..=21)
/// the half blocks and stairs beside full ones, row C (z 32..=37) thin cover blocks (carpet, petals, litter) over
/// grass, row D upper-half slabs and row E lower-half slabs, row G stairs. Away from the blend lab proper, at x +40 of `BLEND_LAB_AT`.
pub const BLEND_AUDIT_ROWS: [&[&str]; 7] = [
    &[
        "grass",
        "snow",
        "moss_block",
        "tilled_dirt",
        "wet_tilled_dirt",
        "dirt",
        "path",
        "sand",
        "gravel",
        "stone",
    ],
    &[
        "grass",
        "path_slab",
        "dirt",
        "grass_slab",
        "sand",
        "sand_slab",
        "grass",
        "path_stair_south",
        "path",
        "snow_slab",
        "snow",
    ],
    &[
        "grass",
        "moss_carpet",
        "grass",
        "cherry_petals",
        "grass",
        "maple_leaf_litter",
        "dirt",
        "moss_carpet",
        "sand",
    ],
    // Row D: upper-half slabs, level with the cubes beside them.
    &[
        "grass",
        "path_slab_top",
        "dirt",
        "grass_slab_top",
        "sand_slab_top",
        "sand",
        "snow_slab_top",
        "grass",
    ],
    // Row F: blocks with a different neighbour on each side (13 Dec bug: both edges wore the higher-ranked one).
    &[
        "grass", "stone", "path", "gravel", "sand", "gravel", "dirt", "stone", "sand",
    ],
    // Row E: lower-half slabs beside each other, level at the half.
    &[
        "grass_slab",
        "path_slab",
        "dirt_slab",
        "sand_slab",
        "snow_slab",
        "grass_slab",
    ],
    // Row G: stair treads level with the cubes beside them (the stair takes the spill, it never gives one).
    &[
        "grass",
        "path_stair_south",
        "dirt",
        "path_stair_north_top",
        "grass",
        "gravel_stair_east",
        "sand",
        "stone_stair_west",
        "grass",
    ],
];

/// Blocks across one strip of an audit row: 3, except row F (index 4) where each strip is a single block.
fn strip_width(row: usize) -> i32 {
    if row == 4 {
        1
    } else {
        3
    }
}

fn block_by_name(name: &str) -> BlockId {
    crate::ids::BLOCK_NAMES
        .iter()
        .position(|n| *n == name)
        .unwrap_or_else(|| panic!("blend audit block {name} is not in blocks::DEFS")) as BlockId
}

/// The audit lab's blocks, in world cells (see `BLEND_AUDIT_ROWS`).
pub fn blend_audit_cells() -> Vec<([i32; 3], BlockId)> {
    let [x0, y0, z0] = BLEND_LAB_AT;
    let (x0, z0) = (x0 + 40, z0);
    let mut out = Vec::new();
    for (row, names) in BLEND_AUDIT_ROWS.iter().enumerate() {
        let z_start = z0 + row as i32 * 16;
        // Row F is one block wide per strip: a block with a different neighbour on each side needs a strip that thin.
        let cw = strip_width(row);
        let width = names.len() as i32 * cw;
        // Clear the air above and in front of the row, so a camera never starts inside terrain (a mountain on some
        // seeds reaches this height). The row's own blocks are pushed after, so they overwrite this.
        for x in -3..width + 3 {
            for z in -9..8 {
                for y in 1..26 {
                    out.push(([x0 + x, y0 + y, z_start + z], 0));
                }
            }
        }
        // Stone base under the row; its front face (z = z_start) shows the side blend of the strips above.
        for x in 0..width {
            for z in 0..6 {
                out.push(([x0 + x, y0 - 1, z_start + z], block_by_name("dirt")));
                out.push(([x0 + x, y0 - 2, z_start + z], block_by_name("stone")));
            }
        }
        for (i, name) in names.iter().enumerate() {
            let id = block_by_name(name);
            for dx in 0..cw {
                for z in 0..6 {
                    let x = x0 + i as i32 * cw + dx;
                    // Row C is cover blocks resting on grass; the ground under them is the strip before it.
                    if row == 2 {
                        let ground = if matches!(
                            *name,
                            "moss_carpet" | "cherry_petals" | "maple_leaf_litter"
                        ) {
                            "grass"
                        } else {
                            name
                        };
                        out.push(([x, y0, z_start + z], block_by_name(ground)));
                        if ground != *name {
                            out.push(([x, y0 + 1, z_start + z], id));
                        }
                    } else {
                        out.push(([x, y0, z_start + z], id));
                    }
                }
            }
        }
    }
    out.extend(blend_mosaic_cells());
    out
}

/// Stress patch (13 Dec): a 20 x 14 mosaic of seven ground blocks laid out by a fixed hash, so most blocks have three or
/// four kinds of neighbour. Every edge must wear the block that is really on that side (`blend_mosaic_top`).
pub const BLEND_MOSAIC_AT: [i32; 2] = [40, 7 * 16];
const MOSAIC_BLOCKS: [&str; 7] = ["stone", "gravel", "cobble", "sand", "path", "dirt", "grass"];

fn blend_mosaic_cells() -> Vec<([i32; 3], BlockId)> {
    let [x0, y0, z0] = BLEND_LAB_AT;
    let (x0, z0) = (x0 + BLEND_MOSAIC_AT[0], z0 + BLEND_MOSAIC_AT[1]);
    let mut out = Vec::new();
    for x in -3..23 {
        for z in -9..20 {
            for y in 1..26 {
                out.push(([x0 + x, y0 + y, z0 + z], 0));
            }
        }
    }
    for x in 0..20i32 {
        for z in 0..14i32 {
            let h = (x as u32).wrapping_mul(0x9E3779B1) ^ (z as u32).wrapping_mul(0x85EBCA6B);
            let h = (h ^ h >> 15).wrapping_mul(0x2C1B3C6D);
            let name = MOSAIC_BLOCKS[((h >> 13) % 7) as usize];
            out.push(([x0 + x, y0 - 1, z0 + z], block_by_name("stone")));
            out.push(([x0 + x, y0, z0 + z], block_by_name(name)));
        }
    }
    out
}

/// Camera views of the audit lab: one straight-down view and one low oblique view per row.
pub fn blend_audit_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = BLEND_LAB_AT;
    let mut out = Vec::new();
    let names = [
        ("a", "audit_a_top", "audit_a_low"),
        ("b", "audit_b_top", "audit_b_low"),
        ("c", "audit_c_top", "audit_c_low"),
        ("d", "audit_d_top", "audit_d_low"),
        ("f", "audit_f_top", "audit_f_low"),
        ("e", "audit_e_top", "audit_e_low"),
        ("g", "audit_g_top", "audit_g_low"),
    ];
    for (row, (_, top, low)) in names.iter().enumerate() {
        let w = BLEND_AUDIT_ROWS[row].len() as f32 * strip_width(row) as f32;
        let cx = bx as f32 + 40.0 + w / 2.0;
        let z = bz as f32 + row as f32 * 16.0;
        // Straight down: yaw is irrelevant, pitch -90 degrees nudged off the pole.
        out.push((
            *top,
            [cx, by as f32 + w * 0.42 + 4.0, z + 3.0],
            std::f32::consts::FRAC_PI_2,
            -1.5,
        ));
        out.push((
            *low,
            [cx, by as f32 + 2.5, z - 6.0],
            std::f32::consts::FRAC_PI_2,
            -0.28,
        ));
    }
    let (mx, mz) = (
        bx as f32 + BLEND_MOSAIC_AT[0] as f32,
        bz as f32 + BLEND_MOSAIC_AT[1] as f32,
    );
    out.push((
        "audit_mosaic_top",
        [mx + 10.0, by as f32 + 14.0, mz + 8.0],
        std::f32::consts::FRAC_PI_2,
        -1.5,
    ));
    out.push((
        "audit_mosaic_close",
        [mx + 6.0, by as f32 + 7.0, mz + 4.0],
        std::f32::consts::FRAC_PI_2,
        -1.5,
    ));
    out
}
