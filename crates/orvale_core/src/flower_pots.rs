//! Flower pots (21 Dec 2026): a clay pot that holds any flower, fern, shrub, mushroom, cactus or sapling.
//!
//! Decisions (Nate, 21 Dec: "pots to put any flowers, plants, or saplings into", from his Blockbench pot models in
//! `flowerpotmodels/`: a small, a medium, a big and a tall pot, a darker glazed one and the empty pot):
//! - One item, `flower_pot` (an empty pot, made from clay). Right-click a plant on it and the pot becomes that plant's
//!   `potted_*` block, in the pot that plant sits best in (`PLANTS`: the style is part of the plant), as in the pack he
//!   took the models from. Left-click a potted plant (hit or break) lifts the plant out and leaves the empty pot.
//! - Each pot shape is a small fine-voxel model on the 16 grid, drawn from his boxes (`voxels`): body, a darker neck band,
//!   a hollow rim ring and soil inside. Half voxels are not on the grid, so his half-pixel neck becomes the band.
//! - The plant is NOT part of the pot's model. It is the plant's own existing prop (a wild flower, a sapling's sprout,
//!   the cactus), put in the pot as a second prop of the same block (`plant_prop`, drawn by `ground::placed_more`),
//!   shrunk by a scale and lifted to the soil. So there is no new plant geometry or library mesh (the cost of a potted
//!   plant is the plant's own few voxels), and the plant keeps its own wind sway; the shader bends a shrunk prop in
//!   proportion to its size (`fine.wgsl`, `place_prop`). The pot stays still.
//! - A pot stands on a floor (`Attach::Floor`) and falls with it, like a candle. The pot collides with its own box and
//!   the aim box is the pot and the plant.
//! - Colours: sunset terracotta with blue-purple shade, never black; the dark glaze is plum.
use crate::models::Canvas;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::{Place, Prop, Voxel};

type Rgb = [u8; 3];

/// The empty pot, the item. Block ids start here.
pub const EMPTY: &str = "flower_pot";

/// Pot shapes: a small, a medium and a big pot, a tall vase pot, a dark glazed small pot.
pub const SMALL: u8 = 0;
pub const MEDIUM: u8 = 1;
pub const BIG: u8 = 2;
pub const TALL: u8 = 3;
pub const DARK: u8 = 4;

/// What one pot shape is, in sixteenths: its widest width, the height of the soil's surface (where the plant stands),
/// the height of the rim's top, the aim box's top (pot and plant) and the sprite.
struct Style {
    sprite: &'static str,
    width: i32,
    soil: i32,
    rim: i32,
    aim_top: f32,
}

const STYLES: [Style; 5] = [
    Style {
        sprite: "pot_small",
        width: 6,
        soil: 5,
        rim: 6,
        aim_top: 0.78,
    },
    Style {
        sprite: "pot_medium",
        width: 8,
        soil: 5,
        rim: 6,
        aim_top: 0.8,
    },
    Style {
        sprite: "pot_big",
        width: 10,
        soil: 5,
        rim: 6,
        aim_top: 0.95,
    },
    Style {
        sprite: "pot_tall",
        width: 6,
        soil: 7,
        rim: 8,
        aim_top: 1.0,
    },
    Style {
        sprite: "pot_dark",
        width: 6,
        soil: 5,
        rim: 6,
        aim_top: 0.7,
    },
];
/// The empty pot's sprite: the small pot with its soil out.
const EMPTY_SPRITE: &str = "pot_empty";

/// A plant a pot can hold: the potted block's name, the plant's block, the pot shape and how much the plant is shrunk
/// (1 is its normal size; wild plants are about a block tall).
pub struct Plant {
    pub potted: &'static str,
    pub plant: &'static str,
    pub style: u8,
    pub scale: f32,
}

const fn p(potted: &'static str, plant: &'static str, style: u8, scale: f32) -> Plant {
    Plant {
        potted,
        plant,
        style,
        scale,
    }
}

/// Every potted plant, in block id order (after the empty pot).
pub const PLANTS: [Plant; 34] = [
    p("potted_buttercup", "flower_yellow", SMALL, 0.62),
    p("potted_cornflower", "flower_blue", SMALL, 0.62),
    p("potted_poppy", "poppy", SMALL, 0.62),
    p("potted_rose", "rose", SMALL, 0.6),
    p("potted_white_daisy", "daisy_white", SMALL, 0.62),
    p("potted_pink_daisy", "daisy_pink", SMALL, 0.62),
    p("potted_aster", "aster", SMALL, 0.6),
    p("potted_orange_poppy", "poppy_orange", SMALL, 0.62),
    p("potted_marigold", "marigold", SMALL, 0.62),
    p("potted_clover", "clover", SMALL, 0.7),
    p("potted_yarrow", "yarrow", SMALL, 0.58),
    p("potted_bluebell", "bluebell", SMALL, 0.62),
    p("potted_mushroom", "mushroom", DARK, 0.55),
    p("potted_sunflower", "sunflower", TALL, 0.42),
    p("potted_lavender", "lavender", TALL, 0.56),
    p("potted_foxglove", "foxglove", TALL, 0.52),
    p("potted_heather", "heather", TALL, 0.6),
    p("potted_fern", "fern", MEDIUM, 0.62),
    p("potted_maple_fern", "maple_fern", MEDIUM, 0.62),
    p("potted_bracken", "bracken", MEDIUM, 0.58),
    p("potted_bush", "bush", MEDIUM, 0.62),
    p("potted_red_shrub", "red_shrub", MEDIUM, 0.66),
    p("potted_dry_grass", "dry_grass", MEDIUM, 0.66),
    p("potted_grass", "grass_tuft", MEDIUM, 0.8),
    p("potted_cactus", "cactus", MEDIUM, 0.45),
    p("potted_oak_sapling", "oak_sapling", BIG, 0.9),
    p("potted_birch_sapling", "birch_sapling", BIG, 0.9),
    p("potted_spruce_sapling", "spruce_sapling", BIG, 0.9),
    p(
        "potted_giant_spruce_sapling",
        "giant_spruce_sapling",
        BIG,
        0.9,
    ),
    p("potted_maple_sapling", "maple_sapling", BIG, 0.9),
    p("potted_cherry_sapling", "cherry_sapling", BIG, 0.9),
    p("potted_acacia_sapling", "acacia_sapling", BIG, 0.9),
    p("potted_willow_sapling", "willow_sapling", BIG, 0.9),
    p("potted_palm_sapling", "palm_sapling", BIG, 0.9),
];

/// How many ids this section adds: the empty pot and each potted plant.
pub const COUNT: usize = PLANTS.len() + 1;

/// Every block name, in id order: the empty pot, then the potted plants.
pub const NAMES: [&str; COUNT] = {
    let mut out = [EMPTY; COUNT];
    let mut i = 0;
    while i < PLANTS.len() {
        out[i + 1] = PLANTS[i].potted;
        i += 1;
    }
    out
};

/// The sprites (one per pot shape, then the empty pot).
pub const SPRITES: [&str; 6] = [
    "pot_small",
    "pot_medium",
    "pot_big",
    "pot_tall",
    "pot_dark",
    EMPTY_SPRITE,
];

// Palette: sunset terracotta, lit to deep, with the shade leaning blue-purple.
const TERRA: [Rgb; 3] = [[0xC8, 0x74, 0x4E], [0xBE, 0x6A, 0x4A], [0xB2, 0x60, 0x48]];
const FOOT: Rgb = [0x98, 0x52, 0x46];
const BAND: Rgb = [0x9E, 0x58, 0x4A];
const STRIPE: Rgb = [0xDE, 0x92, 0x66];
const RIM: [Rgb; 2] = [[0xDC, 0x8A, 0x5E], [0xD0, 0x7E, 0x58]];
const INNER: Rgb = [0x7E, 0x46, 0x4C];
const SOIL: [Rgb; 3] = [[0x5C, 0x40, 0x3E], [0x50, 0x38, 0x3C], [0x6A, 0x4A, 0x42]];
// The dark glaze: plum, with a gold fleck on the rim.
const GLAZE: [Rgb; 3] = [[0x6C, 0x44, 0x5C], [0x62, 0x3C, 0x56], [0x58, 0x36, 0x52]];
const GLAZE_FOOT: Rgb = [0x4E, 0x30, 0x4C];
const GLAZE_RIM: [Rgb; 2] = [[0x86, 0x58, 0x70], [0x7A, 0x4E, 0x68]];
const GOLD: Rgb = [0xE0, 0xB0, 0x5C];

fn hash(x: i32, y: i32, z: i32) -> usize {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA6B)
        ^ (z as u32).wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    (h >> 12) as usize
}

fn pick<const N: usize>(set: [Rgb; N], x: i32, y: i32, z: i32) -> Rgb {
    set[hash(x, y, z) % N]
}

/// The pot of `style`, with soil (`filled`) or without. Sixteenths: x and z centred, y from the floor.
fn pot(style: u8, filled: bool) -> Canvas {
    let mut c = Canvas::default();
    let dark = style == DARK;
    let (body, foot, rim, stripe): (&[Rgb], Rgb, &[Rgb], Option<Rgb>) = if dark {
        (&GLAZE, GLAZE_FOOT, &GLAZE_RIM, None)
    } else {
        (&TERRA, FOOT, &RIM, Some(STRIPE))
    };
    let tone = |set: &[Rgb], x: i32, y: i32, z: i32| set[hash(x, y, z) % set.len()];
    let ring = |c: &mut Canvas, lo: i32, hi: i32, y: i32, col: &dyn Fn(i32, i32) -> Rgb| {
        for z in lo..=hi {
            for x in lo..=hi {
                if x == lo || x == hi || z == lo || z == hi {
                    c.set(x, y, z, col(x, z));
                }
            }
        }
    };
    let soil = |c: &mut Canvas, lo: i32, hi: i32, y: i32| {
        for z in lo..=hi {
            for x in lo..=hi {
                c.set(x, y, z, pick(SOIL, x, y, z));
            }
        }
    };
    if style == TALL {
        // A vase: a 4 wide foot, a 6 wide belly, a 4 wide shoulder and neck, and a 6 wide lip round the soil.
        let layer = |c: &mut Canvas, lo: i32, hi: i32, y: i32, col: &dyn Fn(i32, i32) -> Rgb| {
            for z in lo..=hi {
                for x in lo..=hi {
                    c.set(x, y, z, col(x, z));
                }
            }
        };
        layer(&mut c, 6, 9, 0, &|x, z| foot_tone(x, z, foot));
        for y in 1..=3 {
            layer(&mut c, 5, 10, y, &|x, z| {
                if y == 2 {
                    stripe.unwrap_or(BAND)
                } else {
                    tone(body, x, y, z)
                }
            });
        }
        layer(&mut c, 6, 9, 4, &|x, z| tone(body, x, 4, z));
        layer(&mut c, 6, 9, 5, &|x, z| tone(body, x, 5, z));
        if filled {
            soil(&mut c, 6, 9, 6);
        } else {
            layer(&mut c, 6, 9, 6, &|_, _| INNER);
        }
        ring(&mut c, 5, 10, 7, &|x, z| tone(rim, x, 7, z));
        return c;
    }
    let w = STYLES[style as usize].width;
    let (lo, hi) = ((16 - w) / 2, (16 - w) / 2 + w - 1);
    for y in 0..=3 {
        for z in lo..=hi {
            for x in lo..=hi {
                let edge = x == lo || x == hi || z == lo || z == hi;
                let col = if y == 0 {
                    foot_tone(x, z, foot)
                } else if y == 2 && edge && stripe.is_some() {
                    stripe.unwrap()
                } else if !edge && y == 3 && !filled {
                    INNER
                } else {
                    tone(body, x, y, z)
                };
                c.set(x, y, z, col);
            }
        }
    }
    // The neck band, with the soil inside it, then the hollow rim over it.
    ring(&mut c, lo, hi, 4, &|_, _| BAND);
    if filled {
        soil(&mut c, lo + 1, hi - 1, 4);
    }
    ring(&mut c, lo, hi, 5, &|x, z| {
        let corner = (x == lo || x == hi) && (z == lo || z == hi);
        if dark && corner {
            GOLD
        } else {
            tone(rim, x, 5, z)
        }
    });
    c
}

fn foot_tone(x: i32, z: i32, foot: Rgb) -> Rgb {
    if (x + z) % 2 == 0 {
        foot
    } else {
        [
            foot[0].saturating_add(8),
            foot[1].saturating_add(4),
            foot[2],
        ]
    }
}

/// The voxels of a pot sprite by name.
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    if sprite == EMPTY_SPRITE {
        return Some(pot(SMALL, false).done());
    }
    let i = STYLES.iter().position(|s| s.sprite == sprite)?;
    Some(pot(i as u8, true).done())
}

/// Every sprite, for the sprite table (`models::sprites`).
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    SPRITES
        .iter()
        .map(|&s| (s, voxels(s).expect("pot sprite")))
        .collect()
}

/// The first block id of this section, found once.
fn first_id() -> BlockId {
    static FIRST: OnceLock<BlockId> = OnceLock::new();
    *FIRST.get_or_init(|| {
        crate::blocks::REGISTRY
            .id_of(EMPTY)
            .expect("flower pot block")
    })
}

/// The index into `NAMES` of a block id: 0 the empty pot, then the potted plants. `None` for any other block.
fn index_of(id: BlockId) -> Option<usize> {
    let d = id.wrapping_sub(first_id()) as usize;
    (d < COUNT).then_some(d)
}

/// Whether `id` is the empty pot or any potted plant.
pub fn is_pot(id: BlockId) -> bool {
    index_of(id).is_some()
}

/// Whether `id` is the empty pot.
pub fn is_empty(id: BlockId) -> bool {
    index_of(id) == Some(0)
}

/// Whether `id` is a potted plant.
pub fn is_potted(id: BlockId) -> bool {
    index_of(id).is_some_and(|i| i > 0)
}

/// The potted plant a block is (`None` for the empty pot and every other block).
pub fn plant_of(id: BlockId) -> Option<&'static Plant> {
    index_of(id)
        .and_then(|i| i.checked_sub(1))
        .map(|i| &PLANTS[i])
}

/// The block id of each plant in `PLANTS` (the plant's own block, found once).
fn plant_blocks() -> &'static [BlockId; PLANTS.len()] {
    static IDS: OnceLock<[BlockId; PLANTS.len()]> = OnceLock::new();
    IDS.get_or_init(|| {
        PLANTS.each_ref().map(|p| {
            crate::blocks::REGISTRY
                .id_of(p.plant)
                .unwrap_or_else(|| panic!("potted plant {} has no block", p.plant))
        })
    })
}

/// The potted block made by putting `held` into the empty pot `pot`. `None` when `pot` is not an empty pot or `held`
/// is no plant a pot takes.
pub fn fill(pot: BlockId, held: BlockId) -> Option<BlockId> {
    if !is_empty(pot) {
        return None;
    }
    let i = plant_blocks().iter().position(|&b| b == held)?;
    Some(first_id() + 1 + i as BlockId)
}

/// What lifting the plant out of a potted block leaves: the empty pot and the plant's block (to drop). `None` for any
/// other block.
pub fn peel(id: BlockId) -> Option<(BlockId, BlockId)> {
    let i = index_of(id)?.checked_sub(1)?;
    Some((first_id(), plant_blocks()[i]))
}

/// The item name of a block's name (`potted_poppy` -> `flower_pot`), for the family lists.
pub fn base_name(name: &str) -> Option<&'static str> {
    NAMES.contains(&name).then_some(EMPTY)
}

/// The sprite a block is drawn with, by block name: its pot.
pub fn sprite(block_name: &str) -> Option<&'static str> {
    if block_name == EMPTY {
        return Some(EMPTY_SPRITE);
    }
    PLANTS
        .iter()
        .find(|p| p.potted == block_name)
        .map(|p| STYLES[p.style as usize].sprite)
}

/// The prop id of the sprite that draws plant block `id`: a wild flower, fern or shrub (one of its family's models,
/// picked by the cell as a placed one is), a sapling's sprout or the cactus.
fn plant_sprite_id(id: BlockId, seed: u64, x: i32, z: i32) -> Option<u32> {
    let sprites = crate::ground::sprites();
    if let Some(sapling) = crate::saplings::prop(id, 0, 0, 0) {
        return Some(sapling.prop);
    }
    if crate::cactus::is_cactus(id) {
        return sprites.get("model_cactus_top", None, 1);
    }
    let name = crate::item_look::plant_sprite(id)?;
    sprites.get(crate::grass_models::variant(name, seed, x, z), None, 1)
}

/// The plant in a potted block's pot, as a second prop of the same cell: the plant's own model, shrunk about the
/// cell's middle and lifted to the soil. `None` for the empty pot and every other block.
pub fn plant_prop(block: BlockId, x: i32, y: i32, z: i32, seed: u64) -> Option<Prop> {
    let i = index_of(block)?.checked_sub(1)?;
    let plant = &PLANTS[i];
    let sprite = plant_sprite_id(plant_blocks()[i], seed, x, z)?;
    let style = &STYLES[plant.style as usize];
    Some(Prop {
        place: Place {
            scale: plant.scale,
            dy: style.soil as f32 / 16.0,
            ..Place::IDENTITY
        },
        ..Prop::at(x, y, z, sprite)
    })
}

/// The box a block's pot fills, as fractions of its cell: the pot only (the body collides with this).
fn pot_box(i: usize) -> [f32; 6] {
    let style = &STYLES[pot_style(i) as usize];
    let lo = (16 - style.width) as f32 / 32.0;
    [lo, 0.0, lo, 1.0 - lo, style.rim as f32 / 16.0, 1.0 - lo]
}

fn pot_style(i: usize) -> u8 {
    if i == 0 {
        SMALL
    } else {
        PLANTS[i - 1].style
    }
}

/// Tells the engine about the pots: each block is a one-state model group standing on a floor, whose base is the
/// empty pot (so a break of a pot drops it). The pot collides; the aim box reaches over the plant. Called from
/// `models::register`.
pub fn groups() -> Vec<Vec<terrane_core::model::StateDef>> {
    use terrane_core::model::{Attach, StateDef};
    let base = first_id();
    NAMES
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let id = crate::blocks::REGISTRY.id_of(n).expect("flower pot block");
            let mut aim = pot_box(i);
            if i > 0 {
                aim[4] = STYLES[pot_style(i) as usize].aim_top;
            }
            vec![StateDef {
                collide: Some(pot_box(i)),
                base_override: (id != base).then_some(base),
                ..StateDef::held(id, Attach::Floor, aim)
            }]
        })
        .collect()
}

/// The pot lab (`TERRANE_POT_LAB`): a cobble floor with every pot in rows, and a stone step with pots on it. Cells
/// relative to `LAB_BASE`.
pub const LAB_BASE: [i32; 3] = [1920, 180, 1792];

pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect(n);
    let (floor, plank) = (id("cobble"), id("plank"));
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -2..=14 {
        for z in -4..=8 {
            out.push((at(x, 0, z), floor));
        }
    }
    // Every pot, twelve to a row, on its own cell with one between.
    for (i, n) in NAMES.iter().enumerate() {
        out.push((at(i as i32 % 12, 1, (i as i32 / 12) * 2), id(n)));
    }
    // A shelf of planks with a pot on it, and an empty pot to plant by hand.
    for x in 4..=6 {
        out.push((at(x, 1, 6), plank));
    }
    out.push((at(5, 2, 6), id("potted_poppy")));
    out.push((at(10, 1, 6), id(EMPTY)));
    out
}

/// The lab's capture views: name, eye, yaw and pitch (`yaw = atan2(dz, dx)`).
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let p = |x: f32, y: f32, z: f32| [bx as f32 + x, by as f32 + y, bz as f32 + z];
    let north = -std::f32::consts::FRAC_PI_2;
    vec![
        ("pot_lab_rows", p(5.5, 3.2, 8.4), north, -0.55),
        ("pot_lab_flowers", p(5.5, 2.3, 3.0), north, -0.5),
        ("pot_lab_close", p(2.5, 1.9, 1.9), north, -0.35),
        ("pot_lab_saplings", p(8.5, 2.1, 5.4), north, -0.4),
        ("pot_lab_shelf", p(5.5, 3.0, 8.0), north, -0.5),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_every_plant_has_a_block() {
        let mut seen = std::collections::HashSet::new();
        for n in NAMES {
            assert!(seen.insert(n), "{n} twice");
        }
        for p in &PLANTS {
            assert!(
                crate::blocks::REGISTRY.id_of(p.plant).is_some(),
                "{} has no block",
                p.plant
            );
            assert!(p.scale > 0.3 && p.scale <= 1.0, "{} scale", p.potted);
        }
    }

    #[test]
    fn a_plant_goes_into_an_empty_pot_and_comes_out_again() {
        let empty = crate::blocks::REGISTRY.id_of(EMPTY).unwrap();
        for (i, p) in PLANTS.iter().enumerate() {
            let plant = crate::blocks::REGISTRY.id_of(p.plant).unwrap();
            let potted = fill(empty, plant).expect(p.plant);
            assert_eq!(plant_of(potted).map(|q| q.potted), Some(p.potted));
            assert_eq!(peel(potted), Some((empty, plant)), "{i}");
            // A pot that is already full takes nothing.
            assert_eq!(fill(potted, plant), None);
        }
        assert_eq!(fill(empty, empty), None);
        assert_eq!(peel(empty), None);
    }

    #[test]
    fn every_shape_fits_the_grid_and_keeps_its_soil_below_the_rim() {
        for s in SPRITES {
            let v = voxels(s).expect(s);
            assert!(!v.is_empty(), "{s}");
            assert!(v.iter().all(|v| v.x < 16 && v.y < 16 && v.z < 16), "{s}");
        }
        for st in &STYLES {
            let v = voxels(st.sprite).unwrap();
            let top = v.iter().map(|v| v.y).max().unwrap() as i32 + 1;
            assert_eq!(top, st.rim, "{}", st.sprite);
            // Soil fills the top of the neck, one layer under the rim.
            assert!(
                v.iter()
                    .any(|v| v.y as i32 == st.soil - 1 && SOIL.contains(&v.rgb)),
                "{}",
                st.sprite
            );
        }
        // The empty pot shows no soil.
        assert!(!voxels(EMPTY_SPRITE)
            .unwrap()
            .iter()
            .any(|v| SOIL.contains(&v.rgb)));
    }

    #[test]
    fn a_pot_is_cheap() {
        // Greedy meshing merges a flat face, but the voxel count is the ceiling: even the big pot is under 600 cells.
        for s in SPRITES {
            assert!(voxels(s).unwrap().len() < 600, "{s}");
        }
    }

    #[test]
    #[ignore = "measurement: cargo test -p orvale_core --release flower_pots::tests::cost -- --ignored --nocapture"]
    fn cost() {
        let t = std::time::Instant::now();
        let mut total = 0;
        for s in SPRITES {
            let n = voxels(s).unwrap().len();
            total += n;
            println!("{s}: {n} voxels");
        }
        println!(
            "all {} pot sprites: {total} voxels, built in {:?}",
            SPRITES.len(),
            t.elapsed()
        );
    }
}

#[cfg(test)]
mod lift_tests {
    use super::*;

    /// Lifting a plant out of its pot must give an item back, for every plant a pot takes.
    #[test]
    fn every_lifted_plant_drops_an_item() {
        for p in PLANTS {
            let pot = fill(first_id(), crate::blocks::REGISTRY.id_of(p.plant).unwrap()).unwrap();
            let (_, plant) = peel(pot).unwrap();
            let key = crate::gameplay::loot::material_for_block(plant, [1, 2, 3]);
            assert!(key.is_some(), "{} drops nothing when lifted", p.plant);
        }
    }
}
