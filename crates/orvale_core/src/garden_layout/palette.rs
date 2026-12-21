//! Ground palettes for the Garden's map (21 Dec): what the plaza, avenue, paths, verges, fields and the wild coast are
//! made of. Pure functions of (x, z) and a hash, so the map stays deterministic. `column` in `mod.rs` asks this module
//! for the block; the zones, heights and tests do not change.
//!
//! Rules (BUILDING.md, DETAIL.md, the SkyBlock refs): ground is never one material, stone gets grass and flower
//! patches cut into it, paths have shoulders, edges get low walls and flowers, and every verge has a few plant types.
use super::*;

/// Garden flowers by colour family: warm, cool and pale (blocks that exist in the registry).
const WARM: [&str; 5] = [
    "marigold",
    "poppy_orange",
    "flower_yellow",
    "rose",
    "daisy_pink",
];
const COOL: [&str; 5] = ["lavender", "bluebell", "flower_blue", "aster", "foxglove"];
const PALE: [&str; 4] = ["daisy_white", "yarrow", "clover", "heather"];

/// One flower for a cell: the patch noise picks the family so flowers come in drifts, the hash picks the bloom.
pub(super) fn flower(x: i32, z: i32, h: u64) -> Cell {
    let patch = vnoise(x as f64 / 9.0, z as f64 / 9.0, 61);
    let list: &[&str] = if patch < 0.33 {
        &WARM
    } else if patch < 0.66 {
        &COOL
    } else {
        &PALE
    };
    Cell::Block(list[(h / 7) as usize % list.len()])
}

/// A low ground plant for verges and wild ground: flowers in drifts, ferns, clumps of mushrooms, bushes and grass.
/// `lush` is the share of cells (out of 100) that hold anything at all.
pub(super) fn verge_plant(x: i32, z: i32, h: u64, lush: u64) -> Cell {
    let r = h % 100;
    if r >= lush {
        return Cell::Air;
    }
    match (h / 100) % 20 {
        0..=7 => flower(x, z, h),
        8..=10 => Cell::Block("fern"),
        11 => Cell::Block("bracken"),
        12 => Cell::Block("mushroom"),
        13 | 14 => Cell::Block("bush"),
        15 => Cell::Block("sunflower"),
        _ => Cell::Block("tall_grass"),
    }
}

/// Centres of the plaza planters, relative to the pad centre: two pairs flanking the arrival axis (x 0). The north pair stands
/// far enough out that its crowns leave the view up the avenue from the spawn open.
pub(super) const PLANTERS: [(i32, i32); 4] = [(-8, -3), (8, -3), (-7, 4), (7, 4)];

/// The arrival medallion's centre, relative to the pad centre. The spawn and the return portal are at (0, 6); the
/// medallion and the axial walk to the avenue are centred on that line so the plaza is built around the arrival.
const MEDALLION: (f64, f64) = (0.0, 5.0);

/// The four lanterns of the plaza (relative to the pad centre): few and placed, not a ring.
pub(super) const LANTERNS: [(i32, i32); 4] = [(-9, 1), (9, 1), (-3, -9), (3, -9)];

/// Potted plants on the plaza paving, one beside each lantern post, by pad offset.
pub(super) const POTS: [((i32, i32), &str); 4] = [
    ((-8, 1), "potted_lavender"),
    ((8, 1), "potted_marigold"),
    ((-2, -9), "potted_poppy"),
    ((4, -9), "potted_bluebell"),
];

/// The entry plaza (`ex`, `ez` from the pad centre, radius `PAD_R`). A round medallion of gravel brick and stone round
/// the arrival, a wide stone walk running north on its axis, mossy and cobbled courses beyond, the rim breaking into
/// grass and flower patches, and four walled planters (5x5, a cherry tree in each; see `plaza_trees.rs`).
/// Returns the surface and what stands above it.
pub(super) fn plaza(x: i32, z: i32, ex: i32, ez: i32) -> (Cell, Cell) {
    let h = hash(x, z, 91);
    // Planters: stone-brick ring wall of low cobble, a turf bed of flowers inside; the tree stands in the middle.
    for (px, pz) in PLANTERS {
        let (dx, dz) = (ex - px, ez - pz);
        let ring = dx.abs().max(dz.abs());
        if ring == 2 {
            let wall = if h % 3 == 0 {
                "cobble_wall"
            } else {
                "mossy_cobble_wall"
            };
            return (Cell::Block("stone_brick"), Cell::Block(wall));
        }
        if ring == 1 {
            return (Cell::Hook(&GARDEN_TURF), flower(x, z, h));
        }
        if ring == 0 {
            return (Cell::Hook(&GARDEN_TURF), Cell::Air);
        }
    }
    let wob = 1.1 * (vnoise(x as f64 / 5.0, z as f64 / 5.0, 92) - 0.5);
    let r = ((ex * ex + ez * ez) as f64).sqrt() + wob;
    let (mx, mz) = (ex as f64 - MEDALLION.0, ez as f64 - MEDALLION.1);
    let rm = (mx * mx + mz * mz).sqrt() + wob;
    let roll = h % 100;
    // Grass and flowers take the rim back: none in the middle, a third of the outer ring.
    if r > 8.6 {
        let share = ((r - 8.6) * 15.0) as u64;
        if roll < share {
            let above = if h % 3 == 0 {
                flower(x, z, h)
            } else {
                Cell::Air
            };
            return (Cell::Hook(&GARDEN_TURF), above);
        }
    }
    let surface = if rm < 1.5 {
        Cell::Block("gravel_bricks")
    } else if rm < 2.5 {
        Cell::Block(if roll < 15 {
            "mossy_stone_brick"
        } else {
            "stone_brick"
        })
    } else if rm < 3.5 {
        // The medallion's cobble border.
        Cell::Block(if roll < 25 { "mossy_cobble" } else { "cobble" })
    } else if mx.abs() < 1.6 + wob && ez < 5 {
        // The axial walk north to the avenue: three wide, in clean stone brick.
        Cell::Block(if roll < 8 {
            "gravel_bricks"
        } else {
            "stone_brick"
        })
    } else if r < 7.2 {
        Cell::Block(match roll {
            0..=14 => "mossy_stone_brick",
            15..=24 => "cobble",
            25..=31 => "gravel_bricks",
            _ => "stone_brick",
        })
    } else {
        Cell::Block(match roll {
            0..=24 => "mossy_stone_brick",
            25..=34 => "mossy_cobble",
            35..=42 => "gravel",
            _ => "stone_brick",
        })
    };
    (surface, Cell::Air)
}

/// The avenue's paving: stone brick with mossy and cobbled courses and the odd cracked gravel brick.
pub(super) fn avenue(x: i32, z: i32) -> Cell {
    let h = hash(x, z, 93);
    // Drifts of moss follow noise, so the wear gathers in patches rather than salt and pepper.
    let moss = vnoise(x as f64 / 6.0, z as f64 / 6.0, 94);
    let roll = h % 100;
    Cell::Block(if moss > 0.62 && roll < 45 {
        "mossy_stone_brick"
    } else if roll < 6 {
        "cobble"
    } else if roll < 10 {
        "gravel_bricks"
    } else {
        "stone_brick"
    })
}

/// The 1-block-wide shoulder beside the avenue (`off` is the distance from the centre line, 1.6 to 2.6): gravel and
/// coarse dirt, so the paving does not end in a hard line against the grass.
pub(super) fn avenue_shoulder(x: i32, z: i32) -> Cell {
    let h = hash(x, z, 95);
    Cell::Block(match h % 10 {
        0..=4 => "gravel",
        5..=7 => "coarse_dirt",
        _ => "path",
    })
}

/// The block of a 1-block path between plots. Mostly trodden path, with coarse dirt and gravel in drifts and a
/// worn centre line.
pub(super) fn path(x: i32, z: i32, edge: f64, path_w: f64) -> Cell {
    let h = hash(x, z, 96);
    let drift = vnoise(x as f64 / 7.0, z as f64 / 7.0, 97);
    let rim = edge > path_w - 0.7;
    Cell::Block(if drift > 0.7 && h % 3 != 0 {
        "gravel"
    } else if rim && h % 4 == 0 {
        "coarse_dirt"
    } else if drift < 0.22 && h % 4 < 2 {
        "coarse_dirt"
    } else {
        "path"
    })
}

/// True for a block that makes up walkable path surface (the path network tests and trailheads read this).
pub(super) fn is_path_surface(c: Cell) -> bool {
    matches!(
        c,
        Cell::Block("path" | "coarse_dirt" | "gravel" | "gravel_bricks" | "cobble")
    )
}

/// What stands on a field's verge, on the grass between a path and its crop rows: mostly low, in drifts.
pub(super) fn verge(x: i32, z: i32, h: u64) -> Cell {
    verge_plant(x, z, h, 34)
}

/// The low wall or fence that edges a farmed plot: stone in mixed courses (a wall, never a full cobble cube).
pub(super) fn wall(h: u64) -> &'static str {
    match h % 5 {
        0 | 1 => "mossy_cobble_wall",
        2 => "stone_brick_wall",
        _ => "cobble_wall",
    }
}

/// The wild coast ground: grass with moss, coarse dirt and leaf-bare patches, and a lush mixed understorey.
pub(super) fn wilds(x: i32, z: i32, hh: u64) -> (Cell, Cell) {
    let patch = vnoise(x as f64 / 11.0, z as f64 / 11.0, 98);
    let surface = if patch > 0.78 && hh % 3 != 0 {
        Cell::Block("moss_block")
    } else if patch < 0.12 && hh % 3 != 0 {
        Cell::Block("coarse_dirt")
    } else {
        Cell::Hook(&GARDEN_TURF)
    };
    let above = match hh {
        0..=17 => Cell::Hook(&WILD_WEEDS),
        18..=22 => Cell::Block("bush"),
        23..=27 => Cell::Block("sunflower"),
        28..=29 => Cell::Hook(&WILD_BOULDER),
        30 => Cell::Hook(&WILD_BRAMBLE),
        31..=36 => Cell::Block("fern"),
        37..=39 => Cell::Block("bracken"),
        40..=41 => Cell::Block("mushroom"),
        42..=50 => flower(x, z, hh),
        51..=69 => Cell::Block("tall_grass"),
        _ => Cell::Air,
    };
    (surface, above)
}

/// Ground of a field that is not tilled soil (stubble, wild plots): coarse dirt and plain dirt in patches (both can be tilled) so a
/// resting field is not one flat brown.
pub(super) fn bare_soil(x: i32, z: i32, h: u64) -> Cell {
    let patch = vnoise(x as f64 / 6.0, z as f64 / 6.0, 99);
    Cell::Block(if patch > 0.66 && h % 3 != 0 {
        "coarse_dirt"
    } else {
        "dirt"
    })
}

/// Open ground inside a plot that would otherwise be a flat green stretch (DETAIL.md rule 1): in a patch of the
/// noise a thick drift of low flowers and ferns, elsewhere nothing, so the planting comes in clumps.
pub(super) fn drift(x: i32, z: i32, h: u64) -> Cell {
    let n = vnoise(x as f64 / 8.0, z as f64 / 8.0, 100);
    if n > 0.6 && h % 100 < 45 {
        verge_plant(x, z, h / 3, 100)
    } else {
        Cell::Air
    }
}
