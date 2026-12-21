//! Named sub-seed salts. Every noise field and random roll in the world is `seed ^ SALT` (or a
//! `SALT`-derived value), so each feature has its own stream. Changing a value here changes the world
//! for every seed, so do not edit one casually: it also clears the chunk cache.
//!
//! Every value is unique. Changing one changes the world for every seed, so the values are fixed once a
//! feature ships. A new feature takes an unused value and says so in its PR.

// --- terrain.rs: land shape ---
pub const WARP_X: u64 = 5;
pub const WARP_Z: u64 = 6;
pub const HILLS: u64 = 1;
pub const RIDGE: u64 = 2;
pub const MOUNTAIN_DETAIL: u64 = 3;
/// Crags and gullies on the high mountains (added 8 Dec 2026, replaces stepped benches there).
pub const MOUNTAIN_CRAG: u64 = 0x5BA;
pub const SEA_FLOOR: u64 = 20;
// --- terrain.rs: seabed and shore ---
pub const SEABED_PATCH: u64 = 50;
pub const SEABED_CLAY: u64 = 51;
pub const SAND_PATCH: u64 = 30;
pub const SAND_EXPOSURE: u64 = 31;
pub const SAND_DITHER: u64 = 32;
// --- terrain.rs: climate and surface ---
pub const TEMPERATURE: u64 = 10;
pub const MOISTURE: u64 = 11;
pub const AUTUMN: u64 = 12;
pub const DESERT_PATCH: u64 = 33;
pub const SCREE: u64 = 0x58;
pub const MARSH_MUD: u64 = 0x59;
pub const STEPPE_WHEAT: u64 = 0x5A;
// --- terrain.rs: relief (PR 3) ---
pub const OCEAN_BASIN: u64 = 0x5B;
pub const ISLAND: u64 = 0x5C;
// Islands (terrain.rs `island_rise`): the per-cell roll, centre, size and peak, a warp for the outline, and the hills.
pub const ISLAND_WARP_X: u64 = 0x5D;
pub const ISLAND_CENTRE_X: u64 = 0x61;
pub const ISLAND_CENTRE_Z: u64 = 0x62;
pub const ISLAND_SIZE: u64 = 0x63;
pub const ISLAND_PEAK: u64 = 0x64;
pub const ISLAND_HILLS: u64 = 0x60;
pub const ISLAND_WARP_Z: u64 = 0x5E;
/// Autumn ground: the field that mixes the lighter olive into the grass, so autumn reads as patches of shade.
pub const AUTUMN_SHADE: u64 = 0x5F;
pub const WOOD: u64 = 0x90D;
pub const GROVE: u64 = 0x90E;
// --- terrain.rs: spawn ring relief (rolling ground past the spawn pad) ---
pub const SPAWN_RING_HILLS: u64 = 0x5B6;
pub const SPAWN_RING_MICRO: u64 = 0x5B7;
// --- terrain.rs: grass shade (soft patches and drifts of the ground colour) ---
pub const GRASS_SHADE: u64 = 0x5B0;
pub const GRASS_FINE: u64 = 0x5B1;
pub const GRASS_DRIFT: u64 = 0x5B2;
// --- terrain.rs: spawn biome (the seed's pick for the village biome, and the dither at its edge) ---
pub const SPAWN_BIOME: u64 = 0x5B8;
pub const SPAWN_ZONE: u64 = 0x5B9;
// --- terrain.rs: meadow copses (small clumps of trees in open meadow) ---
pub const COPSE: u64 = 0x5B5;
// --- plan.rs ---
pub const LANDMARK_RING_ANGLE: u64 = 0xA11;
pub const LANDMARK_RING_DIST: u64 = 0xB22;
pub const TRAIL_WARP_X: u64 = 0x77;
pub const TRAIL_WARP_Z: u64 = 0x78;
pub const TRAIL_WIDTH: u64 = 0x79;
pub const TRAIL_EDGE: u64 = 0x7A;
pub const TRAIL_EDGE_CLUMP: u64 = 0x7B;
// --- gen.rs: trees and landmarks ---
pub const TREE_CELL_X: u64 = 0x51;
pub const TREE_CELL_Z: u64 = 0x52;
pub const TREE_CELL_ROLL: u64 = 0x53;
pub const TREE_SPECIES: u64 = 0x55;
/// A landmark's forest edge (`Landmark::tree_allowed`).
pub const LANDMARK_TREE_ROLL: u64 = 0x56;
/// A tree cell's keep roll, separate from the landmark roll so the two are independent.
pub const TREE_KEEP: u64 = 0x57;
/// Whether a broadleaf tree cell comes out as a bush or sapling, and which one (`gen::plant_trees`).
pub const TREE_SMALL: u64 = 0x5B3;
pub const TREE_SMALL_KIND: u64 = 0x5B4;
pub const FAR_TREE_ROLL: u64 = 0x7EE;
pub const FAR_LEAF: u64 = 0x7EF;
/// Sub-seed handed to a tree's own shape.
pub const TREE_SUBSEED: u64 = 0x7EE5;
pub const LANDMARK_SCATTER: u64 = 0xE1;
// --- seabed.rs ---
pub const SEABED_PROPS: u64 = 0x5EA_BED;
// --- village.rs (spawn plaza) ---
pub const VILLAGE_CAIRN: u64 = 0xCA1;
pub const VILLAGE_ROCK: u64 = 0xF10;
pub const VILLAGE_STONE_EDGE: u64 = 0x9E;
pub const VILLAGE_WOBBLE: u64 = 0x9A;
// --- foliage.rs ---
pub const FOLIAGE_PATCH: u64 = 0xF17;
pub const FOLIAGE_ROLL: u64 = 0xF11;
pub const FOLIAGE_DENSITY: u64 = 0xF13;
pub const FOLIAGE_SPOT: u64 = 0xF14;
pub const FOLIAGE_PICK: u64 = 0xF15;
pub const FOLIAGE_VARIANT: u64 = 0xF16;
// --- noise.rs ---
pub const PERLIN_GRADIENT: u64 = 0x9E37;
// --- landform.rs: climate warp, rare landforms and rivers (worldgen overhaul, 7 Dec 2026) ---
// Spaced by 0x10: a cell feature also uses its salt ^ 1 to ^ 4 for the site rolls (`landform::cell_site`).
pub const CLIMATE_WARP_X: u64 = 0xC100;
pub const CLIMATE_WARP_Z: u64 = 0xC110;
pub const CLIMATE_EDGE: u64 = 0xC120;
pub const TOR: u64 = 0xC130;
pub const BUTTE: u64 = 0xC140;
pub const BUTTE_WARP: u64 = 0xC150;
pub const SPIRE: u64 = 0xC160;
pub const LAKE: u64 = 0xC170;
pub const LAKE_WARP: u64 = 0xC180;
pub const RIVER: u64 = 0xC190;
pub const RIVER_WARP_X: u64 = 0xC1A0;
pub const RIVER_WARP_Z: u64 = 0xC1B0;
pub const RIVER_WIDTH: u64 = 0xC1C0;
pub const SWELL: u64 = 0xC1D0;
/// Rolling hills in open country: a middle-sized layer over the long swells, so the plains have relief you can walk up.
pub const PLAIN_ROLL: u64 = 0xC3A0;
/// Gentle rolls and dips on inland low ground, kept above the sea (10 Dec 2026).
pub const LOW_RELIEF: u64 = 0xC3A1;
/// Bluffs and rises on flat ground by the sea (`terrain::base_parts`).
pub const SHORE_BLUFF: u64 = 0xC3A2;
pub const POND: u64 = 0xC1E0;
pub const RIDGE_FINE: u64 = 0xC1F0;
pub const RIVER_GREAT: u64 = 0xC200;
pub const RIVER_POCKET: u64 = 0xC210;
pub const RIVER_DEPTH: u64 = 0xC220;
pub const GLADE: u64 = 0xC230;
// --- rivernet.rs: drainage nodes and river bends (natural water rework, 7 Dec 2026) ---
pub const RIVER_NODE: u64 = 0xC240;
pub const RIVER_BEND: u64 = 0xC250;
// --- terrain blocks (ground covers and rock variants, 9 Dec 2026): forest floor, coarse dirt, granite, andesite, slate ---
pub const FOREST_FLOOR: u64 = 0xC300;
pub const COARSE_PATCH: u64 = 0xC310;
pub const ROCK_MIX: u64 = 0xC320;
pub const ROCK_KIND: u64 = 0xC330;
pub const ROCK_DEEP: u64 = 0xC340;
// --- terrain refine (organic terrain pass, 8 Dec 2026): rough meadow relief, rock cap ---
pub const PLAIN_ROUGH: u64 = 0xC260;
pub const ROCK_CAP: u64 = 0xC270;
pub const ROCK_CALCITE: u64 = 0xC350;
/// Flat rock outcrops that break up the open desert sand.
pub const DESERT_OUTCROP: u64 = 0xC351;
// --- river and lake beds (water part 3, 12 Dec 2026): pools and riffles, bed roughness, lake shelves ---
pub const RIVER_POOL: u64 = 0xC360;
pub const RIVER_ROUGH: u64 = 0xC370;
pub const LAKE_SHELF: u64 = 0xC380;
// --- watersheds (12 Dec 2026): which hollows a river fills to a lake instead of cutting through ---
pub const LAKE_FILL: u64 = 0xC390;
// --- new biomes (13 Dec 2026): the maple-spruce belt's warp, the cherry grove patches, petals on the ground ---
pub const MAPLE_BELT: u64 = 0xC400;
pub const CHERRY_PATCH: u64 = 0xC410;
pub const PETALS: u64 = 0xC420;
pub const GIANT_SPRUCE: u64 = 0xC430;
// --- old growth spruce (14 Dec 2026): the patches inside the pine forest where the giants stand ---
pub const OLD_GROWTH: u64 = 0xC440;
// --- river shapes (13 Dec 2026): meanders, delta distributaries, marsh braids ---
pub const RIVER_MEANDER: u64 = 0xC393;
pub const RIVER_DELTA: u64 = 0xC394;
pub const RIVER_BRAID: u64 = 0xC395;
// --- valley sides (13 Dec 2026): spurs and bays along a valley's walls, so no valley is a perfect bowl ---
pub const VALLEY_SIDE: u64 = 0xC396;
// --- cacti (13 Dec 2026): where they stand in the desert, and how each one is shaped (`cactus.rs`) ---
pub const CACTUS_FIELD: u64 = 0xC4A0;
pub const CACTUS_CELL_X: u64 = 0xC4A1;
pub const CACTUS_CELL_Z: u64 = 0xC4A2;
pub const CACTUS_ROLL: u64 = 0xC4A3;
pub const CACTUS_SHAPE: u64 = 0xC4A4;
// --- reeds (13 Dec 2026): stands of tall plants along a shore (`reeds.rs`) ---
pub const REEDS_FIELD: u64 = 0xC4B0;
pub const REEDS_CELL_X: u64 = 0xC4B1;
pub const REEDS_CELL_Z: u64 = 0xC4B2;
pub const REEDS_ROLL: u64 = 0xC4B3;
pub const REEDS_SHAPE: u64 = 0xC4B4;
// --- shrubs (14 Dec 2026): scattered patches of fruiting shrubs on a forest floor (`shrubs.rs`) ---
pub const SHRUB_PATCH: u64 = 0xC4C0;
pub const SHRUB_PATCH_X: u64 = 0xC4C1;
pub const SHRUB_PATCH_Z: u64 = 0xC4C2;
pub const SHRUB_COUNT: u64 = 0xC4C3;
pub const SHRUB_SPOT: u64 = 0xC4C4;
pub const SHRUB_STAGE: u64 = 0xC4C5;
pub const LATITUDE: u64 = 0xC1A7;
pub const MEADOW_GLADE: u64 = 0xC1A8;
// --- continents (21 Dec 2026, `continent.rs`) ---
pub const CONT_WARP_X: u64 = 0xC500;
pub const CONT_WARP_Z: u64 = 0xC501;
pub const CONT_EDGE_X: u64 = 0xC502;
pub const CONT_EDGE_Z: u64 = 0xC503;
pub const CONT_PRESENT: u64 = 0xC504;
pub const CONT_X: u64 = 0xC505;
pub const CONT_Z: u64 = 0xC506;
pub const CONT_SIZE: u64 = 0xC507;
pub const CONT_RANGE: u64 = 0xC508;
pub const CONT_MASSIF: u64 = 0xC509;
pub const CONT_PLATEAU: u64 = 0xC50A;
pub const CONT_CLIFF: u64 = 0xC50B;
pub const CONT_VALLEY: u64 = 0xC50C;
pub const CALDERA: u64 = 0xC50D;
pub const CALDERA_X: u64 = 0xC50E;
pub const CALDERA_Z: u64 = 0xC50F;
pub const CALDERA_SIZE: u64 = 0xC510;
pub const CALDERA_EDGE: u64 = 0xC511;
pub const CALDERA_GAP: u64 = 0xC512;
pub const CALDERA_FLOOR: u64 = 0xC513;
pub const CALDERA_RIM: u64 = 0xC514;
pub const CONT_SHAPE: u64 = 0xC520;
pub const CONT_AXIS: u64 = 0xC521;
pub const CONT_STRETCH: u64 = 0xC522;
pub const CONT_ARETE: u64 = 0xC523;
pub const CONT_GORGE: u64 = 0xC524;
pub const CONT_GORGE_AT: u64 = 0xC525;
pub const CONT_BRIDGE: u64 = 0xC526;
