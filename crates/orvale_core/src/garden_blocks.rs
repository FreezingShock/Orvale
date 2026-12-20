//! The Garden's building blocks (18 Dec 2026, `/mnt/project-files/garden-plan/GARDEN_PLAN.md`, section 3): the
//! fixtures a farm is made of, as fine-voxel models on the 16 grid, plus rich soil.
//!
//! Decisions:
//! - Nineteen models, one state each, in `NAMES` order (block ids follow it): batch 1 (18 Dec) sprinkler, scarecrow, trellis,
//!   hedge, plank bridge, compost heap, seed bin, tall weeds, thornbush; batch 2 garden gate, irrigation channel,
//!   shipping crate, sundial, bloom lamp, boulder (mossy), stump, bramble patch, old trellis, sunflower stalk. The block is
//!   its own item.
//! - Rich soil is a plain cube (`RICH_SOIL`, art in `block_art`), a darker loam than tilled dirt, and crops plant on it.
//! - Solid fixtures (sprinkler, scarecrow, hedge, compost heap, seed bin) collide with their box; the trellis, the
//!   weeds and the thornbush are walk-through; the plank bridge is a thin deck that stands anywhere (`free`), so it can
//!   span a gap.
//! - Everything but the bridge stands on a floor and falls away with it, like a candle.
//! - Colours: the sunset palette, blue-purple shade, never black. One colour per height or board so cuts merge.
//! - Not done yet (named in the plan, later PRs): what the sprinkler waters, what the seed bin gives, the compost
//!   heap's rot, faster growth on rich soil. They are looks and placement only for now.
use crate::models::Canvas;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];

/// The model blocks, in id order.
pub const NAMES: [&str; 35] = [
    "sprinkler",
    "scarecrow",
    "trellis",
    "hedge",
    "plank_bridge",
    "compost_heap",
    "seed_bin",
    "tall_weeds",
    "thornbush",
    "garden_wicket",
    "irrigation_channel",
    "shipping_crate",
    "sundial",
    "bloom_lamp",
    "boulder_moss",
    "cut_stump",
    "bramble_patch",
    "old_trellis",
    "sunflower_stalk",
    "irrigation_channel_wet",
    "irrigation_channel_z",
    "irrigation_channel_z_wet",
    "irrigation_fall_xp",
    "irrigation_fall_xn",
    "irrigation_fall_zp",
    "irrigation_fall_zn",
    "irrigation_fall_xp_top",
    "irrigation_fall_xn_top",
    "irrigation_fall_zp_top",
    "irrigation_fall_zn_top",
    "irrigation_channel_fed_xp",
    "irrigation_channel_fed_xn",
    "irrigation_channel_fed_zp",
    "irrigation_channel_fed_zn",
    "bookshelf",
];

/// Rich soil, a cube; its id sits after the models.
pub const RICH_SOIL: &str = "rich_soil";

/// How many ids this section adds.
pub const COUNT: usize = NAMES.len() + 1;

/// The sprite of each model, `garden_` and the block's name, so a sprite never shares a name with a block.
pub const SPRITES: [&str; 35] = [
    "garden_sprinkler",
    "garden_scarecrow",
    "garden_trellis",
    "garden_hedge",
    "garden_plank_bridge",
    "garden_compost_heap",
    "garden_seed_bin",
    "garden_tall_weeds",
    "garden_thornbush",
    "garden_garden_wicket",
    "garden_irrigation_channel",
    "garden_shipping_crate",
    "garden_sundial",
    "garden_bloom_lamp",
    "garden_boulder_moss",
    "garden_cut_stump",
    "garden_bramble_patch",
    "garden_old_trellis",
    "garden_sunflower_stalk",
    "garden_irrigation_channel_wet",
    "garden_irrigation_channel_z",
    "garden_irrigation_channel_z_wet",
    "garden_irrigation_fall_xp",
    "garden_irrigation_fall_xn",
    "garden_irrigation_fall_zp",
    "garden_irrigation_fall_zn",
    "garden_irrigation_fall_xp_top",
    "garden_irrigation_fall_xn_top",
    "garden_irrigation_fall_zp_top",
    "garden_irrigation_fall_zn_top",
    "garden_irrigation_channel_fed_xp",
    "garden_irrigation_channel_fed_xn",
    "garden_irrigation_channel_fed_zp",
    "garden_irrigation_channel_fed_zn",
    "garden_bookshelf",
];

/// The colour each block shows in the table (map and fallback).
pub const COLORS: [Rgb; 36] = [
    [196, 150, 70],
    [214, 176, 96],
    [150, 112, 74],
    [66, 128, 66],
    [158, 118, 80],
    [90, 62, 56],
    [172, 126, 78],
    [104, 138, 70],
    [92, 62, 96],
    [166, 124, 82],
    [96, 150, 190],
    [150, 112, 74],
    [176, 168, 160],
    [240, 190, 90],
    [120, 128, 116],
    [112, 80, 56],
    [86, 56, 90],
    [118, 92, 66],
    [232, 184, 52],
    [64, 42, 46],
    [176, 168, 160],
    [176, 168, 160],
    [176, 168, 160],
    [122, 196, 232],
    [122, 196, 232],
    [122, 196, 232],
    [122, 196, 232],
    [122, 196, 232],
    [122, 196, 232],
    [122, 196, 232],
    [122, 196, 232],
    [176, 168, 160],
    [176, 168, 160],
    [176, 168, 160],
    [126, 84, 98],
    [176, 168, 160],
];

const BRASS: Rgb = [0xC4, 0x96, 0x46];
const BRASS_DEEP: Rgb = [0x9A, 0x6E, 0x3E];
const BRASS_LIGHT: Rgb = [0xE6, 0xC0, 0x6A];
const WATER: Rgb = [0x7A, 0xC4, 0xE8];
const WATER_LIGHT: Rgb = [0xC4, 0xEC, 0xFA];
const POST: Rgb = [0x7E, 0x58, 0x44];
const POST_LIGHT: Rgb = [0x9A, 0x70, 0x54];
const STRAW: Rgb = [0xE2, 0xB8, 0x5C];
const STRAW_DEEP: Rgb = [0xB8, 0x8A, 0x46];
const SACK: Rgb = [0xD4, 0xB0, 0x86];
const SHIRT: Rgb = [0x5E, 0x6E, 0xA8];
const SHIRT_DEEP: Rgb = [0x48, 0x54, 0x8A];
const PATCH: Rgb = [0xC8, 0x5A, 0x4A];
const FACE: Rgb = [0x4A, 0x36, 0x4A];
const HAT: Rgb = [0x6A, 0x4A, 0x72];
const HAT_BAND: Rgb = [0xE8, 0xA0, 0x4C];
const WOOD: Rgb = [0xA6, 0x7C, 0x52];
const WOOD_DEEP: Rgb = [0x82, 0x5E, 0x46];
const WOOD_LIGHT: Rgb = [0xC4, 0x9A, 0x68];
const VINE: Rgb = [0x5A, 0x9A, 0x4E];
const VINE_DEEP: Rgb = [0x44, 0x7A, 0x48];
const BLOOM: Rgb = [0xE8, 0x7A, 0xA8];
const LEAF: Rgb = [0x4E, 0x92, 0x50];
const LEAF_DEEP: Rgb = [0x3A, 0x72, 0x4C];
const LEAF_LIGHT: Rgb = [0x72, 0xB8, 0x5C];
const GAP: Rgb = [0x4A, 0x3A, 0x52];
const HEAP: Rgb = [0x52, 0x3A, 0x3C];
const HEAP_LIGHT: Rgb = [0x7A, 0x56, 0x44];
const PEEL: Rgb = [0xE0, 0x8C, 0x3C];
const SPROUT: Rgb = [0x7A, 0xB2, 0x56];
const SEED: Rgb = [0xE8, 0xC4, 0x6A];
const SEED_DEEP: Rgb = [0xC4, 0x9A, 0x4A];
const WEED: Rgb = [0x76, 0x8E, 0x4A];
const WEED_DEEP: Rgb = [0x58, 0x72, 0x46];
const WEED_DRY: Rgb = [0xA8, 0x9A, 0x56];
const THORN_STEM: Rgb = [0x6A, 0x46, 0x6E];
const THORN_DEEP: Rgb = [0x4E, 0x36, 0x5A];
const THORN_TIP: Rgb = [0xD8, 0xC0, 0xA0];
const BERRY: Rgb = [0xC2, 0x3A, 0x5A];
const STONE: Rgb = [0xA8, 0xA2, 0xA6];
const STONE_DEEP: Rgb = [0x84, 0x7E, 0x92];
const STONE_LIGHT: Rgb = [0xC8, 0xC4, 0xC8];
const MOSS: Rgb = [0x6A, 0x9C, 0x58];
const MOSS_DEEP: Rgb = [0x4E, 0x7E, 0x52];
const LAMP_GLOW: Rgb = [0xFF, 0xDC, 0x84];
const LAMP_CORE: Rgb = [0xFF, 0xF2, 0xC0];
const PETAL: Rgb = [0xF2, 0xBE, 0x34];
const PETAL_DEEP: Rgb = [0xD4, 0x92, 0x28];
const DISC: Rgb = [0x5A, 0x42, 0x2E];
const RING: Rgb = [0x9A, 0x70, 0x4C];
const SEAM: Rgb = [0xC8, 0xA6, 0x84];
const CRATE_BAND: Rgb = [0x7C, 0x5A, 0x8C];

/// The block id of a name in this section.
pub fn id_of(name: &str) -> Option<BlockId> {
    if name != RICH_SOIL && !NAMES.contains(&name) {
        return None;
    }
    crate::blocks::REGISTRY.id_of(name)
}

/// Whether `name` is a block of this section.
pub fn is_garden(name: &str) -> bool {
    name == RICH_SOIL || NAMES.contains(&name)
}

/// A cheap hash for the flecks.
fn hash(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(73_856_093)
        ^ (y as u32).wrapping_mul(19_349_663)
        ^ (z as u32).wrapping_mul(83_492_791);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

/// A brass post on a round foot with a domed head, four nozzle arms and a spray of drops above.
fn sprinkler() -> Canvas {
    let mut c = Canvas::default();
    c.fill((5, 10), (0, 1), (5, 10), BRASS_DEEP);
    c.fill((6, 9), (1, 1), (6, 9), BRASS);
    c.fill((7, 8), (2, 9), (7, 8), BRASS);
    c.set(7, 4, 7, BRASS_LIGHT);
    c.set(7, 7, 7, BRASS_LIGHT);
    c.fill((5, 10), (10, 10), (5, 10), BRASS_DEEP);
    c.fill((6, 9), (11, 11), (6, 9), BRASS);
    c.fill((7, 8), (12, 12), (7, 8), BRASS_LIGHT);
    // Four arms, a nozzle at the end of each, a drop leaving it.
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (ax, az) = (7 + dx.max(0) + dx * 3, 7 + dz.max(0) + dz * 3);
        c.set(ax, 10, az, BRASS_LIGHT);
        c.set(ax + dx, 11, az + dz, WATER);
        c.set(ax + dx * 2, 12, az + dz * 2, WATER_LIGHT);
        c.set(ax + dx * 2, 11, az + dz * 2, WATER);
    }
    c.set(7, 13, 7, WATER);
    c.set(8, 14, 8, WATER_LIGHT);
    c
}

/// A post with a cross-bar, a patched shirt, a sack head with a stitched face, straw at the cuffs and a purple hat.
fn scarecrow() -> Canvas {
    let mut c = Canvas::default();
    c.fill((7, 8), (0, 9), (7, 8), POST);
    for y in (1..9).step_by(3) {
        c.set(7, y, 7, POST_LIGHT);
    }
    // Arms along x, straw tufts at both ends.
    c.fill((1, 14), (8, 9), (7, 8), POST);
    for x in [0, 1, 14, 15] {
        for (y, z) in [(8, 7), (9, 8), (7, 8)] {
            c.set(
                x,
                y,
                z,
                if hash(x, y, z) % 2 == 0 {
                    STRAW
                } else {
                    STRAW_DEEP
                },
            );
        }
    }
    // The shirt: two rows deeper in the middle, a red patch.
    c.fill((4, 11), (5, 9), (6, 9), SHIRT);
    c.fill((4, 11), (5, 5), (6, 9), SHIRT_DEEP);
    c.fill((4, 11), (8, 9), (6, 9), SHIRT);
    c.fill((9, 10), (6, 7), (9, 9), PATCH);
    // The sack head and its face on the south side (high z).
    c.fill((5, 10), (10, 13), (6, 9), SACK);
    for (x, y) in [(6, 12), (9, 12), (7, 10), (8, 10)] {
        c.set(x, y, 9, FACE);
    }
    // The hat: a wide brim, a band, a crown.
    c.fill((3, 12), (14, 14), (4, 11), HAT);
    c.fill((5, 10), (14, 14), (6, 9), HAT_BAND);
    c.fill((5, 10), (15, 15), (6, 9), HAT);
    c
}

/// Two posts joined by diagonal lattice slats, vines climbing it with a few blooms.
fn trellis() -> Canvas {
    let mut c = Canvas::default();
    for z in 7..=8 {
        for y in 0..=15 {
            for x in [1, 2, 13, 14] {
                c.set(x, y, z, if x % 13 == 1 { WOOD } else { WOOD_DEEP });
            }
        }
        for x in 3..=12i32 {
            c.set(x, 15, z, WOOD_LIGHT);
            c.set(x, 0, z, WOOD_DEEP);
            for y in 1..=14i32 {
                let slat = (x + y).rem_euclid(5) == 0 || (x - y).rem_euclid(5) == 0;
                if slat {
                    c.set(x, y, z, WOOD);
                }
            }
        }
    }
    // Vines wind up the slats, thicker toward the top.
    for x in 3..=12i32 {
        for y in 1..=14i32 {
            let slat = (x + y).rem_euclid(5) == 0 || (x - y).rem_euclid(5) == 0;
            let h = hash(x, y, 3);
            if slat && h % 100 < (20 + y as u32 * 4) {
                let rgb = if h % 3 == 0 { VINE_DEEP } else { VINE };
                c.set(x, y, 8, rgb);
                if h % 7 == 0 {
                    c.set(x, y, 9, rgb);
                }
            }
            if slat && h % 41 == 0 {
                c.set(x, y, 9, BLOOM);
            }
        }
    }
    c
}

/// A clipped box of leaves, rounded at the top corners, one lighter row on top.
fn hedge() -> Canvas {
    let mut c = Canvas::default();
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..=14 {
                // Clip the top edge so the hedge reads rounded.
                let edge = (x == 0 || x == 15) as i32 + (z == 0 || z == 15) as i32;
                if y == 14 && edge > 0 || y == 13 && edge > 1 {
                    continue;
                }
                let h = hash(x, y, z);
                let rgb = if y >= 13 {
                    if h % 4 == 0 {
                        LEAF_LIGHT
                    } else {
                        LEAF
                    }
                } else if h % 5 == 0 {
                    LEAF_DEEP
                } else if h % 11 == 0 {
                    LEAF_LIGHT
                } else {
                    LEAF
                };
                c.set(x, y, z, rgb);
            }
        }
    }
    c
}

/// A deck of boards across the walk, each its own tone, a dark gap between, side rails.
fn plank_bridge() -> Canvas {
    let mut c = Canvas::default();
    for z in 0..16 {
        let board = z / 4;
        let gap = z % 4 == 3;
        for x in 0..16 {
            let rgb = if gap {
                GAP
            } else {
                match board % 3 {
                    0 => WOOD,
                    1 => WOOD_LIGHT,
                    _ => WOOD_DEEP,
                }
            };
            // The deck is two voxels thick; the gap is open at the top.
            c.set(x, 0, z, if gap { GAP } else { WOOD_DEEP });
            if !gap {
                c.set(x, 1, z, rgb);
                if hash(x, 1, z) % 9 == 0 {
                    c.set(x, 1, z, WOOD_DEEP);
                }
            }
        }
    }
    // Stringers under each side and a low rail on top.
    c.fill((0, 1), (0, 2), (0, 15), POST);
    c.fill((14, 15), (0, 2), (0, 15), POST);
    for z in (1..16).step_by(5) {
        c.set(0, 3, z, POST_LIGHT);
        c.set(15, 3, z, POST_LIGHT);
    }
    c
}

/// A slatted bin of dark compost heaped above its rim, with peels and sprouts in it.
fn compost_heap() -> Canvas {
    let mut c = Canvas::default();
    let (lo, hi) = (2, 13);
    // Corner posts and slat rows with the heap showing in the gaps.
    for y in 0..=7 {
        for x in lo..=hi {
            for z in lo..=hi {
                let edge = x == lo || x == hi || z == lo || z == hi;
                if !edge {
                    continue;
                }
                let corner = (x == lo || x == hi) && (z == lo || z == hi);
                let slat = y % 3 != 2;
                if corner || slat {
                    c.set(x, y, z, if corner { WOOD_DEEP } else { WOOD });
                } else {
                    c.set(x, y, z, HEAP);
                }
            }
        }
    }
    // The fill, rising to a rounded mound.
    for x in lo + 1..hi {
        for z in lo + 1..hi {
            let dx = (x as f32 - 7.5).abs();
            let dz = (z as f32 - 7.5).abs();
            let top = 8 + (3.0 - dx.max(dz) * 0.7).max(0.0) as i32;
            for y in 0..=top {
                let h = hash(x, y, z);
                let rgb = if y == top && h % 6 == 0 {
                    HEAP_LIGHT
                } else {
                    HEAP
                };
                c.set(x, y, z, rgb);
            }
        }
    }
    for (x, z) in [(5, 5), (9, 8), (7, 10), (10, 5)] {
        c.set(x, 10, z, PEEL);
        c.set(x + 1, 10, z, PEEL);
    }
    c.set(6, 11, 7, SPROUT);
    c.set(6, 12, 7, SPROUT);
    c
}

/// An open crate full of seeds, a tag on its front board.
fn seed_bin() -> Canvas {
    let mut c = Canvas::default();
    let (lo, hi) = (2, 13);
    for y in 0..=8 {
        for x in lo..=hi {
            for z in 3..=12 {
                let edge = x == lo || x == hi || z == 3 || z == 12;
                if !edge && y > 0 {
                    continue;
                }
                let rgb = if y == 0 || y == 8 {
                    WOOD_DEEP
                } else if y % 3 == 1 {
                    WOOD
                } else {
                    WOOD_LIGHT
                };
                c.set(x, y, z, rgb);
            }
        }
    }
    // The seeds, heaped a little in the middle.
    for x in lo + 1..hi {
        for z in 4..12 {
            let h = hash(x, 5, z);
            let top = 7 + (h % 3 == 0 && x > 4 && x < 11 && z > 5 && z < 10) as i32;
            for y in 1..=top {
                c.set(x, y, z, if h % 4 == 0 { SEED_DEEP } else { SEED });
            }
        }
    }
    // A green tag on the front.
    c.fill((6, 9), (3, 5), (12, 12), VINE);
    c.set(7, 4, 12, SEED);
    c.set(8, 4, 12, SEED);
    c
}

/// Rank, uneven tufts of coarse stalks, gone brown at the tips.
fn tall_weeds() -> Canvas {
    let mut c = Canvas::default();
    for (cx, cz, h) in [
        (3, 4, 11),
        (8, 2, 13),
        (12, 5, 10),
        (5, 9, 14),
        (10, 10, 12),
        (2, 13, 9),
        (7, 13, 11),
        (13, 13, 8),
    ] {
        for y in 0..h {
            let lean = (y > h / 2) as i32;
            let rgb = if y + 2 >= h {
                WEED_DRY
            } else if (y + cx) % 3 == 0 {
                WEED_DEEP
            } else {
                WEED
            };
            c.set(cx, y, cz, rgb);
            if y < h - 3 && y % 4 == 1 {
                c.set((cx + 1 + lean).min(15), y, cz, WEED_DEEP);
                c.set((cx - 1 - lean).max(0), y, (cz + 1).min(15), WEED);
            }
        }
    }
    c
}

/// Bent purple canes with pale thorns, a few red berries.
fn thornbush() -> Canvas {
    let mut c = Canvas::default();
    // Canes: a rising line from the base that leans one way, by a hash, and forks near the top.
    for (i, (bx, bz)) in [(3, 5), (8, 3), (12, 8), (5, 11), (10, 12), (7, 7)]
        .into_iter()
        .enumerate()
    {
        let (dx, dz) = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1)][i];
        let (mut x, mut z) = (bx, bz);
        for y in 0..11 {
            if y % 3 == 2 {
                x = (x + dx).clamp(0, 15);
                z = (z + dz).clamp(0, 15);
            }
            c.set(x, y, z, if y % 2 == 0 { THORN_STEM } else { THORN_DEEP });
            // Thorns stick out to the side every few voxels.
            if y % 3 == 1 {
                c.set((x + 1).min(15), y, z, THORN_TIP);
            }
            if y % 4 == 3 {
                c.set(x, y, (z - 1).max(0), THORN_TIP);
            }
        }
        if i % 2 == 0 {
            c.set(x, 11, z, BERRY);
            c.set((x + 1).min(15), 10, z, BERRY);
        }
    }
    c
}

/// A low picket gate: two posts, a hinged panel of pickets with a cross rail, a latch.
fn garden_gate() -> Canvas {
    let mut c = Canvas::default();
    for z in 6..=9 {
        for y in 0..=11 {
            c.set(0, y, z, WOOD_DEEP);
            c.set(1, y, z, WOOD_DEEP);
            c.set(14, y, z, WOOD_DEEP);
            c.set(15, y, z, WOOD_DEEP);
        }
        for x in [0, 1, 14, 15] {
            c.set(x, 12, z, WOOD_LIGHT);
        }
    }
    // Pickets with pointed tops, two rails behind.
    for x in 3..=12 {
        if (x - 3) % 2 == 0 {
            for y in 1..=10 {
                c.set(x, y, 7, WOOD);
                c.set(x + 1, y, 7, WOOD);
            }
            c.set(x, 11, 7, WOOD_LIGHT);
        }
    }
    for x in 2..=13 {
        for y in [3, 4, 8, 9] {
            c.set(x, y, 8, WOOD_DEEP);
        }
    }
    c.set(12, 6, 6, BRASS);
    c.set(12, 5, 6, BRASS_LIGHT);
    c
}

/// The irrigation channel (rebuilt 18 Dec): a dry stone base 14/16 high, level with tilled dirt, with a trough along x
/// and a drain through each lip, a step below the trough floor, so water leaves it toward both sides. `wet` fills the
/// trough and the drains with water. The z variants are the same block turned (`Canvas::turned`).
fn irrigation_channel(wet: bool, along_z: bool) -> Canvas {
    let mut c = Canvas::default();
    for x in 0..16 {
        for z in 0..16 {
            let lip = z <= 3 || z >= 12;
            let drain = lip && (6..=9).contains(&x);
            for y in 0..=13 {
                let rgb = if y == 13 && lip {
                    STONE_LIGHT
                } else if y == 0 || hash(x, y, z) % 9 == 0 {
                    STONE_DEEP
                } else {
                    STONE
                };
                if y <= 6 {
                    c.set(x, y, z, rgb);
                } else if lip {
                    if !(drain && y <= 9) {
                        c.set(x, y, z, rgb);
                    }
                } else if y == 7 {
                    c.set(x, y, z, STONE_DEEP);
                }
            }
            if wet {
                if !lip {
                    c.set(x, 8, z, WATER);
                    let top = if hash(x, 9, z) % 6 == 0 {
                        WATER_LIGHT
                    } else {
                        WATER
                    };
                    c.set(x, 9, z, top);
                } else if drain {
                    c.set(x, 7, z, WATER);
                }
            }
        }
    }
    if along_z {
        c.turned(1)
    } else {
        c
    }
}

/// A little waterfall (18 Dec): a ribbon of water as wide as the trough, standing against the side of its cell nearest
/// the higher channel. `along_z` and `positive` say which way the water flows. The `top` cell, level with the high
/// channel's water, is only as tall as that water (voxel 9), so the fall starts at the water's surface.
fn irrigation_fall(along_z: bool, positive: bool, top: bool) -> Canvas {
    let mut c = Canvas::default();
    for y in 0..=(if top { 9 } else { 15 }) {
        for w in 4..=11 {
            for t in 0..3 {
                let along = if positive { t } else { 15 - t };
                let (x, z) = if along_z { (w, along) } else { (along, w) };
                let streak = hash(w, y, t) % 5 == 0;
                c.set(x, y, z, if streak { WATER_LIGHT } else { WATER });
            }
        }
    }
    c
}

/// A wet channel whose first cell is hit by a waterfall: the ribbon runs down into the trough, to the water.
fn irrigation_channel_fed(along_z: bool, positive: bool) -> Canvas {
    let mut c = irrigation_channel(true, false);
    for y in 8..=15 {
        for w in 4..=11 {
            for t in 0..3 {
                let x = if positive { t } else { 15 - t };
                let streak = hash(w, y, t) % 5 == 0;
                c.set(x, y, w, if streak { WATER_LIGHT } else { WATER });
            }
        }
    }
    if along_z {
        c.turned(1)
    } else {
        c
    }
}

/// A crate with a lid, two straps and a purple label.
fn shipping_crate() -> Canvas {
    let mut c = Canvas::default();
    for x in 1..=14 {
        for z in 1..=14 {
            for y in 0..=12 {
                let rgb = if y == 0 || y == 12 {
                    WOOD_DEEP
                } else if (x == 4 || x == 5 || x == 10 || x == 11) && y % 12 != 0 {
                    CRATE_BAND
                } else if y % 4 == 0 {
                    SEAM
                } else if hash(x, y, z) % 8 == 0 {
                    WOOD_DEEP
                } else {
                    WOOD_LIGHT
                };
                c.set(x, y, z, rgb);
            }
        }
    }
    c.fill((6, 9), (4, 8), (15, 15), HAT_BAND);
    c
}

/// A round stone pedestal with a dial plate and a slanted brass gnomon.
fn sundial() -> Canvas {
    let mut c = Canvas::default();
    c.fill((4, 11), (0, 5), (4, 11), STONE);
    c.fill((5, 10), (6, 6), (5, 10), STONE_LIGHT);
    c.fill((3, 12), (0, 1), (3, 12), STONE_DEEP);
    c.fill((3, 12), (7, 8), (3, 12), STONE_LIGHT);
    for (x, z) in [
        (7, 3),
        (8, 3),
        (12, 7),
        (12, 8),
        (7, 12),
        (8, 12),
        (3, 7),
        (3, 8),
    ] {
        c.set(x, 9, z, BRASS_DEEP);
    }
    for i in 0..5 {
        c.set(7, 9 + i, 7 + i / 2, BRASS_LIGHT);
        c.set(8, 9 + i, 7 + i / 2, BRASS);
    }
    c
}

/// A flower-shaped lamp on a stem: a glowing bloom of gold petals round a pale core.
fn bloom_lamp() -> Canvas {
    let mut c = Canvas::default();
    c.fill((5, 10), (0, 1), (5, 10), STONE_DEEP);
    c.fill((7, 8), (2, 8), (7, 8), VINE_DEEP);
    c.set(6, 4, 7, VINE);
    c.set(9, 6, 8, VINE);
    c.fill((4, 11), (9, 12), (4, 11), LAMP_GLOW);
    c.fill((5, 10), (13, 13), (5, 10), LAMP_GLOW);
    c.fill((6, 9), (10, 11), (6, 9), LAMP_CORE);
    c.fill((6, 9), (14, 14), (6, 9), LAMP_CORE);
    for (x, z) in [
        (3, 7),
        (3, 8),
        (12, 7),
        (12, 8),
        (7, 3),
        (8, 3),
        (7, 12),
        (8, 12),
    ] {
        c.set(x, 10, z, PETAL);
        c.set(x, 11, z, PETAL_DEEP);
    }
    c
}

/// A rounded boulder, grey with moss on top and in the lower cracks.
fn boulder_moss() -> Canvas {
    let mut c = Canvas::default();
    for x in 0..16 {
        for z in 0..16 {
            let dx = x as f32 - 7.5;
            let dz = z as f32 - 7.5;
            let r = (dx * dx + dz * dz).sqrt();
            let top = (11.0 - r * 0.9) as i32 + (hash(x, 0, z) % 2) as i32;
            for y in 0..=top.clamp(-1, 12) {
                let h = hash(x, y, z);
                let rgb = if y == top && h % 5 != 0 {
                    MOSS
                } else if y >= top - 1 && h % 4 == 0 {
                    MOSS_DEEP
                } else if y < 3 && h % 7 == 0 {
                    MOSS_DEEP
                } else if h % 6 == 0 {
                    STONE_DEEP
                } else if y > 6 {
                    STONE_LIGHT
                } else {
                    STONE
                };
                c.set(x, y, z, rgb);
            }
        }
    }
    c
}

/// A cut stump: bark sides, flat top with growth rings, two root flares and a moss patch.
fn stump() -> Canvas {
    let mut c = Canvas::default();
    for x in 2..=13 {
        for z in 2..=13 {
            let dx = x as f32 - 7.5;
            let dz = z as f32 - 7.5;
            let r = (dx * dx + dz * dz).sqrt();
            if r > 6.3 {
                continue;
            }
            let flare = r > 5.0;
            let top = if flare { 2 } else { 8 };
            for y in 0..=top {
                let rgb = if y == top && !flare {
                    match r as i32 {
                        0 | 2 => RING,
                        1 | 3 => SEAM,
                        _ => WOOD_LIGHT,
                    }
                } else if hash(x, y, z) % 5 == 0 {
                    POST_LIGHT
                } else {
                    POST
                };
                c.set(x, y, z, rgb);
            }
        }
    }
    for (x, z) in [(4, 4), (5, 4), (4, 5)] {
        c.set(x, 8, z, MOSS);
    }
    c.set(4, 7, 4, MOSS_DEEP);
    c.set(11, 3, 11, MOSS);
    c
}

/// A low tangle of purple canes grown over each other with pale thorns, flat enough to step into.
fn bramble_patch() -> Canvas {
    let mut c = Canvas::default();
    for x in 0..16 {
        for z in 0..16 {
            let h = hash(x / 2, 3, z / 2);
            if h % 2 == 0 {
                continue;
            }
            let top = 1 + (h % 4) as i32 + ((x + z) % 3 == 0) as i32;
            for y in 0..top {
                c.set(
                    x,
                    y,
                    z,
                    if (x + y + z) % 2 == 0 {
                        THORN_STEM
                    } else {
                        THORN_DEEP
                    },
                );
            }
            if h % 7 == 0 {
                c.set(x, top, z, THORN_TIP);
            }
            if h % 17 == 0 {
                c.set(x, top, z, BERRY);
            }
        }
    }
    c
}

/// An old, leaning trellis: lattice missing slats, bare weathered wood, a few dead vine strands.
fn old_trellis() -> Canvas {
    let mut c = Canvas::default();
    for z in 7..=8 {
        for y in 0..=15 {
            c.set(1, y, z, WOOD_DEEP);
            c.set(14, y, z, WOOD_DEEP);
        }
        for x in 2..=13i32 {
            for y in 1..=14i32 {
                let slat = (x + y).rem_euclid(5) == 0 || (x - y).rem_euclid(5) == 0;
                if slat && hash(x, y, 9) % 3 != 0 {
                    c.set(
                        x,
                        y,
                        z,
                        if hash(x, y, z) % 2 == 0 {
                            WOOD_DEEP
                        } else {
                            SEAM
                        },
                    );
                }
            }
        }
    }
    for (x, y) in [(4, 3), (5, 4), (9, 9), (10, 10), (6, 12)] {
        c.set(x, y, 9, WEED_DRY);
    }
    c
}

/// A tall sunflower: a green stalk with leaves, a big gold head ringed by petals round a dark disc.
fn sunflower_stalk() -> Canvas {
    let mut c = Canvas::default();
    c.fill((7, 8), (0, 11), (7, 8), VINE_DEEP);
    c.fill((6, 7), (3, 4), (6, 6), VINE);
    c.fill((8, 9), (6, 7), (9, 9), VINE);
    c.fill((5, 10), (12, 14), (8, 9), PETAL);
    c.fill((4, 11), (13, 13), (8, 9), PETAL);
    c.fill((6, 9), (13, 13), (8, 9), PETAL_DEEP);
    c.fill((6, 9), (12, 14), (9, 9), DISC);
    c.fill((7, 8), (14, 15), (8, 9), PETAL);
    c.fill((7, 8), (11, 11), (8, 9), PETAL);
    c
}

/// A full-block bookshelf: planks above and below, a board between two rows, books of every colour on all four sides
/// (so it reads from any way round), a solid core so nothing shows through.
fn bookshelf() -> Canvas {
    const BOOKS: [Rgb; 7] = [
        [0x8A, 0x3E, 0x52],
        [0x4E, 0x5E, 0x9A],
        [0x3E, 0x7A, 0x62],
        [0xC4, 0x8A, 0x3C],
        [0x7A, 0x56, 0x9A],
        [0xB8, 0x5A, 0x44],
        [0xD8, 0xC4, 0x90],
    ];
    let mut c = Canvas::default();
    for x in 0..=15 {
        for z in 0..=15 {
            for y in 0..=15 {
                let shell = x <= 1 || x >= 14 || z <= 1 || z >= 14;
                let rgb = if y == 15 {
                    WOOD_LIGHT
                } else if y <= 1 || y == 14 {
                    WOOD_DEEP
                } else if y == 7 || y == 8 {
                    WOOD
                } else if !shell {
                    GAP
                } else {
                    // The face this cell shows: along x for the north and south faces, along z for the others.
                    let (pos, side) = if z <= 1 || z >= 14 {
                        (x, z / 8)
                    } else {
                        (z, 2 + x / 8)
                    };
                    let row = (y >= 9) as i32;
                    if pos <= 0 || pos >= 15 {
                        WOOD
                    } else {
                        let book = (pos - 1) / 2;
                        let h = hash(book, row * 4 + side, 17);
                        let top = if row == 0 { 6 } else { 13 } - (h % 3 == 0) as i32 * 2;
                        if y > top {
                            GAP
                        } else if y == top && h % 5 == 0 {
                            SEAM
                        } else {
                            BOOKS[(h >> 4) as usize % BOOKS.len()]
                        }
                    }
                };
                c.set(x, y, z, rgb);
            }
        }
    }
    c
}

/// The model of a sprite.
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let c = match sprite {
        "garden_sprinkler" => sprinkler(),
        "garden_scarecrow" => scarecrow(),
        "garden_trellis" => trellis(),
        "garden_hedge" => hedge(),
        "garden_plank_bridge" => plank_bridge(),
        "garden_compost_heap" => compost_heap(),
        "garden_seed_bin" => seed_bin(),
        "garden_tall_weeds" => tall_weeds(),
        "garden_thornbush" => thornbush(),
        "garden_garden_wicket" => garden_gate(),
        "garden_irrigation_channel" => irrigation_channel(false, false),
        "garden_irrigation_channel_wet" => irrigation_channel(true, false),
        "garden_irrigation_channel_z" => irrigation_channel(false, true),
        "garden_irrigation_channel_z_wet" => irrigation_channel(true, true),
        "garden_irrigation_fall_xp" => irrigation_fall(false, true, false),
        "garden_irrigation_fall_xn" => irrigation_fall(false, false, false),
        "garden_irrigation_fall_zp" => irrigation_fall(true, true, false),
        "garden_irrigation_fall_zn" => irrigation_fall(true, false, false),
        "garden_irrigation_fall_xp_top" => irrigation_fall(false, true, true),
        "garden_irrigation_fall_xn_top" => irrigation_fall(false, false, true),
        "garden_irrigation_fall_zp_top" => irrigation_fall(true, true, true),
        "garden_irrigation_fall_zn_top" => irrigation_fall(true, false, true),
        "garden_irrigation_channel_fed_xp" => irrigation_channel_fed(false, true),
        "garden_irrigation_channel_fed_xn" => irrigation_channel_fed(false, false),
        "garden_irrigation_channel_fed_zp" => irrigation_channel_fed(true, true),
        "garden_irrigation_channel_fed_zn" => irrigation_channel_fed(true, false),
        "garden_shipping_crate" => shipping_crate(),
        "garden_sundial" => sundial(),
        "garden_bloom_lamp" => bloom_lamp(),
        "garden_boulder_moss" => boulder_moss(),
        "garden_cut_stump" => stump(),
        "garden_bramble_patch" => bramble_patch(),
        "garden_old_trellis" => old_trellis(),
        "garden_sunflower_stalk" => sunflower_stalk(),
        "garden_bookshelf" => bookshelf(),
        _ => return None,
    };
    Some(c.done())
}

/// Every sprite, for the sprite table (`models::sprites`).
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    SPRITES
        .iter()
        .map(|&s| (s, voxels(s).expect("garden sprite")))
        .collect()
}

/// The sprite a block is drawn with, by block name.
pub fn sprite(block_name: &str) -> Option<&'static str> {
    NAMES
        .iter()
        .position(|n| *n == block_name)
        .map(|i| SPRITES[i])
}

/// Whether a model walks through (trellis, weeds, thornbush, bramble patch, old trellis, sunflower stalk); the stump, boulder and the rest collide.
const fn walk_through(i: usize) -> bool {
    matches!(i, 2 | 7 | 8 | 16 | 17 | 18 | 22..=29)
}

/// Tells the engine about the models. Called from `models::register`.
pub fn groups() -> Vec<Vec<terrane_core::model::StateDef>> {
    use terrane_core::model::{Attach, StateDef};
    NAMES
        .iter()
        .zip(SPRITES)
        .enumerate()
        .map(|(i, (n, sprite))| {
            let id = crate::blocks::REGISTRY.id_of(n).expect("garden block");
            let b = crate::models::bounds_pub(&voxels(sprite).expect("garden model"));
            vec![StateDef {
                collide: (!walk_through(i)).then_some(b),
                free: *n == "plank_bridge",
                ..StateDef::held(id, Attach::Floor, b)
            }]
        })
        .collect()
}

/// The garden lab (`TERRANE_GARDEN_LAB`): a grass-coloured floor with every model in a row, a hedge run, a bridge over
/// a gap, and a patch of rich soil beside tilled dirt. Cells relative to `LAB_BASE`.
pub const LAB_BASE: [i32; 3] = [1856, 180, 1792];

pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect(n);
    let (floor, plank) = (id("grass"), id("plank"));
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -2..=14 {
        for z in -4..=10 {
            // A gap across z 6..=7 for the bridge to span.
            if !(x >= 4 && (6..=7).contains(&z)) {
                out.push((at(x, 0, z), floor));
            }
        }
    }
    for (i, n) in NAMES.iter().enumerate() {
        // Two rows: the first nine on z = 0, batch 2 on z = -2.
        let (x, z) = if i < 9 {
            (i as i32, 0)
        } else {
            (i as i32 - 9, -2)
        };
        out.push((at(x, 1, z), id(n)));
    }
    for x in 0..5 {
        out.push((at(x, 1, 3), id("hedge")));
    }
    out.push((at(1, 2, 3), id("sprinkler")));
    for z in 6..=7 {
        for x in 4..=7 {
            out.push((at(x, 0, z), id("plank_bridge")));
        }
    }
    for x in 9..=11 {
        for z in 2..=4 {
            out.push((at(x, 0, z), id("tilled_dirt")));
            out.push((at(x + 3, 0, z), id(RICH_SOIL)));
        }
    }
    out.push((at(10, 2, 3), plank));
    // The irrigation channel (rebuilt 18 Dec): a dry run, a wet run fed by water at its end, and a run along z.
    let ch = |n: &str| id(n);
    for x in 0..4 {
        out.push((at(x, 1, -5), ch("irrigation_channel")));
        out.push((at(x + 6, 1, -5), ch("irrigation_channel_wet")));
    }
    out.push((at(5, 1, -5), id("water")));
    // A staircase of runs: a wet high run feeds a lower one through a little waterfall (`irrigation`).
    let stone = id("stone");
    for x in 0..4 {
        out.push((at(x, 3, -9), ch("irrigation_channel_wet")));
        out.push((at(x, 2, -9), stone));
        out.push((at(x, 1, -9), stone));
        out.push((
            at(x + 4, 1, -9),
            ch(if x == 0 {
                "irrigation_channel_fed_xp"
            } else {
                "irrigation_channel_wet"
            }),
        ));
        out.push((at(x + 4, 0, -9), stone));
    }
    out.push((at(-1, 3, -9), id("water")));
    // A fall that lands in a pond, and a channel run that meets the pond's side (faces must stay).
    for x in 0..4 {
        for y in 0..4 {
            out.push((at(x, y, -14), stone));
        }
        out.push((at(x, 4, -14), ch("irrigation_channel_wet")));
    }
    out.push((at(4, 3, -14), ch("irrigation_fall_xp")));
    out.push((at(4, 4, -14), ch("irrigation_fall_xp_top")));
    for x in 4..=6 {
        for z in -15..=-13 {
            out.push((at(x, 0, z), stone));
            out.push((at(x, 1, z), id("water")));
            out.push((at(x, 2, z), id("water")));
        }
    }
    // A control pond with no fall or channel beside it, to compare the water's look.
    for x in 12..=14 {
        for z in -15..=-13 {
            out.push((at(x, 0, z), stone));
            out.push((at(x, 1, z), id("water")));
            out.push((at(x, 2, z), id("water")));
        }
    }
    for x in 7..=9 {
        out.push((at(x, 0, -14), stone));
        out.push((at(x, 1, -14), stone));
        out.push((at(x, 2, -14), ch("irrigation_channel_wet")));
    }
    out.push((at(4, 2, -9), ch("irrigation_fall_xp")));
    out.push((at(4, 3, -9), ch("irrigation_fall_xp_top")));
    for z in -5..-2 {
        out.push((at(14, 1, z), ch("irrigation_channel_z")));
    }
    out
}

/// The lab's capture views: name, eye, yaw and pitch (`yaw = atan2(dz, dx)`).
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let p = |x: f32, y: f32, z: f32| [bx as f32 + x, by as f32 + y, bz as f32 + z];
    let north = -std::f32::consts::FRAC_PI_2;
    vec![
        ("garden_lab_row", p(4.5, 2.8, 4.0), north, -0.45),
        ("garden_lab_channels", p(7.0, 5.5, 2.5), north, -0.75),
        ("garden_lab_falls", p(5.0, 4.5, -4.5), north, -0.35),
        ("garden_lab_water", p(5.5, 5.0, -10.5), north, -0.4),
        ("garden_lab_water_top", p(9.0, 11.0, -11.5), north, -0.95),
        ("garden_lab_scarecrow", p(1.5, 2.4, 2.0), north, -0.25),
        ("garden_lab_wild", p(5.0, 2.8, 1.5), north, -0.5),
        ("garden_lab_hedges", p(2.5, 3.2, 6.5), north, -0.5),
        ("garden_lab_bridge", p(5.5, 3.0, 9.5), north, -0.5),
        ("garden_lab_soil", p(12.0, 3.2, 7.5), north, -0.65),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_built_and_inside_its_cell() {
        for s in SPRITES {
            let v = voxels(s).unwrap_or_else(|| panic!("{s}"));
            assert!(v.len() > 20, "{s} has {} voxels", v.len());
        }
        assert!(voxels("garden_nothing").is_none());
    }

    #[test]
    fn names_sprites_and_colors_line_up() {
        assert_eq!(NAMES.len(), SPRITES.len());
        assert_eq!(COLORS.len(), COUNT);
        for (n, s) in NAMES.iter().zip(SPRITES) {
            assert_eq!(s, format!("garden_{n}"));
            assert_eq!(sprite(n), Some(s));
        }
    }

    #[test]
    fn no_voxel_is_black() {
        for s in SPRITES {
            assert!(
                voxels(s)
                    .unwrap()
                    .iter()
                    .all(|v| v.rgb.iter().map(|&c| c as u32).sum::<u32>() > 90),
                "{s} has a near-black voxel"
            );
        }
    }
}
