//! The job blocks that are new with villagers (15 Dec 2026): seven fine-voxel models in four facings each, built the
//! way the cutting board is (`cooking`): the south-facing block is the item, `_w`, `_n`, `_e` are turned copies, and
//! the front (+z in the drawings below) turns to the player who places it.
//!
//! The turn is the chest's quarter: 0 south, 1 west, 2 north, 3 east. Colours are flat palette values; the darkest
//! shade is blue-purple, never black.
use crate::blocks;
use crate::models::Canvas;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];

/// One new job block: item name, shown name, block colour (map and particles) and break hardness.
pub struct Station {
    pub name: &'static str,
    pub title: &'static str,
    pub color: Rgb,
    pub hardness: f32,
    /// Stone (pickaxe) or wood (axe).
    pub stone: bool,
}

pub const STATIONS: [Station; 7] = [
    Station {
        name: "compost_bin",
        title: "Compost Bin",
        color: [128, 96, 62],
        hardness: 0.8,
        stone: false,
    },
    Station {
        name: "whetwheel",
        title: "Whetwheel",
        color: [132, 134, 150],
        hardness: 2.0,
        stone: true,
    },
    Station {
        name: "lectern",
        title: "Lectern",
        color: [150, 104, 64],
        hardness: 1.0,
        stone: false,
    },
    Station {
        name: "loom",
        title: "Loom",
        color: [176, 128, 82],
        hardness: 1.0,
        stone: false,
    },
    Station {
        name: "fletching_bench",
        title: "Fletching Bench",
        color: [190, 150, 96],
        hardness: 1.0,
        stone: false,
    },
    Station {
        name: "stone_saw",
        title: "Stone Saw",
        color: [126, 124, 134],
        hardness: 2.5,
        stone: true,
    },
    Station {
        name: "map_table",
        title: "Map Table",
        color: [164, 118, 72],
        hardness: 1.0,
        stone: false,
    },
];

/// Every facing's block name, station by station then quarter. Appended last of all (`blocks::DEFS`).
pub const FACING_NAMES: [&str; 28] = [
    "compost_bin",
    "compost_bin_w",
    "compost_bin_n",
    "compost_bin_e",
    "whetwheel",
    "whetwheel_w",
    "whetwheel_n",
    "whetwheel_e",
    "lectern",
    "lectern_w",
    "lectern_n",
    "lectern_e",
    "loom",
    "loom_w",
    "loom_n",
    "loom_e",
    "fletching_bench",
    "fletching_bench_w",
    "fletching_bench_n",
    "fletching_bench_e",
    "stone_saw",
    "stone_saw_w",
    "stone_saw_n",
    "stone_saw_e",
    "map_table",
    "map_table_w",
    "map_table_n",
    "map_table_e",
];

/// The sprite of each facing, same order as [`FACING_NAMES`].
pub const SPRITES: [&str; 28] = [
    "model_compost_bin",
    "model_compost_bin_w",
    "model_compost_bin_n",
    "model_compost_bin_e",
    "model_whetwheel",
    "model_whetwheel_w",
    "model_whetwheel_n",
    "model_whetwheel_e",
    "model_lectern",
    "model_lectern_w",
    "model_lectern_n",
    "model_lectern_e",
    "model_loom",
    "model_loom_w",
    "model_loom_n",
    "model_loom_e",
    "model_fletching_bench",
    "model_fletching_bench_w",
    "model_fletching_bench_n",
    "model_fletching_bench_e",
    "model_stone_saw",
    "model_stone_saw_w",
    "model_stone_saw_n",
    "model_stone_saw_e",
    "model_map_table",
    "model_map_table_w",
    "model_map_table_n",
    "model_map_table_e",
];

fn split(name: &str) -> Option<(&'static Station, u8)> {
    let i = FACING_NAMES.iter().position(|n| *n == name)?;
    Some((&STATIONS[i / 4], (i % 4) as u8))
}

/// The item a facing's name belongs to (`loom_w` -> `loom`).
pub fn base_of(name: &str) -> Option<&'static str> {
    split(name).map(|(s, _)| s.name)
}

/// The station a block is, if it is one.
pub fn station_of(id: BlockId) -> Option<&'static Station> {
    split(blocks::def(id)?.name).map(|(s, _)| s)
}

/// Whether a block is the south-facing item of a station.
pub fn is_item(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| STATIONS.iter().any(|s| s.name == d.name))
}

/// The facing block of `station` for `quarter`.
pub fn state(station: &str, quarter: u8) -> Option<BlockId> {
    let s = STATIONS.iter().position(|s| s.name == station)?;
    blocks::REGISTRY.id_of(FACING_NAMES[s * 4 + (quarter % 4) as usize])
}

/// The station block placed while looking along `look`: its front turns to the player.
pub fn for_look(station: BlockId, look: [f32; 3]) -> BlockId {
    let name = station_of(station).map_or("", |s| s.name);
    state(name, crate::furnace_face::quarter_for_look(look)).unwrap_or(station)
}

/// The sprite of a station block, by block name.
pub fn sprite(name: &str) -> Option<&'static str> {
    let i = FACING_NAMES.iter().position(|n| *n == name)?;
    Some(SPRITES[i])
}

/// The model of one facing, by sprite name (`models::voxels_of` calls this).
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let i = SPRITES.iter().position(|s| *s == sprite)?;
    let c = match i / 4 {
        0 => compost_bin(),
        1 => whetwheel(),
        2 => lectern(),
        3 => loom(),
        4 => fletching_bench(),
        5 => stone_saw(),
        _ => map_table(),
    };
    Some(c.turned((i % 4) as u8).done())
}

// ---- Palette ----
const OAK: Rgb = [176, 128, 82];
const OAK_L: Rgb = [200, 152, 98];
const OAK_D: Rgb = [132, 92, 60];
const OAK_DD: Rgb = [98, 70, 62];
const IRON: Rgb = [92, 98, 124];
const IRON_L: Rgb = [150, 158, 186];
const SHADE: Rgb = [58, 52, 80];

/// A hash for grid-snapped speckle.
fn speck(x: i32, y: i32, z: i32, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ (z as u32).wrapping_mul(0xC2B2_AE3D)
        ^ salt;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// Four legs and a top: the table frame most stations share. `top` is the top layer's y.
fn table(c: &mut Canvas, top: i32, lo: i32, hi: i32) {
    for (x, z) in [(lo, lo), (hi - 1, lo), (lo, hi - 1), (hi - 1, hi - 1)] {
        c.fill((x, x + 1), (0, top - 1), (z, z + 1), OAK_D);
    }
    // Stretchers low between the legs.
    c.fill((lo + 2, hi - 2), (2, 2), (lo, lo), OAK_DD);
    c.fill((lo + 2, hi - 2), (2, 2), (hi, hi), OAK_DD);
    // The top: boards along x, every other one a shade lighter.
    for z in (lo - 1)..=(hi + 1) {
        let col = if z % 2 == 0 { OAK } else { OAK_L };
        c.fill((lo - 1, hi + 1), (top, top), (z, z), col);
    }
    c.fill(
        (lo - 1, hi + 1),
        (top - 1, top - 1),
        (lo - 1, hi + 1),
        OAK_D,
    );
}

/// Compost Bin (Grower): a slatted crate with gaps between the boards, heaped with dark compost, a few green sprigs
/// and a hand fork stuck in the top.
fn compost_bin() -> Canvas {
    let mut c = Canvas::default();
    let (lo, hi) = (2, 13);
    // Corner posts.
    for (x, z) in [(lo, lo), (hi, lo), (lo, hi), (hi, hi)] {
        c.fill((x, x), (0, 12), (z, z), OAK_D);
    }
    // Slats: every third row is a gap that shows the compost.
    for y in 0..=11 {
        if y % 3 == 2 {
            continue;
        }
        let col = if y % 3 == 0 { OAK } else { OAK_L };
        c.fill((lo + 1, hi - 1), (y, y), (lo, lo), col);
        c.fill((lo + 1, hi - 1), (y, y), (hi, hi), col);
        c.fill((lo, lo), (y, y), (lo + 1, hi - 1), col);
        c.fill((hi, hi), (y, y), (lo + 1, hi - 1), col);
    }
    // The compost: dark soil to y 10, mounded higher in the middle.
    const SOIL: Rgb = [84, 62, 58];
    const SOIL_L: Rgb = [108, 80, 66];
    const SOIL_D: Rgb = [66, 50, 62];
    for x in (lo + 1)..hi {
        for z in (lo + 1)..hi {
            let d = (x - 7).abs().max((z - 7).abs());
            let top = 10 + (d < 3) as i32 + (d < 2) as i32;
            for y in 0..=top {
                let col = match speck(x, y, z, 0x51) % 6 {
                    0 => SOIL_L,
                    1 => SOIL_D,
                    _ => SOIL,
                };
                c.set(x, y, z, col);
            }
        }
    }
    // Sprigs and peel: green leaves and a few orange scraps.
    for (x, z, col) in [
        (5, 5, [110, 160, 84]),
        (9, 6, [92, 140, 76]),
        (6, 10, [226, 142, 64]),
        (10, 9, [110, 160, 84]),
        (4, 8, [200, 180, 92]),
    ] {
        let top = 10 + ((x - 7i32).abs().max((z - 7i32).abs()) < 3) as i32;
        c.set(x, top + 1, z, col);
    }
    // A hand fork: handle up from the heap, leaning nowhere (grid-snapped).
    c.fill((9, 9), (12, 15), (8, 8), OAK_DD);
    c.set(9, 15, 8, OAK_L);
    c
}

/// Whetwheel (Bladewright): a round grindstone on an axle between two oak trestles, a crank on its right, a water
/// trough under it and a pedal at the front.
fn whetwheel() -> Canvas {
    let mut c = Canvas::default();
    const STONE: Rgb = [150, 148, 160];
    const STONE_L: Rgb = [178, 176, 188];
    const STONE_D: Rgb = [112, 110, 130];
    const WATER: Rgb = [92, 140, 196];
    // Trestles: an A of two legs each side (x 2-3 and 12-13), along z.
    for x in [2, 12] {
        for y in 0..=9 {
            let spread = (9 - y) / 3;
            c.fill((x, x + 1), (y, y), (6 - spread, 6 - spread), OAK_D);
            c.fill((x, x + 1), (y, y), (9 + spread, 9 + spread), OAK_D);
        }
        c.fill((x, x + 1), (9, 10), (6, 9), OAK);
        c.fill((x, x + 1), (2, 2), (4, 11), OAK_DD);
    }
    // Trough under the wheel.
    c.fill((4, 11), (0, 2), (4, 11), OAK_D);
    c.fill((5, 10), (2, 2), (5, 10), WATER);
    // The wheel: a disc in the y-z plane, centred on y 10, z 7.5, radius 5.5, three cells thick (x 6-8), the rim
    // lighter where it is worn.
    for y in 4..=15 {
        for z in 2..=13 {
            let (dy, dz) = (y as f32 - 9.5, z as f32 - 7.5);
            let r = (dy * dy + dz * dz).sqrt();
            if r > 5.6 {
                continue;
            }
            for x in 6..=9 {
                let col = if r > 4.6 {
                    STONE_L
                } else if (x == 6 || x == 9) && speck(x, y, z, 0x77) % 5 == 0 {
                    STONE_D
                } else {
                    STONE
                };
                c.set(x, y, z, col);
            }
        }
    }
    // Axle through the middle and the crank out the right (+x) side.
    c.fill((1, 14), (9, 10), (7, 8), IRON);
    c.fill((14, 14), (6, 10), (7, 8), IRON);
    c.fill((14, 15), (5, 6), (7, 8), OAK_DD);
    // Pedal at the front.
    c.fill((5, 10), (1, 1), (13, 14), OAK_DD);
    c
}

/// Lectern (Lorekeeper): a stepped base, a carved post, and a slanted desk with an open book and a red ribbon.
fn lectern() -> Canvas {
    let mut c = Canvas::default();
    const PAGE: Rgb = [240, 226, 196];
    const PAGE_D: Rgb = [214, 196, 168];
    const INK: Rgb = [108, 96, 130];
    const COVER: Rgb = [120, 64, 84];
    const RIBBON: Rgb = [210, 70, 78];
    // Base, stepped.
    c.fill((2, 13), (0, 1), (2, 13), OAK_D);
    c.fill((4, 11), (2, 2), (4, 11), OAK);
    // Post with grooves.
    c.fill((6, 9), (3, 10), (6, 9), OAK);
    for y in [4, 7] {
        c.fill((6, 9), (y, y), (6, 9), OAK_D);
    }
    c.fill((6, 9), (3, 10), (6, 6), OAK_L);
    // The desk: slants up toward the back (low z is back). Each step back is one higher.
    for z in 2..=13 {
        let y = 11 + (13 - z) / 3;
        c.fill((2, 13), (y, y), (z, z), OAK);
        c.fill((2, 13), (y - 1, y - 1), (z, z), OAK_D);
    }
    // Lip at the front to hold the book.
    c.fill((2, 13), (12, 12), (14, 14), OAK_DD);
    // The book, open: cover a little wider than the pages, spine down the middle, lines of ink.
    for z in 4..=13 {
        let y = 12 + (13 - z) / 3;
        c.fill((3, 12), (y, y), (z, z), COVER);
        if z >= 5 && z <= 12 {
            for x in 4..=11 {
                let col = if x == 7 || x == 8 {
                    PAGE_D
                } else if z % 2 == 0 && x != 4 && x != 11 && speck(x, y, z, 0x3) % 4 != 0 {
                    INK
                } else {
                    PAGE
                };
                c.set(x, y + 1, z, col);
            }
        }
    }
    // Ribbon hanging over the front lip.
    c.fill((8, 8), (10, 13), (14, 15), RIBBON);
    c
}

/// Loom (Weaver): an upright frame, a top beam with a hanging comb, warp threads strung top to bottom in three
/// dyed colours, and woven rose cloth rolled onto the front beam.
fn loom() -> Canvas {
    let mut c = Canvas::default();
    const CLOTH: Rgb = [210, 120, 132];
    const CLOTH_L: Rgb = [232, 150, 156];
    const CLOTH_D: Rgb = [170, 92, 116];
    const WARP: [Rgb; 3] = [[236, 222, 196], [226, 170, 86], [108, 140, 196]];
    // Side frames: posts front and back, joined top and bottom, at x 1-2 and 13-14.
    for x in [1, 13] {
        c.fill((x, x + 1), (0, 15), (3, 4), OAK_D);
        c.fill((x, x + 1), (0, 9), (12, 13), OAK_D);
        c.fill((x, x + 1), (1, 2), (3, 13), OAK);
        c.fill((x, x + 1), (9, 9), (5, 12), OAK);
    }
    // Top beam (back), breast beam (front), and the bench-height cloth roll.
    c.fill((1, 14), (14, 15), (3, 4), OAK);
    c.fill((1, 14), (9, 10), (12, 13), OAK_L);
    // Warp threads from the top beam down and forward to the breast beam: the plane runs from (y 14, z 5) to
    // (y 10, z 11). Woven cloth covers the lower part.
    for x in 3..=12 {
        let warp = WARP[(x as usize / 2) % 3];
        for step in 0..=6 {
            let (y, z) = (13 - step / 2, 5 + step);
            let col = if step >= 4 {
                match (x + step) % 3 {
                    0 => CLOTH_L,
                    1 => CLOTH_D,
                    _ => CLOTH,
                }
            } else {
                warp
            };
            c.set(x, y, z, col);
        }
    }
    // The beater (comb) hanging from the top, mid-way.
    c.fill((2, 13), (12, 12), (7, 7), OAK_DD);
    c.fill((2, 2), (12, 14), (7, 7), OAK_DD);
    c.fill((13, 13), (12, 14), (7, 7), OAK_DD);
    // The cloth roll at the front, rose.
    c.fill((3, 12), (8, 8), (12, 13), CLOTH);
    // A shuttle resting on the front beam.
    c.fill((5, 8), (11, 11), (12, 12), [120, 84, 60]);
    c.set(6, 11, 12, WARP[1]);
    c
}

/// Fletching Bench (Fletcher): a low work table with a jaw vise at the front corner, a sheaf of arrows in a pot at
/// the back, loose feathers and shafts on top.
fn fletching_bench() -> Canvas {
    let mut c = Canvas::default();
    const SHAFT: Rgb = [214, 178, 120];
    const FEATHER: [Rgb; 3] = [[238, 232, 220], [210, 92, 86], [96, 132, 200]];
    const FLINT: Rgb = [100, 104, 126];
    table(&mut c, 10, 2, 13);
    // Vise at the front right: two iron jaws on a block, a screw handle.
    c.fill((10, 12), (11, 12), (12, 13), OAK_DD);
    c.fill((10, 10), (13, 14), (12, 13), IRON);
    c.fill((12, 12), (13, 14), (12, 13), IRON);
    c.fill((11, 11), (13, 15), (12, 12), SHAFT);
    c.fill((9, 13), (12, 12), (15, 15), IRON_L);
    // Arrow pot at the back left with shafts standing in it.
    c.fill((2, 5), (11, 13), (2, 5), [170, 100, 72]);
    c.fill((3, 4), (13, 13), (3, 4), SHADE);
    for (i, (x, z)) in [(3, 3), (4, 4), (3, 4), (4, 3)].into_iter().enumerate() {
        let h = 15 - (i as i32 % 2);
        c.fill((x, x), (14, h), (z, z), SHAFT);
        c.set(x, h, z, FEATHER[i % 3]);
    }
    // Loose shafts lying along x, feathers fanned near them, a flint head.
    c.fill((4, 9), (11, 11), (9, 9), SHAFT);
    c.fill((5, 10), (11, 11), (11, 11), SHAFT);
    c.set(10, 11, 9, FLINT);
    c.set(3, 11, 9, FEATHER[1]);
    c.set(7, 11, 7, FEATHER[0]);
    c.set(8, 11, 6, FEATHER[2]);
    c.set(6, 11, 6, FEATHER[1]);
    c
}

/// Stone Saw (Mason): a stone block base with a slot cut along z, a round steel blade standing up out of it, and a
/// cut stone brick waiting on the side.
fn stone_saw() -> Canvas {
    let mut c = Canvas::default();
    const STONE: Rgb = [138, 136, 148];
    const STONE_L: Rgb = [160, 158, 170];
    const STONE_D: Rgb = [108, 106, 124];
    const BLADE: Rgb = [196, 204, 220];
    const TEETH: Rgb = [140, 148, 176];
    // Base: a chiselled block, the rim lighter.
    for x in 0..=15 {
        for z in 0..=15 {
            for y in 0..=8 {
                let edge = x == 0 || x == 15 || z == 0 || z == 15;
                let col = if y == 8 && edge {
                    STONE_L
                } else if y == 4 && edge {
                    STONE_D
                } else if speck(x, y, z, 0x9) % 7 == 0 {
                    STONE_D
                } else {
                    STONE
                };
                c.set(x, y, z, col);
            }
        }
    }
    // An iron band round the top.
    c.fill((0, 15), (7, 7), (0, 0), IRON);
    c.fill((0, 15), (7, 7), (15, 15), IRON);
    // The slot along z where the blade sits.
    c.fill((7, 8), (8, 8), (1, 14), SHADE);
    // The blade: a half disc above the top in the y-z plane, centred z 7.5, radius 6, one cell thick, teeth at the rim.
    for y in 9..=15 {
        for z in 1..=14 {
            let (dy, dz) = (y as f32 - 8.0, z as f32 - 7.5);
            let r = (dy * dy + dz * dz).sqrt();
            if r <= 6.4 {
                let col = if r > 5.5 { TEETH } else { BLADE };
                c.set(7, y, z, col);
                c.set(8, y, z, col);
            }
        }
    }
    c.fill((7, 8), (10, 10), (7, 8), IRON);
    c
}

/// Map Table (Wayfinder): a broad table with a map spread on top (land, sea and a dotted path), a brass compass and a
/// rolled chart.
fn map_table() -> Canvas {
    let mut c = Canvas::default();
    const PAPER: Rgb = [232, 214, 172];
    const LAND: Rgb = [150, 184, 112];
    const SEA: Rgb = [116, 160, 200];
    const PATH: Rgb = [196, 84, 76];
    const BRASS: Rgb = [214, 168, 72];
    const SCROLL: Rgb = [220, 204, 164];
    table(&mut c, 11, 2, 13);
    // The map: paper on x 2-12, z 3-12, one layer above the top.
    for x in 2..=12 {
        for z in 3..=12 {
            // A coast: sea on the right, land on the left, a wobbly edge.
            let coast = 8 + ((z * 7) % 3) - 1;
            let col = if x > coast + 1 {
                SEA
            } else if x >= 3 && x <= coast && z >= 4 && z <= 11 {
                LAND
            } else {
                PAPER
            };
            c.set(x, 12, z, col);
        }
    }
    // A dotted route over the land and an X.
    for (x, z) in [(3, 10), (4, 9), (5, 9), (6, 7), (6, 6)] {
        c.set(x, 12, z, PATH);
    }
    c.set(5, 12, 5, PATH);
    c.set(7, 12, 5, PATH);
    c.set(6, 12, 4, PATH);
    // The compass on the front right corner.
    c.fill((11, 13), (12, 12), (12, 14), BRASS);
    c.set(12, 13, 13, [196, 70, 74]);
    // A rolled chart across the back.
    c.fill((3, 12), (12, 13), (1, 1), SCROLL);
    c.fill((3, 3), (12, 13), (1, 1), [180, 160, 120]);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_facing_has_a_model() {
        for s in SPRITES {
            assert!(voxels(s).is_some_and(|v| v.len() > 40), "{s}");
        }
    }

    #[test]
    fn names_line_up() {
        for (i, s) in STATIONS.iter().enumerate() {
            assert_eq!(FACING_NAMES[i * 4], s.name);
            assert_eq!(SPRITES[i * 4], format!("model_{}", s.name));
            for (q, suf) in ["", "_w", "_n", "_e"].into_iter().enumerate() {
                assert_eq!(FACING_NAMES[i * 4 + q], format!("{}{suf}", s.name));
            }
        }
    }
}
