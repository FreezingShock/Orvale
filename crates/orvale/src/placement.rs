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
    fine::Prop,
    noise::{fbm, hash, rand, smoothstep},
    plan::WorldPlan,
    terrain::{grass_for, Biome, Column},
    CS, SEA,
};

// Salts for this module. Any value that no other salt uses; changing one re-rolls that choice for every seed.
const S_PATCH: u64 = 0x0F1A_7001;
const S_ROLL: u64 = 0x0F1A_7002;
const S_PICK: u64 = 0x0F1A_7003;
const S_FLOWER_FIELD: u64 = 0x0F1A_7004;
const S_FLOWER_ROLL: u64 = 0x0F1A_7005;

/// Sprites drawn in their biome's ground colour.
pub const TINTED: [&str; 3] = ["grass_tall", "grass_short", "fern"];

/// Every biome that can have ground plants, to build the tinted sprite set.
pub const BIOMES: [Biome; 10] = [
    Biome::Beach,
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

/// The colour a biome's tinted plants take: its ground block's colour.
pub fn ground_tint(biome: Biome) -> [u8; 3] {
    COLORS[grass_for(biome) as usize]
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
}

type Mix = &'static [(&'static str, u32)];

struct Rules {
    /// Chance per ground column inside a patch, 0 to 1. Each plant covers its whole block face.
    density: f32,
    /// How open the patches are: the noise value where plants start. Lower means more ground is planted.
    patch_lo: f32,
    mix: Mix,
    /// Chance of a flower, inside flower patches.
    flowers: f32,
    flower_mix: Mix,
}

fn rules(biome: Biome) -> Option<Rules> {
    Some(match biome {
        Biome::Meadow => Rules {
            density: 0.80,
            patch_lo: 0.36,
            mix: &[("grass_tall", 42), ("grass_short", 58)],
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
            ],
        },
        Biome::Forest => Rules {
            density: 0.65,
            patch_lo: 0.38,
            mix: &[
                ("fern", 25),
                ("grass_short", 28),
                ("grass_tall", 34),
                ("mushroom_red", 4),
                ("mushroom_brown", 9),
            ],
            flowers: 0.08,
            flower_mix: &[("aster", 60), ("daisy_white", 40)],
        },
        Biome::Autumn => Rules {
            density: 0.60,
            patch_lo: 0.38,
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
            flower_mix: &[("marigold", 50), ("aster", 30), ("heather", 20)],
        },
        Biome::PineForest => Rules {
            density: 0.50,
            patch_lo: 0.40,
            mix: &[
                ("fern", 38),
                ("grass_short", 28),
                ("grass_tall", 20),
                ("mushroom_red", 5),
                ("mushroom_brown", 9),
            ],
            flowers: 0.0,
            flower_mix: &[],
        },
        Biome::Highland => Rules {
            density: 0.32,
            patch_lo: 0.42,
            mix: &[
                ("grass_short", 38),
                ("grass_tall", 12),
                ("grass_dry", 25),
                ("pebbles", 25),
            ],
            flowers: 0.25,
            flower_mix: &[("heather", 80), ("aster", 20)],
        },
        Biome::Marsh => Rules {
            density: 0.80,
            patch_lo: 0.34,
            mix: &[
                ("reeds", 30),
                ("grass_tall", 46),
                ("grass_short", 14),
                ("fern", 10),
            ],
            flowers: 0.0,
            flower_mix: &[],
        },
        Biome::Steppe => Rules {
            density: 0.50,
            patch_lo: 0.40,
            mix: &[
                ("grass_dry", 38),
                ("wheat", 18),
                ("grass_short", 22),
                ("grass_tall", 22),
            ],
            flowers: 0.15,
            flower_mix: &[("poppy_red", 50), ("poppy_orange", 30), ("marigold", 20)],
        },
        // Mostly bare: a scatter of dry tufts so the ground is not dead.
        Biome::Desert => Rules {
            density: 0.07,
            patch_lo: 0.40,
            mix: &[("grass_dry", 100)],
            flowers: 0.0,
            flower_mix: &[],
        },
        Biome::Snow => Rules {
            density: 0.05,
            patch_lo: 0.40,
            mix: &[("grass_dry", 100)],
            flowers: 0.0,
            flower_mix: &[],
        },
        Biome::Beach => Rules {
            density: 0.07,
            patch_lo: 0.40,
            mix: &[("grass_dry", 100)],
            flowers: 0.0,
            flower_mix: &[],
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

/// What grows on the ground of one column, if anything. `x` and `z` are the column's world block coordinates.
/// Nothing grows on water, on trails, paving or stone, or inside a landmark.
pub fn place(seed: u64, plan: &WorldPlan, x: i32, z: i32, c: &Column) -> Option<Placed> {
    if c.height <= SEA + 1 || c.top != grass_for(c.biome) {
        return None;
    }
    let rules = rules(c.biome)?;
    // The cheapest test first: one hash decides most columns before any noise is read.
    let roll = rand(seed ^ S_ROLL, x, z);
    if roll >= rules.density {
        return None;
    }
    if plan
        .landmarks
        .iter()
        .any(|l| ((x - l.x).pow(2) + (z - l.z).pow(2)) as f32 <= (l.radius * 1.15).powi(2))
    {
        return None;
    }
    let (fx, fz) = (x as f32, z as f32);
    // Patches: the field is near 0.5 on average; plants thin out as it falls below `patch_lo`.
    let patch = smoothstep(
        rules.patch_lo,
        rules.patch_lo + 0.16,
        fbm(seed ^ S_PATCH, fx * 0.045, fz * 0.045, 2),
    );
    if roll >= rules.density * patch {
        return None;
    }
    let name = if rules.flowers > 0.0
        && rand(seed ^ S_FLOWER_ROLL, x, z)
            < rules.flowers
                * smoothstep(
                    0.55,
                    0.66,
                    fbm(seed ^ S_FLOWER_FIELD, fx * 0.09, fz * 0.09, 2),
                )
    {
        pick(rules.flower_mix, hash(seed ^ S_PICK, x, z))
    } else {
        pick(rules.mix, hash(seed ^ S_PICK, x, z))
    };
    let tint = TINTED.contains(&name).then(|| ground_tint(c.biome));
    Some(Placed { name, tint })
}

/// Finds a sprite's library id from its name and tint.
pub struct SpriteIndex {
    ids: HashMap<(&'static str, Option<[u8; 3]>), u32>,
}

impl SpriteIndex {
    pub fn new() -> Self {
        let ids = crate::sprites::world_entries()
            .iter()
            .enumerate()
            .map(|(i, e)| ((e.name, e.tint), i as u32))
            .collect();
        Self { ids }
    }
    pub fn get(&self, name: &'static str, tint: Option<[u8; 3]>) -> Option<u32> {
        self.ids.get(&(name, tint)).copied()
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
                if let Some(id) = index.get(p.name, p.tint) {
                    out.push(Prop { x, y, z, prop: id });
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

    fn column(biome: Biome) -> Column {
        Column {
            height: SEA + 10,
            low: SEA + 10,
            top: grass_for(biome),
            biome,
            tree_density: 0.0,
            grass: ground_tint(biome),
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
                    *m.entry(p.name).or_insert(0) += 1;
                }
            }
        }
        m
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
        for b in [Biome::Desert, Biome::Snow, Biome::Beach] {
            assert!(total(b) < 0.08, "{b:?} covered {}", total(b));
        }
        assert!(
            total(Biome::Meadow) > 0.3,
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
        ];
        let n = |b| {
            counts(b)
                .iter()
                .filter(|(k, _)| flowers.contains(k))
                .map(|(_, v)| *v)
                .sum::<u32>()
        };
        assert!(n(Biome::Meadow) > 0);
        for b in [Biome::Desert, Biome::PineForest, Biome::Marsh, Biome::Snow] {
            assert_eq!(n(b), 0, "{b:?}");
        }
    }

    #[test]
    fn nothing_grows_on_water_paths_or_inside_a_landmark() {
        let plan = WorldPlan::new(7);
        let mut c = column(Biome::Meadow);
        c.height = SEA;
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
            for (name, _) in counts(b) {
                let tint = TINTED.contains(&name).then(|| ground_tint(b));
                assert!(idx.get(name, tint).is_some(), "{b:?} {name}");
            }
        }
    }
}
