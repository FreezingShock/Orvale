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
//! No textures: every box is one palette colour, made in code from the block art, and the shade side comes from the
//! lighting, as in the world.
use crate::blocks;
use crate::gameplay::action::Action;
use crate::gameplay::inventory::{item_block, Stack};
use crate::gameplay::item::{Armour, Gear, Layer, Trinket};
use crate::gameplay::weapons::Kind;
use crate::item_forge as forge;
use crate::sprites;
use std::sync::OnceLock;
use terrane_core::art::{Art, Pattern, TEXELS};
use terrane_core::art_paint;
use terrane_core::block::BlockId;
use terrane_core::registry::Tool;
use terrane_core::registry::{Material, Shape};

pub type Rgb = [u8; 3];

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

const WOOD: Rgb = [0x8A, 0x6A, 0x4F];
const WOOD_LIGHT: Rgb = [0xC4, 0x9A, 0x62];
const BARK: Rgb = [0x5E, 0x42, 0x3A];
const IRON: Rgb = [0x9A, 0xA3, 0xB5];
const GOLD: Rgb = [0xD9, 0xA4, 0x41];
const EMBER: Rgb = [0xF7, 0xB4, 0x5A];
const SAP: Rgb = [0xE0, 0x9A, 0x2E];
const SAP_LIGHT: Rgb = [0xF5, 0xC8, 0x6A];
const SAP_DEEP: Rgb = [0xB0, 0x6A, 0x1E];
const LEAF: Rgb = [0x6F, 0x8F, 0x3A];
const LEAF_LIGHT: Rgb = [0xA3, 0xB5, 0x52];
const STEM: Rgb = [0x66, 0x44, 0x3A];
const HONEY: Rgb = [0xE8, 0xB0, 0x3A];
const PEARL: Rgb = [0xF2, 0xEE, 0xE6];
const PEARL_SHADE: Rgb = [0xC9, 0xC4, 0xD6];
const HIDE: Rgb = [0x94, 0x6C, 0x4E];
const HIDE_LIGHT: Rgb = [0xAC, 0x84, 0x62];
const LEATHER: Rgb = [0xB0, 0x70, 0x48];
const LEATHER_LIGHT: Rgb = [0xC4, 0x88, 0x5C];
const LEATHER_EDGE: Rgb = [0x7C, 0x4C, 0x4C];
const PAPER: Rgb = [0xF2, 0xE8, 0xD0];
const PAPER_SHADE: Rgb = [0xCC, 0xC2, 0xB4];
const ANTLER_BONE: Rgb = [0xE0, 0xD2, 0xB4];
const ANTLER_DARK: Rgb = [0xA8, 0x98, 0x88];
const BONE: Rgb = [0xEC, 0xE2, 0xC8];
const BONE_SHADE: Rgb = [0xBC, 0xAE, 0x96];
const ROT: Rgb = [0x7E, 0x8C, 0x52];
const ROT_DARK: Rgb = [0x56, 0x64, 0x3C];
const ROT_RAW: Rgb = [0xA8, 0x6C, 0x62];
const TATTER: Rgb = [0x9C, 0x8E, 0x7A];
const TATTER_DARK: Rgb = [0x6C, 0x62, 0x5C];
const TATTER_EDGE: Rgb = [0x7E, 0x6E, 0x7E];
const FEATHER: Rgb = [0xE6, 0xE0, 0xD6];
const FEATHER_SHADE: Rgb = [0xB4, 0xB0, 0xC8];
const FEATHER_RIB: Rgb = [0xC8, 0xB8, 0x98];
const FLINT: Rgb = [0x4A, 0x4E, 0x68];
const FLINT_EDGE: Rgb = [0x8E, 0x94, 0xB0];
const FOX: Rgb = [0xD8, 0x6E, 0x32];
const FOX_LIGHT: Rgb = [0xEA, 0x8C, 0x4A];
const FOX_DARK: Rgb = [0xA8, 0x4E, 0x2E];
const FOX_TIP: Rgb = [0xF2, 0xEC, 0xE0];
const BONE_LIGHT: Rgb = [0xF2, 0xEA, 0xD2];
const WOOL: Rgb = [0xEE, 0xEA, 0xE0];
/// A folded bolt of cloth: cream weave, a shaded fold and a brass-thread stripe.
const CLOTH_BOLT: Rgb = [0xE6, 0xDC, 0xC8];
const CLOTH_FOLD: Rgb = [0xB8, 0xAC, 0xB4];
const CLOTH_THREAD: Rgb = [0xD9, 0xA8, 0x4E];
const WOOL_SHADE: Rgb = [0xC8, 0xC2, 0xB6];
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

/// The sprite a plant block is drawn with, in the world when placed and as its item. Every cross-shaped block in
/// `blocks::DEFS` has one (a test checks).
pub fn plant_sprite(block: BlockId) -> Option<&'static str> {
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
        "rose" => "rose",
        // The flowers that are a block of their own wear the sprite of the same name.
        "daisy_white" => "daisy_white",
        "daisy_pink" => "daisy_pink",
        "aster" => "aster",
        "poppy_orange" => "poppy_orange",
        "heather" => "heather",
        "marigold" => "marigold",
        "sunflower" => "sunflower",
        "lavender" => "lavender",
        "foxglove" => "foxglove",
        "clover" => "clover",
        "yarrow" => "yarrow",
        "bluebell" => "bluebell",
        "fern" => "fern",
        "maple_fern" => "fern_maple",
        "bracken" => "bracken",
        "tall_fern" => "fern_double",
        "tall_maple_fern" => "fern_maple_double",
        "double_tall_grass" => "grass_double",
        "dry_grass" => "grass_dry",
        "red_shrub" => "red_shrub",
        "cherry_petals" => "petal_drift_1",
        "cherry_petals_2" => "petal_drift_2",
        "cherry_petals_3" => "petal_drift_3",
        "cherry_petals_4" => "petal_drift_4",
        "maple_leaf_litter" => "litter_drift_1",
        "maple_leaf_litter_2" => "litter_drift_2",
        "maple_leaf_litter_3" => "litter_drift_3",
        "maple_leaf_litter_4" => "litter_drift_4",
        "moss_carpet" => "moss_mat",
        n => {
            if let Some((crop, stage)) = crate::crops::crop_of_block(n) {
                return Some(crate::crop_models::sprite_name(crop, stage, 0));
            }
            return crate::dyes::carpet_sprite(n);
        }
    })
}

/// The sprite an item model uses for a plant block. Usually the placed sprite; grass uses a fuller tuft for its icon
/// and drop so it reads as grass at 32 pixels, where the sparse short tuft looks like a few green specks.
fn item_sprite(block: BlockId) -> Option<&'static str> {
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
    // A double-tall plant stands two blocks high: its icon shrinks to fit one block, on a grid of its box's side.
    voxel_pieces(&s.voxels, sprites::side_of(s.name, s.grid))
}

/// Voxels on a grid as boxes, centred on the origin, the grid filling one block.
fn voxel_pieces(voxels: &[terrane_core::fine::Voxel], grid: u8) -> Vec<Piece> {
    let cell = 1.0 / grid as f32;
    let mut out: Vec<Piece> = voxels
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
pub(crate) fn centre(pieces: &mut [Piece]) {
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

/// Plates per face: a texel is a plate of 1/16 block, laid inward from the face so the cube keeps its size.
const PLATE: f32 = 1.0 / 16.0;

/// The box of a run of texels `u0..u1` by `v0..v1` on one face (the shader's face order, see `terrane_core::art_paint`).
fn plate_box(face: u8, u0: u32, u1: u32, v0: u32, v1: u32) -> ([f32; 3], [f32; 3]) {
    let t = TEXELS as f32;
    let (fixed, lo, hi, a, b) = match face {
        0 => (0, 0.5 - PLATE, 0.5, 2, 1),
        1 => (0, -0.5, -0.5 + PLATE, 2, 1),
        2 => (1, 0.5 - PLATE, 0.5, 0, 2),
        3 => (1, -0.5, -0.5 + PLATE, 0, 2),
        4 => (2, 0.5 - PLATE, 0.5, 0, 1),
        _ => (2, -0.5, -0.5 + PLATE, 0, 1),
    };
    let mut min = [0.0; 3];
    let mut max = [0.0; 3];
    min[fixed] = lo;
    max[fixed] = hi;
    min[a] = -0.5 + u0 as f32 / t;
    max[a] = -0.5 + u1 as f32 / t;
    min[b] = -0.5 + v0 as f32 / t;
    max[b] = -0.5 + v1 as f32 / t;
    (min, max)
}

/// Whether a cube's art draws a pattern (not one flat colour), so its icon and held model need the texel plates.
fn is_patterned(art: &Art) -> bool {
    [art.top, art.side, art.bottom]
        .iter()
        .any(|&p| p != Pattern::Flat)
}

/// A stair as its material's art: every box face of the bag's form is painted texel by texel with the same painter
/// as a cube face (`art_paint::paint`), one run of texels per plate. A face's texels are its place in the cube, so the
/// step's boards line up with a full block of the same material.
fn stair_pieces(m: usize) -> Vec<Piece> {
    let base = blocks::REGISTRY
        .id_of(crate::blocks::STAIR_BASES[m])
        .expect("stair material");
    let art = crate::block_art::art(base);
    let mut out = Vec::new();
    for bx in crate::stairs::item_boxes() {
        for d in 0..3usize {
            for sign in 0..2usize {
                let face = (2 * d + sign) as u8;
                let at = if sign == 0 { bx[d + 3] } else { bx[d] };
                let (a, b) = match d {
                    0 => (2, 1),
                    1 => (0, 2),
                    _ => (0, 1),
                };
                let (lo_a, hi_a) = (
                    (bx[a] * 16.0).round() as u32,
                    (bx[a + 3] * 16.0).round() as u32,
                );
                let (lo_b, hi_b) = (
                    (bx[b] * 16.0).round() as u32,
                    (bx[b + 3] * 16.0).round() as u32,
                );
                if hi_a <= lo_a || hi_b <= lo_b || bx[d] == bx[d + 3] {
                    continue;
                }
                let (fixed_lo, fixed_hi) = if sign == 0 {
                    (at - PLATE, at)
                } else {
                    (at, at + PLATE)
                };
                for tv in lo_b..hi_b {
                    let mut tu = lo_a;
                    while tu < hi_a {
                        let paint = |u: u32| {
                            let t = art_paint::paint(&art, face, u, tv);
                            (
                                [
                                    (t.rgb[0] * 255.0).round().clamp(0.0, 255.0) as u8,
                                    (t.rgb[1] * 255.0).round().clamp(0.0, 255.0) as u8,
                                    (t.rgb[2] * 255.0).round().clamp(0.0, 255.0) as u8,
                                ],
                                t.glow >= 0.5,
                            )
                        };
                        let first = paint(tu);
                        let mut e = tu + 1;
                        while e < hi_a && paint(e) == first {
                            e += 1;
                        }
                        let mut min = [0.0f32; 3];
                        let mut max = [0.0f32; 3];
                        min[d] = fixed_lo - 0.5;
                        max[d] = fixed_hi - 0.5;
                        min[a] = tu as f32 / 16.0 - 0.5;
                        max[a] = e as f32 / 16.0 - 0.5;
                        min[b] = tv as f32 / 16.0 - 0.5;
                        max[b] = (tv + 1) as f32 / 16.0 - 0.5;
                        out.push(Piece {
                            min,
                            max,
                            rgb: first.0,
                            glow: first.1,
                        });
                        tu = e;
                    }
                }
            }
        }
    }
    out
}

/// A cube block as its world art: each face is a grid of texels, each painted by `terrane_core::art_paint` exactly as
/// the block shader paints it. Runs of one colour are merged into one plate, first along a row, then down the
/// column, so a flat stretch costs one box.
/// Which texel plates a cube shows: its solid art, a glass pane, or one leaf layer (the outer leaves, or the inner
/// layer behind their holes).
#[derive(Clone, Copy, PartialEq)]
enum TexelLayer {
    Solid,
    Glass,
    LeafOuter,
    LeafInner,
}

fn texel_pieces(id: BlockId, layer: TexelLayer) -> Vec<Piece> {
    let art = crate::block_art::art(id);
    let mut out = Vec::new();
    for face in 0..6u8 {
        // A box cannot take two colours, so the corner cubes belong to the top and bottom faces: a side face's top and
        // bottom texel rows are left to them.
        // The z faces also leave their outer columns to the x faces, so the vertical edges have one owner too.
        let side = face / 2 != 1;
        let (row0, row1) = if side { (1, TEXELS - 1) } else { (0, TEXELS) };
        let (col0, col1) = if face >= 4 {
            (1, TEXELS - 1)
        } else {
            (0, TEXELS)
        };
        // None is a hole: no plate there, so what lies behind shows through.
        let mut grid: [[Option<(Rgb, bool)>; 16]; 16] = [[None; 16]; 16];
        for v in row0..row1 {
            for u in col0..col1 {
                let texel = match layer {
                    TexelLayer::Glass => Some((art_paint::glass(art.base, u, v), 0.0)),
                    TexelLayer::Solid => {
                        let t = art_paint::paint(&art, face, u, v);
                        Some((t.rgb, t.glow))
                    }
                    TexelLayer::LeafOuter | TexelLayer::LeafInner => {
                        let inner = layer == TexelLayer::LeafInner;
                        art_paint::leaf(art.base, face, u, v, inner).map(|c| (c, 0.0))
                    }
                };
                let q = |x: f32| (x * 255.0).round().clamp(0.0, 255.0) as u8;
                grid[v as usize][u as usize] =
                    texel.map(|(rgb, glow)| ([q(rgb[0]), q(rgb[1]), q(rgb[2])], glow >= 0.5));
            }
        }
        // Row runs, then extend each run down while the row below has the same run.
        let mut open: Vec<(u32, u32, u32, Rgb, bool)> = Vec::new(); // (u0, u1, v0, colour, glow)
        for v in row0..row1 {
            let mut runs: Vec<(u32, u32, Rgb, bool)> = Vec::new();
            let mut u = col0;
            while u < col1 {
                let Some((c, g)) = grid[v as usize][u as usize] else {
                    u += 1;
                    continue;
                };
                let mut e = u + 1;
                while e < col1 && grid[v as usize][e as usize] == Some((c, g)) {
                    e += 1;
                }
                runs.push((u, e, c, g));
                u = e;
            }
            let mut next_open = Vec::new();
            for (u0, u1, c, g) in runs {
                if let Some(pos) = open
                    .iter()
                    .position(|o| o.0 == u0 && o.1 == u1 && o.3 == c && o.4 == g)
                {
                    let o = open.swap_remove(pos);
                    next_open.push(o);
                } else {
                    next_open.push((u0, u1, v, c, g));
                }
            }
            // Runs left in `open` did not continue: close them.
            for o in open.drain(..) {
                let (min, max) = plate_box(face, o.0, o.1, o.2, v);
                out.push(Piece {
                    min,
                    max,
                    rgb: o.3,
                    glow: o.4,
                });
            }
            open = next_open;
        }
        for o in open {
            let (min, max) = plate_box(face, o.0, o.1, o.2, row1);
            out.push(Piece {
                min,
                max,
                rgb: o.3,
                glow: o.4,
            });
        }
    }
    out
}

/// The model of a cube block, a whole block in size. A patterned block is its world art, texel by texel (see
/// `texel_pieces`); a leaf block is its leaf texels with holes (see `art_paint::leaf`); anything else is one box in
/// its flat colour.
fn cube_pieces(id: BlockId) -> Vec<Piece> {
    let Some(def) = blocks::def(id) else {
        return vec![boxed([0.0; 3], [1.0; 3], [255, 0, 255])];
    };
    // The block palette (block_art), so a held or dropped block matches the placed one.
    let c = crate::block_art::base(id);
    if def.material == Material::Leaf {
        // A leaf block is its leaf texels on the outside, with a second, darker layer set inside, so the holes show
        // depth as they do in the world. The inner layer sits at 0.84 of the block's half size.
        let mut v = texel_pieces(id, TexelLayer::LeafOuter);
        let mut inner = texel_pieces(id, TexelLayer::LeafInner);
        for p in &mut inner {
            p.min = p.min.map(|x| x * 0.84);
            p.max = p.max.map(|x| x * 0.84);
        }
        v.append(&mut inner);
        return v;
    }
    let art = crate::block_art::art(id);
    if def.material == Material::Glass {
        return texel_pieces(id, TexelLayer::Glass);
    }
    if is_patterned(&art) {
        return texel_pieces(id, TexelLayer::Solid);
    }
    vec![piece([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5], c)]
}

/// The model of a block item, a whole block in size.
pub fn block_look(id: BlockId) -> Look {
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
    if let Shape::Slab { top } = shape {
        // A slab is its base block cut at the half: the same model, squashed into the lower or upper half of the cell.
        let mut pieces = cube_pieces(crate::carpentry::art_block(id));
        let lift = if top { 0.5 } else { 0.0 };
        for p in pieces.iter_mut() {
            p.min[1] = (p.min[1] + 0.5) * 0.5 - 0.5 + lift;
            p.max[1] = (p.max[1] + 0.5) * 0.5 - 0.5 + lift;
        }
        return Look {
            pieces,
            form: Form::Block,
            glow,
        };
    }
    if let Some(depth) = crate::snow_layers::depth_of(id).filter(|&d| d < 8) {
        // A snow layer is the snow block squashed to its depth, lying on the floor of the cell.
        let k = f32::from(depth) / 8.0;
        let mut pieces = cube_pieces(crate::carpentry::art_block(id));
        for p in pieces.iter_mut() {
            p.min[1] = (p.min[1] + 0.5) * k - 0.5;
            p.max[1] = (p.max[1] + 0.5) * k - 0.5;
        }
        return Look {
            pieces,
            form: Form::Block,
            glow,
        };
    }
    if let Some((m, _)) = crate::stairs::stair_of(id) {
        // A stair is its bag form (the straight south-facing bottom step), painted with its material's art.
        return Look {
            pieces: stair_pieces(m),
            form: Form::Block,
            glow,
        };
    }
    if let Some((wood, _)) = crate::doors::door_of(id) {
        // A door item is the whole door, held upright.
        return Look {
            pieces: voxel_pieces(&crate::doors::item_voxels(wood), 32),
            form: Form::Plant,
            glow,
        };
    }
    if let Some(stage) = crate::cherry_bush::stage_of(id) {
        // A cherry bush in the hand or an icon is the bush at its stage, upright like a plant.
        return Look {
            pieces: voxel_pieces(&crate::cherry_bush::voxels(stage), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if let Some((k, _)) = crate::saplings::kind_of(id) {
        // A sapling in the hand or an icon is the young tree, upright like a plant, whichever stage the block is.
        return Look {
            pieces: voxel_pieces(
                &crate::saplings::voxels(k, crate::saplings::YOUNG),
                crate::models::GRID,
            ),
            form: Form::Plant,
            glow,
        };
    }
    if crate::sugarcane::is_cane(id) {
        // A sugarcane item is the bladed cane, held upright like a plant.
        return Look {
            pieces: voxel_pieces(&crate::sugarcane::item_voxels(), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if crate::cactus::is_cactus(id) {
        // A cactus item is the capped cactus, held upright like a plant.
        return Look {
            pieces: voxel_pieces(&crate::cactus::item_voxels(), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if let Some((colour, _)) = crate::banners::banner_of(id) {
        // A banner item is the whole hanging banner, both cells and the rod, on a grid twice as fine.
        return Look {
            pieces: voxel_pieces(
                &crate::banners::item_voxels(colour),
                crate::banners::ITEM_GRID,
            ),
            form: Form::Plant,
            glow,
        };
    }
    if let Some((wood, _)) = crate::signs::sign_of(id) {
        // A sign item is a standing sign, held upright.
        return Look {
            pieces: voxel_pieces(&crate::signs::item_voxels(wood), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if let Some((wood, _)) = crate::fence_gates::gate_of(id) {
        // A gate item is the shut gate, held upright like a fence.
        return Look {
            pieces: voxel_pieces(&crate::fence_gates::item_voxels(wood), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if let Some((wood, _)) = crate::trapdoors::trapdoor_of(id) {
        // A trapdoor item is the shut board, shown from above like a slab, so it reads as a hatch and not as a picture.
        return Look {
            pieces: voxel_pieces(&crate::trapdoors::item_voxels(wood), crate::models::GRID),
            form: Form::Block,
            glow,
        };
    }
    if let Some((c, _)) = crate::beds::bed_of(id) {
        // A bed item is the whole bed, both halves end to end, shown from above like a block.
        return Look {
            pieces: voxel_pieces(&crate::beds::item_voxels(c), 32),
            form: Form::Block,
            glow,
        };
    }
    if crate::panes::is_pane(id) {
        // A pane is its post with an arm either side, held upright like a fence.
        return Look {
            pieces: voxel_pieces(&crate::panes::item_voxels(id), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if crate::iron_bars::is_bars(id) {
        // Iron bars are a short grate: three rods and their links, held upright like a fence.
        return Look {
            pieces: voxel_pieces(&crate::iron_bars::item_voxels(), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if crate::chains::is_chain(id) {
        // A chain item is three of its links, upright.
        return Look {
            pieces: voxel_pieces(&crate::chains::item_voxels(), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if crate::models::attach_of(id).is_some() {
        // A lantern is the standing lantern with its knob; the flame stays bright in a dark hand.
        let mut pieces = voxel_pieces(&crate::models::item_voxels(), crate::models::GRID);
        for p in pieces.iter_mut() {
            p.glow = p.rgb == crate::models::CORE;
        }
        return Look {
            pieces,
            form: Form::Plant,
            glow,
        };
    }
    if let Some(i) = crate::carpentry::fence_index(id) {
        // A fence is its post with a rail either side, held upright like a plant.
        return Look {
            pieces: voxel_pieces(&crate::carpentry::item_voxels(i), crate::models::GRID),
            form: Form::Plant,
            glow,
        };
    }
    if shape == Shape::Model {
        // A model block (the lantern) is its own fine-voxel model, held upright. The flame behind the glass is drawn
        // unlit, so it stays bright in a dark hand and in the dark.
        if let Some(name) = crate::models::sprite_of(id) {
            let mut pieces = sprite_pieces(name);
            if !pieces.is_empty() {
                for p in pieces.iter_mut() {
                    p.glow = p.rgb == crate::models::CORE;
                }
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
        // A dye is a corked glass bottle in its colour (`DYE_CONTAINER`; Nate chose bottles over pouches, 13 Dec).
        k if crate::dyes::of_dye(k).is_some() => {
            let i = crate::dyes::COLOURS.iter().position(|c| c.dye == k)?;
            let base = crate::dyes::rgb(i);
            small(dye_container(DYE_CONTAINER, base), base)
        }
        "orvale:hearth_mark" => small(forge::coin(), GOLD),
        "orvale:iron_ingot" => ingot_look(3),
        "orvale:gold_ingot" => small(forge::ingot(&forge::GOLD), GOLD),
        "orvale:sunbrass_ingot" => ingot_look(4),
        "orvale:azure_steel_ingot" => ingot_look(5),
        "orvale:glow_steel_ingot" => ingot_look(6),
        "orvale:rime_diamond_ingot" => ingot_look(7),
        "orvale:verdant_ingot" => ingot_look(8),
        "orvale:iron_bars" => small(forge::bars(forge::swatch(3)), IRON),
        "orvale:gold_bars" => small(forge::bars(&forge::GOLD), GOLD),
        "orvale:coal" | "orvale:coal_lump" => small(
            forge::lump(
                3,
                [
                    [0x2A, 0x26, 0x38],
                    [0x3A, 0x34, 0x48],
                    [0x4E, 0x48, 0x60],
                    [0x9A, 0x94, 0xB8],
                ],
                None,
            ),
            [0x4E, 0x48, 0x60],
        ),
        "orvale:lapis_lazuli" => small(
            forge::lump(
                7,
                [
                    [0x1E, 0x2A, 0x78],
                    [0x2E, 0x40, 0xA8],
                    [0x4A, 0x60, 0xD0],
                    [0x8A, 0xA0, 0xFF],
                ],
                Some(([0xF0, 0xC8, 0x60], false, 0.08)),
            ),
            [0x4A, 0x60, 0xD0],
        ),
        "orvale:diamond" => small(
            forge::brilliant(
                [
                    [0x3A, 0x88, 0xC0],
                    [0x6C, 0xC4, 0xE8],
                    [0xB0, 0xEC, 0xFA],
                    [0xFF, 0xFF, 0xFF],
                ],
                [0xC8, 0xFC, 0xFF],
            ),
            [0x9F, 0xE6, 0xF6],
        ),
        "orvale:emerald" => small(
            forge::crystal(
                [
                    [0x1A, 0x70, 0x40],
                    [0x2F, 0xB0, 0x60],
                    [0x62, 0xE0, 0x90],
                    [0xC0, 0xFF, 0xD8],
                ],
                [0x9C, 0xFF, 0xC8],
            ),
            [0x4C, 0xE0, 0x88],
        ),
        "orvale:xp_bottle" => small(
            forge::flask([
                [0x2E, 0x9A, 0x62],
                [0x5C, 0xD8, 0x8E],
                [0x9C, 0xF6, 0xBC],
                [0xE4, 0xFF, 0xEE],
            ]),
            [0x7F, 0xE3, 0xA0],
        ),
        "orvale:redspark_dust" => small(
            forge::pile(
                5,
                [
                    [0x7A, 0x1E, 0x1E],
                    [0xA8, 0x2A, 0x26],
                    [0xD8, 0x40, 0x2E],
                    [0xF0, 0x60, 0x40],
                ],
                [0xFF, 0x7A, 0x4A],
                0.18,
            ),
            [0xFF, 0x6A, 0x3A],
        ),
        "orvale:gem_dust" => small(
            forge::pile(
                9,
                [
                    [0xC0, 0x8A, 0x2A],
                    [0xE0, 0xB0, 0x40],
                    [0xF5, 0xD0, 0x60],
                    [0xFF, 0xE8, 0x90],
                ],
                [0xFF, 0xF0, 0xA0],
                0.35,
            ),
            [0xFF, 0xE0, 0x70],
        ),
        "orvale:oak_log" => small(forge::log(), WOOD),
        "orvale:bucket" => Look {
            pieces: forge::bucket(false),
            form: Form::Tool,
            glow: [0x9A, 0xA8, 0xB8],
        },
        "orvale:water_bucket" => Look {
            pieces: forge::bucket(true),
            form: Form::Tool,
            glow: [0x3C, 0x8C, 0xBE],
        },
        k if crate::bow::arrow_def(k).is_some() => {
            let head = crate::bow::arrow_def(key).map_or([0x9A, 0x96, 0xA8], |a| a.head);
            Look {
                pieces: forge::arrow(head),
                form: Form::Tool,
                glow: head,
            }
        }
        "orvale:fishing_rod" => Look {
            pieces: forge::fishing_rod(),
            form: Form::Tool,
            glow: [0xE8, 0x5A, 0x4A],
        },
        k if crate::fishing::fish_of(k).is_some() => {
            let f = crate::fishing::fish_of(k).expect("checked");
            small(
                forge::fish(f.body, f.belly, f.fin, crate::fishing::is_cooked(k)),
                f.body,
            )
        }
        k if crate::creatures::egg::kind_of(k).is_some() => {
            let c =
                crate::creatures::egg::colours(crate::creatures::egg::kind_of(k).expect("checked"));
            small(forge::spawn_egg(c.shell, c.accent), c.accent)
        }
        k if crate::cooking::is_knife(k) => {
            let (sw, glow) = forge::knife_swatch(k);
            Look {
                pieces: forge::knife(&sw),
                form: Form::Tool,
                glow,
            }
        }
        "orvale:shears" => Look {
            pieces: forge::shears(),
            form: Form::Tool,
            glow: IRON,
        },
        "orvale:flint_and_steel" => Look {
            pieces: forge::flint_and_steel(),
            form: Form::Tool,
            glow: [0xFF, 0xB4, 0x4A],
        },
        "orvale:stick" => Look {
            pieces: forge::stick(),
            form: Form::Tool,
            glow: [0xA8, 0x7B, 0x4B],
        },
        // A tied sheaf of golden stalks, so the item never reads as the single plant the crop block draws.
        "orvale:wheat" => small(forge::wheat_sheaf(), [0xEE, 0xBC, 0x44]),
        "orvale:wheat_seeds" => small(forge::seed_pouch(), [0xF2, 0xC2, 0x4A]),
        // Barley: a nodding, bearded sheaf bound in dusk blue, and its seeds in a grey linen pouch.
        "orvale:barley" => small(forge::barley_sheaf(), [0xE8, 0xA6, 0x48]),
        "orvale:barley_seeds" => small(forge::barley_seed_pouch(), [0xDE, 0xC4, 0x7A]),
        // Rice: a golden sheaf with bowed panicles, and its seeds in a pale pouch with a green cord.
        "orvale:rice" => small(forge::rice_sheaf(), [0xE8, 0xBE, 0x4C]),
        "orvale:rice_seeds" => small(forge::rice_seed_pouch(), [0xF2, 0xEA, 0xC8]),
        // Corn: a husked ear with silk, and its seeds in a tan pouch with a gold cord.
        "orvale:corn" => small(forge::corn_cob(), [0xF8, 0xCE, 0x3A]),
        "orvale:corn_seeds" => small(forge::corn_seed_pouch(), [0xD2, 0xB0, 0x72]),
        // Onion: a papery gold bulb with a green tuft, and its seeds in a grey-brown pouch with a green cord.
        "orvale:onion" => small(forge::onion(), [0xE8, 0xB0, 0x5C]),
        "orvale:onion_seeds" => small(forge::onion_seed_pouch(), [0xB8, 0xA8, 0x88]),
        // The root crops: an orange carrot with its green tuft, and a lumpy tan potato.
        "orvale:carrot" => small(forge::carrot(), [0xFA, 0xA6, 0x48]),
        "orvale:potato" => small(forge::potato(), [0xEC, 0xCA, 0x88]),
        "orvale:golden_carrot" => small(forge::golden_carrot(), [0xFC, 0xD8, 0x54]),
        "orvale:baked_potato" => small(forge::baked_potato(), [0xC4, 0x8E, 0x4C]),
        "orvale:carrot_cake_slice" => small(forge::carrot_cake_slice(), [0xEC, 0xA2, 0x58]),
        "orvale:cherry_pie_slice" => small(forge::cherry_pie_slice(), [0xC8, 0x32, 0x4C]),
        "orvale:wheat_pretzel" => small(forge::wheat_pretzel(), [0xCC, 0x86, 0x3E]),
        "orvale:honey_biscuit" => small(forge::honey_biscuit(), [0xF2, 0xC4, 0x4A]),
        "orvale:wheat_flour" => small(forge::wheat_flour_sack(), [0xF2, 0xDC, 0xA8]),
        "orvale:barley_flour" => small(forge::barley_flour_sack(), [0xDC, 0xCE, 0xB4]),
        "orvale:wheat_bread" => small(forge::wheat_bread(), [0xE8, 0xAE, 0x58]),
        "orvale:barley_bread" => small(forge::barley_bread(), [0xB8, 0x8A, 0x58]),
        // Two dark red cherries on stalks that meet at a leaf, in fine voxels like the bush they grow on.
        "orvale:apple" => small(
            voxel_pieces(&crate::orchard::apple_voxels(), crate::models::GRID),
            [0xBA, 0x34, 0x3C],
        ),
        "orvale:pear" => small(
            voxel_pieces(&crate::orchard::pear_voxels(), crate::models::GRID),
            [0xB2, 0xBA, 0x48],
        ),
        "orvale:cherry" => small(
            voxel_pieces(&crate::cherry_bush::cherry_voxels(), crate::models::GRID),
            [0xCE, 0x46, 0x52],
        ),
        "orvale:fertilizer" => small(
            forge::lump(
                11,
                [
                    [0x2E, 0x4A, 0x22],
                    [0x46, 0x6C, 0x32],
                    [0x66, 0x8E, 0x48],
                    [0xB8, 0xD8, 0x86],
                ],
                None,
            ),
            [0x66, 0x8E, 0x48],
        ),
        "orvale:sap" => small(
            forge::drop_of([SAP_DEEP, SAP, SAP_LIGHT, [0xFF, 0xF0, 0xC0]]),
            SAP,
        ),
        "orvale:honeycomb" => small(forge::honeycomb(), HONEY),
        "orvale:pearl" => small(
            forge::ball(
                3.5,
                [PEARL_SHADE, [0xE0, 0xDA, 0xE6], PEARL, [0xFF, 0xFD, 0xF8]],
            ),
            PEARL,
        ),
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
        "orvale:cloth" => small(
            vec![
                // Three folded layers stacked, each a shade darker at its fold, with a thread stripe across the top.
                boxed([0.0, -0.18, 0.0], [0.66, 0.12, 0.46], CLOTH_FOLD),
                boxed([0.0, -0.06, 0.0], [0.62, 0.12, 0.44], CLOTH_BOLT),
                boxed([0.0, 0.06, 0.0], [0.58, 0.12, 0.42], CLOTH_FOLD),
                boxed([0.0, 0.17, 0.0], [0.54, 0.1, 0.4], CLOTH_BOLT),
                boxed([0.0, 0.23, 0.0], [0.12, 0.03, 0.41], CLOTH_THREAD),
            ],
            CLOTH_BOLT,
        ),
        "orvale:hide" => small(
            vec![
                boxed([0.0, 0.0, 0.0], [0.62, 0.1, 0.5], HIDE),
                boxed([0.0, 0.08, 0.0], [0.5, 0.06, 0.38], HIDE_LIGHT),
                boxed([-0.3, -0.04, 0.2], [0.14, 0.1, 0.14], HIDE),
                boxed([0.3, -0.04, -0.2], [0.14, 0.1, 0.14], HIDE),
            ],
            HIDE,
        ),
        // Ground bone: a pale heap, like fertilizer's lump but white.
        "orvale:bone_meal" => small(
            forge::lump(
                17,
                [
                    [0xA8, 0x9C, 0x84],
                    [0xC8, 0xBC, 0xA0],
                    [0xE6, 0xDE, 0xC6],
                    [0xFA, 0xF6, 0xE8],
                ],
                None,
            ),
            BONE_LIGHT,
        ),
        // A rack of two beams in a V, each stepped outward with a tine or two, on a dark burr: wide enough to fill
        // an icon like a block does.
        "orvale:antler" => small(
            vec![
                boxed([0.0, -0.34, 0.0], [0.2, 0.1, 0.12], ANTLER_DARK),
                boxed([-0.08, -0.22, 0.0], [0.12, 0.16, 0.1], ANTLER_DARK),
                boxed([0.08, -0.22, 0.0], [0.12, 0.16, 0.1], ANTLER_DARK),
                boxed([-0.16, -0.08, 0.0], [0.1, 0.16, 0.1], ANTLER_BONE),
                boxed([-0.24, 0.08, 0.0], [0.1, 0.18, 0.1], ANTLER_BONE),
                boxed([-0.3, 0.26, 0.0], [0.1, 0.18, 0.1], ANTLER_BONE),
                boxed([-0.4, 0.14, 0.0], [0.14, 0.08, 0.08], ANTLER_BONE),
                boxed([-0.14, 0.2, 0.0], [0.08, 0.2, 0.08], ANTLER_BONE),
                boxed([0.16, -0.08, 0.0], [0.1, 0.16, 0.1], ANTLER_BONE),
                boxed([0.24, 0.08, 0.0], [0.1, 0.18, 0.1], ANTLER_BONE),
                boxed([0.3, 0.26, 0.0], [0.1, 0.18, 0.1], ANTLER_BONE),
                boxed([0.4, 0.14, 0.0], [0.14, 0.08, 0.08], ANTLER_BONE),
                boxed([0.14, 0.2, 0.0], [0.08, 0.2, 0.08], ANTLER_BONE),
            ],
            ANTLER_BONE,
        ),
        // A long shaft with two knuckles at each end, lit on top and shaded under.
        "orvale:bone" => small(
            vec![
                boxed([0.0, 0.0, 0.0], [0.62, 0.12, 0.12], BONE),
                boxed([0.0, -0.06, 0.0], [0.58, 0.04, 0.1], BONE_SHADE),
                boxed([-0.38, 0.08, 0.0], [0.16, 0.16, 0.16], BONE),
                boxed([-0.38, -0.08, 0.0], [0.16, 0.16, 0.16], BONE_SHADE),
                boxed([0.38, 0.08, 0.0], [0.16, 0.16, 0.16], BONE),
                boxed([0.38, -0.08, 0.0], [0.16, 0.16, 0.16], BONE_SHADE),
            ],
            BONE,
        ),
        // A ragged lump of spoiled meat: a sickly green slab, darker rot patches and a raw pink tear.
        "orvale:rotting_flesh" => small(
            vec![
                boxed([0.0, -0.04, 0.0], [0.54, 0.14, 0.38], ROT_DARK),
                boxed([0.02, 0.06, 0.0], [0.5, 0.14, 0.34], ROT),
                boxed([-0.22, 0.12, 0.12], [0.16, 0.08, 0.12], ROT_DARK),
                boxed([0.16, 0.14, -0.08], [0.2, 0.06, 0.14], ROT_RAW),
                boxed([0.3, 0.02, 0.14], [0.1, 0.1, 0.1], ROT),
                boxed([-0.32, 0.0, -0.14], [0.08, 0.1, 0.1], ROT_DARK),
            ],
            ROT,
        ),
        // A worn linen scrap: a flat sheet with two dark stripes, a blue-purple hem and frayed tabs along the
        // bottom.
        "orvale:tattered_cloth" => small(
            vec![
                boxed([0.0, 0.04, 0.0], [0.56, 0.52, 0.06], TATTER),
                boxed([0.0, 0.16, 0.02], [0.56, 0.06, 0.06], TATTER_DARK),
                boxed([0.0, -0.04, 0.02], [0.56, 0.04, 0.06], TATTER_DARK),
                boxed([0.0, 0.31, 0.0], [0.56, 0.06, 0.08], TATTER_EDGE),
                boxed([-0.2, -0.26, 0.0], [0.1, 0.1, 0.06], TATTER),
                boxed([0.02, -0.28, 0.0], [0.12, 0.14, 0.06], TATTER),
                boxed([0.22, -0.25, 0.0], [0.08, 0.08, 0.06], TATTER),
                boxed([0.24, 0.1, 0.0], [0.08, 0.1, 0.08], TATTER_DARK),
            ],
            TATTER,
        ),
        // A feather: a pale quill with a vane that curves to a point, split by a darker rib.
        "orvale:feather" => small(
            vec![
                boxed([0.0, -0.36, 0.0], [0.05, 0.16, 0.05], FEATHER_RIB),
                boxed([0.0, -0.18, 0.0], [0.05, 0.28, 0.05], FEATHER_RIB),
                boxed([0.0, 0.0, 0.0], [0.26, 0.2, 0.05], FEATHER),
                boxed([0.02, 0.18, 0.0], [0.3, 0.2, 0.05], FEATHER),
                boxed([0.05, 0.34, 0.0], [0.2, 0.16, 0.05], FEATHER),
                boxed([0.08, 0.46, 0.0], [0.1, 0.1, 0.05], FEATHER_SHADE),
                boxed([-0.1, 0.1, 0.0], [0.08, 0.3, 0.04], FEATHER_SHADE),
            ],
            FEATHER,
        ),
        // A chip of flint: a dark blue-grey shard with a pale chipped edge.
        "orvale:flint" => small(
            vec![
                boxed([0.0, -0.1, 0.0], [0.42, 0.3, 0.26], FLINT),
                boxed([0.04, 0.14, 0.0], [0.3, 0.2, 0.22], FLINT),
                boxed([0.08, 0.3, 0.0], [0.16, 0.14, 0.16], FLINT),
                boxed([-0.2, -0.1, 0.0], [0.06, 0.26, 0.2], FLINT_EDGE),
                boxed([0.1, 0.2, 0.12], [0.1, 0.14, 0.04], FLINT_EDGE),
            ],
            FLINT_EDGE,
        ),
        // A fox's brush: thick at the root, bellied in the middle, ending in a white tip.
        "orvale:fox_tail" => small(
            vec![
                boxed([-0.14, -0.34, 0.0], [0.18, 0.2, 0.18], FOX),
                boxed([-0.08, -0.14, 0.0], [0.28, 0.24, 0.26], FOX),
                boxed([0.0, 0.08, 0.0], [0.34, 0.26, 0.3], FOX_LIGHT),
                boxed([0.1, 0.28, 0.0], [0.3, 0.22, 0.26], FOX),
                boxed([0.18, 0.44, 0.0], [0.2, 0.18, 0.18], FOX_TIP),
                boxed([-0.08, -0.04, 0.0], [0.08, 0.36, 0.2], FOX_DARK),
            ],
            FOX,
        ),
        // Leather: a flat tanned panel, warm brown with a darker edge stitched along one side.
        "orvale:leather" => small(
            vec![
                boxed([0.0, 0.0, 0.0], [0.6, 0.08, 0.5], LEATHER_EDGE),
                boxed([0.0, 0.05, 0.0], [0.54, 0.06, 0.44], LEATHER),
                boxed([-0.1, 0.09, 0.0], [0.3, 0.03, 0.3], LEATHER_LIGHT),
                boxed([0.24, 0.09, 0.0], [0.04, 0.03, 0.34], LEATHER_EDGE),
            ],
            LEATHER,
        ),
        // Paper: a pale sheet with a curled corner, over a second sheet a little askew.
        "orvale:paper" => small(
            vec![
                boxed([0.04, -0.02, 0.03], [0.5, 0.05, 0.5], PAPER_SHADE),
                boxed([0.0, 0.03, 0.0], [0.5, 0.05, 0.5], PAPER),
                boxed([0.22, 0.08, 0.22], [0.1, 0.06, 0.1], PAPER_SHADE),
            ],
            PAPER,
        ),
        "orvale:raw_venison" => meat([0xB8, 0x54, 0x62], [0xE6, 0xD6, 0xC8], [0x8E, 0x3C, 0x50]),
        "orvale:cooked_venison" => meat([0x9A, 0x62, 0x3E], [0xD8, 0xBE, 0x92], [0x6E, 0x42, 0x32]),
        "orvale:raw_rabbit" => meat([0xE0, 0x8C, 0x8C], [0xF0, 0xE4, 0xD8], [0xB8, 0x66, 0x72]),
        "orvale:cooked_rabbit" => meat([0xC8, 0x92, 0x58], [0xEC, 0xD4, 0xA4], [0x92, 0x62, 0x44]),
        "orvale:raw_chicken" => meat([0xEC, 0xB4, 0xA6], [0xF4, 0xEA, 0xDC], [0xC8, 0x82, 0x84]),
        "orvale:cooked_chicken" => meat([0xD8, 0xA4, 0x62], [0xF0, 0xDC, 0xB0], [0xA2, 0x6E, 0x46]),
        "orvale:raw_mutton" => meat([0xC4, 0x5C, 0x6E], [0xEE, 0xE2, 0xD4], [0x96, 0x40, 0x58]),
        "orvale:cooked_mutton" => meat([0x8C, 0x5A, 0x40], [0xD0, 0xB4, 0x8C], [0x62, 0x3C, 0x34]),
        "orvale:raw_pork" => meat([0xEC, 0x9A, 0xA0], [0xF6, 0xE6, 0xDC], [0xC8, 0x6E, 0x80]),
        "orvale:cooked_pork" => meat([0xC0, 0x84, 0x5A], [0xE8, 0xC8, 0xA0], [0x8E, 0x58, 0x44]),
        // An egg: an oval shell, paler at the top, with a soft shade down one side.
        "orvale:egg" => small(
            vec![
                boxed([0.0, -0.16, 0.0], [0.2, 0.1, 0.2], [0xC4, 0xA6, 0x8E]),
                boxed([0.0, -0.06, 0.0], [0.3, 0.14, 0.3], [0xE0, 0xC4, 0xA8]),
                boxed([0.0, 0.08, 0.0], [0.34, 0.16, 0.34], [0xF0, 0xDA, 0xBE]),
                boxed([0.0, 0.2, 0.0], [0.28, 0.1, 0.28], [0xF8, 0xE8, 0xD0]),
                boxed([0.0, 0.29, 0.0], [0.16, 0.06, 0.16], [0xFC, 0xF0, 0xDC]),
            ],
            [0xF0, 0xDA, 0xBE],
        ),
        "orvale:ember" => small(forge::ember(), EMBER_HOT),
        _ => return None,
    })
}

/// A tool for `action`: a handle up the middle, a head across the top in the action's shape.
/// The head colour of a break tool by its tier: wood 1 (the handle's wood), stone 2, iron 3.
fn tier_metal(tier: u8) -> Rgb {
    let sw = forge::swatch(tier);
    sw.glow.unwrap_or(sw.light)
}

/// The key of a gear piece's item, or an empty string for an unknown key.
fn def_key(gear: &Gear) -> &str {
    gear.def().map_or("", |d| d.key)
}

/// An armour set's tier, so a set is forged in the same metal as that tier's tools: wood 1 up to Verdant 8.
fn set_tier(item_key: &str) -> u8 {
    match super::gameplay::sets::set_of(item_key).map(|s| s.key) {
        Some("slate") => 2,
        Some("forgeplate") => 3,
        Some("sunbrass") => 4,
        Some("azure") => 5,
        Some("glow_steel") => 6,
        Some("rime") => 7,
        Some("verdant") => 8,
        _ => 1,
    }
}

/// A cast ingot in its tier's metal, its drop halo in the tier's glow.
fn ingot_look(tier: u8) -> Look {
    let sw = forge::swatch(tier);
    small(forge::ingot(sw), sw.glow.unwrap_or(sw.base))
}

/// A small model held in the palm.
/// A cut of meat: a thick slab with a bone knob at one end and a darker underside (`flesh`, `bone`, `shade`).
fn meat(flesh: Rgb, bone: Rgb, shade: Rgb) -> Look {
    small(
        vec![
            boxed([0.0, -0.06, 0.0], [0.5, 0.12, 0.34], shade),
            boxed([0.0, 0.06, 0.0], [0.52, 0.16, 0.36], flesh),
            boxed([0.02, 0.18, 0.02], [0.34, 0.06, 0.22], flesh),
            boxed([-0.34, 0.04, 0.0], [0.2, 0.1, 0.1], bone),
            boxed([-0.46, 0.04, 0.06], [0.08, 0.14, 0.14], bone),
        ],
        flesh,
    )
}

/// What a dye item is drawn as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DyeContainer {
    /// A drawstring cloth pouch dyed in the colour.
    Pouch,
    /// A corked glass bottle full of the colour.
    Bottle,
}

/// The container every dye item uses.
pub const DYE_CONTAINER: DyeContainer = DyeContainer::Bottle;

/// `base` pulled toward `t` by `f`.
fn toward(base: Rgb, t: Rgb, f: f32) -> Rgb {
    let m = |j: usize| (base[j] as f32 + (t[j] as f32 - base[j] as f32) * f).round() as u8;
    [m(0), m(1), m(2)]
}

/// A dye's model: shades lean to blue-purple, never black.
pub fn dye_container(kind: DyeContainer, base: Rgb) -> Vec<Piece> {
    let deep = toward(base, [0x3A, 0x34, 0x58], 0.38);
    let light = toward(base, [0xFF, 0xF4, 0xE0], 0.28);
    let shine = toward(base, [0xFF, 0xFF, 0xFF], 0.6);
    match kind {
        DyeContainer::Pouch => {
            const CORD: Rgb = [0xC8, 0xA8, 0x70];
            const CORD_D: Rgb = [0x8E, 0x70, 0x4A];
            const TAG: Rgb = [0xEE, 0xE2, 0xC4];
            vec![
                // The sack: a wide belly, a round shoulder, a gathered neck and a ruffled mouth.
                boxed([0.0, -0.22, 0.0], [0.46, 0.12, 0.40], deep),
                boxed([0.0, -0.10, 0.0], [0.56, 0.16, 0.48], base),
                boxed([0.0, 0.05, 0.0], [0.58, 0.16, 0.50], base),
                boxed([0.0, 0.18, 0.0], [0.46, 0.12, 0.40], light),
                boxed([0.0, 0.27, 0.0], [0.26, 0.08, 0.24], base),
                // The drawstring, wound twice with two loose ends, and the ruffle above it.
                boxed([0.0, 0.25, 0.0], [0.32, 0.04, 0.30], CORD),
                boxed([0.0, 0.31, 0.0], [0.38, 0.07, 0.34], light),
                boxed([0.0, 0.35, 0.0], [0.30, 0.04, 0.26], base),
                boxed([0.17, 0.19, 0.12], [0.04, 0.10, 0.04], CORD_D),
                boxed([0.19, 0.14, 0.14], [0.04, 0.06, 0.04], CORD),
                // A cream tag on the belly, a fleck of the colour on it, and a highlight on the shoulder.
                boxed([0.0, -0.06, 0.25], [0.22, 0.16, 0.02], TAG),
                boxed([0.0, -0.06, 0.26], [0.10, 0.08, 0.02], base),
                boxed([-0.17, 0.12, 0.2], [0.10, 0.08, 0.08], shine),
            ]
        }
        DyeContainer::Bottle => {
            const GLASS: Rgb = [0xC8, 0xD6, 0xF0];
            const GLASS_SHINE: Rgb = [0xF4, 0xFA, 0xFF];
            const CORK: Rgb = [0x8A, 0x5E, 0x3A];
            const CORK_TOP: Rgb = [0xAE, 0x7E, 0x52];
            vec![
                // A squat, wide-shouldered bottle: the colour fills it to the neck, glass rim round it.
                boxed([0.0, -0.20, 0.0], [0.46, 0.10, 0.40], deep),
                boxed([0.0, -0.10, 0.0], [0.50, 0.12, 0.44], base),
                boxed([0.0, 0.02, 0.0], [0.50, 0.14, 0.44], base),
                boxed([0.0, 0.14, 0.0], [0.40, 0.10, 0.34], light),
                boxed([0.0, 0.0, 0.0], [0.54, 0.04, 0.48], GLASS),
                boxed([0.0, 0.20, 0.0], [0.44, 0.03, 0.38], GLASS),
                boxed([0.0, 0.27, 0.0], [0.20, 0.12, 0.20], GLASS),
                boxed([0.0, 0.26, 0.0], [0.12, 0.10, 0.12], light),
                boxed([0.0, 0.36, 0.0], [0.24, 0.05, 0.24], GLASS_SHINE),
                boxed([0.0, 0.42, 0.0], [0.18, 0.08, 0.18], CORK),
                boxed([0.0, 0.47, 0.0], [0.14, 0.03, 0.14], CORK_TOP),
                // The highlight streak down the upper left, and a bright fleck of the colour.
                boxed([-0.2, 0.0, 0.2], [0.05, 0.30, 0.04], GLASS_SHINE),
                boxed([-0.12, 0.08, 0.2], [0.06, 0.10, 0.04], shine),
            ]
        }
    }
}

fn small(pieces: Vec<Piece>, glow: Rgb) -> Look {
    Look {
        pieces,
        form: Form::Small,
        glow,
    }
}

/// A break tool: a handle with a head in its tier's metal. The head's shape says the class: a pick's bar, an axe's
/// blade, a shovel's spade.
fn break_pieces(class: Tool, tier: u8) -> Vec<Piece> {
    match class {
        Tool::Pick | Tool::Hand => forge::pickaxe(tier),
        Tool::Axe => forge::axe(tier),
        Tool::Shovel => forge::shovel(tier),
        Tool::Hoe => forge::hoe(tier),
    }
}

/// A press tool for `action`, in the forge style. A sword is its tier's sword; the others are fixed metals.
fn tool_pieces(action: Action, tier: u8) -> Vec<Piece> {
    match action {
        Action::Chop => forge::axe(tier),
        Action::Mine => forge::pickaxe(tier),
        Action::Forage => forge::sickle(),
        Action::Fight => forge::sword(tier),
        Action::Craft => forge::hammer(),
        Action::Fish => vec![
            // A rod: long and thin, with a line and a float.
            boxed([0.0, 0.0, 0.0], [0.05, 1.0, 0.05], WOOD),
            boxed([0.07, 0.3, 0.0], [0.02, 0.36, 0.02], [0xE8, 0xD9, 0xA8]),
            boxed([0.07, 0.1, 0.0], [0.07, 0.07, 0.07], [0xC8, 0x3A, 0x32]),
        ],
    }
}

/// Whether a held hoe or axe is drawn with its head on the other side of the handle. Only the hand changes: the icon
/// and the bag keep the head as the forge draws it (Nate, 8 Dec: the held hoe and axe faced the wrong way).
pub fn holds_mirrored(stack: &Stack) -> bool {
    matches!(stack, Stack::Gear(gear) if matches!(
        gear.def().map(|d| d.layer),
        Some(Layer::Break(Tool::Hoe | Tool::Axe)) | Some(Layer::Tool(Action::Chop))
    ))
}

/// The model of any bag stack.
pub fn of(stack: &Stack) -> Look {
    match stack {
        Stack::Material { key, .. } => of_key(key),
        Stack::Gear(gear) => match gear.def().map(|d| d.layer) {
            Some(Layer::Tool(action)) => {
                let tier = gear.def().map_or(1, |d| d.tier);
                let pieces = match (action, crate::gameplay::weapons::kind_of(def_key(gear))) {
                    (Action::Fight, Kind::Spear) => forge::spear(tier),
                    _ => tool_pieces(action, tier),
                };
                Look {
                    pieces,
                    form: Form::Tool,
                    glow: if action == Action::Fight {
                        tier_metal(tier)
                    } else {
                        IRON
                    },
                }
            }
            Some(Layer::Break(class)) => {
                let tier = gear.def().map_or(1, |d| d.tier);
                Look {
                    pieces: break_pieces(class, tier),
                    form: Form::Tool,
                    glow: tier_metal(tier),
                }
            }
            Some(Layer::Accessory(_)) if crate::equipment_forge::look(gear.item).is_some() => {
                crate::equipment_forge::look(gear.item).expect("checked by the guard")
            }
            Some(Layer::Companion) => crate::companion_forge::look(gear.item).unwrap_or(Look {
                pieces: vec![boxed([0.0; 3], [0.3; 3], GOLD)],
                form: Form::Small,
                glow: GOLD,
            }),
            Some(Layer::Book) => crate::book_forge::look(gear),
            Some(Layer::Bow) => {
                let look = crate::bow::def(gear.item).map_or(crate::bow::OAK_BOW.look, |b| b.look);
                Look {
                    pieces: forge::bow(&look),
                    form: Form::Tool,
                    glow: look.wood,
                }
            }
            Some(Layer::Talisman) => crate::talisman_forge::look(gear.item).unwrap_or(Look {
                pieces: vec![boxed([0.0; 3], [0.3; 3], GOLD)],
                form: Form::Small,
                glow: GOLD,
            }),
            Some(Layer::Armour(piece)) => {
                let tier = set_tier(def_key(gear));
                let leather = crate::gameplay::sets::set_of(def_key(gear))
                    .is_some_and(|s| s.key == "leather");
                let slot = match piece {
                    Armour::Helmet => 0,
                    Armour::Chestplate => 1,
                    Armour::Leggings => 2,
                    Armour::Boots => 3,
                };
                Look {
                    pieces: if leather {
                        forge::leather_armour(slot)
                    } else {
                        forge::armour(slot, tier)
                    },
                    // Flat and upright, so its front-on silhouette reads, as a plant's does.
                    form: Form::Plant,
                    glow: if leather {
                        forge::LEATHER.light
                    } else {
                        tier_metal(tier)
                    },
                }
            }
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

/// The model of a material key: its block if it is one, else its own shape.
pub fn of_key(key: &str) -> Look {
    // An item that puts a block down is drawn as that block, so the hand, the icon and the world agree (a log in the
    // hand is the trunk block it places).
    // The one exception: a cherry plants a young bush but is held as the cherry, like a seed.
    if key == crate::cherry_bush::CHERRY {
        if let Some(look) = material_look(key) {
            return look;
        }
    }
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
    use terrane_core::art::Pattern;

    #[test]
    fn a_break_tool_glows_in_its_tiers_metal_and_has_a_model() {
        let wood = of(&Stack::Gear(Gear::new("orvale:wood_pickaxe")));
        let iron = of(&Stack::Gear(Gear::new("orvale:iron_shovel")));
        assert_eq!(wood.glow, forge::swatch(1).light);
        assert_eq!(iron.glow, forge::swatch(3).light);
        assert!(!iron.pieces.is_empty());
        assert_eq!(iron.form, Form::Tool);
    }

    #[test]
    fn every_block_item_has_a_model_inside_one_block() {
        for (id, def) in blocks::DEFS.iter().enumerate() {
            if item_block(def.name).is_none() {
                continue;
            }
            let look = block_look(id as BlockId);
            assert!(!look.pieces.is_empty(), "{} has no model", def.name);
            let (lo, hi) = bounds(&look.pieces);
            for i in 0..3 {
                assert!(lo[i] >= -0.56 && hi[i] <= 0.56, "{} is too big", def.name);
            }
        }
    }

    /// The icon and held model of a patterned cube are the world's art, texel by texel: the plate over each texel
    /// has the colour `art_paint` gives it, the colour the block shader paints in the world.
    #[test]
    fn a_patterned_block_icon_is_its_world_art() {
        let mut checked = 0;
        for (id, def) in blocks::DEFS.iter().enumerate() {
            let id = id as BlockId;
            if def.shape != Shape::Cube {
                continue;
            }
            let glass = def.material == Material::Glass;
            let art = crate::block_art::art(id);
            if !glass && !is_patterned(&art) {
                continue;
            }
            if def.material == Material::Leaf {
                continue;
            }
            let pieces = block_look(id).pieces;
            for face in 0..6u8 {
                let side = face / 2 != 1;
                for v in 0..TEXELS {
                    // A side's top and bottom rows are the corner cubes, which the top and bottom faces own.
                    if side && (v == 0 || v == TEXELS - 1) {
                        continue;
                    }
                    for u in 0..TEXELS {
                        // The z faces' outer columns are the x faces' corners.
                        if face >= 4 && (u == 0 || u == TEXELS - 1) {
                            continue;
                        }
                        let (lo, hi) = plate_box(face, u, u + 1, v, v + 1);
                        let centre = [
                            (lo[0] + hi[0]) / 2.0,
                            (lo[1] + hi[1]) / 2.0,
                            (lo[2] + hi[2]) / 2.0,
                        ];
                        let hit = pieces.iter().find(|p| {
                            (0..3).all(|i| {
                                p.min[i] - 1e-4 <= centre[i] && centre[i] <= p.max[i] + 1e-4
                            })
                        });
                        let hit = hit.unwrap_or_else(|| {
                            panic!("{} face {face} texel {u},{v} has no plate", def.name)
                        });
                        let want = if glass {
                            art_paint::glass(art.base, u, v)
                        } else {
                            art_paint::paint(&art, face, u, v).rgb
                        };
                        let q = |x: f32| (x * 255.0).round().clamp(0.0, 255.0) as u8;
                        let want = [q(want[0]), q(want[1]), q(want[2])];
                        assert_eq!(hit.rgb, want, "{} face {face} texel {u},{v}", def.name);
                    }
                }
            }
            checked += 1;
        }
        assert!(checked >= 40, "only {checked} patterned blocks checked");
    }

    /// The Rust patterns are a port of the shader's. The shader's pattern numbers must match the enum, or the icons
    /// would paint the wrong pattern.
    #[test]
    fn the_shader_pattern_numbers_match_the_enum() {
        const SHADER: &str = include_str!("../../terrane_app/src/shader.wgsl");
        let all = [
            ("FLAT", Pattern::Flat),
            ("TURF", Pattern::Turf),
            ("TURF_SIDE", Pattern::TurfSide),
            ("SOIL", Pattern::Soil),
            ("UNDER_SOIL", Pattern::UnderSoil),
            ("ROCK", Pattern::Rock),
            ("COBBLE", Pattern::Cobble),
            ("MOSSY", Pattern::MossyCobble),
            ("GRAIN", Pattern::Grain),
            ("PEBBLES", Pattern::Pebbles),
            ("LAYERS", Pattern::Layers),
            ("BOARDS", Pattern::Boards),
            ("BARK", Pattern::Bark),
            ("PAPER", Pattern::PaperBark),
            ("RINGS", Pattern::Rings),
            ("ORE", Pattern::Ore),
            ("BRICK", Pattern::Brick),
            ("POWDER", Pattern::Powder),
            ("TILES", Pattern::Tiles),
            ("STRAW", Pattern::Straw),
            ("VEINED", Pattern::Veined),
            ("FRAMED", Pattern::Framed),
            ("CRYSTAL", Pattern::Crystal),
            ("PLASTER", Pattern::Plaster),
            ("FIBRE", Pattern::Fibre),
            ("WOOL", Pattern::Wool),
            ("WORKBENCH", Pattern::Workbench),
            ("FURNACE", Pattern::Furnace),
            ("FURNACE_TOP", Pattern::FurnaceTop),
            ("BALE", Pattern::Bale),
            ("BALE_END", Pattern::BaleEnd),
            ("POLISHED", Pattern::Polished),
            ("TILE", Pattern::Tile),
            ("COLUMNS", Pattern::Columns),
            ("STRATA", Pattern::Strata),
            ("PEBBLE_BRICK", Pattern::PebbleBrick),
            ("DUNE", Pattern::Dune),
            ("TUFF", Pattern::Tuff),
            ("BEVEL_BRICK", Pattern::BevelBrick),
            ("MOSSY_BRICK", Pattern::MossyBrick),
            ("TILE_SMALL", Pattern::TileSmall),
            ("SLATE", Pattern::Slate),
            ("CRAG", Pattern::Crag),
            ("POLISHED_TUFF", Pattern::PolishedTuff),
            ("SAND_TOP", Pattern::SandTop),
            ("GRANITE", Pattern::Granite),
        ];
        for (name, pattern) in all {
            let line = format!("const P_{name}: u32 = {}u;", pattern as u8);
            assert!(SHADER.contains(&line), "shader lacks `{line}`");
        }
    }

    #[test]
    fn every_plant_block_is_drawn_as_a_sprite() {
        for (id, def) in blocks::DEFS.iter().enumerate() {
            if def.shape != Shape::Cross {
                continue;
            }
            let sprite =
                plant_sprite(id as BlockId).unwrap_or_else(|| panic!("{} has no sprite", def.name));
            assert!(
                sprite_table().iter().any(|s| s.name == sprite),
                "{sprite} is not a sprite"
            );
            assert_eq!(block_look(id as BlockId).form, Form::Plant, "{}", def.name);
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
            "orvale:bucket",
            "orvale:water_bucket",
            "orvale:wheat",
            "orvale:wheat_seeds",
            "orvale:barley",
            "orvale:barley_seeds",
            "orvale:rice",
            "orvale:rice_seeds",
            "orvale:corn",
            "orvale:corn_seeds",
            "orvale:onion",
            "orvale:onion_seeds",
            "orvale:carrot",
            "orvale:potato",
            "orvale:golden_carrot",
            "orvale:baked_potato",
            "orvale:carrot_cake_slice",
            "orvale:cherry_pie_slice",
            "orvale:wheat_pretzel",
            "orvale:honey_biscuit",
            "orvale:wheat_flour",
            "orvale:barley_flour",
            "orvale:wheat_bread",
            "orvale:barley_bread",
            "orvale:fertilizer",
            "orvale:sap",
            "orvale:gem_dust",
            "oak_sapling",
            "orvale:honeycomb",
            "orvale:pearl",
            "orvale:wool",
            "orvale:red_dye",
            "orvale:white_dye",
            "orvale:hide",
            "orvale:cherry",
            "orvale:apple",
            "orvale:pear",
            "orvale:cloth",
            "orvale:antler",
            "orvale:rotting_flesh",
            "orvale:tattered_cloth",
            "orvale:bone",
            "orvale:leather",
            "orvale:paper",
            "orvale:bone_meal",
            "orvale:raw_venison",
            "orvale:cooked_venison",
            "orvale:raw_rabbit",
            "orvale:cooked_rabbit",
            "orvale:raw_chicken",
            "orvale:cooked_chicken",
            "orvale:raw_mutton",
            "orvale:cooked_mutton",
            "orvale:raw_pork",
            "orvale:cooked_pork",
            "orvale:egg",
            "orvale:shears",
            "orvale:flint_and_steel",
            "orvale:iron_knife",
            "orvale:gold_knife",
            "orvale:diamond_knife",
            "orvale:fishing_rod",
            "orvale:raw_carp",
            "orvale:cooked_bream",
            "orvale:arrow",
            "orvale:feather",
            "orvale:flint",
            "orvale:fox_tail",
            "orvale:red_tipped_arrow",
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
            "orvale:leather_helmet",
            "orvale:leather_chestplate",
            "orvale:leather_leggings",
            "orvale:leather_boots",
            "orvale:hunters_spear",
            "orvale:rime_spear",
            "orvale:twine_belt",
            "orvale:bark_gloves",
        ] {
            assert!(!of(&Stack::Gear(Gear::new(key))).pieces.is_empty(), "{key}");
        }
    }
}
