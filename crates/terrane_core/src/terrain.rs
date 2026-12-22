//! Height, climate and biome for any column in the world, with landmarks and trails blended in.
use crate::{
    block::{Block, BlockId, COLORS},
    content::Palette,
    landform,
    noise::*,
    plan::{Kind, WorldPlan},
    salt, SEA,
};
use std::cell::RefCell;
use std::collections::HashMap;

/// Entries kept in the shore height memo before it starts again. Each is about 24 bytes.
/// Blocks over which the low-ground relief eases into its floor (`base_parts`).
const SOFT_FLOOR: f32 = 3.0;
/// Tallest shore rise or bluff on flat ground by the sea (`base_parts`), in blocks.
const BLUFF_MAX: f32 = 5.0;
const SHORE_MEMO_MAX: usize = 1 << 18;

/// Islands are placed per cell of `ISLAND_CELL` blocks. A cell holds an island with chance `ISLAND_CHANCE`, its
/// centre jittered inside the cell, so islands never pile up on one spot and the count is steady across the map.
const ISLAND_CELL: f32 = 224.0;
const ISLAND_CHANCE: f32 = 0.45;
/// A dome must rise this far above the sea floor before it lifts anything. This removes the speck islands: small domes
/// on a shallow shelf that only just poke above the sea. Continuous, because the lift is `rise - ISLAND_MIN_RISE` clamped at 0.
const ISLAND_MIN_RISE: f32 = 4.5;

/// How far an island rises at (x, z), as the height above the sea it reaches there. Zero off the islands.
/// Each island is a dome: its height falls smoothly to zero at its warped, ragged outline, with hills on top.
/// Only the 3 by 3 cells around (x, z) are looked at, and each is a hash of its own position, so the answer is a
/// pure function of (seed, x, z) and chunk load order cannot change it.
fn island_rise(seed: u64, x: f32, z: f32) -> f32 {
    let (cx, cz) = (
        (x / ISLAND_CELL).floor() as i32,
        (z / ISLAND_CELL).floor() as i32,
    );
    // Warp and hills are shared by every island that reaches this point, so they are sampled once, and only when an
    // island is close enough to matter. A point far from every island costs just the cell hashes.
    let mut warp: Option<f32> = None;
    let mut best = 0.0f32;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let (ix, iz) = (cx + dx, cz + dz);
            if rand(seed ^ salt::ISLAND, ix, iz) > ISLAND_CHANCE {
                continue;
            }
            let centre_x =
                (ix as f32 + 0.2 + 0.6 * rand(seed ^ salt::ISLAND_CENTRE_X, ix, iz)) * ISLAND_CELL;
            let centre_z =
                (iz as f32 + 0.2 + 0.6 * rand(seed ^ salt::ISLAND_CENTRE_Z, ix, iz)) * ISLAND_CELL;
            let radius = 40.0 + 40.0 * rand(seed ^ salt::ISLAND_SIZE, ix, iz);
            let peak = 9.0 + 12.0 * rand(seed ^ salt::ISLAND_PEAK, ix, iz);
            let (px, pz) = (x - centre_x, z - centre_z);
            // The warp moves the distance by at most a quarter of the radius, so farther islands cannot reach (x, z).
            if (px * px + pz * pz).sqrt() > radius * 1.3 {
                continue;
            }
            // Warp the distance so the outline wanders instead of being a circle.
            let w = *warp.get_or_insert_with(|| {
                fbm(seed ^ salt::ISLAND_WARP_X, x * 0.02, z * 0.02, 3) - 0.5
            });
            let d = (px * px + pz * pz).sqrt() / radius + w * 0.5;
            if d >= 1.0 {
                continue;
            }
            let dome = (1.0 - d * d).max(0.0);
            let hills = (fbm(seed ^ salt::ISLAND_HILLS, x * 0.05, z * 0.05, 3) - 0.5) * 6.0 * dome;
            best = best.max(peak * dome + hills);
        }
    }
    best.max(0.0)
}

/// Hash for the shore memo's (x, z, seed) keys. The memo only speeds up lookups, so any hash of the key does:
/// a multiply and a mix replace SipHash, which cost about a tenth of level-0 generation in the shore search.
#[derive(Default)]
pub(crate) struct MemoHasher(u64);

impl std::hash::Hasher for MemoHasher {
    #[inline]
    fn finish(&self) -> u64 {
        let mut h = self.0;
        h ^= h >> 31;
        h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^ (h >> 29)
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    #[inline]
    fn write_i32(&mut self, i: i32) {
        self.write_u64(i as u32 as u64);
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(23) ^ i).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

type MemoMap = HashMap<(i32, i32, u64), (f32, i32), std::hash::BuildHasherDefault<MemoHasher>>;

/// Whether `TERRANE_SURFACE_MEMO=1` turns on the per-thread surface memo in `Terrain::surface`. Off by default:
/// on the PC (3060 Ti, 24 cores) it made the load 4 to 7% slower, so it stays opt-in until that is understood.
fn surface_memo_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_SURFACE_MEMO").is_some_and(|v| v == "1"))
}

/// Surfaces kept per thread by `Terrain::surface` (see there).
const SURFACE_MEMO_MAX: usize = 1 << 16;

type SurfaceMemo = HashMap<(i32, i32, u64), Surface, std::hash::BuildHasherDefault<MemoHasher>>;

thread_local! {
    /// Heights and water levels at whole-block points for the shore search, keyed by (x, z, seed).
    static SHORE_HEIGHTS: RefCell<MemoMap> = RefCell::new(MemoMap::default());
    /// Full surfaces by the bit patterns of (x, z) and the seed. Filled by `Terrain::surface`, which generation
    /// asks for the same column many times over.
    static SURFACES: RefCell<SurfaceMemo> = RefCell::new(SurfaceMemo::default());
}

/// The grass colour of a biome: the colour its grass blocks and its leaves take. The colour of the ground block,
/// except in the desert, whose ground is the grass block in a dry straw colour.
pub fn grass_color(biome: Biome) -> [u8; 3] {
    match biome {
        Biome::Desert => DRY_GRASS,
        Biome::Autumn | Biome::Steppe => OLIVE_GRASS,
        Biome::MapleSpruce => MAPLE_SPRUCE_GRASS,
        Biome::Cherry => CHERRY_GRASS,
        Biome::OldGrowth => OLD_GROWTH_GRASS,
        _ => COLORS[grass_for(biome) as usize],
    }
}

/// The maple-spruce wood's grass: the old cool sage [70, 128, 80] warmed partway (about 45%) toward a red, so it is
/// still grass but russet-olive under the red maples (Nate, 14 Dec).
pub const MAPLE_SPRUCE_GRASS: [u8; 3] = [124, 106, 71];
/// The cherry grove's grass: a pale fresh spring green, lighter than the meadow.
pub const CHERRY_GRASS: [u8; 3] = [138, 194, 104];
/// The old-growth spruce wood's grass: a deep, cool, mossy green, darker than the pine forest's.
pub const OLD_GROWTH_GRASS: [u8; 3] = [54, 104, 76];

/// The desert's grass colour: dry straw (the old desert ground colour).
pub const DRY_GRASS: [u8; 3] = [214, 182, 98];

/// The autumn and steppe grass colour: olive. These biomes lay down the one grass block (`Block::Grass`) in this
/// colour, so there is no separate olive block (`OliveGrass` and `OliveLight` are retired, see `Block`).
pub const OLIVE_GRASS: [u8; 3] = [166, 150, 62];

/// The ground block of a biome. Trees take their leaf color from `grass_color`, so a forest's
/// leaves match the grass beside them.
pub fn grass_for(biome: Biome) -> Block {
    match biome {
        Biome::Ocean | Biome::Beach => Block::Sand,
        Biome::Snow => Block::Snow,
        Biome::Forest => Block::ForestGrass,
        Biome::Autumn => Block::Grass,
        // Desert ground is sand (Nate, 12 Dec 2026). Sand is the shore's block, and the desert's sand is the same block:
        // `sand_above_the_sea_is_always_near_water` allows it inland on desert only.
        Biome::Desert => Block::Sand,
        Biome::PineForest => Block::PineGrass,
        Biome::Meadow => Block::Grass,
        Biome::Highland => Block::WornGrass,
        Biome::Marsh => Block::PineGrass,
        Biome::Steppe => Block::Grass,
        Biome::MapleSpruce => Block::ForestGrass,
        Biome::Cherry => Block::Grass,
        Biome::OldGrowth => Block::PineGrass,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Biome {
    Ocean,
    Beach,
    Meadow,
    Forest,
    PineForest,
    Autumn,
    Desert,
    Snow,
    /// High bare ground above the tree line: scree, and heath between the rocks.
    Highland,
    /// Low wet ground just above the water: dark reed-green with clay mud and willows.
    Marsh,
    /// Dry open grass between meadow and desert: olive-tinted grass with sparse acacias.
    Steppe,
    /// Cool mixed wood between the pine forest and the broadleaf forest: tall spruce among red maples.
    MapleSpruce,
    /// Rolling upland groves of blossom trees on pale spring grass, where meadow meets forest.
    Cherry,
    /// Patches inside the pine forest of giant 2x2 spruces over mossy ground, ferns and mushrooms.
    OldGrowth,
}

/// Beds in a high rock face: true where a paler bed of stone crosses the dark rock at this height.
fn strata(seed: u64, x: f32, z: f32, y: i32) -> bool {
    let tilt = fbm(seed ^ salt::SCREE, x * 0.02, z * 0.02, 2) * 14.0;
    ((y as f32 + tilt) / 6.0).floor().rem_euclid(3.0) < 1.0
}

/// What breaks through on a mountain's steeper ground: outcrops of rock and fans of loose gravel, or None where
/// the ground keeps its cover.
fn scree(seed: u64, x: f32, z: f32) -> Option<Block> {
    let patch = fbm(seed ^ salt::SCREE, x * 0.045, z * 0.045, 3);
    if patch > 0.54 {
        Some(Block::Stone)
    } else if patch < 0.36 {
        Some(Block::Gravel)
    } else {
        None
    }
}

/// Raw land height before landmarks touch it. Continents, climate-shaped hills, ridged mountains and the rare
/// landforms (tors, buttes, spires, lakes). Rivers come later (`Terrain::shape`), so the plan's trail routes can
/// ford them.
/// Blocks of gentle bump on open plains (peak to trough, before the `open` mask). Tunable: raise for livelier meadows.
pub const PLAIN_ROUGH_BLOCKS: f32 = 6.0;
/// Steepest height step per block (`Column` slope) that still wears grass. At or above it the bank is stone, so
/// cliffs and steep sides show rock while flat tops keep their grass. Tunable: lower it for more exposed rock.
pub const CLIFF_SLOPE: i32 = 3;
/// Desert sand holds steeper banks than grass does: only real cliffs show stone there, so the stepped benches stop
/// leaving thin dark stone slivers in the sand (audit 12 Dec 2026).
pub const DESERT_CLIFF_SLOPE: i32 = 5;

/// Whether a column is cherry grove: temperate, between the meadow's and the forest's moisture, on rising ground off
/// the valley floors, inside a slow patch field so groves come as a few hills' worth of blossom, not as a band.
/// Reads only the column's own climate and the seed, so every chunk agrees.
pub fn cherry_here(
    seed: u64,
    x: f32,
    z: f32,
    temp: f32,
    moist: f32,
    above: i32,
    slope: i32,
) -> bool {
    if !(0.42..0.58).contains(&temp)
        || !(0.37..0.54).contains(&moist)
        || above < 6
        || slope >= CLIFF_SLOPE
    {
        return false;
    }
    let patch = fbm(seed ^ salt::CHERRY_PATCH, x * 0.0028, z * 0.0028, 3);
    // The climate window shrinks the patch at its edges, so a grove fades out where its climate does.
    let fit = cherry_fit(temp, moist);
    patch + 0.08 * fit > CHERRY_PATCH_AT
}

/// Patch field value above which a column is grove (with the climate fit added). Lower it for more groves.
const CHERRY_PATCH_AT: f32 = 0.545;

/// Where the old-growth patch field turns the pine forest into old growth (about a fifth of the pine forest).
const OLD_GROWTH_AT: f32 = 0.56;

/// The old-growth patch field at a point: a slow noise, so the stands are a few hundred blocks across.
fn old_growth_field(seed: u64, x: f32, z: f32) -> f32 {
    fbm(seed ^ salt::OLD_GROWTH, x * 0.0030, z * 0.0030, 3)
}

/// How much of the pine forest's ground at a point is old growth, 0 to 1 (a soft edge for the grass colour).
fn old_growth_weight(seed: u64, x: f32, z: f32) -> f32 {
    smoothstep(
        OLD_GROWTH_AT - 0.05,
        OLD_GROWTH_AT + 0.01,
        old_growth_field(seed, x, z),
    )
}

/// How well a climate suits blossom: 1 at the window's heart, 0 at its edge.
fn cherry_fit(temp: f32, moist: f32) -> f32 {
    ((1.0 - ((temp - 0.50) / 0.08).abs()) * (1.0 - ((moist - 0.455) / 0.085).abs())).max(0.0)
}

/// The soft share of cherry grass on a column, 0 to 1: the grove's patch field over a ramp a little wider than the
/// biome's own edge, so the pale grass fades in round a grove instead of stopping at its last tree.
pub fn cherry_weight(seed: u64, x: f32, z: f32, temp: f32, moist: f32, above: i32) -> f32 {
    if !(0.42..0.58).contains(&temp) || !(0.37..0.54).contains(&moist) || above < 2 {
        return 0.0;
    }
    let patch = fbm(seed ^ salt::CHERRY_PATCH, x * 0.0028, z * 0.0028, 3);
    let v = patch + 0.08 * cherry_fit(temp, moist);
    smoothstep(CHERRY_PATCH_AT - 0.06, CHERRY_PATCH_AT + 0.01, v)
        * smoothstep(2.0, 6.0, above as f32)
}

pub fn base_height(seed: u64, x: f32, z: f32) -> f32 {
    let b = base_parts(seed, x, z);
    b.h + b.extra
}
/// Whether rivers carve their valleys into the land (`landform::carve_valley`). On by default; `TERRANE_VALLEYS=off`
/// leaves the land as the noise made it (rivers still cut their channels), for measuring what the valleys cost and
/// change. It changes the world, so it is a separate mode with its own digests. Read once.
pub fn valleys_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_VALLEYS").is_none_or(|v| v != "off"))
}

/// Octaves of the hill noise in `base_parts`. The default is 4, the output the world has always had. `TERRANE_FAST_HILLS=1`
/// drops the finest octave (about one sixth of the hill term's instructions), which changes the land, so it is a
/// separate mode with its own digests. Read once.
fn hill_octaves() -> u32 {
    static FAST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *FAST.get_or_init(|| std::env::var_os("TERRANE_FAST_HILLS").is_some_and(|v| v == "1")) {
        3
    } else {
        4
    }
}

/// Height range of the small knolls and hollows on mountain slopes (`mountain_knoll`).
const MOUNTAIN_KNOLLS: f32 = 20.0;
/// Blocks past a channel's edge where the knolls begin (`Terrain::shape`).
const KNOLL_CLEAR: f32 = 4.0;

/// Knolls and hollows a dozen blocks across on high mountain ground (`Terrain::shape`, after the valleys are carved),
/// so a broad slope or a wide valley side breaks into irregular steps instead of long even terrace rings (13 Dec 2026,
/// the "curved terraced bowl" at seed 7 near 1420,-1224, which is a valley side carved smooth by `rivernet::sample`).
fn mountain_knoll(seed: u64, x: f32, z: f32, mountains: f32, h: f32) -> f32 {
    if mountains <= 0.0 || !knolls_on() {
        return 0.0;
    }
    let altitude = smoothstep(SEA as f32 + 12.0, SEA as f32 + 50.0, h);
    (fbm(seed ^ salt::MOUNTAIN_DETAIL ^ 0x5EED, x * 0.07, z * 0.07, 2) - 0.5)
        * MOUNTAIN_KNOLLS
        * mountains
        * altitude
}

/// Whether `TERRANE_MOUNTAIN_KNOLLS=off` turns the mountain knolls off (A/B for the look).
fn knolls_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_MOUNTAIN_KNOLLS").is_none_or(|v| v != "off"))
}

/// Raw height, the hill noise it is built from, that noise's height scale, and the mountain mask. `shape` reuses the hill noise to
/// level trails instead of computing it twice.
pub fn base_parts(seed: u64, x: f32, z: f32) -> BaseParts {
    if crate::continent::on() {
        return crate::continent::parts(seed, x, z);
    }
    let sea = SEA as f32;
    // Bend the coordinates first so coasts and ranges meander instead of forming round blobs.
    let (wx, wz) = (
        x + (fbm(seed ^ salt::WARP_X, x * 0.0019, z * 0.0019, 2) - 0.5) * 300.0,
        z + (fbm(seed ^ salt::WARP_Z, x * 0.0019, z * 0.0019, 2) - 0.5) * 300.0,
    );
    let cont = fbm(seed, wx * 0.0011, wz * 0.0011, 4);
    let st = landform::styles(landform::climate(seed, x, z));
    let hills = fbm(seed ^ salt::HILLS, x * 0.008, z * 0.008, hill_octaves());
    let mountains = smoothstep(0.52, 0.70, cont);
    // Ridged mountains: sharp crests and spurs with smooth valleys between, instead of round domes.
    let ridge = if mountains > 0.0 {
        landform::ridged(seed ^ salt::RIDGE, wx * 0.0021, wz * 0.0021, 3)
    } else {
        0.0
    };
    // The hills take the climate's shape: pressed flat in open plains, fuller in woods and cold country, and
    // a little rougher in dry country so its terraces read. Mountains keep their full relief everywhere.
    let open = st.plains * (1.0 - mountains);
    let amp = 24.0
        * (0.4 + mountains)
        * (1.0 + 0.35 * st.woods + 0.4 * st.cold + 0.5 * st.arid - 0.72 * open);
    // Long low swells keep the plains from being a table: the ground rises and falls a few blocks over hundreds.
    // Rolling hills sit on top: raise-only, band-limited to one value-noise octave about 130 blocks across, so the
    // coarse LOD rings sample them about as well as the fine ones (tests/lod_match.rs). They fade out toward the sea.
    let inland = smoothstep(sea + 2.0, sea + 14.0, sea + (cont - 0.43) * 130.0);
    let far = smoothstep(sea + 30.0, sea + 80.0, sea + (cont - 0.43) * 130.0);
    let roll = if open > 0.0 {
        (value(seed ^ salt::PLAIN_ROLL, x * 0.008, z * 0.008) - 0.5).max(0.0)
            * (48.0 + 110.0 * far)
            * open
            * inland
    } else {
        0.0
    };
    let swell = if open > 0.0 {
        (fbm(seed ^ salt::SWELL, x * 0.0032, z * 0.0032, 2) - 0.5) * 18.0 * open
    } else {
        0.0
    } + roll;
    // Open plains get gentle bumps a few blocks high, so meadows read as rolling ground, not stepped benches.
    // Faded out near the coast, gated on the broad height (as the wet flats are), so the bumps never cut the shore.
    // Skipped where the plains mask is zero (most of the map), so the noise is only computed where it is used.
    let inland = smoothstep(sea + 14.0, sea + 30.0, sea + (cont - 0.43) * 130.0);
    let plain_rough = if open * inland > 0.0 {
        (fbm(seed ^ salt::PLAIN_ROUGH, x * 0.02, z * 0.02, 2) - 0.5)
            * PLAIN_ROUGH_BLOCKS
            * open
            * inland
    } else {
        0.0
    };
    let mut h = sea
        + (cont - 0.43) * 130.0
        + (hills - 0.5) * amp
        + swell
        + plain_rough
        + mountains * ridge * 165.0
        + (fbm(seed ^ salt::MOUNTAIN_DETAIL, x * 0.035, z * 0.035, 2) - 0.5)
            * 5.0
            * (0.25 + mountains + 0.25 * st.cold);
    // Gentle relief on inland low ground (10 Dec 2026): small rolls and dips, only where the land already stands above
    // the sea, and never below sea + 1, so the shore band and the ocean keep their places.
    let low = (1.0 - mountains) * (1.0 - inland) * smoothstep(sea - 1.0, sea + 3.0, h);
    if low > 0.0 {
        let dip = (value(seed ^ salt::LOW_RELIEF, x * 0.012, z * 0.012) - 0.5) * 14.0 * low;
        // Never raise the ground: lifting every low column to sea + 1 left a flat shelf whose edge was a sheer wall
        // under the water (17 Dec 2026, seed 738 at -300, 124). The dip may only lower it, down to sea + 1.
        // A hard floor at sea + 1 pressed wide plains into one flat sheet at 48 (shores with no elevation change), so
        // the floor is soft: a smooth maximum over `SOFT_FLOOR` blocks, still never below the floor itself.
        let floor = h.min(sea + 1.0);
        let d = h + dip - floor;
        h = floor
            + if d >= SOFT_FLOOR {
                d
            } else if d <= -SOFT_FLOOR {
                0.0
            } else {
                (d + SOFT_FLOOR) * (d + SOFT_FLOOR) / (4.0 * SOFT_FLOOR)
            };
    }
    let land = smoothstep(sea + 2.0, sea + 8.0, h);
    // The broad height: continents and mountains, without the hills. The wet flats and lakes are gated on it, not
    // on the local height, because a gate on the height it changes would fold the ground into steps.
    let broad = sea + (cont - 0.43) * 130.0 + mountains * ridge * 165.0;

    // Wet lowland flattens into wet flats a few blocks above the sea, with pools in the hollows.
    let low = 1.0 - smoothstep(sea + 6.0, sea + 20.0, broad);
    if st.wet > 0.0 && low > 0.0 {
        let pond = fbm(seed ^ salt::POND, x * 0.009, z * 0.009, 2);
        // Low, gently rolling flats a few blocks over the sea, with a few broad pools in the deepest hollows (not a
        // field of small round ponds).
        let flat =
            sea + 4.5 + (h - sea) * 0.25 + (0.5 - pond) * 4.0 - smoothstep(0.62, 0.86, pond) * 6.5;
        h += (flat - h) * st.wet * low * 0.85;
    }
    // Rare landforms, each only in its own country. Kept apart from the height and returned on their own: the plan
    // routes trails over the ground without them, and `shape` lowers them where a trail passes.
    let mut extra = 0.0;
    // Shore relief (17 Dec 2026), added below with the other landforms so trails level it where they pass: near a coast the continent noise can sit flat for hundreds of blocks, so plains met
    // the sea at one height. Raise-only rises and bluffs, up to `BLUFF_MAX` blocks, gated on the broad height (not
    // on `h`, which a gate on its own result would fold into steps). Zero where the broad ground is at the sea, so
    // the coastline stays put; full a few blocks of broad height inland, fading out in the hills.
    let mut shore_rise = 0.0;
    let broad_here = sea + (cont - 0.43) * 130.0;
    let bluff_w = smoothstep(sea + 0.5, sea + 3.5, broad_here)
        * (1.0 - smoothstep(sea + 14.0, sea + 30.0, broad_here))
        * (1.0 - mountains);
    if bluff_w > 0.0 {
        let n = value(seed ^ salt::SHORE_BLUFF, x * 0.010, z * 0.010);
        shore_rise = smoothstep(0.20, 0.95, n) * BLUFF_MAX * bluff_w;
    }
    extra += shore_rise;
    // Dry country is stepped: flat benches with short risers, which turn to stone where they are steep.
    // Mountains are left out: the benches stay on the highlands only.
    let bench_w = st.arid * (1.0 - smoothstep(0.2, 0.6, mountains));
    if bench_w > 0.0 && h > sea + 3.0 {
        let a = h - sea;
        extra += (sea + landform::terrace(a, 6.0) - h) * bench_w * 0.85;
    }
    // Mountains get crags and gullies instead of benches: ridged noise, more relief the higher the ground. It sits
    // with the landforms, so trails route over the smooth ground and `shape` levels them where they pass.
    if mountains > 0.0 {
        let altitude = smoothstep(sea + 8.0, sea + 50.0, h);
        let crag = landform::ridged(seed ^ salt::MOUNTAIN_CRAG, x * 0.047, z * 0.047, 4) - 0.42;
        let scree = landform::ridged(seed ^ salt::MOUNTAIN_CRAG ^ 1, x * 0.13, z * 0.13, 2) - 0.45;
        extra += (crag * 16.0 + scree * 3.0) * mountains * altitude;
    }
    let tor_w = (st.plains * 0.9 + st.woods * 0.3 + st.cold * 0.5).min(1.0) * land;
    if tor_w > 0.05 {
        extra += landform::tors(seed, x, z) * tor_w;
    }
    if st.arid > 0.05 && land > 0.0 {
        extra += landform::buttes(seed, x, z) * st.arid * land;
    }
    let spire_w = (st.cold * smoothstep(sea + 18.0, sea + 40.0, h))
        .max(smoothstep(sea + 60.0, sea + 80.0, h) * (1.0 - st.woods));
    if spire_w > 0.05 {
        extra += landform::spires(seed, x, z) * spire_w;
    }
    // Lakes are sunk later, each at its own level (`Terrain::shape`).
    BaseParts {
        h,
        hills,
        amp,
        mountains,
        extra,
    }
}

/// The parts of the raw height (`base_parts`).
#[derive(Clone, Copy, Debug)]
pub struct BaseParts {
    /// Height without the rare landforms.
    pub h: f32,
    /// The hill noise and its height scale, for levelling trails.
    pub hills: f32,
    pub amp: f32,
    /// The smooth mountain mask.
    pub mountains: f32,
    /// Height the landforms add on top (terraces, tors, buttes, spires). A terrace can also take some away.
    pub extra: f32,
}

/// Spacing of the grid the land's lower envelope is sampled on, in blocks.
const ENVELOPE_GRID: i32 = 48;
/// River levels sit this share of the envelope's height over the sea, so rivers in high country cut a little below
/// the land round them instead of running along its top.
const LEVEL_SHARE: f32 = 0.6;
/// And this many blocks under it, so the hollows between envelope samples stay dry.
const LEVEL_MARGIN: f32 = 3.0;

/// The lowest raw ground (`coarse_height`) among the 3 by 3 envelope grid points round grid point (i, j). Memoized
/// per thread: neighbouring columns ask for the same few points. A pure function of (seed, i, j).
fn envelope_node(seed: u64, i: i32, j: i32) -> f32 {
    let slot = ((i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77)) >> 20;
    ENVELOPE_MEMO.with(|m| {
        let mut m = m.borrow_mut();
        let e = &mut m[slot as usize & (ENVELOPE_MEMO_SIZE - 1)];
        if e.0 == seed && e.1 == i && e.2 == j {
            return e.3;
        }
        let mut low = f32::MAX;
        for b in j - 1..=j + 1 {
            for a in i - 1..=i + 1 {
                low = low.min(grid_height(seed, a, b));
            }
        }
        *e = (seed, i, j, low);
        low
    })
}
/// `coarse_height` at envelope grid point (i, j), memoized per thread: each point serves the nine envelope nodes
/// round it.
fn grid_height(seed: u64, i: i32, j: i32) -> f32 {
    let slot = ((i as u32).wrapping_mul(0x85EB_CA77) ^ (j as u32).wrapping_mul(0x9E37_79B1)) >> 20;
    GRID_MEMO.with(|m| {
        if let Some(e) = m.borrow().get(slot as usize & (ENVELOPE_MEMO_SIZE - 1)) {
            if e.0 == seed && e.1 == i && e.2 == j {
                return e.3;
            }
        }
        let g = ENVELOPE_GRID as f32;
        let h = coarse_height(seed, i as f32 * g, j as f32 * g);
        m.borrow_mut()[slot as usize & (ENVELOPE_MEMO_SIZE - 1)] = (seed, i, j, h);
        h
    })
}
const ENVELOPE_MEMO_SIZE: usize = 4096;
thread_local! {
    static ENVELOPE_MEMO: RefCell<Vec<(u64, i32, i32, f32)>> =
        RefCell::new(vec![(u64::MAX, i32::MIN, i32::MIN, 0.0); ENVELOPE_MEMO_SIZE]);
    static ENVELOPE_LAST: std::cell::Cell<(u64, i32, i32, [f32; 4])> =
        const { std::cell::Cell::new((u64::MAX, i32::MIN, i32::MIN, [0.0; 4])) };
    static GRID_MEMO: RefCell<Vec<(u64, i32, i32, f32)>> =
        RefCell::new(vec![(u64::MAX, i32::MIN, i32::MIN, 0.0); ENVELOPE_MEMO_SIZE]);
}

/// The land's lower envelope at (x, z): a smooth surface that stays at or under the ground round it, sampled every
/// `ENVELOPE_GRID` blocks and blended between samples. Water levels come from it, so water never stands above the
/// land beside it. A coast pulls it down to the sea floor.
pub fn envelope(seed: u64, x: f32, z: f32) -> f32 {
    let g = ENVELOPE_GRID as f32;
    let (fx, fz) = (x / g, z / g);
    let (i, j) = (fx.floor() as i32, fz.floor() as i32);
    let (tx, tz) = (fx - i as f32, fz - j as f32);
    // Smoothstep weights: the level has no kinks at the grid lines.
    let (tx, tz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    // Neighbouring columns nearly always fall in the same grid square, so its four corners are kept from the last
    // call on this thread.
    let [a, b, c, d] = ENVELOPE_LAST.with(|last| {
        let l = last.get();
        if l.0 == seed && l.1 == i && l.2 == j {
            return l.3;
        }
        let corners = [
            envelope_node(seed, i, j),
            envelope_node(seed, i + 1, j),
            envelope_node(seed, i, j + 1),
            envelope_node(seed, i + 1, j + 1),
        ];
        last.set((seed, i, j, corners));
        corners
    });
    let top = a + (b - a) * tx;
    let bottom = c + (d - c) * tx;
    top + (bottom - top) * tz
}

/// The water level a river or lake takes at (x, z), as a height in blocks: the water's top block is its floor.
/// Never under the sea. High country holds its rivers high, and they come down toward the coast a block at a time.
pub fn level_at(seed: u64, x: f32, z: f32) -> f32 {
    let e = envelope(seed, x, z) - SEA as f32;
    SEA as f32 + (LEVEL_SHARE * e - LEVEL_MARGIN).max(0.0)
}

/// The water level of the rivers at a column: the level of the river whose channel holds it most, or of the nearer
/// river when neither channel reaches it. The sea's level where no river is near.
pub fn river_level(_seed: u64, _x: f32, _z: f32, rivers: &landform::Rivers) -> f32 {
    holding(rivers).map_or(SEA as f32, |c| c.level)
}

/// The river cut that holds a column most: the stronger channel, else the nearer river.
fn holding(rivers: &landform::Rivers) -> Option<&landform::RiverCut> {
    let (g, s) = (rivers.great(), rivers.stream());
    match (g.present(), s.present()) {
        (false, false) => None,
        (true, false) => Some(g),
        (false, true) => Some(s),
        (true, true) => Some(
            if g.channel > s.channel || (g.channel == s.channel && g.past <= s.past) {
                g
            } else {
                s
            },
        ),
    }
}

/// A lake's one water level, from its pit (`rivernet`). The value sits half a block over its top block, so rounding
/// never splits a lake.
pub fn lake_level(_seed: u64, lake: &landform::Lake) -> f32 {
    water_top(lake.level) as f32 + 0.5
}

/// The river current at (x, z) for the renderer: `landform::river_flow`, faded out inside a lake. A river's line runs
/// on through its lake to the pit, but a lake's water is still, so the current eases out as the river enters it.
pub fn river_current(seed: u64, x: f32, z: f32) -> Option<(f32, f32, f32)> {
    let (dx, dz, s) = landform::river_flow(seed, x, z)?;
    let lake = landform::lake(seed, x, z, &|x, z, roll| lake_allowed(seed, x, z, roll))
        .map_or(0.0, |l| l.strength);
    let s = s * (1.0 - smoothstep(0.05, 0.35, lake));
    (s > 0.0).then_some((dx, dz, s))
}

/// Lake strength at which its rim stands at full height (`shape`); water stands only inside it.
const LAKE_RIM_FULL: f32 = 0.06;

/// No lake is centred within this many blocks of the origin, where the spawn plaza stands.
const LAKE_SPAWN_CLEAR: f32 = 170.0;
/// Blocks past the spawn plaza's blend over which mountain valleys fade in (`shape`).
const SPAWN_VALLEY_FADE: f32 = 160.0;
/// Two channel edges closer than this to a column, at one level, take the ground between them under water.
const MERGE_PAST: f32 = 3.0;

/// Whether the lake whose basin is centred at (x, z) exists, from its roll (0..1): lakes lie in the lowland and the
/// hills alike, but not up in the high ranges, and seldom in dry country. Decided once for the whole lake, at its
/// centre, so a lake is either there in full or not at all.
pub fn lake_allowed(seed: u64, x: f32, z: f32, roll: f32) -> bool {
    // The spawn plaza at the origin keeps its ground dry (`shape`), so no lake sits round it.
    if x * x + z * z < LAKE_SPAWN_CLEAR * LAKE_SPAWN_CLEAR {
        return false;
    }
    let (mountains, arid) = lake_site(seed, x, z);
    roll < (1.0 - smoothstep(0.45, 0.8, mountains)) * (1.0 - 0.8 * arid)
}

/// The mountain mask and aridity at a lake centre. `rivernet::pit_lake` asks about the same few centres again for every
/// point it searches, so the last 256 answers are kept in a direct-mapped table keyed by the exact bits of (seed, x, z).
/// The values are a pure function of those bits, so the table never changes an answer.
fn lake_site(seed: u64, x: f32, z: f32) -> (f32, f32) {
    const SLOTS: usize = 256;
    type Slot = Option<(u64, u32, u32, f32, f32)>;
    thread_local! {
        static SITES: std::cell::RefCell<[Slot; SLOTS]> = const { std::cell::RefCell::new([None; SLOTS]) };
    }
    let (xb, zb) = (x.to_bits(), z.to_bits());
    let h = (seed
        ^ (xb as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (zb as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
    .wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let slot = (h >> 56) as usize % SLOTS;
    SITES.with(|t| {
        let mut t = t.borrow_mut();
        if let Some((s, a, b, m, ar)) = t[slot] {
            if s == seed && a == xb && b == zb {
                return (m, ar);
            }
        }
        let (wx, wz) = (
            x + (fbm(seed ^ salt::WARP_X, x * 0.0019, z * 0.0019, 2) - 0.5) * 300.0,
            z + (fbm(seed ^ salt::WARP_Z, x * 0.0019, z * 0.0019, 2) - 0.5) * 300.0,
        );
        let mountains = if crate::continent::on() {
            base_parts(seed, x, z).mountains
        } else {
            smoothstep(0.52, 0.70, fbm(seed, wx * 0.0011, wz * 0.0011, 4))
        };
        let arid = landform::styles(landform::climate(seed, x, z)).arid;
        t[slot] = Some((seed, xb, zb, mountains, arid));
        (mountains, arid)
    })
}

/// Rivers and lakes stand at whole multiples of this many blocks over the sea, so a river runs flat for a stretch
/// and then drops this far in a short fall, instead of a one-block step every few blocks.
pub const WATER_STEP: f32 = 2.0;

/// The highest block holding water for a water level (`level_at`): the level rounded down to a whole step over the
/// sea, so the sea itself is exact.
pub fn water_top(level: f32) -> i32 {
    let over = (level - SEA as f32).max(0.0);
    SEA + ((over / WATER_STEP).floor() * WATER_STEP) as i32
}

/// Whether the column `dx`, `dz` blocks away is under water, when the caller already knows (see `column_near`).
pub type Near<'a> = &'a dyn Fn(i32, i32) -> Option<bool>;

/// The search for water round one column, in rings of whole blocks along the four axes, kept between asks: the
/// shore rules ask several reaches about the same column, and each ring is looked at once. `within(r)` answers as
/// a fresh search out to `r` would.
struct WaterSearch<'a> {
    terrain: &'a Terrain,
    x: i32,
    z: i32,
    near: Near<'a>,
    /// Rings 1 to `done` are searched; `found` is the first wet ring among them.
    done: std::cell::Cell<i32>,
    found: std::cell::Cell<Option<i32>>,
}

impl<'a> WaterSearch<'a> {
    fn new(terrain: &'a Terrain, x: i32, z: i32, near: Near<'a>) -> Self {
        Self {
            terrain,
            x,
            z,
            near,
            done: std::cell::Cell::new(0),
            found: std::cell::Cell::new(None),
        }
    }
    /// True when there is water within `reach` blocks along one of the four axes.
    fn within(&self, reach: f32) -> bool {
        const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        if let Some(d) = self.found.get() {
            return d as f32 <= reach;
        }
        let last = reach.floor() as i32;
        for r in self.done.get() + 1..=last {
            self.done.set(r);
            for (dx, dz) in DIRS {
                let wet = match (self.near)(dx * r, dz * r) {
                    Some(wet) => wet,
                    None => {
                        let (h, water) =
                            self.terrain.shore_height(self.x + dx * r, self.z + dz * r);
                        h < water as f32
                    }
                };
                if wet {
                    self.found.set(Some(r));
                    return true;
                }
            }
        }
        false
    }
}

/// The ground at a column and the water over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub h: f32,
    pub on_trail: bool,
    /// A path column on the stepped strip down the middle of a trail (`trail::STEP_REACH`) whose ground is half a
    /// block over the whole block below: it stands one block up, with a path slab or stair on its top.
    pub path_step: bool,
    /// True in a trail's fade, where coarse dirt breaks the path up into the grass.
    pub trail_coarse: bool,
    /// True within `trail::CLEAR` blocks of a trail's edge, where steppe coarse-dirt patches are left out.
    pub trail_near: bool,
    /// The highest block that holds water at this column (`SEA` for the sea). Water fills every block above the
    /// ground up to and including this one.
    pub water: i32,
    /// The water top of a river channel or lake within a few blocks of this column (`SEA` when none is). Coarse
    /// levels read it to find narrow channels their own samples step over.
    pub water_near: i32,
}
/// Rolling relief past the spawn plaza's flat pad. `rim` is the rim distance in blocks, `pad` the flat pad's
/// edge and `end` the far end of the blend. Zero on the pad and the village (its farms reach about 50 blocks
/// out), it fades in from the pad's edge over 18 blocks and fades out over the last 24 blocks of the blend, so
/// the land rejoins the natural world. Hills are about 40 blocks across with a few blocks of rise, plus
/// block-scale micro-relief. A pure function of (x, z) and the plan, so load order cannot change it.
fn spawn_ring_relief(seed: u64, x: f32, z: f32, rim: f32, pad: f32, end: f32) -> f32 {
    let w = smoothstep(pad, pad + 18.0, rim) * (1.0 - smoothstep(end - 24.0, end, rim));
    if w <= 0.0 {
        return 0.0;
    }
    let hills = (fbm(seed ^ salt::SPAWN_RING_HILLS, x * 0.012, z * 0.012, 3) - 0.5) * 20.0;
    let micro = (value(seed ^ salt::SPAWN_RING_MICRO, x * 0.22, z * 0.22) - 0.5) * 1.6;
    (hills + micro) * w
}

/// The densest a column's tree density can be. A tree candidate above this roll never plants.
pub const MAX_TREE_DENSITY: f32 = 0.95;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Column {
    pub height: i32,
    /// The highest block that can hold water here: `SEA` at sea and on most land, higher on a river or lake above the
    /// sea. The column is under water when `height < water`.
    pub water: i32,
    /// How far the water beside this column stands over this column's own (0 almost everywhere): where a river steps
    /// down, the lower side gets a short fall of flowing water this many blocks tall. Level 0 only.
    pub fall: u8,
    /// Lowest fine ground under this column. Equal to `height` at level 0. A coarse cell is water
    /// if any fine column under it is under water, so the water test uses this value.
    pub low: i32,
    pub top: Block,
    pub biome: Biome,
    pub tree_density: f32,
    /// Grass color of this column, blended softly between biomes. Renderers use it for grass tops.
    pub grass: [u8; 3],
    /// A terrain block that shows on the top instead of `top` (forest floor, coarse dirt, exposed rock). 0: `top`.
    /// Game ids from `content::Palette`; it never changes what the column is (trees, water and plants read `top`).
    pub cover: BlockId,
    /// The stone band's block above `SLATE_DEPTH` (granite or andesite in rocky ground). 0: plain stone.
    pub rock: BlockId,
    /// The stone band's block below `SLATE_DEPTH` (slate). 0: the same as `rock`, or plain stone.
    pub deep: BlockId,
}

/// Below this world height the stone of a column can turn to slate (`Column::deep`).
pub const SLATE_DEPTH: i32 = 20;

/// Raises a dry column beside water that stands higher than its ground to that water's top, so a river held up above
/// the sea never spills sideways when the fluid rule looks at it (`tests/river_fluid.rs`): where a river steps down,
/// the bank on the lower side of the step can sit a block or two under the upper water. `beside` holds the surfaces
/// of the four columns that share a face with this one. Level 0 only.
pub fn seal_bank(c: &mut Column, beside: [Surface; 4]) {
    if c.height < c.water {
        return;
    }
    // A dry column exactly at a lake's or river's water top is a block poking up flush with the surface, a ring of
    // them round every pond. Sink it one block under that water, as lake bed sand, so the surface stays one level.
    // At the sea's level only a dry block with water on all four sides is an islet top poking through the sea: a
    // shore keeps its beach, so the coastline does not move.
    let wet = |o: &Surface| (o.h.floor() as i32) < o.water && o.water == c.water;
    let rim = c.water > SEA && beside.iter().all(wet);
    let islet = c.water == SEA && beside.iter().all(wet);
    if c.height == c.water && (rim || islet) {
        c.height -= 1;
        c.low = c.height;
        c.top = Block::Sand;
        // An islet top sunk under the sea is the sea's own ground (a narrow spring at the sea's level left some).
        if islet {
            c.biome = Biome::Ocean;
        }
        return;
    }
    // A dry column with the same water on two opposite sides, at most two blocks over it, is a one-wide strip between
    // two waters (a bar between a channel's lobes, a ridge where a stream runs in beside a river, a sandbar off a
    // flat shore). It goes under that water, so the two are one surface. `beside` is +x, -x, +z, -z.
    let open = |o: &Surface| ((o.h.floor() as i32) < o.water).then_some(o.water);
    for (a, b) in [(0, 1), (2, 3)] {
        if let (Some(wa), Some(wb)) = (open(&beside[a]), open(&beside[b])) {
            if wa == wb && c.height >= wa && c.height <= wa + 2 {
                c.water = wa;
                c.height = wa - 1;
                c.low = c.low.min(c.height);
                c.top = Block::Sand;
                // Under the sea it is the sea's own ground.
                if wa <= SEA {
                    c.biome = Biome::Ocean;
                }
                return;
            }
        }
    }
    let was = c.height;
    for o in beside {
        if (o.h.floor() as i32) < o.water && o.water > c.height {
            c.height = o.water;
            c.low = c.height;
        }
    }
    // A trail column lifted to hold a pond in is the pond's bank, not the path: it stays out of the
    // walkable strip so the path's own steps stay one block (tests/trail_profile.rs, seed 7 at -445, 703).
    if c.top == Block::Path && c.height > was {
        c.top = Block::Sand;
    }
}

pub struct Terrain {
    pub plan: std::sync::Arc<WorldPlan>,
    /// Surfaces already computed, shared by every thread (`Terrain::surface`).
    surfaces: SharedSurfaces,
}

/// Whether `TERRANE_SURFACE_SHARED=off` turns off the shared surface memo in `Terrain::surface`.
fn surface_shared_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_SURFACE_SHARED").is_none_or(|v| v != "off"))
}

/// Shards of the shared surface memo. A column set asks for its 34 x 34 ring and its shore pad, most of which its
/// neighbours (often built on other threads) ask for too: on `bench 7` two thirds of the surfaces asked for are
/// repeats. Shards keep the locks short and apart.
const SURFACE_SHARDS: usize = 64;
/// Surfaces kept per shard; a full shard starts over. Clearing changes speed, never results.
const SURFACE_SHARD_MAX: usize = 1 << 14;

type SurfaceShard = HashMap<(u32, u32), Surface, std::hash::BuildHasherDefault<MemoHasher>>;

/// The shared surface memo: every surface is a pure function of the plan and the point, so whichever thread computed
/// it, the value is the same.
struct SharedSurfaces(Box<[std::sync::Mutex<SurfaceShard>]>);

impl SharedSurfaces {
    fn new() -> Self {
        Self(
            (0..SURFACE_SHARDS)
                .map(|_| std::sync::Mutex::new(SurfaceShard::default()))
                .collect(),
        )
    }
    fn shard(&self, key: (u32, u32)) -> &std::sync::Mutex<SurfaceShard> {
        // Points a chunk apart land in different shards, so threads on different chunks rarely meet on a lock.
        let h = ((key.0 >> 5) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ ((key.1 >> 5) as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        &self.0[(h >> 58) as usize % SURFACE_SHARDS]
    }
}

impl Terrain {
    pub fn new(plan: std::sync::Arc<WorldPlan>) -> Self {
        Self {
            plan,
            surfaces: SharedSurfaces::new(),
        }
    }
}
/// Underwater ground by place and depth: Perlin patches of sand, gravel and clay. Shallows are mostly
/// sand in fine patches; deeper water has broader patches with more gravel, and clay pools in the deep.
/// Depends only on the seed and the column, so it is the same whatever order chunks load in.
fn seabed_material(seed: u64, x: f32, z: f32, depth: i32) -> Block {
    let deep = smoothstep(2.0, 9.0, depth as f32);
    let freq = 0.09 - 0.05 * deep;
    let patch = perlin(seed ^ salt::SEABED_PATCH, x * freq, z * freq);
    let clay = perlin(seed ^ salt::SEABED_CLAY, x * 0.05, z * 0.05);
    if deep > 0.3 && clay > 0.72 {
        Block::Clay
    } else if patch > 0.66 - 0.14 * deep {
        Block::Gravel
    } else {
        Block::Sand
    }
}

/// True when the real ocean lies within about six blocks of (x, z): one of eight points round it is under the sea.
/// Only called for the low ground that could be beach, so the eight extra height reads stay rare.
pub fn near_ocean(seed: u64, x: f32, z: f32) -> bool {
    const R: f32 = 6.0;
    let k = std::f32::consts::FRAC_1_SQRT_2 * R;
    [
        (R, 0.0),
        (-R, 0.0),
        (0.0, R),
        (0.0, -R),
        (k, k),
        (k, -k),
        (-k, k),
        (-k, -k),
    ]
    .iter()
    .any(|&(dx, dz)| coarse_height(seed, x + dx, z + dz) < SEA as f32)
}

/// Gentle beach slope. Heights at or below the sea are unchanged, so the coastline stays where it is.
/// Land above the sea is pulled down to half its height over the first 6 blocks, which spreads the
/// sand into a wide band. Output is never below the sea when the input is not.
pub fn shore_profile(h: f32) -> f32 {
    let a = h - SEA as f32;
    if a <= 0.0 {
        return h;
    }
    let w = 1.0 - smoothstep(0.0, 6.0, a);
    SEA as f32 + a + (0.5 * a - a) * w
}

/// Blocks past the spawn plaza's flat pad that the spawn biome covers in full: the village and the ground around it.
pub const SPAWN_ZONE: f32 = 56.0;
/// Blocks over which the spawn biome thins out past `SPAWN_ZONE`. A per-column dither decides, so no edge shows.
pub const SPAWN_FEATHER: f32 = 16.0;
/// Blocks over which the spawn grass colour fades out. Longer than `SPAWN_FEATHER`, so no colour step between
/// neighbouring blocks is larger than the biome borders already allow.
pub const SPAWN_GRASS_FEATHER: f32 = 40.0;
/// The biomes a seed can give its spawn village. Shore and high ground are left out: a village sits on dry, flat ground.
const SPAWN_BIOMES: [Biome; 8] = [
    Biome::Meadow,
    Biome::Forest,
    Biome::PineForest,
    Biome::MapleSpruce,
    Biome::Desert,
    Biome::Snow,
    Biome::Marsh,
    Biome::Steppe,
];

/// The biome of the spawn village for `seed`: the seed's pick when the world has that biome near the origin, else the
/// biome of the nearest suitable ground (`plan::spawn_choice`). A pure function of the seed, cached per seed.
pub fn spawn_biome(seed: u64) -> Biome {
    crate::plan::spawn_choice(seed).biome
}

/// The seed's own pick for its spawn village, before the search for ground that has that biome (`plan::spawn_choice`).
pub fn spawn_biome_pick(seed: u64) -> Biome {
    let pick = (rand(seed ^ salt::SPAWN_BIOME, 0, 0) * SPAWN_BIOMES.len() as f32) as usize;
    SPAWN_BIOMES[pick.min(SPAWN_BIOMES.len() - 1)]
}

/// Position of `b` in the table of spawn biomes (`SPAWN_BIOMES`), for a fixed order that does not depend on search order.
pub fn spawn_biome_rank(b: Biome) -> usize {
    SPAWN_BIOMES
        .iter()
        .position(|&x| x == b)
        .unwrap_or(usize::MAX)
}

/// Whether `b` can be a spawn village's biome.
pub fn is_spawn_biome(b: Biome) -> bool {
    SPAWN_BIOMES.contains(&b)
}

/// The biome the climate gives dry, flat ground at (x, z) whose height is `above` blocks over the sea, using the same
/// rules as `Terrain::column_full` minus water, slope and shore. The spawn search reads it to find ground that already
/// has the seed's biome. `tests/spawn_biome.rs` checks it against the real columns, so the two cannot drift apart.
pub fn climate_biome(seed: u64, x: f32, z: f32, above: i32) -> Biome {
    let clim = landform::climate(seed, x, z);
    let temp = clim.temp - above.max(0) as f32 / ALTITUDE_COOLING;
    let site = BiomeSite {
        temp,
        moist: clim.moist,
        above,
        slope: 0,
        pond: false,
    };
    land_biome(seed, x, z, site)
}

/// Where wet, flat lowland is open meadow: patches (clearings) among its woods, so the lowlands are not one grass
/// plain. Share of that ground that is clear is `1 - GLADE_AT` roughly.
const GLADE_AT: f32 = 0.44;

/// Blocks of height that cool the air by 1.0 on the temperature scale (so 0.1 cooler per 50 blocks up).
const ALTITUDE_COOLING: f32 = 500.0;

/// What `land_biome` reads about one point: its climate, its height over the sea, how steep it is, and whether
/// water stands over it.
struct BiomeSite {
    temp: f32,
    moist: f32,
    above: i32,
    slope: i32,
    pond: bool,
}

/// The land biome of a dry column from climate and ground: the one place that chooses it, read by both
/// `Terrane::column_full` and `climate_biome`. `temp` already has the altitude cooling taken off. `pond` is true where
/// river, lake or pond water stands over the ground above the sea. Roughly Whittaker's diagram: cold gives snow
/// (high ground and the cold belts), hot and dry gives desert with steppe at its edge, wet ground is wooded, and
/// meadow is the temperate dry grassland between them plus the clearings in the wet lowland.
fn land_biome(seed: u64, x: f32, z: f32, site: BiomeSite) -> Biome {
    let BiomeSite {
        temp,
        moist,
        above,
        slope,
        pond,
    } = site;
    let wet_flat = above < 12 && moist > 0.52 && slope < 2;
    if temp < 0.26 {
        Biome::Snow
    } else if above > 70 && moist < 0.45 {
        // Only dry high ground is bare: wet hills keep their forest.
        Biome::Highland
    } else if temp > 0.60 && moist < 0.42 {
        Biome::Desert
    } else if wet_flat && pond {
        // Marsh is kept for ground with a river, lake or pond standing over it (10 Dec 2026).
        Biome::Marsh
    } else if wet_flat && fbm(seed ^ salt::MEADOW_GLADE, x * 0.0025, z * 0.0025, 2) > GLADE_AT {
        Biome::Meadow
    } else if cherry_here(seed, x, z, temp, moist, above, slope) {
        Biome::Cherry
    } else if moist > 0.45 || (temp < 0.37 && moist > 0.40) {
        // Boreal forest also grows on drier ground than the broadleaf woods do.
        // The maple-spruce belt sits on the warm edge of the pine forest. Its edges wander with a slow warp, so
        // the belt widens and narrows instead of running as a stripe.
        let warp = 0.03 * (fbm(seed ^ salt::MAPLE_BELT, x * 0.004, z * 0.004, 2) - 0.5) * 2.0;
        if temp < 0.37 + warp {
            if old_growth_field(seed, x, z) > OLD_GROWTH_AT {
                Biome::OldGrowth
            } else {
                Biome::PineForest
            }
        } else if temp < 0.46 + warp || fbm(seed ^ salt::AUTUMN, x * 0.003, z * 0.003, 2) > 0.63 {
            // The old autumn woods' patches are maple-spruce wood too (Nate, 13 Dec 2026: it replaces them).
            Biome::MapleSpruce
        } else {
            Biome::Forest
        }
    } else if temp > 0.48 {
        Biome::Steppe
    } else {
        Biome::Meadow
    }
}

/// The sea floor, its basins and the islands, applied to the raw land height `h`. Landmarks, trails and the shore
/// profile come after this. A pure function of (seed, x, z).
fn offshore(seed: u64, x: f32, z: f32, mut h: f32) -> f32 {
    // Sea floor relief: rises and dips up to 5 blocks, so the seabed is not one smooth bowl.
    // It fades out toward the shore, so the coastline and everything above the sea stay put.
    // Max change keeps h below SEA, so relief never turns a dip into dry land.
    let sea_w = 1.0 - smoothstep(SEA as f32 - 8.0, SEA as f32 - 1.0, h);
    // Above the fade `sea_w` is exactly 0, so the relief would add nothing and is not sampled.
    if sea_w > 0.0 {
        h += (fbm(seed ^ salt::SEA_FLOOR, x * 0.021, z * 0.021, 3) - 0.5) * 10.0 * sea_w;
    }
    // Deep ocean: basins sink up to 12 blocks, leaving shelves between them. `deep` is 0 at the shore and 1 well
    // out to sea, so the coastline stays put.
    let deep = 1.0 - smoothstep(SEA as f32 - 10.0, SEA as f32 - 4.0, h);
    if deep > 0.0 {
        // One octave each: the basins are broad, and one value-noise call is about a third of the cost of fbm.
        let basin = smoothstep(
            0.45,
            0.72,
            value(seed ^ salt::OCEAN_BASIN, x * 0.003, z * 0.003),
        );
        h -= 12.0 * deep * basin;
    }
    // Islands rise out of the sea floor and fade out where the raw ground is already at or above the sea, so the
    // coast and the hills stay put. Not gated on `deep`: a hard gate there would cut an island off along a contour.
    let shelf = 1.0 - smoothstep(SEA as f32 - 4.0, SEA as f32 + 16.0, h);
    // Added, not set: a set level would lift the sea floor to one height at every island's outline, a cliff.
    // Past the fade `shelf` is 0, so the island cells are not looked at on land.
    if shelf > 0.0 {
        h += (island_rise(seed, x, z) - ISLAND_MIN_RISE).max(0.0) * shelf;
    }
    sea_drop(h)
}

/// Extra depth the sea floor gains just past the shore (`sea_drop`), in blocks, reached within a few blocks.
pub const SHELF_DROP: f32 = 4.5;
/// How fast that extra depth comes in: raw depth (blocks under the sea) at which about 63% of it is reached.
const SHELF_RATE: f32 = 1.1;
/// Further out, the floor sinks this much faster than the raw land falls.
const SHELF_STEEP: f32 = 0.6;

/// The sea floor shelves off quickly: real coasts are a narrow band of shallows, then a drop into deep water, not
/// hundreds of blocks of water one block deep. Heights at or above the sea are unchanged, so the coastline, the beach
/// and every land test stay where they are; under the sea the depth only grows, and grows smoothly from zero at the
/// shore. Raw depth 0.5 becomes about 2.1, 1 becomes 3.5, 3 becomes 9.0.
pub fn sea_drop(h: f32) -> f32 {
    let d = SEA as f32 - h;
    if d <= 0.0 {
        return h;
    }
    h - SHELF_DROP * (1.0 - (-d / SHELF_RATE).exp()) - SHELF_STEEP * d
}

/// The ground height without landmarks, trails or the shore profile. The plan uses it to route trails around water
/// before any chunk exists. The water test (`< SEA`) is the same as the terrain's, because the shore profile never
/// moves a height across the sea.
pub fn coarse_height(seed: u64, x: f32, z: f32) -> f32 {
    inland_fill(
        seed,
        x,
        z,
        offshore(seed, x, z, base_parts(seed, x, z).h),
        DIP_MAX,
    )
}

/// `coarse_height` before `inland_fill`: the ground the open-sea test looks along.
fn coarse_raw(seed: u64, x: f32, z: f32) -> f32 {
    offshore(seed, x, z, base_parts(seed, x, z).h)
}

/// Inland dips up to this deep under the sea fill to dry ground (`inland_fill`); deeper ones stay sea-level pools.
const DIP_MAX: f32 = 6.0;
/// The drainage network sees every inland dip up to this deep as filled (`drain_height`), so a river runs on through
/// a deeper pool to the real sea instead of ending in it.
const DRAIN_DIP_MAX: f32 = 40.0;
/// Spacing of the grid the open-sea test is decided on (`open_sea_at`), in blocks.
const DIP_GRID: i32 = 8;
/// Distances along each ray that must all be under the sea for open water (`open_sea_at`).
const DIP_RAY: [f32; 3] = [24.0, 64.0, 128.0];
/// Rays the open-sea test casts.
const DIP_DIRS: usize = 12;

/// Whether `TERRANE_INLAND_FILL=on` fills inland ground under the sea's level. Off by default: on the PC (3060 Ti,
/// seed 7, view 12) it cost about 9% of the load before the shared memo, and the larger river network it makes still
/// costs about 2.5% of the instructions (13 Dec 2026), so it waits for a cheaper form.
fn inland_fill_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_INLAND_FILL").is_some_and(|v| v == "on"))
}

/// Inland ground a little under the sea's level with no open sea beyond it stands just over the sea instead, so a
/// dip in low country is a dry flat, not a round pool of sea water a river runs through (13 Dec 2026, seed 7 near
/// -330,780; Nate chose the fill). Ground deeper than `DIP_MAX` and anything joined to open water keep the sea.
fn inland_fill(seed: u64, x: f32, z: f32, h: f32, max: f32) -> f32 {
    if h >= SEA as f32 || h < SEA as f32 - max || !inland_fill_on() {
        return h;
    }
    // Blended between the four grid corners round the column, so where a dip opens to the sea the ground eases
    // from the flat down into the water instead of stepping at a cell edge.
    let (fx, fz) = (x / DIP_GRID as f32, z / DIP_GRID as f32);
    let (gx, gz) = (fx.floor() as i32, fz.floor() as i32);
    let (tx, tz) = (fx - gx as f32, fz - gz as f32);
    let o = |i: i32, j: i32| f32::from(u8::from(open_sea_at(seed, gx + i, gz + j)));
    let open = (o(0, 0) * (1.0 - tx) + o(1, 0) * tx) * (1.0 - tz)
        + (o(0, 1) * (1.0 - tx) + o(1, 1) * tx) * tz;
    if open >= 1.0 {
        return h;
    }
    // Deeper dips fill less, fading out over the last 4 blocks to `max`, so there is no cliff at that depth.
    let shallow = smoothstep(SEA as f32 - max, SEA as f32 - max + 4.0, h);
    let lifted = SEA as f32 + 0.5;
    h + (lifted - h) * (1.0 - open) * shallow
}

/// Open-sea answers per `DIP_GRID` grid point, keyed by (grid x, grid z, seed), shared by every generation thread
/// (each grid point costs up to 36 height reads, and neighbouring chunks on other threads ask for the same ones).
type DipShard = HashMap<(i32, i32, u64), bool, std::hash::BuildHasherDefault<MemoHasher>>;
const DIP_SHARDS: usize = 64;
const DIP_SHARD_MAX: usize = 1 << 14;
static DIP_MEMO: std::sync::OnceLock<Box<[std::sync::Mutex<DipShard>]>> =
    std::sync::OnceLock::new();

thread_local! {
    /// The ray that found open sea last on this thread: tried first next time. Only the order of the tries
    /// changes, never the answer (`open_sea_at` asks whether any ray is open).
    static DIP_LAST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether the `DIP_GRID` grid point (gx, gz) lies on open sea: along at least one of `DIP_DIRS` rays from it the
/// ground is under the sea at every `DIP_RAY` distance. A pond a few dozen blocks across fails every ray; a shore,
/// a bay or an estuary opens to the sea along one. Decided per cell, from the seed alone, so every chunk agrees.
fn open_sea_at(seed: u64, gx: i32, gz: i32) -> bool {
    let key = (gx, gz, seed);
    let shards = DIP_MEMO.get_or_init(|| {
        (0..DIP_SHARDS)
            .map(|_| std::sync::Mutex::new(DipShard::default()))
            .collect()
    });
    let shard = &shards[(gx.wrapping_mul(0x9E37_79B1u32 as i32)
        ^ gz.wrapping_mul(0x85EB_CA77u32 as i32)) as u32 as usize
        % DIP_SHARDS];
    if let Some(&v) = shard.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        return v;
    }
    let (cx, cz) = ((gx * DIP_GRID) as f32, (gz * DIP_GRID) as f32);
    let first = DIP_LAST.with(|c| c.get());
    let open_ray = (0..DIP_DIRS).map(|i| (first + i) % DIP_DIRS).find(|&k| {
        let a = k as f32 * std::f32::consts::TAU / DIP_DIRS as f32;
        let (ux, uz) = (a.cos(), a.sin());
        DIP_RAY
            .iter()
            .all(|&r| coarse_raw(seed, cx + ux * r, cz + uz * r) < SEA as f32)
    });
    if let Some(k) = open_ray {
        DIP_LAST.with(|c| c.set(k));
    }
    let open = open_ray.is_some();
    let mut m = shard.lock().unwrap_or_else(|e| e.into_inner());
    if m.len() >= DIP_SHARD_MAX {
        m.clear();
    }
    m.insert(key, open);
    open
}

/// The ground height the drainage network reads at (x, z): the land as `shape` sees it before rivers and lakes,
/// including the landform extra and the shore's slope, so a node near the coast is as high as the coast really is.
pub fn drain_height(seed: u64, x: f32, z: f32) -> f32 {
    let b = base_parts(seed, x, z);
    shore_profile(inland_fill(
        seed,
        x,
        z,
        offshore(seed, x, z, b.h + b.extra),
        DRAIN_DIP_MAX,
    ))
}

/// How strongly a river cuts at (x, z), 0..=1, before the height gate in `landform::carve_river`. Exposed for the
/// vegetation: willows and reeds follow the banks.
pub fn river_strength(seed: u64, x: f32, z: f32) -> f32 {
    landform::river_under(seed, x, z, f32::NEG_INFINITY).strength()
}

impl Terrain {
    pub fn height(&self, x: f32, z: f32) -> (f32, bool) {
        let s = self.shape(x, z, true);
        (s.h, s.on_trail)
    }
    /// The ground height, whether it is a trail, and the water level over it.
    pub fn surface(&self, x: f32, z: f32) -> Surface {
        if !surface_memo_on() {
            if !surface_shared_on() {
                return self.shape(x, z, true);
            }
            let key = (x.to_bits(), z.to_bits());
            let shard = self.surfaces.shard(key);
            if let Some(s) = shard.lock().ok().and_then(|m| m.get(&key).copied()) {
                return s;
            }
            let s = self.shape(x, z, true);
            if let Ok(mut m) = shard.lock() {
                if m.len() >= SURFACE_SHARD_MAX {
                    m.clear();
                }
                m.insert(key, s);
            }
            return s;
        }
        // A pure function of the seed and the point, so the memo changes speed, never results (as `shore_height`).
        let key = (x.to_bits() as i32, z.to_bits() as i32, self.plan.seed);
        if let Some(s) = SURFACES.with(|m| m.borrow().get(&key).copied()) {
            return s;
        }
        let s = self.shape(x, z, true);
        SURFACES.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= SURFACE_MEMO_MAX {
                m.clear();
            }
            m.insert(key, s);
        });
        s
    }
    /// The ground height and water level. `trails` is false for the shore search, which only needs to know where
    /// the water is; the trail levelling is a small change near paths and costs a lot to compute.
    /// The height a trail's profile is levelled on at (x, z): the carved ground with no trail and no rare landform, or
    /// the water's surface where a river or lake lies over it (a ford crosses at the water).
    pub fn trail_ground_height(&self, x: f32, z: f32) -> f32 {
        let s = self.shape_with(x, z, false, true);
        s.h.max(s.water as f32 + 1.0)
    }

    /// The ground height at (x, z) with no trail on it: what a trail's profile must stay close to (tests).
    #[doc(hidden)]
    pub fn natural_height(&self, x: f32, z: f32) -> f32 {
        self.shape_with(x, z, false, true).h
    }

    /// The height `h` after the landmarks' pull (and the plaza's relief), the same arithmetic as the landmark loop in
    /// `shape_with`, without its water handling.
    fn landmark_height(&self, x: f32, z: f32, mut h: f32) -> f32 {
        let seed = self.plan.seed;
        for lm in &self.plan.landmarks {
            let (dx, dz) = (x - lm.x as f32, z - lm.z as f32);
            let outer = lm.kind.blend_outer();
            let reach = lm.radius * outer * 1.2;
            if dx.abs() > reach || dz.abs() > reach {
                continue;
            }
            let d = lm.rim_distance(x, z) / lm.radius;
            let w = 1.0 - smoothstep(lm.kind.blend_flat(), outer, d);
            h += (lm.ground - h) * w;
            if lm.kind == Kind::SpawnPlaza {
                let rim = lm.rim_distance(x, z);
                let pad = lm.radius * lm.kind.blend_flat();
                let end = lm.radius * outer;
                let keep = h.min(SEA as f32 + 1.0);
                h = (h + spawn_ring_relief(seed, x, z, rim, pad, end)
                    * smoothstep(SEA as f32 + 1.0, SEA as f32 + 6.0, h))
                .max(keep);
            }
        }
        h
    }
    fn shape(&self, x: f32, z: f32, trails: bool) -> Surface {
        self.shape_with(x, z, trails, false)
    }

    /// `no_extra` drops the rare landforms, as a trail's own sinking does, for the test's reference ground.
    fn shape_with(&self, x: f32, z: f32, trails: bool, no_extra: bool) -> Surface {
        let seed = self.plan.seed;
        let BaseParts {
            h: base,
            mountains,
            extra,
            ..
        } = base_parts(seed, x, z);
        // Trail distance first: a trail fords a river on a low causeway instead of dropping into it, and the rare
        // landforms sink away where a trail passes.
        let trail = if trails {
            self.plan.trail_ground_within(x, z, 12.0)
        } else {
            None
        };
        let td = trail.map_or(f32::MAX, |(d, _)| d);
        let trail_profile = trail.map(|(_, ph)| ph);
        let keep = if no_extra {
            0.0
        } else {
            smoothstep(3.0, 12.0, td)
        };
        let mut h = base + extra * keep;
        h = inland_fill(seed, x, z, offshore(seed, x, z, h), DIP_MAX);
        let a = h - SEA as f32;
        let in_span = a > landform::RIVER_SPAN.0 && a < landform::RIVER_SPAN.1;
        let floor_cap = if valleys_on() {
            h + crate::rivernet::VALLEY_ROUND
        } else {
            f32::NEG_INFINITY
        };
        let cut = in_span.then(|| landform::river_under(seed, x, z, floor_cap));
        // Every river and gully has carved its valley into the land, down to its graded bed (`rivernet::sample`).
        if let Some(c) = cut.as_ref().filter(|_| valleys_on()) {
            // The rounding at the top of a valley wall never takes dry land under the water: low flats beside the
            // sea stood a hair under it and became sheets of one-deep water with dry strips through them.
            let keep = h.min(c.1).min(SEA as f32 + 1.0);
            let carved = landform::carve_valley(h, c.1).max(keep);
            // Round a plaza in the mountains the valleys fade out over `SPAWN_VALLEY_FADE` blocks past its blend: the
            // village keeps its own slopes, and gullies cut into the plaza's ramp were most of the coarse-level seams
            // on a mountain spawn (tests/lod_match.rs, seed 2026). Lowland spawns keep their valleys.
            let lm = &self.plan.landmarks[0];
            let end = lm.radius * lm.kind.blend_outer();
            let near = 1.0 - smoothstep(end, end + SPAWN_VALLEY_FADE, lm.rim_distance(x, z));
            let w = 1.0 - near * smoothstep(0.0, 0.25, mountains);
            h += (carved - h) * w;
        }
        // Knolls on the high slopes and valley sides, carved in after the valleys so the smooth valley walls break up
        // too. None within `KNOLL_CLEAR` of a channel (banks and beds keep their levels), on a trail or round the spawn plaza.
        let past = cut
            .as_ref()
            .map_or(f32::MAX, |c| c.0[0].past.min(c.0[1].past));
        // The continent layout shapes its own slopes (spurs and gullies); noise knolls would only roughen them.
        let knoll = if crate::continent::on() {
            0.0
        } else {
            mountain_knoll(seed, x, z, mountains, h)
        };
        if knoll != 0.0 {
            // The spawn plaza's ramp keeps its own slopes, as with the valleys (`SPAWN_VALLEY_FADE`).
            let lm = &self.plan.landmarks[0];
            let end = lm.radius * lm.kind.blend_outer();
            let away = smoothstep(end, end + SPAWN_VALLEY_FADE, lm.rim_distance(x, z));
            h += knoll * keep * away * smoothstep(KNOLL_CLEAR, KNOLL_CLEAR + 12.0, past);
        }
        // Water stands only where a river's channel or a lake holds it. Everywhere else the water level is the sea's,
        // so a dip in a valley's side stays dry instead of filling to the river's level.
        let mut water = SEA;
        let mut water_near = SEA;
        let mut lake_top = None;
        let mut lake_w = 0.0f32;
        // Lakes: low ground round the basin rises to a rim a little over the water, then the basin sinks to a few
        // blocks under the lake's level, so the shore is soft and follows the basin, not every dip in the land. A
        // trail keeps its ground, so it crosses on a causeway.
        if keep > 0.0 {
            if let Some(lake) =
                landform::lake(seed, x, z, &|x, z, roll| lake_allowed(seed, x, z, roll))
            {
                let l = lake.strength * keep;
                if l > 0.0 {
                    let level = lake_level(seed, &lake);
                    let top = water_top(level);
                    let rim = top as f32 + 1.5;
                    let raised = h.max(h + (rim - h) * smoothstep(0.0, LAKE_RIM_FULL, l));
                    // The bed: a shallow shelf by the shore, then a drop to a deep middle (deeper in a wider lake,
                    // up to 14 blocks), with broad shelves and holes and small lumps so it is not one smooth bowl.
                    // Real lakes shelve off fast: a narrow margin of shallows, then the slope into deep water. The
                    // middle is 6 to 18 blocks down, deeper in a wider lake.
                    let deepest = (4.0 + lake.r * 0.2).clamp(6.0, 18.0);
                    let shelf = value(seed ^ salt::LAKE_SHELF, x * 0.05, z * 0.05) - 0.5;
                    let lumps = value(seed ^ salt::RIVER_ROUGH, x * 0.3, z * 0.3) - 0.5;
                    let deep = 2.5
                        + (deepest - 2.5) * smoothstep(0.05, 0.6, l)
                        + 4.0 * shelf * smoothstep(0.3, 0.8, l)
                        + 0.9 * lumps * smoothstep(0.15, 0.5, l);
                    let bed = level - deep.max(2.5);
                    h = raised.min(raised + (bed - raised) * smoothstep(0.1, 1.0, l));
                    // The outer ring, where the rim is still rising, holds no water: a lake's water stands only inside
                    // its full rim, even where the land round it lies lower than the lake (a river valley beside it).
                    if l >= LAKE_RIM_FULL {
                        water = water.max(top);
                        water_near = water_near.max(top);
                    }
                    lake_top = Some(level);
                    lake_w = l;
                }
            }
        }
        // Rivers run down the drainage network, stepping down from the hills to the sea or a lake.
        if let Some(mut cut) = cut {
            // A river running into a lake comes down to the lake's level inside it, so its channel meets the lake.
            // It eases down to that level as it runs into the basin (not a step the moment the basin begins), so the
            // river's last fall is an ordinary one and the lake's own surface carries on from it.
            if let Some(lake) = lake_top {
                let w = smoothstep(0.0, 0.15, lake_w);
                for c in cut.0.iter_mut() {
                    c.level -= (c.level - lake).max(0.0) * w;
                }
            }
            let mut carved = landform::carve_river(h, cut, mountains, 1.0);
            // Where a stream runs in beside a great river (a confluence, or two channels into one lake) the ground
            // between two channel edges at one level sinks under their water: a ridge one or two blocks wide stood
            // there as a dry strip.
            let [g, st] = cut.0;
            if g.past < MERGE_PAST && st.past < MERGE_PAST && (g.level - st.level).abs() < 1.0 {
                let level = g.level.min(st.level);
                carved = carved.min(level - 1.0);
                water = water.max(water_top(level));
            }
            // Inside a lake the lake's bed rules. A river's banks and valley floor must not lift that bed (they stood up
            // as dry walls with their own foam across the water), and its trench eases out into the bed, so the river
            // and the lake share one bed and one surface.
            if lake_w > 0.0 {
                let no_raise = carved.min(h);
                let trench = no_raise + (h - no_raise) * smoothstep(0.3, 0.8, lake_w);
                carved += (trench - carved) * smoothstep(0.0, 0.1, lake_w);
                // Ground left standing between a river's channel and the lake beside it (the lake's own sloping shore
                // seen from the river's side) sinks to a shallow bed, so the two waters are one body with no strip
                // between them. A river further off keeps its bank.
                let past = holding(&cut).map_or(f32::MAX, |c| c.past);
                let join = smoothstep(0.15, 0.35, lake_w) * (1.0 - smoothstep(2.0, 8.0, past));
                carved -= (carved - (lake_top.unwrap_or(0.0).floor() - 1.0)).max(0.0) * join;
            }
            if let Some(c) = holding(&cut) {
                // Inside a lake its own flat level stands; a river running in meets it there.
                if c.channel > 0.0 {
                    water = water.max(water_top(c.level));
                }
                if c.past < 6.0 {
                    water_near = water_near.max(water_top(c.level));
                }
            }
            // A trail fords the river on a low causeway a block or so above the water, which slopes into the
            // valley on either side instead of standing up as a wall of the old ground.
            let ford = carved.max(h.min(water as f32 + 1.5));
            h = ford + (carved - ford) * smoothstep(2.5, 9.0, td);
            // Ground at the channel's edge that stands inside the water's top block (a bar between two lobes of the
            // channel, or between the channel and the sea) would show as a dry strip flush with the water: it sinks
            // just under, so the two waters join.
            if holding(&cut).is_some_and(|c| c.channel > 0.0)
                && h.floor() as i32 == water
                && td > 9.0
            {
                h = water as f32 - 0.05;
            }
        }
        // Shore: the land within 6 blocks of the sea is pulled down to a gentle slope, so the beach
        // is a long gradual band instead of a cliff. Water and the coastline itself do not move.
        h = shore_profile(h);
        // Trails: level the small bumps so a path is walkable. The big shape of the land stays.
        // The profile follows the land's base height, but rivers, gullies and graded valleys carve below it, and the
        // sea shore slopes it down. Where the carved ground is further under the profile than a trail can level
        // (`trail::MAX_RAISE`), the trail is not here: it would stand on a causeway between the valley's walls. The
        // pull fades out over `trail::RAISE_FADE` blocks of that gap, so the ground eases back to its natural shape.
        // The profile was laid on the ground with the landmarks' pull in it, so the gap is measured against that same
        // ground. Measured before the pull, a trail across a plaza's apron looked like a causeway and was dropped.
        let gap = trail_profile.map_or(0.0, |ph| (ph - self.landmark_height(x, z, h)).abs());
        let gate = 1.0
            - smoothstep(
                crate::trail::MAX_RAISE,
                crate::trail::MAX_RAISE + crate::trail::RAISE_FADE,
                gap,
            );
        let td = if gap > crate::trail::MAX_RAISE {
            f32::MAX
        } else {
            td
        };
        let cover = crate::trail::cover(seed, x, z, td);
        let on_trail = (cover == crate::trail::Cover::Path || td <= crate::trail::STEP_REACH)
            && td <= crate::trail::PULL_FULL
            && trail_profile.unwrap_or(h) > water as f32 + 0.5;
        let trail_coarse = cover == crate::trail::Cover::Coarse && h > water as f32 + 0.5;
        let trail_near = td < crate::trail::EDGE_REACH && crate::trail::near_path(seed, x, z, td);
        // Near a walkable trail the ground is pulled to the trail's profile (see `plan::trail_segments`), which
        // is the same at every column across the trail, so the path climbs at a limited grade and never jumps.
        // It comes before the landmarks, whose own pull then fades over the trail as it does over any ground.
        // Landmarks: pull the ground to the height the structure needs, fading out with distance.
        let mut lm_w = 0.0f32;
        for lm in &self.plan.landmarks {
            let (dx, dz) = (x - lm.x as f32, z - lm.z as f32);
            let outer = lm.kind.blend_outer();
            // The box is 20% wider than the blend, because a rim can sit 18% out (see `rim_distance`).
            let reach = lm.radius * outer * 1.2;
            if dx.abs() > reach || dz.abs() > reach {
                continue;
            }
            let d = lm.rim_distance(x, z) / lm.radius;
            let w = 1.0 - smoothstep(lm.kind.blend_flat(), outer, d);
            h += (lm.ground - h) * w;
            lm_w = lm_w.max(w);
            // A landmark's ground stays dry: river water near it settles under the ground it was built on.
            if w > 0.0 && water > SEA {
                water = water.min((lm.ground.floor() as i32 - 2).max(SEA));
            }
            if lm.kind == Kind::SpawnPlaza {
                let rim = lm.rim_distance(x, z);
                let pad = lm.radius * lm.kind.blend_flat();
                let end = lm.radius * outer;
                // The relief's dips never take dry land under the water (they left one-deep sheets with dry strips).
                let keep = h.min(SEA as f32 + 1.0);
                h = (h + spawn_ring_relief(seed, x, z, rim, pad, end)
                    * smoothstep(SEA as f32 + 1.0, SEA as f32 + 6.0, h))
                .max(keep);
            }
        }
        // The pull comes after the landmarks, because the profile was laid on the ground with their pull in it: pulling
        // the ground before the landmarks lifted a trail on a plaza's apron by the landmark's own offset. It fades out
        // with the landmark's own weight, so a pad stays as flat as the landmark made it.
        if let Some(ph) = trail_profile.filter(|_| trail.is_some_and(|(d, _)| d < 12.0)) {
            let d = trail.map_or(f32::MAX, |(d, _)| d);
            h += (ph - h)
                * (1.0 - smoothstep(crate::trail::PULL_FULL, 9.0, d))
                * gate
                * (1.0 - lm_w);
        }
        // The strip forced to path past the ragged edge stays only where nothing (a landmark's pull) moved the ground
        // off the profile.
        let on_trail = on_trail
            && (cover == crate::trail::Cover::Path
                || trail_profile.is_some_and(|ph| (h - ph).abs() < 0.3));
        let path_step = on_trail
            && trail_profile.is_some_and(|ph| (h - ph).abs() < 0.02)
            && td <= crate::trail::STEP_REACH
            && h - h.floor() >= 0.5;
        // Gorges come last, after every river has found its course: a river never runs along a gorge floor, and a
        // gorge stops short of a channel or a lake.
        if crate::continent::on() && water <= SEA && water_near <= SEA && lake_w <= 0.0 {
            let past = cut.as_ref().and_then(holding).map_or(f32::MAX, |c| c.past);
            let clear = smoothstep(6.0, 18.0, past) * smoothstep(8.0, 14.0, td) * (1.0 - lm_w);
            if clear > 0.0 {
                h = crate::continent::cut_gorge(seed, x, z, h, clear);
            }
        }
        Surface {
            h,
            on_trail,
            path_step,
            trail_coarse,
            trail_near,
            water,
            water_near,
        }
    }
    /// The top block of a column in the spawn plaza's flat ground, or the block it already had.
    /// The paving is laid over the flat pad, a circle, so its edge is where the ground starts to bend
    /// and never a square cut into the ramp.
    fn village_top(&self, x: i32, z: i32, height: i32, top: Block, biome: Biome) -> Block {
        let spawn_lm = &self.plan.landmarks[0];
        let spawn = spawn_lm.ground as i32;
        let pad = spawn_lm.radius * spawn_lm.kind.blend_flat();
        let far = spawn_lm.rim_distance(x as f32, z as f32) > pad;
        if (height - spawn).abs() > 2 || far {
            return top;
        }
        // The spawn content works in offsets from the plaza's centre, which is not the origin on every seed.
        self.plan
            .spawn
            .surface_in(biome, x - spawn_lm.x, z - spawn_lm.z, self.plan.seed)
            .unwrap_or(top)
    }
    /// How much of the spawn biome covers (x, z): 1 over the plaza and the ground round it, fading to 0 over
    /// `feather` blocks past `SPAWN_ZONE`. Depends only on the seed and the position.
    fn spawn_zone(&self, x: f32, z: f32, feather: f32) -> f32 {
        let lm = &self.plan.landmarks[0];
        let pad = lm.radius * lm.kind.blend_flat();
        let rim = lm.rim_distance(x, z);
        1.0 - smoothstep(pad + SPAWN_ZONE, pad + SPAWN_ZONE + feather, rim)
    }
    /// The level-0 column at (x, z), as the generator makes it, banks sealed (`seal_bank`).
    pub fn column(&self, x: i32, z: i32, slope: i32) -> Column {
        let s = self.surface(x as f32, z as f32);
        let mut c = self.column_with(x, z, s, slope);
        let side = |dx: i32, dz: i32| self.surface((x + dx) as f32, (z + dz) as f32);
        seal_bank(&mut c, [side(1, 0), side(-1, 0), side(0, 1), side(0, -1)]);
        // The biome follows the final height: an islet sunk under the sea reads as the sea's own ground, not beach.
        if c.height < SEA && c.water <= SEA && c.biome == Biome::Beach {
            c.biome = Biome::Ocean;
        }
        c
    }
    /// `slope` is the steepest height difference to a neighbouring column, in blocks per block.
    /// True when there is water within `reach` blocks of (x, z). Looks out in 4 directions, one
    /// block per step, and stops at `reach`, so a column far from water costs only a few samples.
    /// Depends only on the seed and the position.
    #[cfg(test)]
    fn water_within(&self, x: i32, z: i32, reach: f32, near: Near) -> bool {
        WaterSearch::new(self, x, z, near).within(reach)
    }
    /// Ground height at a whole-block point for the shore search, memoized. The search asks for
    /// the same points from many neighbouring columns, so the memo cuts most of the work. The value
    /// is a pure function of the seed and the point, so the memo changes speed, never results.
    fn shore_height(&self, x: i32, z: i32) -> (f32, i32) {
        let key = (x, z, self.plan.seed);
        if let Some(h) = SHORE_HEIGHTS.with(|m| m.borrow().get(&key).copied()) {
            return h;
        }
        let s = self.shape(x as f32, z as f32, false);
        let h = (s.h, s.water);
        SHORE_HEIGHTS.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= SHORE_MEMO_MAX {
                m.clear();
            }
            m.insert(key, h);
        });
        h
    }
    /// How far sand reaches from the water, in blocks. Gentle ground holds sand; a steep bank holds none.
    /// Patches of noise make the band wider here and narrower there, and a dither breaks the edge so
    /// sand fades into grass instead of stopping on a line. Wide spits come from a low-frequency
    /// exposure field.
    fn sand_reach(&self, x: f32, z: f32, slope: i32) -> f32 {
        let seed = self.plan.seed;
        let gentle = (1.0 - slope as f32 * 0.4).max(0.0);
        let patch = fbm(seed ^ salt::SAND_PATCH, x * 0.045, z * 0.045, 2);
        let exposed = smoothstep(
            0.62,
            0.80,
            fbm(seed ^ salt::SAND_EXPOSURE, x * 0.007, z * 0.007, 2),
        );
        let dither = (rand(seed ^ salt::SAND_DITHER, x as i32, z as i32) - 0.5) * 1.5;
        (2.0 + 1.5 * patch + 2.5 * exposed) * gentle + dither
    }
    pub fn column_with(&self, x: i32, z: i32, surface: Surface, slope: i32) -> Column {
        self.column_near(x, z, surface, slope, &|_, _| None)
    }
    /// `column_with`, where `near(dx, dz)` may already know whether the column `dx`, `dz` blocks away is under water
    /// (`None` when it does not). The generator passes the grid of columns it has already computed.
    pub fn column_near(&self, x: i32, z: i32, surface: Surface, slope: i32, near: Near) -> Column {
        self.column_full(x, z, surface, slope, near, true)
    }
    /// The column under a tree candidate: as `column`, but the top block is exact only where it changes the tree
    /// density (sand). Marsh clay, which only colours the ground, is not looked for.
    pub fn tree_ground(&self, x: i32, z: i32) -> Column {
        let s = self.surface(x as f32, z as f32);
        self.column_full(x, z, s, 0, &|_, _| None, false)
    }
    /// Which way a path stair at (x, z) faces (0 south, 1 north, 2 east, 3 west: the low front, downhill), or `None`
    /// where the path is not climbing along one axis or this row of steps stays a slab. A function of the seed and
    /// the profile only, one answer for a whole row across the path.
    fn path_stair_facing(&self, x: i32, z: i32) -> Option<usize> {
        let p = |dx: i32, dz: i32| {
            self.plan
                .trail_ground((x + dx) as f32, (z + dz) as f32)
                .map(|(_, h)| h)
        };
        let (xm, xp, zm, zp) = (p(-1, 0)?, p(1, 0)?, p(0, -1)?, p(0, 1)?);
        let (dx, dz) = ((xp - xm) * 0.5, (zp - zm) * 0.5);
        let (along_x, d) = if dx.abs() >= dz.abs() {
            (true, dx)
        } else {
            (false, dz)
        };
        let other = if along_x { dz } else { dx };
        if d.abs() < 0.12 || other.abs() > 0.06 {
            return None;
        }
        // Every other row or so: a hash of the row and of a 16-block stretch of it.
        let (row, run) = if along_x { (x, z >> 4) } else { (z, x >> 4) };
        let hsh = crate::noise::hash(self.plan.seed ^ 0x0057_A125, row, run);
        if !hsh.is_multiple_of(3) {
            return None;
        }
        Some(match (along_x, d > 0.0) {
            (true, true) => 3, // rises east: the low front is west
            (true, false) => 2,
            (false, true) => 1, // rises south: the low front is north
            (false, false) => 0,
        })
    }

    fn column_full(
        &self,
        x: i32,
        z: i32,
        surface: Surface,
        slope: i32,
        near: Near,
        exact_top: bool,
    ) -> Column {
        let Surface {
            h,
            on_trail,
            path_step,
            trail_coarse,
            trail_near,
            water,
            ..
        } = surface;
        let search = WaterSearch::new(self, x, z, near);
        let seed = self.plan.seed;
        let (xf, zf) = (x as f32, z as f32);
        // A path column half a block above the whole block below is a path slab on top of it (`Palette::path_slab`).
        let half_step = path_step;
        let height = h.floor() as i32 + i32::from(half_step);
        let above = height - SEA;
        // Height over the water: negative on a river or lake bed and on the sea floor alike.
        let dry = height - water;
        let clim = landform::climate(seed, xf, zf);
        let temp = clim.temp - above.max(0) as f32 / ALTITUDE_COOLING;
        let moist = clim.moist;
        let autumn_f = fbm(seed ^ salt::AUTUMN, xf * 0.003, zf * 0.003, 2);
        // Low ground is beach only on a real coast: a river bank sits low too, but the land it was cut from is
        // high, so it keeps the biome of the country round it.
        // Ocean is the sea's own ground. A lake or river bed sunk under the sea's level keeps the land biome round it.
        let biome = if above < 0 && water <= SEA {
            Biome::Ocean
        } else if (0..=2).contains(&above)
            && coarse_height(seed, xf, zf) < (SEA + 4) as f32
            && near_ocean(seed, xf, zf)
        {
            // Beach is the strip where the real ocean is a few blocks away, not any low ground at the sea's level
            // (10 Dec 2026): the flat inland plain near spawn was labelled beach by its height alone.
            Biome::Beach
        } else {
            let site = BiomeSite {
                temp,
                moist,
                above,
                slope,
                pond: water > SEA,
            };
            land_biome(seed, xf, zf, site)
        };
        // The spawn biome: the seed's pick covers the village and the ground round it. Shore and sea keep their own
        // biome. Past the full zone a dither, from the seed and the column, gives the feather its edge.
        let zone = self.spawn_zone(xf, zf, SPAWN_FEATHER);
        let grass_zone = self.spawn_zone(xf, zf, SPAWN_GRASS_FEATHER);
        let spawn_b = self.plan.spawn_biome;
        let biome = if above > 2
            && zone > 0.0
            && (zone >= 1.0 || rand(seed ^ salt::SPAWN_ZONE, x, z) < zone)
        {
            spawn_b
        } else {
            biome
        };
        // Shore sand lies only where real shores put it: near the water, on gentle ground.
        let sand_here = if dry < 0 {
            false
        } else if dry <= 6 && slope < 3 {
            let reach = self.sand_reach(xf, zf, slope);
            reach > 0.0 && search.within(reach)
        } else {
            false
        };
        // A trail is only land: the trail smoothing can drop a column under the sea, and that column stays seabed.
        let top = if on_trail && dry >= 0 {
            Block::Path
        } else if trail_coarse
            && dry >= 0
            && !matches!(
                biome,
                Biome::Meadow
                    | Biome::Forest
                    | Biome::Autumn
                    | Biome::PineForest
                    | Biome::Marsh
                    | Biome::Steppe
                    | Biome::MapleSpruce
                    | Biome::Cherry
                    | Biome::OldGrowth
            )
        {
            // The path breaking up into coarse dirt reads as a wide brown band under green woods and meadow, so
            // there the fade goes straight from path to grass, and the same on steppe. Desert, snow and highland fade
            // into their own ground (sand, snow, gravel): dark dirt patches there read as holes.
            match biome {
                Biome::Desert => Block::Sand,
                Biome::Snow => Block::Snow,
                Biome::Highland => Block::Gravel,
                _ => Block::Dirt,
            }
        } else if slope
            >= if biome == Biome::Desert {
                DESERT_CLIFF_SLOPE
            } else {
                CLIFF_SLOPE
            }
            && !(biome == Biome::Snow && slope < 5 && above > 30 && !crate::continent::on())
        {
            // A steep bank is stone at the shore, and stone or dark stone further up. Snow holds on the
            // moderate slopes of cold high ground, so peaks wear caps instead of bare grey.
            if above > 90 && !(crate::continent::on() && strata(seed, xf, zf, height)) {
                Block::DarkStone
            } else {
                Block::Stone
            }
        } else if let Some(bare) = (crate::continent::on() && slope == 2 && above > 26 && dry > 0)
            .then(|| scree(seed, xf, zf))
            .flatten()
        {
            bare
        } else if sand_here {
            Block::Sand
        } else if dry < 0 {
            // Underwater ground: patches of sand, gravel and clay.
            seabed_material(seed, xf, zf, -dry)
        } else {
            match biome {
                Biome::Snow => Block::Snow,
                Biome::Highland => {
                    if fbm(seed ^ salt::SCREE, xf * 0.05, zf * 0.05, 2) > 0.52 {
                        Block::Stone
                    } else {
                        Block::WornGrass
                    }
                }
                Biome::Marsh => {
                    // Clay in broad patches near the water (a wide scale, so the map has no speckle).
                    if exact_top
                        && fbm(seed ^ salt::MARSH_MUD, xf * 0.012, zf * 0.012, 2) > 0.58
                        && search.within(6.0)
                    {
                        Block::Clay
                    } else {
                        Block::PineGrass
                    }
                }
                Biome::Steppe => {
                    // Grass everywhere: the steppe's tint comes from `grass_color`, not from a second block.
                    grass_for(biome)
                }
                // Beach ground that the sand rule left out is grass, not sand.
                Biome::Beach => Block::Grass,
                // Desert ground is sand (Nate, 12 Dec 2026), the same block the village paves its desert ground with.
                Biome::Desert => Block::Sand,
                _ => grass_for(biome),
            }
        };
        // The spawn plaza's paving and paths, set on the column itself so every level of detail shows them.
        let top = self.village_top(x, z, height, top, biome);
        // Only the biomes that plant trees sample the stand fields, so underwater and bare ground skip them.
        let tree_density = if on_trail
            || trail_coarse
            || slope >= 3
            || biome == Biome::Ocean
            || dry < 0
            || (crate::continent::on() && crate::continent::gorge_floor(seed, xf, zf))
        {
            0.0
        } else {
            // Two slow noise fields decide the stands: `wood` makes thick woods and `grove` makes
            // scattered groves in open meadow. Both are functions of (x, z) only, so every chunk agrees.
            let wood = || {
                smoothstep(
                    0.42,
                    0.60,
                    fbm(seed ^ salt::WOOD, xf * 0.0045, zf * 0.0045, 3),
                )
            };
            let grove = || {
                smoothstep(
                    0.50,
                    0.62,
                    fbm(seed ^ salt::GROVE, xf * 0.009, zf * 0.009, 2),
                )
            };
            // The rim of a wood. Moisture draws the forest line, so the stands thin out across a band of
            // moisture instead of stopping at the biome edge. Inside the band the trees turn into bushes and
            // saplings (`tree::small_share`), so the edge reads as a thinning wood, not a wall.
            let rim = smoothstep(0.445, 0.50, moist);
            // Copses: small blobs (about 20 blocks across) where a few trees stand close together, so open
            // meadow has clumps and gaps instead of an even scatter. Only meadow reads it.
            let copse = || {
                smoothstep(
                    0.64,
                    0.72,
                    fbm(seed ^ salt::COPSE, xf * 0.055, zf * 0.055, 2),
                )
            };
            // Glades: open clearings inside the woods, a few dozen blocks across, so a forest has meadows in it.
            let glade = || {
                1.0 - 0.9
                    * smoothstep(
                        0.64,
                        0.72,
                        fbm(seed ^ salt::GLADE, xf * 0.011, zf * 0.011, 2),
                    )
            };
            // Open plains keep only a light scatter, so meadows read as wide open country between the groves.
            let open = landform::styles(clim).plains;
            let stand = match biome {
                Biome::Forest => (0.60 + 0.35 * wood()) * rim * glade(),
                // Autumn is patchier: open glades between thick woods.
                Biome::Autumn => (0.20 + 0.65 * wood()) * rim * glade(),
                Biome::PineForest => (0.80 + 0.15 * wood()) * rim * glade(),
                // Tall and close, with glades: the giant spruces need the room the glades leave.
                Biome::MapleSpruce => (0.62 + 0.30 * wood()) * rim * glade(),
                // Giants stand far apart: a lower stand, no glades, so the 2x2 trunks have room.
                Biome::OldGrowth => (0.52 + 0.14 * wood()) * rim,
                // Groves, not woods: blossom trees stand apart over open grass, thicker in the patch's heart.
                Biome::Cherry => 0.46 + 0.26 * grove() + 0.14 * copse(),
                Biome::Meadow => {
                    (0.24 - 0.12 * open)
                            + 0.55 * grove()
                            + 0.25 * copse()
                            // Low grass above the beach band gets lone trees and bushes, so the coast is not bare.
                            + 0.30 * smoothstep(1.0, 6.0, (height - crate::SEA) as f32)
                            + 0.10 * smoothstep(0.34, 0.45, moist)
                }
                Biome::Snow => 0.20,
                Biome::Highland => 0.05 + 0.15 * grove(),
                Biome::Marsh => 0.30 + 0.30 * wood(),
                Biome::Steppe => 0.04 + 0.16 * grove(),
                Biome::Beach if top == Block::Sand => {
                    (0.05 + 0.25 * grove()) * smoothstep(0.40, 0.50, temp)
                }
                // Beach-biome grass above the sand band (the coastal flats) gets lone trees and bushes too.
                Biome::Beach => {
                    0.12 * grove() + 0.36 * smoothstep(1.0, 6.0, (height - crate::SEA) as f32)
                }
                _ => 0.0,
            };
            // The ground shapes every stand: trees thin on steep ground and stop at a tree line high up, and
            // low banks beside water grow a fringe of trees (gallery woods along rivers and lakes).
            let steep = 1.0 - 0.5 * smoothstep(0.5, 2.5, slope as f32);
            let line = 1.0 - smoothstep(95.0, 135.0, above as f32);
            let bank = if (1..=5).contains(&dry)
                && !matches!(biome, Biome::Desert | Biome::Beach | Biome::Snow)
                && top != Block::Sand
            {
                0.25 * stand.max(0.3) * f32::from(search.within(5.0))
            } else {
                0.0
            };
            ((stand + bank) * steep * line).min(MAX_TREE_DENSITY)
        };
        // Terrain blocks from the game's palette (`content::Palette`). Each pick is a function of the seed and (x, z),
        // so every chunk agrees. Trails, water and the shore keep their own tops; these only change what shows.
        let pal = self.plan.spawn.palette();
        let (mut cover, mut rock, mut deep) = (0 as BlockId, 0 as BlockId, 0 as BlockId);
        if on_trail && dry >= 0 {
            // The trail's material follows the biome: sand across desert, gravel across high bare ground and snow.
            let kit = match biome {
                Biome::Desert => pal.desert_path,
                Biome::Highland | Biome::Snow => pal.highland_path,
                _ => crate::content::PathKit::NONE,
            };
            let (flat, slab, stairs) = if kit.slab != 0 {
                (kit.top, kit.slab, kit.stairs)
            } else {
                (0, pal.path_slab, pal.path_stairs)
            };
            cover = flat;
            if half_step && slab != 0 {
                // The top of a half-step path column: the slab shows over the whole block.
                cover = slab;
                // Where the trail climbs along one axis a row of the steps is a stair instead, the low front facing downhill.
                if let Some(f) = self.path_stair_facing(x, z) {
                    if stairs[f] != 0 {
                        cover = stairs[f];
                    }
                }
            }
        }
        if pal != Palette::NONE && dry >= 0 && !on_trail {
            // Rock: high ground and steep banks are stony, so their stone band turns to granite or andesite. The
            // mountain term makes most high columns rocky while low land keeps only the odd lump.
            let mount =
                smoothstep(30.0, 80.0, above as f32).max(smoothstep(2.0, 4.0, slope as f32));
            let mix = fbm(seed ^ salt::ROCK_MIX, xf * 0.02, zf * 0.02, 3);
            if pal.granite != 0 && mix + 0.45 * mount > 0.62 {
                let kind = fbm(seed ^ salt::ROCK_KIND, xf * 0.03, zf * 0.03, 2);
                // Diorite fills the third share of the mountain rock, so high peaks read as speckled diorite.
                rock = if kind < 0.34 {
                    pal.granite
                } else if kind < 0.67 || pal.diorite == 0 {
                    pal.andesite
                } else {
                    pal.diorite
                };
            }
            // Calcite: pale cover on dry cliffs and plateaus (bare stone on highland and dry steppe ground).
            if pal.calcite != 0
                && matches!(biome, Biome::Highland | Biome::Steppe | Biome::Desert)
                && matches!(top, Block::Stone | Block::DarkStone)
                && fbm(seed ^ salt::ROCK_CALCITE, xf * 0.025, zf * 0.025, 2) > 0.5
            {
                cover = pal.calcite;
            }
            // Slate: lumps of it deeper down, under any ground (`SLATE_DEPTH`).
            if pal.slate != 0 && fbm(seed ^ salt::ROCK_DEEP, xf * 0.02, zf * 0.02, 2) > 0.5 {
                deep = pal.slate;
            }
            // Cover: the ground block that shows on the top.
            let patch = fbm(seed ^ salt::COARSE_PATCH, xf * 0.04, zf * 0.04, 2);
            let floor = fbm(seed ^ salt::FOREST_FLOOR, xf * 0.02, zf * 0.02, 2);
            if pal.coarse_dirt != 0
                && ((trail_coarse && top == Block::Dirt)
                    || (matches!(biome, Biome::Steppe | Biome::Desert)
                        && top == Block::Grass
                        && patch > 0.58
                        && !trail_near))
            {
                cover = pal.coarse_dirt;
            } else if pal.forest_floor != 0
                && matches!(top, Block::Grass | Block::ForestGrass | Block::PineGrass)
                && matches!(
                    biome,
                    Biome::Forest
                        | Biome::Autumn
                        | Biome::PineForest
                        | Biome::MapleSpruce
                        | Biome::OldGrowth
                )
                && tree_density >= 0.5
                // Only ground that can grow the trees: `gen` plants none within 2 blocks of the water's level, so a
                // flat at the sea's level showed a bare fan of forest floor with no wood over it (13 Dec 2026, seed
                // 9257 at -1522,2202, a glade edge on a sea-level flat).
                && dry > 2
                && self.spawn_zone(xf, zf, 24.0) <= 0.0
                && !self
                    .plan
                    .landmarks
                    .iter()
                    .any(|lm| lm.rim_distance(xf, zf) < 24.0)
                && {
                    // Autumn gets about half the coverage (higher bar); the edge is a per-column dither so it
                    // speckles instead of cutting a line.
                    let lo = if biome == Biome::Autumn { 0.52 } else { 0.40 };
                    rand(seed ^ salt::FOREST_FLOOR, x, z) < smoothstep(lo, lo + 0.08, floor)
                }
            {
                // Forest floor shows under the canopy in patches, so the woods keep some grass in the gaps.
                cover = pal.forest_floor;
            } else if rock != 0 && matches!(top, Block::Stone | Block::DarkStone) {
                cover = rock;
            } else if biome == Biome::Desert
                && top == Block::Sand
                && slope < 2
                && !trail_near
                && pal.granite != 0
                && fbm(seed ^ salt::DESERT_OUTCROP, xf * 0.08, zf * 0.08, 2) > 0.64
                && rand(seed ^ salt::DESERT_OUTCROP, x, z) < 0.5
            {
                // Rock outcrops: small warm granite clusters in the open sand, so a flat plain is not one colour.
                cover = pal.granite;
            }
        }
        // Soft weights from the same fields that pick the biome, so the grass color changes gradually.
        let wet = smoothstep(0.42, 0.48, moist);
        // The maple-spruce belt sits between pine and forest, on the same warped edges the biome uses.
        let warp = if wet > 0.0 {
            0.03 * (fbm(seed ^ salt::MAPLE_BELT, xf * 0.004, zf * 0.004, 2) - 0.5) * 2.0
        } else {
            0.0
        };
        let pine = 1.0 - smoothstep(0.34, 0.40, temp - warp);
        let maple = (1.0 - pine) * (1.0 - smoothstep(0.43, 0.49, temp - warp));
        let aut = smoothstep(0.58, 0.68, autumn_f);
        let og = old_growth_weight(seed, xf, zf);
        let broad = 1.0 - pine - maple;
        let autumn_w = wet * broad * aut;
        let weights = [
            (Biome::Meadow, 1.0 - wet),
            (Biome::PineForest, wet * pine * (1.0 - og)),
            (Biome::OldGrowth, wet * pine * og),
            (Biome::MapleSpruce, wet * maple),
            (Biome::Autumn, autumn_w),
            (Biome::Forest, wet * broad * (1.0 - aut)),
        ];
        let mut mix = [0f32; 3];
        for (b, w) in weights {
            let c = grass_color(b);
            for (m, &v) in mix.iter_mut().zip(c.iter()) {
                *m += w * v as f32;
            }
        }
        // The new biomes fade in over the same kind of soft weight, so their grass borders blend too.
        let high = smoothstep(60.0, 84.0, above as f32) * (1.0 - smoothstep(0.40, 0.45, moist));
        // Wide ramp: the marsh colour fades over 24 blocks, since its green is far from meadow.
        // 36 blocks: the wet flats and river valleys put more height change near the marsh than the old land did.
        let marsh = (1.0 - smoothstep(-8.0, 28.0, above as f32)) * smoothstep(0.48, 0.54, moist);
        let steppe = smoothstep(0.44, 0.50, temp) * (1.0 - smoothstep(0.40, 0.45, moist));
        // The desert's straw grass fades in over the same edge the biome uses (temp 0.60, moist 0.42).
        let desert = smoothstep(0.57, 0.63, temp) * (1.0 - smoothstep(0.39, 0.45, moist));
        for (b, w) in [
            (Biome::Highland, high),
            (Biome::Marsh, marsh),
            (Biome::Steppe, steppe),
            (Biome::Desert, desert),
            (
                Biome::Cherry,
                cherry_weight(seed, xf, zf, temp, moist, above),
            ),
        ] {
            let c = grass_color(b);
            for (m, &v) in mix.iter_mut().zip(c.iter()) {
                *m += w * (v as f32 - *m);
            }
        }
        // The spawn biome's grass settles in over the zone, so no other green reaches the village.
        let zone_grass = grass_color(spawn_b);
        for (m, &v) in mix.iter_mut().zip(zone_grass.iter()) {
            *m += grass_zone * (v as f32 - *m);
        }
        // Wildflower drifts: in open meadow, soft drifts lean a little toward the warm wheat tone, so the
        // meadow is not one green. Only the colour changes here; the flowers themselves are plants.
        // Only open meadow (not wet ground) takes a drift, so the field is skipped where its weight is zero.
        let drift = if wet < 1.0 {
            smoothstep(
                0.58,
                0.70,
                fbm(seed ^ salt::GRASS_DRIFT, xf * 0.02, zf * 0.02, 2),
            ) * (1.0 - wet)
                * 0.12
        } else {
            0.0
        };
        let wheat = COLORS[Block::Wheat as usize];
        for (m, &v) in mix.iter_mut().zip(wheat.iter()) {
            *m += drift * (v as f32 - *m);
        }
        // Soft patches: a slow field lightens or darkens the ground by a few percent, and a finer one adds a
        // little more tone. Thick woods darken the floor a touch, as leaf litter and shade do. Every shift is
        // a multiple of the same colour, so the leaves that share it still match the ground.
        let patch = fbm(seed ^ salt::GRASS_SHADE, xf * 0.03, zf * 0.03, 3) - 0.5;
        let fine = fbm(seed ^ salt::GRASS_FINE, xf * 0.11, zf * 0.11, 2) - 0.5;
        // The desert's bare patches (they were the fixed olive block, so the blend never touched them) keep the straw
        // colour: where the desert meets meadow the blend would turn them green. A wide, soft field, so the step between
        // neighbouring blocks stays inside the grass-gradient limit.
        {
            let w = smoothstep(
                0.36,
                0.76,
                fbm(seed ^ salt::DESERT_PATCH, xf * 0.012, zf * 0.012, 1),
            ) * f32::from(biome == Biome::Desert)
                // Zero at the biome's own edge (temp 0.60 or moist 0.42), full 0.06 inside it, so the patches never
                // step against the steppe's olive across the border.
                * smoothstep(0.0, 0.06, (temp - 0.60).min(0.42 - moist));
            for (m, &v) in mix.iter_mut().zip(DRY_GRASS.iter()) {
                *m += w * (v as f32 - *m);
            }
        }
        // Autumn grass also carries a lighter olive where a slow field is high: the old olive shade block, now as tint
        // noise on the one grass block. It is weighted by the autumn part of the blend (`autumn_w`), so meadow away from
        // the autumn biome gets nothing, and the step is a constant olive difference, not a pull toward the light colour,
        // so the border stays as soft as the blend's own. Leaves take the same colour, so the trees match the ground.
        {
            let olive_light = [188.0, 172.0, 84.0];
            let t = autumn_w
                * smoothstep(
                    0.45,
                    0.75,
                    fbm(seed ^ salt::AUTUMN_SHADE, xf * 0.025, zf * 0.025, 2),
                )
                * 0.5;
            for ((m, &v), &o) in mix
                .iter_mut()
                .zip(olive_light.iter())
                .zip(OLIVE_GRASS.iter())
            {
                *m += t * (v - o as f32);
            }
        }
        let litter = 0.06 * tree_density.clamp(0.0, 1.0);
        let shade = 1.0 + patch * 0.70 + fine * 0.12 - litter;
        Column {
            height,
            water,
            fall: 0,
            low: height,
            top,
            biome,
            tree_density,
            grass: mix.map(|v| (v * shade).round().clamp(0.0, 255.0) as u8),
            cover,
            rock,
            deep,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sand_above_the_sea_is_always_near_water() {
        use crate::world::World;
        let w = World::new(7, 1 << 28, None);
        let t = &w.gen.terrain;
        let (mut sand, mut land) = (0, 0);
        for z in (-1500..1500).step_by(7) {
            for x in (-1500..1500).step_by(7) {
                let mut s = t.surface(x as f32, z as f32);
                s.on_trail = false;
                s.path_step = false;
                let c = t.column_with(x, z, s, 0);
                if c.height < SEA {
                    continue;
                }
                land += 1;
                // Desert sand is the one inland sand: the shore rule covers every other biome.
                if c.top == Block::Sand {
                    let desert = c.biome == Biome::Desert;
                    // The cap below is for shore sand: a big desert in the sample must not trip it.
                    sand += usize::from(!desert);
                    assert!(
                        desert || t.water_within(x, z, 6.75, &|_, _| None),
                        "sand at {x},{z} is too far from water"
                    );
                }
            }
        }
        assert!(sand > 0, "no shore sand found in the sample");
        // Sand is a band, not the whole shore country.
        assert!(sand * 4 < land, "sand covers {sand} of {land} land samples");
    }

    #[test]
    fn shore_keeps_the_sea_and_slopes_the_beach() {
        let sea = SEA as f32;
        for i in -40..=80 {
            let h = sea + i as f32 * 0.25;
            let out = shore_profile(h);
            if h <= sea {
                assert_eq!(out, h, "below the sea must not change");
            } else {
                assert!(out >= sea, "land must stay at or above the sea");
                assert!(out <= h, "the shore never rises");
            }
        }
        // The first 3 blocks above the water rise to about 2.25 blocks, a slope near 1 in 2.
        assert!(shore_profile(sea + 3.0) - sea < 2.5);
        // Going inland the land never dips, so the beach has no hollow.
        let mut prev = shore_profile(sea);
        for i in 1..=120 {
            let out = shore_profile(sea + i as f32 * 0.1);
            assert!(out >= prev - 1e-4, "shore dips at step {i}");
            prev = out;
        }
    }
}
