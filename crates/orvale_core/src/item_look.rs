//! What every item looks like: one small model of flat-coloured boxes, used three ways. The bag and hotbar bake it
//! into an icon, a drop on the ground spins it, and the hand holds it. One model per item, so the three always agree.
//!
//! A model is in block units, centred on the origin, y up, about one block across at most (a block item is a whole
//! block). Users scale it: a drop is about a third of a block, a held block a quarter.
//!
//! - A cube block is its block: one box in its colour, with a grass cap and dirt sides for grassy ground, end rings
//!   on logs, a lit core in a lantern, and specks on ores.
//! - A plant block (a cross-shaped registry entry) is its sprite: the same fine-voxel template the world draws.
//! - The ingredient materials have a shape each (a log, a drop of sap, a pile of dust, a sapling).
//! - Gear: a tool is a handle and a head shaped by its action; armour a plate; an accessory a charm.
//!
//! No textures: every box is one palette colour, and the shade side comes from the lighting, as in the world.
use crate::blocks;
use crate::gameplay::action::Action;
use crate::gameplay::inventory::{item_block, Stack};
use crate::gameplay::item::{Armour, Gear, Layer, Trinket};
use crate::sprites;
use std::sync::OnceLock;
use terrane_core::registry::Tool;
use terrane_core::registry::{Material, Shape};

type Rgb = [u8; 3];

/// One box of a model: its two corners and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub rgb: Rgb,
    /// Drawn unlit (a lantern's flame, a glowing stone).
    pub glow: bool,
}

/// How the item is held and shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A cube, held in the fist and shown from above at an angle.
    Block,
    /// A plant or a flat thing, held upright and shown nearly side on, so its outline reads.
    Plant,
    /// A tool, held by its handle with the head forward.
    Tool,
    /// Anything else small: held in the palm.
    Small,
}

/// An item's model and how to show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub pieces: Vec<Piece>,
    pub form: Form,
    /// The item's own colour: the glow around a drop, and the flat fill of anything that cannot show the model.
    pub glow: Rgb,
}

const DIRT: Rgb = [116, 84, 68];
const DIRT_DARK: Rgb = [94, 66, 58];
const WOOD: Rgb = [0x8A, 0x6A, 0x4F];
const WOOD_LIGHT: Rgb = [0xC4, 0x9A, 0x62];
const BARK: Rgb = [0x5E, 0x42, 0x3A];
const IRON: Rgb = [0x9A, 0xA3, 0xB5];
const STONE_GREY: Rgb = [0x8C, 0x8F, 0x98];
const IRON_DARK: Rgb = [0x6E, 0x74, 0x88];
/// Rime: pale ice blue, the tier 7 set.
const RIME: Rgb = [0xBF, 0xE3, 0xF0];
/// Verdant: a deep green, the tier 8 set.
const VERDANT: Rgb = [0x3F, 0x7D, 0x4E];
/// Slate: grey-blue, the tier 2 set.
const SLATE: Rgb = [0x5E, 0x66, 0x78];
const GOLD: Rgb = [0xD9, 0xA4, 0x41];
/// Sunbrass: a warm brass between iron and gold, the sunset palette.
const SUNBRASS: Rgb = [0xD9, 0x9A, 0x3C];
/// Azure Steel: blue-purple, never black.
const AZURE: Rgb = [0x4A, 0x5C, 0xB8];
/// Glow Steel: a pale green-yellow that reads as lit.
const GLOW: Rgb = [0xC9, 0xE8, 0x7A];
const EMBER: Rgb = [0xF7, 0xB4, 0x5A];
const SAP: Rgb = [0xE0, 0x9A, 0x2E];
const SAP_LIGHT: Rgb = [0xF5, 0xC8, 0x6A];
const GEM: Rgb = [0x9F, 0xD6, 0xE8];
const GEM_LIGHT: Rgb = [0xD2, 0xF0, 0xF6];
const LEAF: Rgb = [0x6F, 0x8F, 0x3A];
const LEAF_LIGHT: Rgb = [0xA3, 0xB5, 0x52];
const STEM: Rgb = [0x66, 0x44, 0x3A];
const HONEY: Rgb = [0xE8, 0xB0, 0x3A];
const HONEY_DARK: Rgb = [0xB9, 0x7E, 0x22];
const PEARL: Rgb = [0xF2, 0xEE, 0xE6];
const PEARL_SHADE: Rgb = [0xC9, 0xC4, 0xD6];
const WOOL: Rgb = [0xEE, 0xEA, 0xE0];
const WOOL_SHADE: Rgb = [0xC8, 0xC2, 0xB6];
const COAL: Rgb = [0x4A, 0x2A, 0x24];
const EMBER_HOT: Rgb = [0xF7, 0x8A, 0x3A];

fn piece(min: [f32; 3], max: [f32; 3], rgb: Rgb) -> Piece {
    Piece {
        min,
        max,
        rgb,
        glow: false,
    }
}

/// A box by its centre and full size.
fn boxed(c: [f32; 3], s: [f32; 3], rgb: Rgb) -> Piece {
    piece(
        [c[0] - s[0] / 2.0, c[1] - s[1] / 2.0, c[2] - s[2] / 2.0],
        [c[0] + s[0] / 2.0, c[1] + s[1] / 2.0, c[2] + s[2] / 2.0],
        rgb,
    )
}

fn scale(c: Rgb, k: f32) -> Rgb {
    let m = |v: u8| (v as f32 * k).round().clamp(0.0, 255.0) as u8;
    [m(c[0]), m(c[1]), m(c[2])]
}

/// The sprite a plant block is drawn with, in the world when placed and as its item. Every cross-shaped block in
/// `blocks::DEFS` has one (a test checks).
pub fn plant_sprite(block: u8) -> Option<&'static str> {
    let name = blocks::def(block)?.name;
    Some(match name {
        "grass_tuft" => "grass_short",
        "tall_grass" => "grass_tall",
        "flower_yellow" => "buttercup",
        "flower_blue" => "cornflower",
        "poppy" => "poppy_red",
        "bush" => "fern",
        "mushroom" => "mushroom_red",
        "pebble" => "pebbles",
        _ => return None,
    })
}

/// The sprite an item model uses for a plant block. Usually the placed sprite; grass uses a fuller tuft for its icon
/// and drop so it reads as grass at 32 pixels, where the sparse short tuft looks like a few green specks.
fn item_sprite(block: u8) -> Option<&'static str> {
    match blocks::def(block)?.name {
        "grass_tuft" => Some("grass_tuft_item"),
        _ => plant_sprite(block),
    }
}

fn sprite_table() -> &'static [sprites::Sprite] {
    static ALL: OnceLock<Vec<sprites::Sprite>> = OnceLock::new();
    ALL.get_or_init(sprites::all)
}

/// A sprite's voxels as boxes, centred on the origin, a sprite's grid filling one block.
fn sprite_pieces(name: &str) -> Vec<Piece> {
    if name == "grass_tuft_item" {
        return grass_tuft_item();
    }
    let Some(s) = sprite_table().iter().find(|s| s.name == name) else {
        return Vec::new();
    };
    let cell = 1.0 / s.grid as f32;
    let mut out: Vec<Piece> = s
        .voxels
        .iter()
        .map(|v| {
            let lo = [
                v.x as f32 * cell - 0.5,
                v.y as f32 * cell - 0.5,
                v.z as f32 * cell - 0.5,
            ];
            piece(lo, [lo[0] + cell, lo[1] + cell, lo[2] + cell], v.rgb)
        })
        .collect();
    centre(&mut out);
    out
}

/// The grass item: a dense tuft of blades on a ten grid, dark at the foot and light at the tips, splayed outward so
/// it reads as a clump of grass from any side. Flat palette greens close to meadow grass.
fn grass_tuft_item() -> Vec<Piece> {
    const DARK: Rgb = [0x3C, 0x74, 0x34];
    const MID: Rgb = [0x58, 0x9C, 0x3C];
    const LIGHT: Rgb = [0x8E, 0xC2, 0x56];
    // (foot x, foot z, height, lean x, lean z): blades fan out from the middle.
    const BLADES: [(i32, i32, i32, i32, i32); 22] = [
        (4, 4, 10, 0, 0),
        (5, 5, 9, 1, 1),
        (4, 5, 8, -1, 2),
        (5, 4, 9, 2, -1),
        (3, 4, 7, -3, 0),
        (6, 4, 7, 3, 0),
        (4, 6, 7, 0, 3),
        (4, 3, 8, 0, -3),
        (3, 6, 6, -3, 2),
        (6, 6, 6, 3, 3),
        (6, 3, 6, 3, -2),
        (3, 3, 6, -2, -3),
        (5, 6, 8, 1, 3),
        (5, 3, 7, 2, -3),
        (3, 5, 8, -3, 1),
        (6, 5, 8, 3, 1),
        (4, 4, 5, -2, -1),
        (5, 5, 5, 2, 1),
        (2, 5, 4, -2, 0),
        (7, 4, 4, 2, 0),
        (5, 2, 4, 0, -2),
        (4, 7, 4, 0, 2),
    ];
    let cell = 0.1;
    let mut out = Vec::new();
    for &(fx, fz, h, lx, lz) in &BLADES {
        for y in 0..h {
            let t = y as f32 / (h - 1).max(1) as f32;
            // The blade bends outward more toward its tip.
            let x = fx + (lx as f32 * t * t).round() as i32;
            let z = fz + (lz as f32 * t * t).round() as i32;
            let rgb = if t < 0.34 {
                DARK
            } else if t < 0.7 {
                MID
            } else {
                LIGHT
            };
            let lo = [x as f32 * cell, y as f32 * cell, z as f32 * cell];
            let p = piece(lo, [lo[0] + cell, lo[1] + cell, lo[2] + cell], rgb);
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    // A dark clump at the foot, so the blades rise from one tuft.
    for x in 3..7 {
        for z in 3..7 {
            let lo = [x as f32 * cell, 0.0, z as f32 * cell];
            let p = piece(lo, [lo[0] + cell, cell, lo[2] + cell], DARK);
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    centre(&mut out);
    out
}

/// Moves a model so the middle of its bounds is the origin.
fn centre(pieces: &mut [Piece]) {
    let (lo, hi) = bounds(pieces);
    let c = [
        (lo[0] + hi[0]) / 2.0,
        (lo[1] + hi[1]) / 2.0,
        (lo[2] + hi[2]) / 2.0,
    ];
    for p in pieces.iter_mut() {
        for (i, ci) in c.iter().enumerate() {
            p.min[i] -= ci;
            p.max[i] -= ci;
        }
    }
}

/// The corners of the box around every piece.
pub fn bounds(pieces: &[Piece]) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for p in pieces {
        for i in 0..3 {
            lo[i] = lo[i].min(p.min[i]);
            hi[i] = hi[i].max(p.max[i]);
        }
    }
    if pieces.is_empty() {
        return ([0.0; 3], [0.0; 3]);
    }
    (lo, hi)
}

/// Grassy ground: a cube whose top is grass and whose sides are dirt under a grass lip.
fn is_grassy(name: &str) -> bool {
    matches!(
        name,
        "grass"
            | "forest_grass"
            | "forest_light"
            | "olive_grass"
            | "olive_light"
            | "pine_grass"
            | "pine_light"
            | "worn_grass"
    )
}

/// The model of a cube block, a whole block in size.
fn cube_pieces(id: u8) -> Vec<Piece> {
    let Some(def) = blocks::def(id) else {
        return vec![boxed([0.0; 3], [1.0; 3], [255, 0, 255])];
    };
    // The block palette (block_art), so a held or dropped block matches the placed one.
    let c = crate::block_art::base(id);
    let name = def.name;
    if is_grassy(name) {
        // Dirt body, a grass cap, and a ragged lip of grass hanging over the sides.
        let mut v = vec![
            piece([-0.5, -0.5, -0.5], [0.5, 0.3, 0.5], DIRT),
            piece([-0.5, 0.3, -0.5], [0.5, 0.5, 0.5], c),
        ];
        let lip = scale(c, 0.9);
        for i in 0..5 {
            let a = -0.5 + i as f32 * 0.2;
            let drop = if i % 2 == 0 { 0.12 } else { 0.06 };
            v.push(piece([a, 0.3 - drop, 0.48], [a + 0.2, 0.3, 0.505], lip));
            v.push(piece([0.48, 0.3 - drop, a], [0.505, 0.3, a + 0.2], lip));
            v.push(piece([a, 0.3 - drop, -0.505], [a + 0.2, 0.3, -0.48], lip));
            v.push(piece([-0.505, 0.3 - drop, a], [-0.48, 0.3, a + 0.2], lip));
        }
        // Two pebbles of darker earth low on the sides.
        v.push(piece([-0.2, -0.3, 0.48], [-0.05, -0.15, 0.505], DIRT_DARK));
        v.push(piece([0.48, -0.1, 0.1], [0.505, 0.05, 0.25], DIRT_DARK));
        return v;
    }
    if def.material == Material::Wood && matches!(name, "trunk" | "birch" | "stripped_trunk") {
        // Bark round the sides, the cut wood showing on top and bottom.
        // The cut wood is the log's ring colour (block_art).
        let inner = crate::block_art::art(id).accent2;
        return vec![
            piece([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5], c),
            piece([-0.38, 0.5, -0.38], [0.38, 0.505, 0.38], inner),
            piece(
                [-0.18, 0.505, -0.18],
                [0.18, 0.51, 0.18],
                scale(inner, 0.85),
            ),
            piece([-0.38, -0.505, -0.38], [0.38, -0.5, 0.38], inner),
        ];
    }
    if def.light > 0 {
        // A frame with a glowing core, so a lamp reads as a lamp.
        let frame = if name == "lantern" {
            BARK
        } else {
            scale(c, 0.7)
        };
        let mut v = vec![boxed([0.0; 3], [0.7, 0.7, 0.7], c)];
        v[0].glow = true;
        for (x, z) in [(-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)] {
            v.push(boxed([x, 0.0, z], [0.2, 1.0, 0.2], frame));
        }
        v.push(boxed([0.0, 0.45, 0.0], [1.0, 0.1, 1.0], frame));
        v.push(boxed([0.0, -0.45, 0.0], [1.0, 0.1, 1.0], frame));
        return v;
    }
    if name.ends_with("_ore") {
        // Stone with specks of the ore standing out of each visible face.
        let art = crate::block_art::art(id);
        let (stone, c) = (art.base, art.accent);
        let mut v = vec![piece([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5], stone)];
        let specks = [(-0.25, 0.2), (0.2, -0.2), (0.15, 0.3), (-0.2, -0.25)];
        for &(a, b) in &specks {
            v.push(boxed([a, 0.5, b], [0.18, 0.04, 0.18], c));
            v.push(boxed([0.5, a, b], [0.04, 0.18, 0.18], c));
            v.push(boxed([a, b, 0.5], [0.18, 0.18, 0.04], c));
        }
        return v;
    }
    if def.material == Material::Leaf {
        // A leaf block: the colour, with lighter tufts poking out of the top and sides.
        let light = scale(c, 1.18);
        let mut v = vec![piece([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5], c)];
        for &(a, b) in &[(-0.3, 0.2), (0.25, -0.25), (0.1, 0.3)] {
            v.push(boxed([a, 0.52, b], [0.2, 0.06, 0.2], light));
            v.push(boxed([0.52, a, b], [0.06, 0.2, 0.2], light));
            v.push(boxed([a, b, 0.52], [0.2, 0.2, 0.06], light));
        }
        return v;
    }
    let mut v = vec![piece([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5], c)];
    if name.contains("brick") || name == "cobble" || name == "mossy_cobble" {
        // Mortar lines: darker strips across the visible faces.
        let mortar = scale(c, 0.78);
        for y in [-0.17, 0.17] {
            v.push(piece(
                [-0.5, y - 0.025, 0.5],
                [0.5, y + 0.025, 0.505],
                mortar,
            ));
            v.push(piece(
                [0.5, y - 0.025, -0.5],
                [0.505, y + 0.025, 0.5],
                mortar,
            ));
        }
    } else if name.contains("plank") {
        let seam = scale(c, 0.82);
        for y in [-0.25, 0.0, 0.25] {
            v.push(piece([-0.5, y - 0.015, 0.5], [0.5, y + 0.015, 0.505], seam));
            v.push(piece([0.5, y - 0.015, -0.5], [0.505, y + 0.015, 0.5], seam));
        }
    }
    v
}

/// The model of a block item, a whole block in size.
pub fn block_look(id: u8) -> Look {
    let shape = blocks::shape(id);
    let glow = blocks::color(id);
    if shape == Shape::Cross {
        if let Some(name) = item_sprite(id) {
            let pieces = sprite_pieces(name);
            if !pieces.is_empty() {
                return Look {
                    pieces,
                    form: Form::Plant,
                    glow,
                };
            }
        }
    }
    Look {
        pieces: cube_pieces(id),
        form: Form::Block,
        glow,
    }
}

/// The model of an ingredient material that is not a block.
fn material_look(key: &str) -> Option<Look> {
    Some(match key {
        "orvale:sunbrass_ingot" => ingot_look(SUNBRASS),
        "orvale:azure_steel_ingot" => ingot_look(AZURE),
        "orvale:glow_steel_ingot" => ingot_look(GLOW),
        "orvale:rime_diamond_ingot" => ingot_look(RIME),
        "orvale:verdant_ingot" => ingot_look(VERDANT),
        "orvale:oak_log" => Look {
            // A short log lying along x: bark, with cut ends.
            pieces: vec![
                boxed([0.0; 3], [0.9, 0.42, 0.42], BARK),
                boxed([0.455, 0.0, 0.0], [0.02, 0.32, 0.32], WOOD_LIGHT),
                boxed([-0.455, 0.0, 0.0], [0.02, 0.32, 0.32], WOOD_LIGHT),
                boxed([0.465, 0.0, 0.0], [0.01, 0.12, 0.12], WOOD),
                boxed([-0.1, 0.22, 0.05], [0.3, 0.04, 0.12], scale(BARK, 1.2)),
            ],
            form: Form::Small,
            glow: WOOD,
        },
        "orvale:stick" => Look {
            // A thin stick with a knot and a twig, lying on the diagonal when shown as an icon.
            pieces: vec![
                boxed([0.0, 0.0, 0.0], [0.08, 0.9, 0.08], [0xA8, 0x7B, 0x4B]),
                boxed([0.0, 0.1, 0.0], [0.1, 0.08, 0.1], [0x8A, 0x62, 0x3A]),
                boxed([0.07, 0.24, 0.0], [0.08, 0.05, 0.05], [0x8A, 0x62, 0x3A]),
            ],
            form: Form::Tool,
            glow: [0xA8, 0x7B, 0x4B],
        },
        "orvale:sap" => Look {
            // A drop: wide at the foot, narrow at the top, with a highlight.
            pieces: vec![
                boxed([0.0, -0.2, 0.0], [0.44, 0.24, 0.44], SAP),
                boxed([0.0, 0.0, 0.0], [0.3, 0.2, 0.3], SAP),
                boxed([0.0, 0.16, 0.0], [0.16, 0.16, 0.16], SAP),
                boxed([0.0, 0.29, 0.0], [0.08, 0.1, 0.08], SAP),
                boxed([-0.1, -0.06, 0.13], [0.08, 0.12, 0.06], SAP_LIGHT),
            ],
            form: Form::Small,
            glow: SAP,
        },
        "orvale:gem_dust" => {
            // A small heap of bright grains.
            let mut pieces = vec![
                boxed([0.0, -0.3, 0.0], [0.6, 0.1, 0.6], GEM),
                boxed([0.0, -0.2, 0.0], [0.4, 0.1, 0.4], GEM),
                boxed([0.0, -0.1, 0.0], [0.2, 0.1, 0.2], GEM_LIGHT),
            ];
            for &(x, z) in &[(-0.35, 0.2), (0.32, -0.25), (0.25, 0.3)] {
                pieces.push(boxed([x, -0.32, z], [0.08, 0.06, 0.08], GEM_LIGHT));
            }
            Look {
                pieces,
                form: Form::Small,
                glow: GEM,
            }
        }
        "orvale:sapling" => {
            // A stem with three leaf clusters.
            let mut pieces = vec![boxed([0.0, -0.2, 0.0], [0.08, 0.6, 0.08], STEM)];
            for &(c, s, rgb) in &[
                ([0.0, 0.18, 0.0], [0.3, 0.2, 0.3], LEAF),
                ([-0.15, 0.0, 0.05], [0.22, 0.14, 0.2], LEAF),
                ([0.14, -0.05, -0.04], [0.2, 0.14, 0.22], LEAF),
                ([0.0, 0.3, 0.0], [0.14, 0.1, 0.14], LEAF_LIGHT),
            ] {
                pieces.push(boxed(c, s, rgb));
            }
            Look {
                pieces,
                form: Form::Plant,
                glow: LEAF,
            }
        }
        "orvale:honeycomb" => {
            // A comb block: a honey-gold slab with a grid of cells pressed into its face.
            let mut pieces = vec![boxed([0.0; 3], [0.7, 0.7, 0.3], HONEY)];
            for &(x, y) in &[
                (-0.2, 0.18),
                (0.2, 0.18),
                (-0.2, -0.18),
                (0.2, -0.18),
                (0.0, 0.0),
            ] {
                pieces.push(boxed([x, y, 0.16], [0.16, 0.16, 0.04], HONEY_DARK));
            }
            Look {
                pieces,
                form: Form::Small,
                glow: HONEY,
            }
        }
        "orvale:pearl" => {
            // A round pearl: a stepped sphere with a bright highlight on one shoulder.
            let mut pieces = vec![
                boxed([0.0, 0.0, 0.0], [0.5, 0.5, 0.5], PEARL),
                boxed([0.0, 0.0, 0.0], [0.62, 0.3, 0.3], PEARL),
                boxed([0.0, 0.0, 0.0], [0.3, 0.62, 0.3], PEARL_SHADE),
            ];
            pieces.push(boxed(
                [-0.14, 0.14, 0.2],
                [0.12, 0.12, 0.06],
                [0xFF, 0xFD, 0xF8],
            ));
            Look {
                pieces,
                form: Form::Small,
                glow: PEARL,
            }
        }
        "orvale:wool" => {
            // A tuft of wool: four soft puffs in a loose cluster, shaded at the foot.
            let mut pieces = Vec::new();
            for &(c, s, rgb) in &[
                ([0.0, 0.0, 0.0], [0.5, 0.4, 0.4], WOOL),
                ([-0.18, 0.12, 0.1], [0.3, 0.26, 0.3], WOOL),
                ([0.2, 0.1, -0.1], [0.28, 0.24, 0.28], WOOL),
                ([0.0, -0.22, 0.0], [0.56, 0.12, 0.44], WOOL_SHADE),
            ] {
                pieces.push(boxed(c, s, rgb));
            }
            Look {
                pieces,
                form: Form::Small,
                glow: WOOL,
            }
        }
        "orvale:ember" => {
            // A glowing coal: a dark core with hot ember faces and a few sparks.
            let mut pieces = vec![
                boxed([0.0, -0.1, 0.0], [0.5, 0.36, 0.5], COAL),
                boxed([0.0, 0.0, 0.0], [0.34, 0.3, 0.34], EMBER_HOT),
                boxed([0.0, 0.1, 0.0], [0.16, 0.16, 0.16], EMBER),
            ];
            for &(x, z) in &[(-0.3, 0.2), (0.28, -0.22)] {
                pieces.push(boxed([x, 0.22, z], [0.08, 0.08, 0.08], EMBER));
            }
            Look {
                pieces,
                form: Form::Small,
                glow: EMBER_HOT,
            }
        }
        _ => return None,
    })
}

/// A tool for `action`: a handle up the middle, a head across the top in the action's shape.
/// The head colour of a break tool by its tier: wood 1 (the handle's wood), stone 2, iron 3.
fn tier_metal(tier: u8) -> Rgb {
    match tier {
        0 | 1 => WOOD_LIGHT,
        2 => STONE_GREY,
        3 => IRON,
        4 => SUNBRASS,
        5 => AZURE,
        6 => GLOW,
        7 => RIME,
        _ => VERDANT,
    }
}

/// The key of a gear piece's item, or an empty string for an unknown key.
fn def_key(gear: &Gear) -> &str {
    gear.def().map_or("", |d| d.key)
}

/// An armour set's colour: its material's tier colour, so a set reads as one metal.
fn set_colour(item_key: &str) -> Rgb {
    match super::gameplay::sets::set_of(item_key).map(|s| s.key) {
        Some("slate") => SLATE,
        Some("forgeplate") => IRON_DARK,
        Some("sunbrass") => SUNBRASS,
        Some("azure") => AZURE,
        Some("glow_steel") => GLOW,
        Some("rime") => RIME,
        Some("verdant") => VERDANT,
        _ => WOOD_LIGHT,
    }
}

/// An ingot: a flat bar in its metal, with a lighter top face so it reads as a bar.
fn ingot_look(rgb: Rgb) -> Look {
    Look {
        pieces: vec![
            boxed([0.0; 3], [0.8, 0.24, 0.4], rgb),
            boxed([0.0, 0.13, 0.0], [0.7, 0.02, 0.32], scale(rgb, 1.15)),
        ],
        form: Form::Small,
        glow: rgb,
    }
}

/// A break tool: a handle with a head in its tier's metal. The head's shape says the class: a pick's bar, an axe's
/// blade, a shovel's spade.
fn break_pieces(class: Tool, tier: u8) -> Vec<Piece> {
    let metal = tier_metal(tier);
    let mut v = vec![boxed([0.0, -0.08, 0.0], [0.08, 0.84, 0.08], WOOD)];
    let head = |v: &mut Vec<Piece>, c: [f32; 3], s: [f32; 3], rgb: Rgb| v.push(boxed(c, s, rgb));
    match class {
        Tool::Pick | Tool::Hand => head(&mut v, [0.0, 0.32, 0.0], [0.5, 0.08, 0.08], metal),
        Tool::Axe => {
            head(&mut v, [0.14, 0.26, 0.0], [0.22, 0.26, 0.06], metal);
            head(&mut v, [-0.08, 0.26, 0.0], [0.1, 0.12, 0.08], metal);
        }
        Tool::Shovel => {
            head(&mut v, [0.0, 0.36, 0.0], [0.2, 0.3, 0.06], metal);
            head(&mut v, [0.0, 0.5, 0.0], [0.12, 0.08, 0.06], WOOD_LIGHT);
        }
    }
    v
}

fn tool_pieces(action: Action) -> Vec<Piece> {
    let mut v = vec![boxed([0.0, -0.08, 0.0], [0.08, 0.84, 0.08], WOOD)];
    let head = |v: &mut Vec<Piece>, c: [f32; 3], s: [f32; 3], rgb: Rgb| v.push(boxed(c, s, rgb));
    match action {
        Action::Chop => {
            // An axe: a blade to one side, a poll to the other.
            head(&mut v, [0.14, 0.26, 0.0], [0.22, 0.26, 0.06], IRON);
            head(&mut v, [0.25, 0.26, 0.0], [0.05, 0.34, 0.06], IRON_DARK);
            head(&mut v, [-0.08, 0.26, 0.0], [0.1, 0.12, 0.08], IRON_DARK);
        }
        Action::Mine => {
            // A pick: a curved bar across the top.
            head(&mut v, [0.0, 0.32, 0.0], [0.5, 0.08, 0.08], IRON);
            head(&mut v, [0.28, 0.27, 0.0], [0.08, 0.1, 0.08], IRON_DARK);
            head(&mut v, [-0.28, 0.27, 0.0], [0.08, 0.1, 0.08], IRON_DARK);
        }
        Action::Forage => {
            // A sickle: a blade curling forward.
            head(&mut v, [0.08, 0.34, 0.0], [0.18, 0.06, 0.06], IRON);
            head(&mut v, [0.2, 0.26, 0.0], [0.06, 0.14, 0.06], IRON);
            head(&mut v, [0.13, 0.18, 0.0], [0.08, 0.05, 0.06], IRON_DARK);
        }
        Action::Fish => {
            // A rod: long and thin, with a line and a float.
            v[0] = boxed([0.0, 0.0, 0.0], [0.05, 1.0, 0.05], WOOD);
            head(
                &mut v,
                [0.07, 0.3, 0.0],
                [0.02, 0.36, 0.02],
                [0xE8, 0xD9, 0xA8],
            );
            head(
                &mut v,
                [0.07, 0.1, 0.0],
                [0.07, 0.07, 0.07],
                [0xC8, 0x3A, 0x32],
            );
        }
        Action::Fight => {
            // A sword: a long blade, a crossguard, a pommel.
            v[0] = boxed([0.0, -0.36, 0.0], [0.07, 0.22, 0.07], WOOD);
            head(&mut v, [0.0, 0.08, 0.0], [0.1, 0.66, 0.04], IRON);
            head(&mut v, [0.0, -0.24, 0.0], [0.32, 0.06, 0.08], GOLD);
            head(&mut v, [0.0, -0.49, 0.0], [0.09, 0.06, 0.09], GOLD);
        }
        Action::Craft => {
            // A hammer: a square head.
            head(&mut v, [0.0, 0.3, 0.0], [0.3, 0.16, 0.16], IRON_DARK);
            head(&mut v, [0.14, 0.3, 0.0], [0.03, 0.18, 0.18], IRON);
        }
    }
    v
}

/// The model of any bag stack.
pub fn of(stack: &Stack) -> Look {
    match stack {
        Stack::Material { key, .. } => of_key(key),
        Stack::Gear(gear) => match gear.def().map(|d| d.layer) {
            Some(Layer::Tool(action)) => Look {
                pieces: tool_pieces(action),
                form: Form::Tool,
                glow: IRON,
            },
            Some(Layer::Break(class)) => {
                let tier = gear.def().map_or(1, |d| d.tier);
                Look {
                    pieces: break_pieces(class, tier),
                    form: Form::Tool,
                    glow: tier_metal(tier),
                }
            }
            Some(Layer::Armour(piece)) => Look {
                pieces: armour_pieces(
                    piece,
                    set_colour(def_key(gear)),
                    scale(set_colour(def_key(gear)), 1.25),
                ),
                form: Form::Small,
                glow: set_colour(def_key(gear)),
            },
            Some(Layer::Accessory(Trinket::Belt)) => Look {
                // A belt: a leather-brown band with a gold buckle.
                pieces: vec![
                    boxed([0.0, 0.0, 0.0], [0.9, 0.18, 0.2], WOOD),
                    boxed([0.0, 0.0, 0.1], [0.9, 0.04, 0.02], WOOD_LIGHT),
                    boxed([0.0, 0.0, 0.12], [0.2, 0.22, 0.06], GOLD),
                    boxed([0.0, 0.0, 0.16], [0.1, 0.1, 0.04], SAP_LIGHT),
                ],
                form: Form::Small,
                glow: WOOD_LIGHT,
            },
            Some(Layer::Accessory(Trinket::Gloves)) => Look {
                // A glove: a palm, four fingers and a thumb.
                pieces: vec![
                    boxed([0.0, -0.1, 0.0], [0.4, 0.4, 0.16], WOOD_LIGHT),
                    boxed([-0.15, 0.3, 0.0], [0.08, 0.26, 0.1], WOOD_LIGHT),
                    boxed([-0.05, 0.34, 0.0], [0.08, 0.3, 0.1], WOOD_LIGHT),
                    boxed([0.05, 0.34, 0.0], [0.08, 0.3, 0.1], WOOD_LIGHT),
                    boxed([0.15, 0.3, 0.0], [0.08, 0.26, 0.1], WOOD_LIGHT),
                    boxed([0.26, -0.02, 0.0], [0.1, 0.22, 0.12], WOOD),
                    boxed([0.0, -0.1, 0.1], [0.36, 0.06, 0.04], BARK),
                ],
                form: Form::Small,
                glow: WOOD_LIGHT,
            },
            Some(Layer::Accessory(_)) => Look {
                // A charm: a gold ring with a stone hanging in it.
                pieces: vec![
                    boxed([0.0, 0.24, 0.0], [0.24, 0.06, 0.06], GOLD),
                    boxed([0.0, -0.24, 0.0], [0.24, 0.06, 0.06], GOLD),
                    boxed([-0.15, 0.0, 0.0], [0.06, 0.42, 0.06], GOLD),
                    boxed([0.15, 0.0, 0.0], [0.06, 0.42, 0.06], GOLD),
                    boxed([0.0, 0.0, 0.0], [0.16, 0.16, 0.1], EMBER),
                ],
                form: Form::Small,
                glow: EMBER,
            },
            None => Look {
                pieces: vec![boxed([0.0; 3], [0.3; 3], IRON)],
                form: Form::Small,
                glow: IRON,
            },
        },
    }
}

/// The pieces of one armour piece: each slot has its own shape, all in the plate colours of the breastplate.
fn armour_pieces(piece: Armour, plate: Rgb, light: Rgb) -> Vec<Piece> {
    match piece {
        Armour::Helmet => vec![
            // A domed helm with a visor slit and a crest.
            boxed([0.0, 0.1, 0.0], [0.5, 0.36, 0.5], plate),
            boxed([0.0, -0.1, 0.24], [0.42, 0.08, 0.06], light),
            boxed([0.0, 0.32, 0.0], [0.1, 0.12, 0.1], GOLD),
        ],
        Armour::Chestplate => vec![
            // A breastplate: two plates, a lighter rim and a gold buckle.
            boxed([0.0, 0.0, 0.0], [0.6, 0.62, 0.14], plate),
            boxed([0.0, 0.33, 0.0], [0.34, 0.06, 0.16], light),
            boxed([-0.3, 0.26, 0.0], [0.14, 0.14, 0.16], light),
            boxed([0.3, 0.26, 0.0], [0.14, 0.14, 0.16], light),
            boxed([0.0, -0.1, 0.08], [0.1, 0.1, 0.04], GOLD),
        ],
        Armour::Leggings => vec![
            // Two greaves under a waistband.
            boxed([-0.16, -0.12, 0.0], [0.22, 0.66, 0.16], plate),
            boxed([0.16, -0.12, 0.0], [0.22, 0.66, 0.16], plate),
            boxed([0.0, 0.3, 0.0], [0.56, 0.12, 0.18], light),
            boxed([0.0, 0.3, 0.1], [0.1, 0.08, 0.04], GOLD),
        ],
        Armour::Boots => vec![
            // Two boots with a turned-up toe each.
            boxed([-0.18, -0.16, 0.0], [0.2, 0.44, 0.24], plate),
            boxed([0.18, -0.16, 0.0], [0.2, 0.44, 0.24], plate),
            boxed([-0.18, -0.4, 0.1], [0.2, 0.1, 0.36], light),
            boxed([0.18, -0.4, 0.1], [0.2, 0.1, 0.36], light),
        ],
    }
}

/// The model of a material key: its block if it is one, else its own shape.
pub fn of_key(key: &str) -> Look {
    // An item that puts a block down is drawn as that block, so the hand, the icon and the world agree (a log in the
    // hand is the trunk block it places).
    if let Some(id) = crate::gameplay::inventory::placed_block_of_key(key) {
        return block_look(id);
    }
    if let Some(look) = material_look(key) {
        return look;
    }
    match item_block(key) {
        Some(id) => block_look(id),
        None => Look {
            pieces: vec![boxed([0.0; 3], [0.3; 3], IRON)],
            form: Form::Small,
            glow: IRON,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::item::Gear;

    #[test]
    fn a_break_tool_glows_in_its_tiers_metal_and_has_a_model() {
        let wood = of(&Stack::Gear(Gear::new("orvale:wood_pickaxe")));
        let iron = of(&Stack::Gear(Gear::new("orvale:iron_shovel")));
        assert_eq!(wood.glow, WOOD_LIGHT);
        assert_eq!(iron.glow, IRON);
        assert!(!iron.pieces.is_empty());
        assert_eq!(iron.form, Form::Tool);
    }

    #[test]
    fn every_block_item_has_a_model_inside_one_block() {
        for (id, def) in blocks::DEFS.iter().enumerate() {
            if item_block(def.name).is_none() {
                continue;
            }
            let look = block_look(id as u8);
            assert!(!look.pieces.is_empty(), "{} has no model", def.name);
            let (lo, hi) = bounds(&look.pieces);
            for i in 0..3 {
                assert!(lo[i] >= -0.56 && hi[i] <= 0.56, "{} is too big", def.name);
            }
        }
    }

    #[test]
    fn every_plant_block_is_drawn_as_a_sprite() {
        for (id, def) in blocks::DEFS.iter().enumerate() {
            if def.shape != Shape::Cross {
                continue;
            }
            let sprite =
                plant_sprite(id as u8).unwrap_or_else(|| panic!("{} has no sprite", def.name));
            assert!(
                sprite_table().iter().any(|s| s.name == sprite),
                "{sprite} is not a sprite"
            );
            assert_eq!(block_look(id as u8).form, Form::Plant, "{}", def.name);
        }
    }

    #[test]
    fn grass_is_a_tuft_not_a_square() {
        let id = blocks::REGISTRY.id_of("grass_tuft").unwrap();
        let look = block_look(id);
        assert_eq!(look.form, Form::Plant);
        // Many small blades, taller than wide at the base.
        assert!(look.pieces.len() > 40);
        let (lo, hi) = bounds(&look.pieces);
        assert!(hi[1] - lo[1] >= 0.8);
    }

    #[test]
    fn materials_and_gear_have_models() {
        for key in [
            "orvale:oak_log",
            "orvale:stick",
            "orvale:sap",
            "orvale:gem_dust",
            "orvale:sapling",
            "orvale:honeycomb",
            "orvale:pearl",
            "orvale:wool",
            "orvale:ember",
            "stone",
            "grass",
        ] {
            assert!(!of_key(key).pieces.is_empty(), "{key}");
        }
        for key in [
            "orvale:oak_axe",
            "orvale:hearth_cloak",
            "orvale:seedling_charm",
            "orvale:wood_helmet",
            "orvale:wood_chestplate",
            "orvale:wood_leggings",
            "orvale:wood_boots",
            "orvale:twine_belt",
            "orvale:bark_gloves",
        ] {
            assert!(!of(&Stack::Gear(Gear::new(key))).pieces.is_empty(), "{key}");
        }
    }
}
