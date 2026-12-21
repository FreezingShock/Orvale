//! The cooking stations and knives (15 Dec 2026), the groundwork for the farming kitchen. Nothing here cooks yet: the
//! stations only stand, face the player and break, and the knives are items with a recipe and a look.
//!
//! One table, [`STATIONS`], says what a station is, so a later function (smoking, blasting, cutting) hooks to a name
//! here and not to a pile of ids:
//! - the blast furnace and the smoker are cubes like the furnace, with their front toward the player (the mouth is
//!   `block_art`'s front pattern, as for `furnace_face`). Their four facings are `blast_furnace`, `blast_furnace_w`,
//!   `_n`, `_e`, and likewise for the smoker.
//! - the cutting board is a flat fine-voxel model, its handle toward the player, four facings the same way.
//! The turn is the chest's quarter: 0 south, 1 west, 2 north, 3 east, the way the front faces.
use crate::blocks;
use crate::models::Canvas;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];

/// What a station's four facings are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// A cube with a front face (`Art::front`).
    Cube,
    /// A fine-voxel model (`voxels`).
    Model,
}

/// One cooking station: its item name, shape, block colour and what it will do.
pub struct Station {
    /// The item and the south-facing block. The other facings add `_w`, `_n`, `_e`.
    pub name: &'static str,
    pub shape: Shape,
    pub color: Rgb,
    /// What the station will cook with, for the code that wires it up later. Nothing reads it yet.
    pub job: &'static str,
}

// FUTURE (Nate's diagram, 15 Dec 2026, not built): a combined station that does the jobs of all three furnaces (ores like
// the blast furnace, food like the smoker, blocks like a kiln) fast. When it comes it is one more row here, with its own
// four facings in `FACING_NAMES`, and its `job` names the three.
pub const STATIONS: [Station; 3] = [
    Station {
        name: "blast_furnace",
        shape: Shape::Cube,
        color: [112, 116, 140],
        job: "smelt ore and metal fast",
    },
    Station {
        name: "smoker",
        shape: Shape::Cube,
        color: [120, 86, 66],
        job: "cook food fast",
    },
    Station {
        name: "cutting_board",
        shape: Shape::Model,
        color: [196, 146, 92],
        job: "cut food with a knife",
    },
];

/// The block names of every facing, station by station then quarter (0 south, 1 west, 2 north, 3 east). These are the
/// ids appended last of all (`blocks::DEFS`).
pub const FACING_NAMES: [&str; 12] = [
    "blast_furnace",
    "blast_furnace_w",
    "blast_furnace_n",
    "blast_furnace_e",
    "smoker",
    "smoker_w",
    "smoker_n",
    "smoker_e",
    "cutting_board",
    "cutting_board_w",
    "cutting_board_n",
    "cutting_board_e",
];

/// The cutting board's item name.
pub const BOARD_NAME: &str = "cutting_board";

/// The sprite name of a cutting board facing, by quarter.
pub const BOARD_SPRITES: [&str; 4] = [
    "model_cutting_board",
    "model_cutting_board_w",
    "model_cutting_board_n",
    "model_cutting_board_e",
];

/// The knives, one per metal: item key, name.
pub const KNIVES: [&str; 3] = [
    "orvale:iron_knife",
    "orvale:gold_knife",
    "orvale:diamond_knife",
];

/// Whether an item key is a knife.
pub fn is_knife(key: &str) -> bool {
    KNIVES.contains(&key)
}

/// The station a block name belongs to and which way it faces, if it is a station block.
fn split(name: &str) -> Option<(&'static Station, u8)> {
    let i = FACING_NAMES.iter().position(|n| *n == name)?;
    Some((&STATIONS[i / 4], (i % 4) as u8))
}

/// The item a facing's name is a variant of (`cutting_board_w` -> `cutting_board`), or `None` for any other name.
pub fn base_of(name: &str) -> Option<&'static str> {
    split(name).map(|(s, _)| s.name)
}

/// Which way a station block faces, and `None` for any other block.
pub fn quarter(id: BlockId) -> Option<u8> {
    split(blocks::def(id)?.name).map(|(_, q)| q)
}

/// The station a block is, if it is one.
pub fn station_of(id: BlockId) -> Option<&'static Station> {
    split(blocks::def(id)?.name).map(|(s, _)| s)
}

/// Whether a block is the south-facing item of a station (what the bag holds and a placement starts from).
pub fn is_item(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| STATIONS.iter().any(|s| s.name == d.name))
}

/// Whether a block is a turned copy of a station's item (never an item of its own).
pub fn is_variant(id: BlockId) -> bool {
    quarter(id).is_some() && !is_item(id)
}

/// The facing block of `station` for `quarter`.
pub fn state(station: &str, quarter: u8) -> Option<BlockId> {
    let s = STATIONS.iter().position(|s| s.name == station)?;
    blocks::REGISTRY.id_of(FACING_NAMES[s * 4 + (quarter % 4) as usize])
}

/// The station block a player places while looking along `look`: its front turns to the player.
pub fn for_look(station: BlockId, look: [f32; 3]) -> BlockId {
    let name = station_of(station).map_or("", |s| s.name);
    state(name, crate::furnace_face::quarter_for_look(look)).unwrap_or(station)
}

/// The shader face index of a cube station's front for `quarter` (the furnace's rule).
pub fn front_face(quarter: u8) -> u8 {
    crate::furnace_face::front_face(quarter)
}

/// The sprite of a cutting board block, by block name.
pub fn board_sprite(name: &str) -> Option<&'static str> {
    let (s, q) = split(name)?;
    (s.shape == Shape::Model).then(|| BOARD_SPRITES[q as usize])
}

const BOARD: Rgb = [200, 152, 98];
const BOARD_L: Rgb = [222, 178, 120];
const BOARD_D: Rgb = [150, 104, 64];
const GROOVE: Rgb = [132, 90, 56];
const HANDLE: Rgb = [112, 76, 52];

/// The board facing south: a thick plank lying flat, a juice groove round its edge, a hole in the handle at the front
/// (+z).
fn board() -> Canvas {
    let mut c = Canvas::default();
    c.fill((2, 13), (0, 1), (3, 12), BOARD);
    c.fill((2, 13), (2, 2), (3, 12), BOARD_L);
    // The underside and the side edges a shade darker.
    c.fill((2, 13), (0, 0), (3, 12), BOARD_D);
    c.fill((2, 2), (1, 2), (3, 12), BOARD_D);
    c.fill((13, 13), (1, 2), (3, 12), BOARD_D);
    // A groove inside the rim,.
    for x in 4..=11 {
        c.set(x, 2, 5, GROOVE);
        c.set(x, 2, 10, GROOVE);
    }
    for z in 5..=10 {
        c.set(4, 2, z, GROOVE);
        c.set(11, 2, z, GROOVE);
    }
    // The handle sticks out of the front, with a hole through it.
    c.fill((6, 9), (0, 2), (13, 15), HANDLE);
    c.fill((6, 9), (2, 2), (13, 15), BOARD_D);
    c.set(7, 1, 14, [60, 44, 48]);
    c.set(8, 1, 14, [60, 44, 48]);
    c
}

/// The model of one cutting board facing, by sprite name (`models::voxels_of` calls this).
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let q = BOARD_SPRITES.iter().position(|s| *s == sprite)?;
    Some(board().turned(q as u8).done())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_facing_is_a_block_and_round_trips() {
        for (i, name) in FACING_NAMES.iter().enumerate() {
            let id = blocks::REGISTRY.id_of(name).expect("station block");
            assert_eq!(quarter(id), Some((i % 4) as u8), "{name}");
            assert_eq!(station_of(id).map(|s| s.name), Some(STATIONS[i / 4].name));
            assert_eq!(is_item(id), i % 4 == 0, "{name}");
            assert_eq!(state(STATIONS[i / 4].name, (i % 4) as u8), Some(id));
        }
    }

    #[test]
    fn the_front_turns_to_the_player() {
        let board = blocks::REGISTRY.id_of("smoker").unwrap();
        // Looking east puts the player west of it: quarter 1. Looking north: quarter 0.
        assert_eq!(quarter(for_look(board, [1.0, 0.0, 0.0])), Some(1));
        assert_eq!(quarter(for_look(board, [0.0, 0.0, -1.0])), Some(0));
    }

    #[test]
    fn the_board_has_a_model_in_each_facing() {
        for sprite in BOARD_SPRITES {
            assert!(voxels(sprite).is_some_and(|v| !v.is_empty()), "{sprite}");
        }
    }

    #[test]
    fn knives_are_items_with_recipes() {
        for k in KNIVES {
            assert!(is_knife(k));
            assert!(
                crate::gameplay::data::BLOCK_RECIPES
                    .iter()
                    .any(|r| r.key == k),
                "{k}"
            );
        }
    }
}
