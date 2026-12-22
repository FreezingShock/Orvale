//! Which ground plant grows where: Orvale's own rules for the sprite templates in `sprites.rs`.
//!
//! A plant is a pure function of the seed and one world column, so the same plant comes out of any chunk in
//! any load order (the generation rule in `CLAUDE.md`). Plants gather in patches, a low-frequency noise field
//! decides where, and a hash decides which sprite. Every biome with ground gets grass and tall grass; flowers
//! come only in their own patches and only in some biomes; desert, snow and beach stay mostly bare.
//!
//! The grass-like sprites (`TINTED`) are drawn in the colour of the ground block of their biome, so the plants
//! read as the ground under them (the same colour the ground and the leaves share).
use std::collections::HashMap;
use terrane_core::{
    block::COLORS,
    fine::{Place, Prop},
    noise::{fbm, hash, rand, smoothstep},
    plan::WorldPlan,
    terrain::{grass_color, grass_for, Biome, Column},
    CS, SEA,
};

// Salts for this module. Any value that no other salt uses; changing one re-rolls that choice for every seed.
const S_ROLL: u64 = 0x0F1A_7002;
const S_PICK: u64 = 0x0F1A_7003;
const S_FLOWER_FIELD: u64 = 0x0F1A_7004;
const S_FLOWER_ROLL: u64 = 0x0F1A_7005;
const S_COVER: u64 = 0x0F1A_7006;
const S_CLUMP_X: u64 = 0x0F1A_7007;
const S_CLUMP_Z: u64 = 0x0F1A_7008;
const S_FILL: u64 = 0x0F1A_7009;
const S_KIND: u64 = 0x0F1A_700A;
const S_OWN_KIND: u64 = 0x0F1A_700B;
const S_STEP: u64 = 0x0F1A_700C;
const S_DOUBLE: u64 = 0x0F1A_7016;
/// Salts for a placed grass cell (the variant, sparse form, step and jitter), apart from the generated ones above.
const S_GRASS_PICK: u64 = 0x0F1A_7010;
const S_GRASS_SPARSE: u64 = 0x0F1A_7011;
const S_GRASS_STEP: u64 = 0x0F1A_7012;
const S_JITTER_X: u64 = 0x0F1A_7013;
const S_JITTER_Z: u64 = 0x0F1A_7014;
const S_TURN: u64 = 0x0F1A_7015;
/// The placed grass's variants and weights: the meadow's grass mix (see `rules`), kept as one table so the two agree.
const PLACED_GRASS_MIX: Mix = &[("grass_tall", 58), ("grass_short", 42)];
/// Chance a placed grass cell uses the sparse form. Generated meadow grass is sparse at the edges of a patch.
const PLACED_SPARSE: f32 = 0.33;
/// How far a plant is moved off its cell corner, each way, in blocks. Small: the tuft stays on its own block.
const JITTER: f32 = 0.15;

const S_RING: u64 = 0x0F1A_700D;
/// Where the bare ring around a trail starts to thin and ends, in blocks from its centre line.
const TRAIL_RING_START: f32 = 2.5;
const TRAIL_RING_END: f32 = 4.5;

/// Distances from the origin, in blocks, between which the spawn's lusher ground fades out.
const LUSH_START: f32 = 60.0;
const LUSH_END: f32 = 220.0;

/// Clump grid cell size in blocks.
const CLUMP: f32 = 6.0;
/// A plant further than this from its clump's point (blocks) takes the thin form.
const SPARSE_RIM: f32 = 3.1;
/// Clumps whose fill is in the lowest this share of the biome's range take the thin form throughout.
const SPARSE_FILL: f32 = 0.25;

/// The lightness steps a tinted plant is drawn in (0 darker, 1 as the ground, 2 lighter), picked per clump.
pub const STEPS: [u8; 3] = [0, 1, 2];

/// Whether a sprite (any model of a family in `grass_models`) is drawn in its biome's ground colour.
pub fn is_tinted(name: &str) -> bool {
    TINTED.contains(&crate::grass_models::family_of(name))
}

/// Plant families drawn in their biome's ground colour, each in all its model variants (`grass_models`).
pub const TINTED: [&str; 7] = [
    "grass_tall",
    "grass_short",
    "grass_tall_sparse",
    "grass_short_sparse",
    "fern",
    "grass_double",
    "fern_double",
];

/// Every biome that can have ground plants, to build the tinted sprite set.
pub const BIOMES: [Biome; 13] = [
    Biome::Beach,
    Biome::MapleSpruce,
    Biome::Cherry,
    Biome::OldGrowth,
    Biome::Meadow,
    Biome::Forest,
    Biome::PineForest,
    Biome::Autumn,
    Biome::Highland,
    Biome::Marsh,
    Biome::Steppe,
    Biome::Desert,
    Biome::Snow,
];

/// The colour a biome's tinted plants take: its grass colour, the same one its ground and leaves take. The desert
/// keeps the meadow green its plants have always had (its ground is straw, and its tufts are not).
pub fn ground_tint(biome: Biome) -> [u8; 3] {
    match biome {
        Biome::Desert => COLORS[grass_for(biome) as usize],
        _ => grass_color(biome),
    }
}

/// The colour of a column's grass plants: the colour of the ground under them (`Column.grass`), snapped to the
/// nearest tint in the sprite library, so a tuft on sand is sand and a tuft on green ground is green. The snap keeps
/// every plant on a library tint (the library is keyed by exact colour), and it is a pure function of the column.
pub fn plant_tint(c: &Column) -> [u8; 3] {
    let dist = |t: &[u8; 3]| -> i32 {
        (0..3)
            .map(|i| {
                let d = t[i] as i32 - c.grass[i] as i32;
                d * d
            })
            .sum()
    };
    let mut best = ground_tint(c.biome);
    let mut best_d = dist(&best);
    for t in tints() {
        let d = dist(&t);
        if d < best_d {
            best = t;
            best_d = d;
        }
    }
    best
}

/// The distinct ground colours of `BIOMES`, in a fixed order.
pub fn tints() -> Vec<[u8; 3]> {
    let mut out: Vec<[u8; 3]> = Vec::new();
    for b in BIOMES {
        let t = ground_tint(b);
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// One plant chosen for a column: a sprite name, and the ground colour when the sprite is tinted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placed {
    pub name: &'static str,
    pub tint: Option<[u8; 3]>,
    /// Lightness step of a tinted plant, 0 to 2 (1 when untinted).
    pub step: u8,
}

type Mix = &'static [(&'static str, u32)];

struct Rules {
    /// Chance per ground column inside a patch, 0 to 1. Each plant covers its whole block face.
    density: f32,
    /// Where the cover field starts to plant: higher means less ground planted.
    patch_lo: f32,
    /// Where flower drifts start in the flower field (0 to 1): lower means bigger, more frequent drifts.
    flower_lo: f32,
    /// Lowering of `patch_lo` at the spawn, falling to nothing by `LUSH_END` blocks: lusher ground near home.
    lush: f32,
    /// Range of a clump's fill (share of its blocks that get a plant).
    fill: (f32, f32),
    mix: Mix,
    /// Chance of a flower, inside flower patches.
    flowers: f32,
    flower_mix: Mix,
    /// Share of the dense tall grass and ferns of a patch that grow double-tall (two blocks high), 0 to 1. This is
    /// the one dial for how tall the biome's plants stand: the biome's own thread tunes it (see `doubled`).
    tall: f32,
}

fn rules(biome: Biome) -> Option<Rules> {
    Some(match biome {
        Biome::Meadow => Rules {
            density: 1.0,
            patch_lo: 0.30,
            flower_lo: 0.44,
            lush: 0.10,
            fill: (0.60, 0.95),
            mix: &[("grass_tall", 58), ("grass_short", 42)],
            flowers: 0.55,
            flower_mix: &[
                ("daisy_white", 20),
                ("daisy_pink", 16),
                ("aster", 14),
                ("poppy_red", 14),
                ("poppy_orange", 10),
                ("heather", 12),
                ("marigold", 8),
                ("sunflower", 6),
                ("cornflower", 12),
                ("buttercup", 12),
                ("clover", 10),
                ("yarrow", 8),
                ("lavender", 8),
            ],
            tall: 0.22,
        },
        Biome::Forest => Rules {
            density: 0.9,
            patch_lo: 0.44,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.20, 0.85),
            mix: &[
                ("fern", 25),
                ("grass_short", 28),
                ("grass_tall", 34),
                ("mushroom_red", 4),
                ("mushroom_brown", 9),
            ],
            flowers: 0.08,
            flower_mix: &[
                ("aster", 40),
                ("daisy_white", 25),
                ("foxglove", 20),
                ("cornflower", 15),
                ("bluebell", 30),
            ],
            tall: 0.25,
        },
        Biome::Autumn => Rules {
            density: 0.9,
            patch_lo: 0.48,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.20, 0.85),
            mix: &[
                ("bracken", 28),
                ("grass_short", 26),
                ("grass_tall", 14),
                ("grass_dry", 14),
                ("leaf_pile", 10),
                ("mushroom_brown", 5),
                ("pumpkin", 3),
            ],
            flowers: 0.30,
            flower_mix: &[
                ("marigold", 40),
                ("aster", 25),
                ("heather", 15),
                ("yarrow", 20),
            ],
            tall: 0.12,
        },
        // Fern and bracken under the spruce, red leaf litter round the maples, berry-red mushrooms.
        Biome::MapleSpruce => Rules {
            density: 0.9,
            patch_lo: 0.46,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.25, 0.85),
            mix: &[
                ("fern", 14),
                ("fern_maple", 24),
                ("bracken", 8),
                ("grass_short", 22),
                ("grass_tall", 16),
                ("litter_drift_1", 12),
                ("litter_drift_2", 6),
                ("mushroom_red", 4),
                ("mushroom_brown", 4),
                // The forest floor under the maples and spruce.
                ("moss_mat", 7),
                ("log_fallen", 3),
                ("stump", 2),
                ("mossy_boulder", 2),
            ],
            flowers: 0.06,
            flower_mix: &[("foxglove", 50), ("aster", 50)],
            tall: 0.30,
        },
        // Soft short grass, drifts of fallen blossom, and pink and white flowers between the trees.
        Biome::Cherry => Rules {
            density: 1.0,
            patch_lo: 0.30,
            flower_lo: 0.46,
            lush: 0.0,
            fill: (0.55, 0.95),
            mix: &[
                ("grass_short", 30),
                ("grass_tall", 18),
                ("petal_drift_1", 30),
                ("petal_drift_2", 22),
            ],
            flowers: 0.30,
            flower_mix: &[
                ("daisy_pink", 30),
                ("daisy_white", 25),
                ("clover", 15),
                ("lavender", 15),
                ("heather", 15),
            ],
            tall: 0.15,
        },
        // Old growth: the ground is almost all forest floor. Ferns and moss everywhere, fallen logs, stumps and mossy
        // boulders between the giants, and both mushrooms in the shade. Little open grass.
        Biome::OldGrowth => Rules {
            density: 1.0,
            patch_lo: 0.40,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.35, 0.90),
            mix: &[
                ("fern", 34),
                ("bracken", 6),
                ("grass_short", 10),
                ("grass_tall", 6),
                ("mushroom_red", 8),
                ("mushroom_brown", 12),
                ("moss_mat", 16),
                ("log_fallen", 6),
                ("stump", 4),
                ("mossy_boulder", 5),
            ],
            flowers: 0.0,
            flower_mix: &[],
            tall: 0.40,
        },
        Biome::PineForest => Rules {
            density: 0.8,
            patch_lo: 0.46,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.20, 0.70),
            mix: &[
                ("fern", 38),
                ("grass_short", 28),
                ("grass_tall", 20),
                ("mushroom_red", 5),
                ("mushroom_brown", 9),
                // The forest floor: moss, fallen logs, stumps and mossy boulders between the ferns.
                ("moss_mat", 8),
                ("log_fallen", 3),
                ("stump", 2),
                ("mossy_boulder", 3),
            ],
            flowers: 0.0,
            flower_mix: &[],
            tall: 0.35,
        },
        Biome::Highland => Rules {
            density: 0.7,
            patch_lo: 0.52,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.15, 0.60),
            mix: &[
                ("grass_short", 38),
                ("grass_tall", 12),
                ("grass_dry", 25),
                ("pebbles", 25),
            ],
            flowers: 0.25,
            flower_mix: &[
                ("heather", 60),
                ("aster", 10),
                ("lavender", 15),
                ("yarrow", 15),
            ],
            tall: 0.06,
        },
        Biome::Marsh => Rules {
            density: 1.0,
            patch_lo: 0.42,
            flower_lo: 0.55,
            lush: 0.06,
            fill: (0.40, 0.95),
            mix: &[
                ("reeds", 30),
                ("grass_tall", 46),
                ("grass_short", 14),
                ("fern", 10),
            ],
            flowers: 0.15,
            flower_mix: &[("buttercup", 60), ("yarrow", 25), ("bluebell", 15)],
            tall: 0.3,
        },
        Biome::Steppe => Rules {
            density: 0.9,
            patch_lo: 0.47,
            flower_lo: 0.55,
            lush: 0.06,
            fill: (0.20, 0.80),
            mix: &[
                ("grass_dry", 24),
                ("grass_seed", 14),
                ("wheat", 18),
                ("grass_short", 22),
                ("grass_tall", 22),
            ],
            flowers: 0.15,
            flower_mix: &[
                ("poppy_red", 35),
                ("poppy_orange", 20),
                ("marigold", 15),
                ("cornflower", 15),
                ("yarrow", 15),
            ],
            tall: 0.12,
        },
        // Mostly bare: a scatter of dry grass and the odd red shrub, so the ground is not dead (Nate, 5 Dec: deserts
        // stay bare; 17 Dec: dry grass is its own plant, and the red shrub is the desert's colour).
        Biome::Desert => Rules {
            density: 0.5,
            patch_lo: 0.46,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.15, 0.45),
            mix: &[("grass_dry", 80), ("red_shrub", 20)],
            flowers: 0.0,
            flower_mix: &[],
            tall: 0.0,
        },
        Biome::Snow => Rules {
            density: 0.3,
            patch_lo: 0.46,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.10, 0.35),
            // The same tall and short grass as a placed tuft, tinted in snow white (see `placed_grass`), not the
            // untinted beige `grass_dry`.
            mix: &[("grass_tall", 58), ("grass_short", 42)],
            flowers: 0.0,
            flower_mix: &[],
            tall: 0.0,
        },
        // Sand above the tide line: dry grass in dune patches (17 Dec 2026), thicker than the desert's scatter. Grassy
        // beach ground takes the meadow rules (`plant_biome`).
        Biome::Beach => Rules {
            density: 0.6,
            patch_lo: 0.42,
            flower_lo: 0.55,
            lush: 0.0,
            fill: (0.25, 0.55),
            mix: &[("grass_dry", 100)],
            flowers: 0.0,
            flower_mix: &[],
            tall: 0.0,
        },
        Biome::Ocean => return None,
    })
}

fn pick(mix: Mix, r: u32) -> &'static str {
    let total: u32 = mix.iter().map(|m| m.1).sum();
    let mut t = r % total.max(1);
    for &(name, w) in mix {
        if t < w {
            return name;
        }
        t -= w;
    }
    mix[0].0
}

/// The clump a block belongs to: the nearest of the jittered points in the 3 x 3 cells around it. Returns the
/// clump's cell, and the distance from the block to its point.
fn clump_of(seed: u64, x: i32, z: i32) -> ((i32, i32), f32) {
    let (fx, fz) = (x as f32 + 0.5, z as f32 + 0.5);
    let (ci, cj) = ((fx / CLUMP).floor() as i32, (fz / CLUMP).floor() as i32);
    let mut best = ((ci, cj), f32::MAX);
    for j in cj - 1..=cj + 1 {
        for i in ci - 1..=ci + 1 {
            let px = (i as f32 + rand(seed ^ S_CLUMP_X, i, j)) * CLUMP;
            let pz = (j as f32 + rand(seed ^ S_CLUMP_Z, i, j)) * CLUMP;
            let d = (px - fx).powi(2) + (pz - fz).powi(2);
            if d < best.1 {
                best = ((i, j), d);
            }
        }
    }
    (best.0, best.1.sqrt())
}

/// The thin version of a dense grass, for clump edges and sparse clumps.
fn sparse(name: &'static str) -> &'static str {
    match name {
        "grass_tall" => "grass_tall_sparse",
        "grass_short" => "grass_short_sparse",
        n => n,
    }
}

/// The double-tall form of a dense grass or fern, if it has one: the same plant two blocks high.
/// `TERRANE_TALL_PLANTS=off` keeps every plant one block high, to compare the GPU cost of the double-tall ones.
fn doubled(name: &'static str) -> &'static str {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = *ON.get_or_init(|| {
        let on = std::env::var("TERRANE_TALL_PLANTS").as_deref() != Ok("off");
        // One line, so a run's log shows which way the switch was read (a harness that drops the variable is seen).
        if !on {
            eprintln!("TERRANE_TALL_PLANTS=off: no double-tall plants");
        }
        on
    });
    if !on {
        return name;
    }
    match name {
        "grass_tall" => "grass_double",
        "fern" => "fern_double",
        "fern_maple" => "fern_maple_double",
        n => n,
    }
}

/// What grows on the ground of one column, if anything. `x` and `z` are the column's world block coordinates.
/// Nothing grows on water, on trails, paving or stone, or inside a landmark.
///
/// Plants come in clumps: a cover field decides where grass grows at all, a jittered grid of clumps (6 blocks)
/// gives each its own fill, kind and lightness, and thin variants sit at clump edges and in sparse clumps.
/// The biome whose plant rules apply to a column. Beach-biome ground that the sand rule left as grass is coastal
/// meadow, so it takes the meadow rules; the beach rules stay for the sand's own (grass_dry) edge.
fn plant_biome(c: &Column) -> Biome {
    if c.biome == Biome::Beach && c.top == terrane_core::block::Block::Grass {
        Biome::Meadow
    } else {
        c.biome
    }
}

/// How strongly the village meadow covers (`x`, `z`): 1 from 41 blocks of the plaza's centre to 66, fading to 0 at 82;
/// 0 inside the village and on sand or snow.
fn village_meadow(plan: &WorldPlan, x: i32, z: i32, biome: Biome) -> f32 {
    let Some(l) = plan.landmarks.first() else {
        return 0.0;
    };
    let d = (((x - l.x).pow(2) + (z - l.z).pow(2)) as f32).sqrt();
    if d < 41.0 || matches!(biome, Biome::Desert | Biome::Snow | Biome::Beach) {
        return 0.0;
    }
    1.0 - smoothstep(66.0, 82.0, d)
}

pub fn place(seed: u64, plan: &WorldPlan, x: i32, z: i32, c: &Column) -> Option<Placed> {
    let meadow = village_meadow(plan, x, z, c.biome);
    // The meadow round the village grows meadow plants, in the colours of the land they stand on.
    let biome = if meadow > 0.0 {
        Biome::Meadow
    } else {
        plant_biome(c)
    };
    // Standing water (a river, lake or the sea under the ground) keeps plants off its edge. Dry ground at the sea's
    // level is not water: the default water level is the sea, so it is not counted as wet (10 Dec 2026).
    let wet = c.height <= c.water + 1 && (c.water > SEA || c.height < SEA);
    if wet || c.top != grass_for(plant_biome(c)) {
        return None;
    }
    // The desert's olive patches were bare ground before they became grass (8 Dec 2026): keep them bare, so the
    // desert does not turn green. The same field the terrain uses picks them.
    if c.biome == Biome::Desert
        && fbm(
            seed ^ terrane_core::salt::DESERT_PATCH,
            x as f32 * 0.06,
            z as f32 * 0.06,
            2,
        ) > 0.56
    {
        return None;
    }
    let rules = rules(biome)?;
    // Trees shade the ground: fewer plants under them. The village meadow stays thick.
    let shade = 1.0 - 0.6 * c.tree_density.clamp(0.0, 1.0);
    let density = rules.density * (shade + (1.0 - shade) * meadow);
    // The cheapest test first: one hash decides most columns before any noise is read.
    let roll = rand(seed ^ S_ROLL, x, z);
    if roll >= density * rules.fill.1 {
        return None;
    }
    if plan
        .landmarks
        .iter()
        .enumerate()
        .filter(|&(i, _)| !(i == 0 && meadow > 0.0))
        .any(|(_, l)| ((x - l.x).pow(2) + (z - l.z).pow(2)) as f32 <= (l.radius * 1.15).powi(2))
    {
        return None;
    }
    // A bare ring around trails: plants thin out between 2.5 blocks (the path's edge) and 4.5 from its centre line.
    // Only the column's own position is used, so it is load-order independent. Village paving is not rung (that
    // needs neighbouring blocks).
    let td = plan.trail_distance_within(x as f32, z as f32, TRAIL_RING_END);
    if td < TRAIL_RING_END
        && rand(seed ^ S_RING, x, z) >= smoothstep(TRAIL_RING_START, TRAIL_RING_END, td)
    {
        return None;
    }
    let (fx, fz) = (x as f32, z as f32);
    // Lusher near the spawn: the cover starts lower there and the effect fades out by LUSH_END blocks.
    let home = 1.0 - smoothstep(LUSH_START, LUSH_END, ((x * x + z * z) as f32).sqrt());
    let patch_lo = rules.patch_lo - rules.lush * home;
    // Low flat meadow near the sea (within 6 blocks of it) has no bare gaps: the cover field only thins the plants
    // on higher or farther ground (10 Dec 2026, seed 1675 flats).
    let cover = if c.biome == Biome::Meadow && c.height <= SEA + 6 {
        1.0
    } else {
        let patchy = smoothstep(
            patch_lo,
            patch_lo + 0.16,
            fbm(seed ^ S_COVER, fx * 0.05, fz * 0.05, 3),
        );
        patchy + (1.0 - patchy) * meadow * 0.8
    };
    if roll >= density * rules.fill.1 * cover {
        return None;
    }
    let ((ci, cj), dist) = clump_of(seed, x, z);
    let fill = rules.fill.0 + (rules.fill.1 - rules.fill.0) * rand(seed ^ S_FILL, ci, cj);
    if roll >= density * cover * fill {
        return None;
    }
    let flower = rules.flowers > 0.0
        && rand(seed ^ S_FLOWER_ROLL, x, z)
            < rules.flowers
                * smoothstep(
                    rules.flower_lo,
                    rules.flower_lo + 0.11,
                    fbm(seed ^ S_FLOWER_FIELD, fx * 0.09, fz * 0.09, 2),
                );
    let name = if flower {
        pick(rules.flower_mix, hash(seed ^ S_PICK, x, z))
    } else if rand(seed ^ S_OWN_KIND, x, z) < 0.8 {
        pick(rules.mix, hash(seed ^ S_KIND, ci, cj))
    } else {
        pick(rules.mix, hash(seed ^ S_PICK, x, z))
    };
    // Thin tufts only at the outer rim of a clump and in the sparsest clumps (17 Dec 2026: the old 2.4-block rim and
    // 40% fill floor made half of all meadow grass the thin form; the census put it at 51%).
    let name = if !flower
        && (fill < rules.fill.0 + SPARSE_FILL * (rules.fill.1 - rules.fill.0) || dist > SPARSE_RIM)
    {
        sparse(name)
    } else {
        name
    };
    // Some dense tall grass and ferns stand two blocks high. A hash of the cell, so it is load-order independent.
    let name = if !flower && rand(seed ^ S_DOUBLE, x, z) < rules.tall {
        doubled(name)
    } else {
        name
    };
    // The model: one of the family's variants, picked by the cell (`grass_models::variant`), as a blockstate picks.
    let name = crate::grass_models::variant(name, seed, x, z);
    let tinted = is_tinted(name);
    let step = if tinted {
        STEPS[(hash(seed ^ S_STEP, ci, cj) % STEPS.len() as u32) as usize]
    } else {
        1
    };
    let tint = tinted.then(|| plant_tint(c));
    Some(Placed { name, tint, step })
}

/// The grass a player puts down (the `grass_tuft` block) at cell (`x`, `z`) on ground column `c`. It draws from the
/// same variant set and weights as generated meadow grass, with the sparse form in about a third of cells, so a
/// placed tuft matches the grass around it. Every choice is a hash of the seed and the cell, so it does not depend on
/// load order and the same cell always draws the same tuft.
pub fn placed_grass(seed: u64, x: i32, z: i32, c: &Column) -> Placed {
    let mut name = pick(PLACED_GRASS_MIX, hash(seed ^ S_GRASS_PICK, x, z));
    if rand(seed ^ S_GRASS_SPARSE, x, z) < PLACED_SPARSE {
        name = sparse(name);
    }
    let name = crate::grass_models::variant(name, seed, x, z);
    let tinted = is_tinted(name);
    let step = if tinted {
        STEPS[(hash(seed ^ S_GRASS_STEP, x, z) % STEPS.len() as u32) as usize]
    } else {
        1
    };
    let tint = tinted.then(|| plant_tint(c));
    Placed { name, tint, step }
}

/// The offset and turn of a plant at cell (`x`, `z`): moved a little off its corner and turned by a random angle,
/// both hashes of the seed and the cell. Generated plants and placed plants use this same rule, so a placed tuft
/// sits like the grass around it. The turn is about the cell's middle (see `terrane_core::fine::Place`).
pub fn jitter(seed: u64, x: i32, z: i32) -> Place {
    let off = |salt: u64| (rand(seed ^ salt, x, z) * 2.0 - 1.0) * JITTER;
    Place {
        dx: off(S_JITTER_X),
        dz: off(S_JITTER_Z),
        turn: rand(seed ^ S_TURN, x, z) * std::f32::consts::TAU,
        scale: 1.0,
        dy: 0.0,
    }
}

/// Finds a sprite's library id from its name and tint.
pub struct SpriteIndex {
    ids: HashMap<(&'static str, Option<[u8; 3]>, u8), u32>,
}

impl SpriteIndex {
    pub fn new() -> Self {
        let ids = crate::sprites::world_entries()
            .iter()
            .enumerate()
            .map(|(i, e)| ((e.name, e.tint, e.step), i as u32))
            .collect();
        Self { ids }
    }
    pub fn get(&self, name: &'static str, tint: Option<[u8; 3]>, step: u8) -> Option<u32> {
        self.ids.get(&(name, tint, step)).copied()
    }
}

impl Default for SpriteIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// The props of the chunk column (`cx`, `cz`) whose origin cell lies in `y0..y1`. `cols` is that chunk column's
/// `CS * CS` ground columns (`Generator::columns` at level 0). The caller still checks the blocks, so a plant
/// whose cell was built on or whose ground was dug away is dropped.
#[allow(clippy::too_many_arguments)]
pub fn chunk_props(
    seed: u64,
    plan: &WorldPlan,
    cx: i32,
    cz: i32,
    cols: &[Column],
    y0: i32,
    y1: i32,
    index: &SpriteIndex,
) -> Vec<Prop> {
    let mut out = Vec::new();
    for k in 0..CS {
        for i in 0..CS {
            let c = &cols[i + k * CS];
            let y = c.height + 1;
            if y < y0 || y >= y1 {
                continue;
            }
            let (x, z) = (cx * CS as i32 + i as i32, cz * CS as i32 + k as i32);
            if let Some(p) = place(seed, plan, x, z, c) {
                if let Some(id) = index.get(p.name, p.tint, p.step) {
                    out.push(Prop {
                        place: jitter(seed, x, z),
                        ..Prop::at(x, y, z, id)
                    });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::block::Block;

    /// Every land biome is in `BIOMES`, or its plants get no sprite (MapleSpruce, Cherry and OldGrowth were missing
    /// until 17 Dec 2026). The match has no wildcard, so a new `Biome` fails to compile here until it is sorted.
    #[test]
    fn every_land_biome_has_its_plants_drawn() {
        let all = [
            Biome::Ocean,
            Biome::Beach,
            Biome::Meadow,
            Biome::Forest,
            Biome::PineForest,
            Biome::Autumn,
            Biome::Desert,
            Biome::Snow,
            Biome::Highland,
            Biome::Marsh,
            Biome::Steppe,
            Biome::MapleSpruce,
            Biome::Cherry,
            Biome::OldGrowth,
        ];
        for b in all {
            let land = match b {
                Biome::Ocean => false,
                Biome::Beach
                | Biome::Meadow
                | Biome::Forest
                | Biome::PineForest
                | Biome::Autumn
                | Biome::Desert
                | Biome::Snow
                | Biome::Highland
                | Biome::Marsh
                | Biome::Steppe
                | Biome::MapleSpruce
                | Biome::Cherry
                | Biome::OldGrowth => true,
            };
            assert_eq!(BIOMES.contains(&b), land, "{b:?}");
        }
    }

    fn column(biome: Biome) -> Column {
        Column {
            height: SEA + 10,
            water: SEA,
            fall: 0,
            low: SEA + 10,
            top: grass_for(biome),
            biome,
            tree_density: 0.0,
            grass: ground_tint(biome),
            cover: 0,
            rock: 0,
            deep: 0,
        }
    }

    fn counts(biome: Biome) -> HashMap<&'static str, u32> {
        let plan = WorldPlan::new(7);
        let c = column(biome);
        let mut m = HashMap::new();
        // A patch of ground far from every landmark.
        for z in 4000..4200 {
            for x in 4000..4200 {
                if let Some(p) = place(7, &plan, x, z, &c) {
                    *m.entry(crate::grass_models::family_of(p.name)).or_insert(0) += 1;
                }
            }
        }
        m
    }

    /// Like `counts`, by model (`grass_tall_3`) rather than by plant.
    fn model_counts(biome: Biome) -> HashMap<&'static str, u32> {
        let plan = WorldPlan::new(7);
        let c = column(biome);
        let mut m = HashMap::new();
        for z in 4000..4200 {
            for x in 4000..4200 {
                if let Some(p) = place(7, &plan, x, z, &c) {
                    *m.entry(p.name).or_insert(0) += 1;
                }
            }
        }
        m
    }

    #[test]
    fn double_tall_plants_grow_where_the_rules_allow_and_are_tinted() {
        for name in crate::sprites::DOUBLE_TALL {
            // The maple fern keeps its own warm colour all year, so it is the one that is not tinted.
            assert!(
                TINTED.contains(&name) || name.contains("maple"),
                "{name} is not tinted"
            );
        }
        // Pine forest has the most ferns and the highest tall share: both double-tall forms turn up there.
        let m = counts(Biome::PineForest);
        assert!(m.get("fern_double").copied().unwrap_or(0) > 0, "{m:?}");
        assert!(m.get("grass_double").copied().unwrap_or(0) > 0, "{m:?}");
        let m = counts(Biome::MapleSpruce);
        assert!(
            m.get("fern_maple").copied().unwrap_or(0)
                + m.get("fern_maple_double").copied().unwrap_or(0)
                > 0,
            "{m:?}"
        );
        // The spruce woods have a forest floor: moss, fallen logs, stumps and mossy boulders all turn up.
        for b in [Biome::PineForest, Biome::MapleSpruce] {
            let m = counts(b);
            for name in ["moss_mat", "log_fallen", "stump", "mossy_boulder"] {
                assert!(m.get(name).copied().unwrap_or(0) > 0, "{b:?} {name} {m:?}");
            }
        }
        // Nowhere that is meant to stay low or bare grows them.
        for b in [Biome::Desert, Biome::Snow, Biome::Beach] {
            let m = counts(b);
            assert!(!m.keys().any(|k| k.ends_with("_double")), "{b:?} {m:?}");
        }
    }

    #[test]
    fn every_biome_with_ground_has_grass_and_tall_grass() {
        for b in BIOMES {
            let m = counts(b);
            let tall = m.get("grass_tall").copied().unwrap_or(0)
                + m.get("grass_dry").copied().unwrap_or(0);
            let low = m.get("grass_short").copied().unwrap_or(0)
                + m.get("grass_dry").copied().unwrap_or(0);
            assert!(tall > 0 && low > 0, "{b:?} has no grass: {m:?}");
        }
    }

    #[test]
    fn desert_snow_and_beach_are_mostly_bare_and_meadow_is_not() {
        let total = |b| counts(b).values().sum::<u32>() as f32 / 40_000.0;
        for b in [Biome::Desert, Biome::Snow] {
            assert!(total(b) < 0.06, "{b:?} covered {}", total(b));
        }
        // Sand beaches grow dry grass in dune patches (17 Dec 2026): thicker than the desert, still mostly sand.
        assert!(
            total(Biome::Beach) < 0.15,
            "Beach covered {}",
            total(Biome::Beach)
        );
        // Nathan wants lots of grass at Minecraft-like density (5 Dec and 10 Dec 2026), so the meadow cap is 0.65 (measured 0.61).
        // The old 0.55 cap predates the clump fill floor of 0.60 below; the spec's 22 to 28 percent target was dropped.
        assert!(
            total(Biome::Meadow) > 0.30 && total(Biome::Meadow) < 0.65,
            "meadow covered {}",
            total(Biome::Meadow)
        );
    }

    #[test]
    fn flowers_only_where_a_biome_allows_them() {
        let flowers = [
            "daisy_white",
            "daisy_pink",
            "aster",
            "poppy_red",
            "poppy_orange",
            "heather",
            "marigold",
            "sunflower",
            "cornflower",
            "lavender",
            "buttercup",
            "foxglove",
            "clover",
            "yarrow",
            "bluebell",
        ];
        let n = |b| {
            counts(b)
                .iter()
                .filter(|(k, _)| flowers.contains(k))
                .map(|(_, v)| *v)
                .sum::<u32>()
        };
        assert!(n(Biome::Meadow) > 0);
        for b in [Biome::Desert, Biome::PineForest, Biome::Snow, Biome::Beach] {
            assert_eq!(n(b), 0, "{b:?}");
        }
    }

    #[test]
    fn nothing_grows_on_water_paths_or_inside_a_landmark() {
        let plan = WorldPlan::new_at_origin(7);
        // Ground under the sea stays bare. Ground exactly at the sea's level with no standing water is dry (10 Dec 2026).
        let mut c = column(Biome::Meadow);
        c.height = SEA - 1;
        assert!((0..2000).all(|x| place(7, &plan, x + 4000, 4000, &c).is_none()));
        let mut c = column(Biome::Meadow);
        c.top = Block::Stone;
        assert!((0..2000).all(|x| place(7, &plan, x + 4000, 4000, &c).is_none()));
        let c = column(Biome::Meadow);
        assert!(
            (-5..5).all(|x| place(7, &plan, x, 0, &c).is_none()),
            "the spawn plaza is clear"
        );
    }

    #[test]
    fn placement_is_the_same_whatever_the_order() {
        let plan = WorldPlan::new(3);
        let c = column(Biome::Forest);
        let cells: Vec<(i32, i32)> = (0..50)
            .flat_map(|z| (0..50).map(move |x| (x + 900, z + 900)))
            .collect();
        let fwd: Vec<_> = cells
            .iter()
            .map(|&(x, z)| place(3, &plan, x, z, &c))
            .collect();
        let mut back: Vec<_> = cells
            .iter()
            .rev()
            .map(|&(x, z)| place(3, &plan, x, z, &c))
            .collect();
        back.reverse();
        assert_eq!(fwd, back);
    }

    #[test]
    fn every_placed_sprite_is_in_the_library() {
        let idx = SpriteIndex::new();
        for b in BIOMES {
            for (name, _) in model_counts(b) {
                let tint = is_tinted(name).then(|| ground_tint(b));
                assert!(
                    idx.get(name, tint, 0).is_some() || idx.get(name, tint, 1).is_some(),
                    "{b:?} {name}"
                );
            }
        }
    }

    #[test]
    fn placed_grass_draws_the_generated_variant_set() {
        let c = column(Biome::Meadow);
        let mut seen = std::collections::HashSet::new();
        let mut models = std::collections::HashSet::new();
        for x in 0..200 {
            for z in 0..20 {
                let p = placed_grass(7, x, z, &c);
                assert!(
                    matches!(
                        crate::grass_models::family_of(p.name),
                        "grass_tall" | "grass_short" | "grass_tall_sparse" | "grass_short_sparse"
                    ),
                    "{} is not a grass variant",
                    p.name
                );
                models.insert(p.name);
                assert_eq!(
                    p,
                    placed_grass(7, x, z, &c),
                    "the same cell draws the same tuft"
                );
                seen.insert(crate::grass_models::family_of(p.name));
            }
        }
        assert_eq!(seen.len(), 4, "all four grass forms appear: {seen:?}");
        // Each form in its model variants: 4 + 4 + 2 + 2.
        assert_eq!(models.len(), 12, "{models:?}");
    }

    #[test]
    fn jitter_is_small_turned_and_repeats_per_cell() {
        let mut turns = std::collections::HashSet::new();
        for x in 0..50 {
            for z in 0..50 {
                let j = jitter(7, x, z);
                assert!(j.dx.abs() <= JITTER && j.dz.abs() <= JITTER);
                assert!((0.0..std::f32::consts::TAU).contains(&j.turn));
                assert_eq!(j.scale, 1.0);
                assert_eq!(j, jitter(7, x, z));
                turns.insert((j.turn * 1000.0) as i32);
            }
        }
        assert!(
            turns.len() > 1000,
            "turns vary across cells: {}",
            turns.len()
        );
    }

    /// Generated grass on snow is the same white as a placed tuft: the same sprite family, the same tint from
    /// `ground_tint`, and no beige `grass_dry`. Checked on real columns from three seeds.
    #[test]
    fn snow_grass_is_white_generated_and_placed_alike() {
        let c = column(Biome::Snow);
        let white = ground_tint(Biome::Snow);
        let mut generated = 0;
        for seed in [7u64, 2026, 99] {
            let plan = WorldPlan::new(seed);
            for x in 0..120 {
                for z in 0..120 {
                    if let Some(p) = place(seed, &plan, x, z, &c) {
                        generated += 1;
                        assert_ne!(p.name, "grass_dry", "beige grass on snow at {x},{z}");
                        assert_eq!(p.tint, Some(white), "generated snow grass is not white");
                        let placed = placed_grass(seed, x, z, &c);
                        assert_eq!(placed.tint, Some(white), "placed snow grass is not white");
                    }
                }
            }
        }
        assert!(generated > 0, "snow grows some grass to check");
    }

    /// Beach tufts on sand keep the sand colour (the look of the beige tufts before), and tufts on green grass on
    /// the beach are the meadow green, generated and placed alike.
    #[test]
    fn beach_sand_tufts_are_sand_and_grass_tufts_are_green() {
        let green = COLORS[grass_for(Biome::Meadow) as usize];
        let sand_col = column(Biome::Beach);
        let mut grass_col = column(Biome::Beach);
        grass_col.top = Block::Grass;
        grass_col.grass = green;
        let mut sand_hits = 0;
        let mut grass_hits = 0;
        for seed in [7u64, 2026, 99] {
            let plan = WorldPlan::new(seed);
            for x in 0..200 {
                for z in 0..200 {
                    if let Some(p) = place(seed, &plan, x, z, &sand_col) {
                        sand_hits += 1;
                        if p.tint.is_some() {
                            assert_eq!(
                                p.tint,
                                Some(ground_tint(Biome::Beach)),
                                "sand tuft at {x},{z} is not sand"
                            );
                        }
                        assert_ne!(
                            p.name, "grass_tall",
                            "sand tufts keep the beige grass_dry look"
                        );
                    }
                    if let Some(p) = place(seed, &plan, x, z, &grass_col) {
                        grass_hits += 1;
                        if p.tint.is_some() {
                            assert_eq!(
                                p.tint,
                                Some(green),
                                "beach grass-top tuft at {x},{z} is not green"
                            );
                        }
                        let placed = placed_grass(seed, x, z, &grass_col);
                        if placed.tint.is_some() {
                            assert_eq!(
                                placed.tint,
                                Some(green),
                                "placed tuft on beach grass is not green"
                            );
                        }
                    }
                }
            }
        }
        assert!(sand_hits > 0, "the beach sand grows tufts to check");
        assert!(grass_hits > 0, "the beach grass top grows tufts to check");
    }
}

#[cfg(test)]
mod cover_report {
    use super::*;
    #[test]
    #[ignore]
    fn report() {
        let plan = WorldPlan::new(7);
        for b in BIOMES {
            let c = Column {
                height: SEA + 10,
                water: SEA,
                fall: 0,
                low: SEA + 10,
                top: grass_for(b),
                biome: b,
                tree_density: 0.0,
                grass: ground_tint(b),
                cover: 0,
                rock: 0,
                deep: 0,
            };
            let n = (4000..4300)
                .flat_map(|z| (4000..4300).map(move |x| (x, z)))
                .filter(|&(x, z)| place(7, &plan, x, z, &c).is_some())
                .count();
            println!("{b:?} {:.1}%", n as f32 / 900.0);
        }
    }
}
