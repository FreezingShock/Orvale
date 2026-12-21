//! Grass, tall grass, ferns, dry grass and the red shrub as model variants: one plant, several models, one picked
//! per cell.
//!
//! The method comes from the way block-model resource packs vary grass (Nate's references, 17 Dec 2026): a
//! blockstate lists several models with weights, and each cell takes one by a hash of its position, so a field of the
//! same block never repeats. Each model is a cross through the middle plus four cards just inside the block edges that
//! lean outward, so neighbouring tufts flare into each other and the block grid disappears under the grass. The art is
//! grey-green with a coloured tip per variant (straw, rose, lilac, mint); the biome tint colours the blade and the tip
//! keeps part of its own hue.
//!
//! Here that becomes fine voxels: a "card" is a row of blade columns, its foot solid and its blades of uneven height,
//! leaning out one cell and then two as they climb. Blade colour bands go by absolute height, so neighbouring blades
//! in a card share bands and the greedy mesher merges them into wide faces; that keeps a full tuft cheaper than the old
//! scattered clumps. No image textures: every voxel is computed here.
//!
//! The variant table (`FAMILIES`) is the blockstate: the placement rules choose a family name (`grass_tall`), and
//! `variant` turns it into one of its models (`grass_tall_3`) by the seed and the cell, so it is load-order free.
use crate::sprites::{
    hash, mix, Canvas, Rgb, BARK, BRACKEN, BRACKEN_D, BRACKEN_L, CREAM, CRIMSON, DRY, DRY_D, DRY_L,
    GOLD, LEAF, LEAF_D, LEAF_L, RED, STONE_L, TERRA, WOOD_D,
};
use terrane_core::fine::Voxel;

/// The tip colours of the green grass variants: straw gold, sunset rose, dusk lilac and fresh mint. Each is a colour
/// no other template uses, so `sprites::tinted` can find a tip and keep part of its hue under the biome tint.
pub const TIP_GOLD: Rgb = [0xE9, 0xC9, 0x6B];
pub const TIP_ROSE: Rgb = [0xE3, 0x9B, 0x9D];
pub const TIP_LILAC: Rgb = [0xB5, 0xA7, 0xE1];
pub const TIP_MINT: Rgb = [0xB9, 0xE1, 0x9B];
/// Every tip colour, for the tint pass.
pub const TIPS: [Rgb; 4] = [TIP_GOLD, TIP_ROSE, TIP_LILAC, TIP_MINT];
/// How much of its own hue a tip keeps once the plant is tinted to its biome (0 none, 1 all).
pub const TIP_KEEP: f32 = 0.45;

/// One plant and its models, with weights: the blockstate of the plant.
pub struct Family {
    pub name: &'static str,
    pub variants: &'static [(&'static str, u32)],
}

/// Every plant drawn in variants. The first model of each family carries the family's own name, so a rule, a block or
/// a test that names the family still finds a model.
pub const FAMILIES: &[Family] = &[
    Family {
        name: "grass_tall",
        variants: &[
            ("grass_tall", 3),
            ("grass_tall_2", 2),
            ("grass_tall_3", 2),
            ("grass_tall_4", 3),
        ],
    },
    Family {
        name: "grass_short",
        variants: &[
            ("grass_short", 3),
            ("grass_short_2", 2),
            ("grass_short_3", 2),
            ("grass_short_4", 3),
        ],
    },
    Family {
        name: "grass_tall_sparse",
        variants: &[("grass_tall_sparse", 1), ("grass_tall_sparse_2", 1)],
    },
    Family {
        name: "grass_short_sparse",
        variants: &[("grass_short_sparse", 1), ("grass_short_sparse_2", 1)],
    },
    Family {
        name: "grass_double",
        variants: &[
            ("grass_double", 3),
            ("grass_double_2", 2),
            ("grass_double_3", 2),
            ("grass_double_4", 3),
        ],
    },
    Family {
        name: "fern",
        variants: &[("fern", 3), ("fern_2", 2), ("fern_3", 2), ("fern_4", 3)],
    },
    Family {
        name: "fern_double",
        variants: &[
            ("fern_double", 3),
            ("fern_double_2", 2),
            ("fern_double_3", 2),
            ("fern_double_4", 3),
        ],
    },
    Family {
        name: "fern_maple",
        variants: &[
            ("fern_maple", 1),
            ("fern_maple_2", 1),
            ("fern_maple_3", 1),
            ("fern_maple_4", 1),
        ],
    },
    Family {
        name: "fern_maple_double",
        variants: &[
            ("fern_maple_double", 1),
            ("fern_maple_double_2", 1),
            ("fern_maple_double_3", 1),
            ("fern_maple_double_4", 1),
        ],
    },
    Family {
        name: "bracken",
        variants: &[
            ("bracken", 1),
            ("bracken_2", 1),
            ("bracken_3", 1),
            ("bracken_4", 1),
        ],
    },
    Family {
        name: "grass_dry",
        variants: &[
            ("grass_dry", 3),
            ("grass_dry_2", 3),
            ("grass_dry_3", 2),
            ("grass_dry_4", 2),
        ],
    },
    Family {
        name: "red_shrub",
        variants: &[
            ("red_shrub", 3),
            ("red_shrub_2", 3),
            ("red_shrub_3", 2),
            ("red_shrub_4", 2),
        ],
    },
];

/// The families whose models stand two blocks high in one piece (`sprites::TALL_SIDE`).
pub const DOUBLE_FAMILIES: [&str; 3] = ["grass_double", "fern_double", "fern_maple_double"];

/// The family a model belongs to (`grass_tall_3` is `grass_tall`). A name that is no model of a family is its own
/// family, so every other sprite passes through unchanged.
pub fn family_of(model: &str) -> &str {
    for f in FAMILIES.iter().chain(crate::flower_models::FAMILIES) {
        if f.variants.iter().any(|v| v.0 == model) {
            return f.name;
        }
    }
    model
}

/// The models of a family with their weights, or `None` when the name is not a family.
pub fn variants_of(family: &str) -> Option<&'static [(&'static str, u32)]> {
    FAMILIES
        .iter()
        .chain(crate::flower_models::FAMILIES)
        .find(|f| f.name == family)
        .map(|f| f.variants)
}

/// Whether a model (or family) stands two blocks high.
pub fn is_double(model: &str) -> bool {
    DOUBLE_FAMILIES.contains(&family_of(model))
}

/// The model a family shows in cell (`x`, `z`): a weighted pick by a hash of the seed and the cell, as a blockstate
/// with weights picks by position. A name that is not a family is returned as it is.
pub fn variant(family: &'static str, seed: u64, x: i32, z: i32) -> &'static str {
    let Some(vars) = variants_of(family) else {
        return family;
    };
    let total: u32 = vars.iter().map(|v| v.1).sum();
    let r = terrane_core::noise::hash(seed ^ 0x0F1A_7017, x, z);
    let mut t = r % total.max(1);
    for &(name, w) in vars {
        if t < w {
            return name;
        }
        t -= w;
    }
    vars[0].0
}

/// One card of blades: a row of blade columns along x (`along_x`) or z at `at`, from `from` to `to` inclusive.
/// `out` is the way its blades lean as they climb (-1, 0 or 1 across the row); `fan` spreads the blades of a middle
/// card away from the card's own middle instead.
struct Card {
    along_x: bool,
    at: i32,
    from: i32,
    to: i32,
    out: i32,
    fan: bool,
}

/// How a tuft is drawn: its height range, how much of each card is blades (the rest is only the foot), how solid the
/// foot is, where the blades start to lean and how far, the three blade colours and the tip colour, and how often a
/// blade wears the tip.
#[derive(Clone, Copy)]
struct Tuft {
    seed: u32,
    /// Height of the box the tuft is drawn in (10, or 20 for the double-tall grass).
    grid: i32,
    lo: i32,
    hi: i32,
    /// Chance (0 to 100) that a column of a card has a blade.
    blades: u32,
    /// Height of the solid foot along each card.
    foot: i32,
    /// Share of a blade's height after which it leans one cell out; the second step comes at `lean + 0.3`.
    lean: f32,
    /// How many cells the edge cards lean out at most (1 or 2).
    reach: i32,
    cols: [Rgb; 3],
    tip: Rgb,
    /// Chance (0 to 100) that a blade's top cell wears the tip colour.
    tips: u32,
    /// Which cards to draw: all four edges and the middle cross, or a thinner set.
    cards: Cards,
}

#[derive(Clone, Copy, PartialEq)]
enum Cards {
    /// The four edge cards and the middle cross: the full bushy tuft.
    Full,
    /// Two edge cards and one middle card: the thin tuft for patch edges.
    Sparse,
    /// The middle cross alone with short edges: the small short-grass tuft at patch edges.
    Few,
}

fn cards(kind: Cards) -> Vec<Card> {
    let edge = |along_x, at, out| Card {
        along_x,
        at,
        from: 2,
        to: 7,
        out,
        fan: false,
    };
    let mid = |along_x, at| Card {
        along_x,
        at,
        from: 3,
        to: 6,
        out: 0,
        fan: true,
    };
    match kind {
        Cards::Full => vec![
            edge(true, 2, -1),
            edge(true, 7, 1),
            edge(false, 2, -1),
            edge(false, 7, 1),
            mid(true, 4),
            mid(false, 5),
        ],
        Cards::Sparse => vec![edge(true, 2, -1), edge(false, 7, 1), mid(true, 5)],
        Cards::Few => vec![mid(true, 4), mid(false, 5)],
    }
}

/// Draws a tuft: every card's foot, then its blades leaning out as they climb, coloured in bands by height.
fn tuft(t: Tuft) -> Vec<Voxel> {
    let mut c = Canvas::with_grid(t.grid);
    let top = t.hi.max(1);
    let band = |y: i32| -> Rgb {
        let f = y as f32 / top as f32;
        if f < 0.3 {
            t.cols[0]
        } else if f < 0.66 {
            t.cols[1]
        } else {
            t.cols[2]
        }
    };
    for (ci, card) in cards(t.cards).iter().enumerate() {
        let mid = (card.from + card.to) as f32 / 2.0;
        for u in card.from..=card.to {
            let r = hash(t.seed * 131 + ci as u32 * 17, u as u32 * 29 + 7);
            // Every other column of a card is a gap more often than not (the alpha gaps between the blades of the
            // reference art), so a card reads as separate blades, not a wall. The parity shifts card to card.
            let rate = if (u + ci as i32) % 2 == 0 {
                t.blades
            } else {
                t.blades / 3
            };
            let blade = r % 100 < rate;
            // The middle cards stand taller, so the tuft is a dome, highest in the middle.
            let boost = if card.out == 0 { (t.hi - t.lo) / 3 } else { 0 };
            // A column with no blade keeps a stub of the foot every other time, so the foot is a ragged fringe with
            // gaps, never a solid wall.
            let h = if blade {
                (t.lo + ((r >> 8) % (t.hi - t.lo + 1) as u32) as i32 + boost).min(t.hi)
            } else if (r >> 20).is_multiple_of(2) {
                t.foot.min(t.hi)
            } else {
                0
            };
            // Only the taller blades wear the tip, as the coloured top rows of the reference art do.
            let tipped = blade && h >= t.hi - (t.hi - t.lo) / 2 && (r >> 16) % 100 < t.tips;
            for y in 0..h {
                let f = y as f32 / h as f32;
                let step = if f >= t.lean + 0.3 {
                    t.reach
                } else if f >= t.lean {
                    1
                } else {
                    0
                };
                let (mut x, mut z) = if card.along_x {
                    (u, card.at + card.out * step)
                } else {
                    (card.at + card.out * step, u)
                };
                if card.fan && step > 0 {
                    let side = if (u as f32) < mid { -1 } else { 1 };
                    if card.along_x {
                        x += side * step.min(1);
                    } else {
                        z += side * step.min(1);
                    }
                }
                let col = if tipped && y == h - 1 { t.tip } else { band(y) };
                c.set(x.clamp(0, 9), y, z.clamp(0, 9), col);
            }
        }
    }
    c.flat()
}

/// The four green grass tips, in variant order (`_1` gold, `_2` rose, `_3` lilac, `_4` mint).
const GREEN_TIPS: [Rgb; 4] = [TIP_GOLD, TIP_ROSE, TIP_LILAC, TIP_MINT];

/// The tall grass, variant `v` (0 to 3): full tufts five to nine cells high.
fn grass_tall(v: u32) -> Vec<Voxel> {
    tuft(Tuft {
        seed: 11 + v * 7,
        grid: 10,
        lo: 5,
        hi: 9,
        blades: 62 + v * 4,
        foot: 2,
        lean: 0.45,
        reach: 2,
        cols: [LEAF_D, LEAF, LEAF_L],
        tip: GREEN_TIPS[v as usize],
        tips: 35,
        cards: Cards::Full,
    })
}

/// The short grass: the same tuft two to five cells high, leaning out one cell.
fn grass_short(v: u32) -> Vec<Voxel> {
    tuft(Tuft {
        seed: 41 + v * 5,
        grid: 10,
        lo: 2,
        hi: 5,
        blades: 58 + v * 5,
        foot: 1,
        lean: 0.5,
        reach: 1,
        cols: [LEAF_D, LEAF, LEAF_L],
        tip: GREEN_TIPS[v as usize],
        tips: 30,
        cards: Cards::Full,
    })
}

/// The thin tall grass at patch edges: three cards, more gaps.
fn grass_tall_sparse(v: u32) -> Vec<Voxel> {
    tuft(Tuft {
        seed: 71 + v * 3,
        grid: 10,
        lo: 5,
        hi: 9,
        blades: 50,
        foot: 1,
        lean: 0.45,
        reach: 2,
        cols: [LEAF_D, LEAF, LEAF_L],
        tip: GREEN_TIPS[(v * 3) as usize % 4],
        tips: 50,
        cards: Cards::Sparse,
    })
}

/// The thin short grass at patch edges: the middle cross alone.
fn grass_short_sparse(v: u32) -> Vec<Voxel> {
    tuft(Tuft {
        seed: 91 + v * 3,
        grid: 10,
        lo: 2,
        hi: 4,
        blades: 55,
        foot: 0,
        lean: 0.5,
        reach: 1,
        cols: [LEAF_D, LEAF, LEAF_L],
        tip: GREEN_TIPS[(v * 3 + 1) as usize % 4],
        tips: 40,
        cards: Cards::Few,
    })
}

/// The double-tall grass: the tall tuft drawn up two blocks as one piece (no seam between halves), blades twelve to
/// nineteen cells high, the foot and lower blades dense like the reference's lower half, the tips flaring out.
fn grass_double(v: u32) -> Vec<Voxel> {
    tuft(Tuft {
        seed: 121 + v * 9,
        grid: crate::sprites::TALL_SIDE as i32,
        lo: 12,
        hi: 19,
        blades: 70 + v * 3,
        foot: 3,
        lean: 0.5,
        reach: 2,
        cols: [LEAF_D, LEAF, LEAF_L],
        tip: GREEN_TIPS[v as usize],
        tips: 40,
        cards: Cards::Full,
    })
}

/// The dry grass of deserts and beaches: straw blades, gappier and more wind-bent than the green grass (they lean
/// from a third of their height), with a sun-coloured tip per variant: rust, bleached cream, gold and sage grey.
fn grass_dry(v: u32) -> Vec<Voxel> {
    let tips = [TERRA, CREAM, GOLD, STONE_L];
    tuft(Tuft {
        seed: 161 + v * 13,
        grid: 10,
        lo: 3 + (v % 2) as i32,
        hi: 8 + (v / 2) as i32,
        blades: 46 + v * 4,
        foot: 1,
        lean: 0.34,
        reach: 2,
        cols: [DRY_D, DRY, DRY_L],
        tip: tips[v as usize],
        tips: 45,
        cards: if v == 3 { Cards::Sparse } else { Cards::Full },
    })
}

/// The red shrub of dry ground: twiggy stems in a bark foot fanning out into red sprigs, in four reds (crimson,
/// scarlet, ember and wine). Untinted: it keeps its own colour on any ground.
fn red_shrub(v: u32) -> Vec<Voxel> {
    let reds: [[Rgb; 2]; 4] = [
        [CRIMSON, mix(CRIMSON, RED, 0.6)],
        [mix(RED, CRIMSON, 0.3), RED],
        [mix(RED, TERRA, 0.5), mix(TERRA, GOLD, 0.25)],
        [
            mix(CRIMSON, BARK, 0.35),
            mix(CRIMSON, crate::sprites::ROSE, 0.4),
        ],
    ];
    let [mid, light] = reds[v as usize];
    let mut voxels = tuft(Tuft {
        seed: 211 + v * 11,
        grid: 10,
        lo: 3,
        hi: 7,
        blades: 60,
        foot: 0,
        lean: 0.4,
        reach: 2,
        cols: [mix(WOOD_D, BARK, 0.5), mid, light],
        tip: light,
        tips: 0,
        cards: Cards::Full,
    });
    // Sprigs: a red leaf beside the upper cells of some stems, so the shrub reads as leafy twigs, not blades.
    let have: std::collections::HashSet<(u8, u8, u8)> =
        voxels.iter().map(|w| (w.x, w.y, w.z)).collect();
    let mut extra = Vec::new();
    for w in &voxels {
        if w.y >= 3 && hash(w.x as u32 * 13 + w.y as u32, w.z as u32 * 7 + v).is_multiple_of(3) {
            let side = if hash(w.x as u32, w.z as u32 + w.y as u32).is_multiple_of(2) {
                (1i32, 0i32)
            } else {
                (0, 1)
            };
            let (x, z) = (w.x as i32 + side.0, w.z as i32 + side.1);
            if (0..10).contains(&x) && (0..10).contains(&z) {
                let k = (x as u8, w.y, z as u8);
                if !have.contains(&k) {
                    extra.push(Voxel {
                        x: k.0,
                        y: k.1,
                        z: k.2,
                        rgb: light,
                    });
                }
            }
        }
    }
    extra.sort_by_key(|w| (w.x, w.y, w.z));
    extra.dedup_by_key(|w| (w.x, w.y, w.z));
    voxels.extend(extra);
    voxels
}

/// The fern's fronds per variant: (height, reach, fronds) for the outer low rank, the diagonal rank and the upright
/// middle rank, on a block-high grid. Variant 0 is the fern as it was; 1 spreads lower and wider, 2 stands upright,
/// 3 has a gap in its outer rank so it is lopsided.
const FERN_RANKS: [[(f32, f32, usize); 3]; 4] = [
    [(5.0, 4.5, 8), (7.0, 3.6, 4), (9.0, 2.0, 4)],
    [(4.0, 4.8, 8), (6.0, 4.0, 4), (8.0, 2.4, 4)],
    [(6.0, 4.0, 8), (8.0, 3.0, 4), (9.0, 1.6, 4)],
    [(5.0, 4.6, 6), (7.0, 3.4, 4), (9.0, 2.2, 4)],
];

/// The same ranks for the two-block fern, on its twenty-high grid.
const FERN_DOUBLE_RANKS: [[(f32, f32, usize); 3]; 4] = [
    [(11.0, 5.0, 8), (15.0, 4.0, 4), (19.0, 2.6, 4)],
    [(9.0, 5.0, 8), (13.0, 4.4, 4), (17.0, 3.0, 4)],
    [(12.0, 4.4, 8), (16.0, 3.4, 4), (19.0, 2.0, 4)],
    [(11.0, 5.0, 6), (15.0, 4.0, 4), (19.0, 2.8, 4)],
];

/// A fern variant in the given colours: `double` for the two-block fern. Green ferns wear the variant's tip; the maple
/// fern and bracken keep their own colour to the tip.
fn fern(v: u32, cols: [Rgb; 3], tip: Option<Rgb>, double: bool) -> Vec<Voxel> {
    let (canvas, ranks, top) = if double {
        (
            Canvas::with_grid(crate::sprites::TALL_SIDE as i32),
            FERN_DOUBLE_RANKS[v as usize],
            19,
        )
    } else {
        (Canvas::new(), FERN_RANKS[v as usize], 9)
    };
    crate::sprites::fern_fronds_tip(canvas, cols, &ranks, top, tip)
}

/// Every variant model, as `(name, voxels)`, in `FAMILIES` order. The names are the ones in `FAMILIES`.
pub fn models() -> Vec<(&'static str, Vec<Voxel>)> {
    let green = [LEAF_D, LEAF, LEAF_L];
    let maple = crate::sprites::maple_cols();
    let bracken = [BRACKEN_D, BRACKEN, BRACKEN_L];
    let mut out = Vec::new();
    for f in FAMILIES {
        for (v, &(name, _)) in f.variants.iter().enumerate() {
            let v = v as u32;
            let tip = Some(GREEN_TIPS[v as usize % 4]);
            let voxels = match f.name {
                "grass_tall" => grass_tall(v),
                "grass_short" => grass_short(v),
                "grass_tall_sparse" => grass_tall_sparse(v),
                "grass_short_sparse" => grass_short_sparse(v),
                "grass_double" => grass_double(v),
                "fern" => fern(v, green, tip, false),
                "fern_double" => fern(v, green, tip, true),
                "fern_maple" => fern(v, maple, None, false),
                "fern_maple_double" => fern(v, maple, None, true),
                "bracken" => fern(v, bracken, None, false),
                "grass_dry" => grass_dry(v),
                "red_shrub" => red_shrub(v),
                other => unreachable!("no model for family {other}"),
            };
            out.push((name, voxels));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_has_its_own_name_first_and_a_model_per_variant() {
        let models = models();
        for f in FAMILIES {
            assert_eq!(
                f.variants[0].0, f.name,
                "{} must lead with its own name",
                f.name
            );
            for &(name, w) in f.variants {
                assert!(w > 0, "{name} has no weight");
                assert_eq!(family_of(name), f.name);
                let m = models.iter().find(|m| m.0 == name).expect(name);
                assert!(!m.1.is_empty(), "{name} is empty");
            }
        }
        assert_eq!(family_of("daisy_white_3"), "daisy_white");
    }

    #[test]
    fn variants_are_all_used_and_differ() {
        let mut seen = std::collections::HashMap::new();
        for z in 0..64 {
            for x in 0..64 {
                *seen.entry(variant("grass_tall", 7, x, z)).or_insert(0u32) += 1;
            }
        }
        assert_eq!(seen.len(), 4, "{seen:?}");
        // Weights 3:2:2:3 over 4096 cells: each model within a few percent of its share.
        for (name, w) in variants_of("grass_tall").unwrap() {
            let share = seen[name] as f32 / 4096.0;
            assert!((share - *w as f32 / 10.0).abs() < 0.04, "{name} {share}");
        }
        let models = models();
        let a = &models.iter().find(|m| m.0 == "grass_tall").unwrap().1;
        let b = &models.iter().find(|m| m.0 == "grass_tall_2").unwrap().1;
        assert_ne!(a, b);
    }

    #[test]
    fn double_models_reach_into_the_upper_block_and_others_do_not() {
        for (name, v) in models() {
            let top = v.iter().map(|w| w.y).max().unwrap();
            if is_double(name) {
                assert!(top >= 14, "{name} tops out at {top}");
            } else {
                assert!(top < 10, "{name} pokes out of its block ({top})");
            }
        }
    }
}
