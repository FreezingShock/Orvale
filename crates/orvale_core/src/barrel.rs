//! The barrel (15 Dec 2026): a directional container. Its hatch is on the front, the face that turns toward the player
//! when it is placed (the way the chest's clasp turns, `furnace_face` for the turn). A right click opens its
//! inventory, which is the chest's menu (`containers::Kind::Barrel`). While it is open, the app swaps in the open
//! state: the hatch is gone and the dark inside shows.
//!
//! Eight block ids, the chest's way: `barrel` is the closed barrel facing south (the item), `barrel_w`, `_n`, `_e`
//! turn it, and `barrel_open` plus its three turns are the same with the hatch open. All are fine-voxel model states
//! (`models::BARREL`), so the body walks through them and the aim hits their box.
use crate::models::Canvas;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];

const STAVE: Rgb = [168, 118, 70];
const STAVE_D: Rgb = [128, 86, 52];
const PLANK_L: Rgb = [196, 146, 92];
const PLANK_SEAM: Rgb = [116, 76, 46];
const HOOP: Rgb = [104, 96, 120];
const HOOP_D: Rgb = [72, 64, 92];
const LATCH: Rgb = [236, 184, 92];
const INSIDE: Rgb = [92, 62, 66];

/// The hoops' heights on the body (voxels of the 16 grid).
const HOOPS: [i32; 3] = [3, 8, 12];

/// The barrel's block states: block name and sprite name. Index `i`: `i % 4` is the quarter it faces, `i >= 4` open.
pub const BARREL: [(&str, &str); 8] = [
    ("barrel", "model_barrel"),
    ("barrel_w", "model_barrel_w"),
    ("barrel_n", "model_barrel_n"),
    ("barrel_e", "model_barrel_e"),
    ("barrel_open", "model_barrel_open"),
    ("barrel_open_w", "model_barrel_open_w"),
    ("barrel_open_n", "model_barrel_open_n"),
    ("barrel_open_e", "model_barrel_open_e"),
];

/// The closed barrel, front (the hatch) on the +z (south) face. `turned` gives the other facings.
fn closed() -> Canvas {
    let mut c = Canvas::default();
    // The staves: a box of wood, its vertical edges a shade darker so it reads as a round barrel.
    c.fill((2, 13), (0, 14), (2, 12), STAVE);
    c.fill((2, 2), (0, 14), (3, 11), STAVE_D);
    c.fill((13, 13), (0, 14), (3, 11), STAVE_D);
    // The top rim.
    c.fill((3, 12), (14, 14), (3, 11), PLANK_L);
    // Iron hoops round the body, one voxel in from each edge.
    for y in HOOPS {
        for x in 2..=13 {
            for z in 2..=12 {
                if x == 2 || x == 13 || z == 2 || z == 12 {
                    c.set(x, y, z, if y == HOOPS[1] { HOOP_D } else { HOOP });
                }
            }
        }
    }
    // The hatch on the front: boards with a seam, and a gold latch.
    c.fill((3, 12), (4, 11), (13, 13), PLANK_L);
    c.fill((3, 12), (7, 7), (13, 13), PLANK_SEAM);
    c.fill((7, 8), (8, 9), (14, 14), LATCH);
    c
}

/// The barrel with its hatch open: the front board is gone, the dark inside shows, and the hatch stands tipped out at
/// the side.
fn open() -> Canvas {
    let mut c = closed();
    // Clear the hatch: its boards and latch, then the inside behind it.
    c.fill((3, 12), (4, 11), (13, 14), INSIDE);
    c.fill((3, 12), (4, 11), (12, 12), INSIDE);
    c.fill((14, 14), (3, 12), (4, 12), PLANK_L);
    c
}

/// The model of one barrel state, by sprite name (`models::voxels_of` calls this for the barrel's sprites).
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let i = BARREL.iter().position(|(_, s)| *s == sprite)?;
    let base = if i >= 4 { open() } else { closed() };
    Some(base.turned((i % 4) as u8).done())
}

/// The barrel block id facing `quarter` (0 south, 1 west, 2 north, 3 east), shut or open.
pub fn state(quarter: u8, open: bool) -> BlockId {
    let i = (quarter % 4) as usize + if open { 4 } else { 0 };
    crate::blocks::REGISTRY
        .id_of(BARREL[i].0)
        .expect("barrel block")
}

/// Which way a barrel block faces (0 south, 1 west, 2 north, 3 east), and `None` for any other block.
pub fn quarter(id: BlockId) -> Option<u8> {
    let name = crate::blocks::def(id)?.name;
    let i = BARREL.iter().position(|(n, _)| *n == name)?;
    Some((i % 4) as u8)
}

/// Whether a block is any barrel: a facing, shut or open.
pub fn is_barrel(id: BlockId) -> bool {
    quarter(id).is_some()
}

/// The shut barrel a player places while looking along `look`: its hatch turns to the player, as the chest's does.
pub fn for_look(look: [f32; 3]) -> BlockId {
    let q = if look[0].abs() >= look[2].abs() {
        if look[0] > 0.0 {
            1
        } else {
            3
        }
    } else if look[2] > 0.0 {
        2
    } else {
        0
    };
    state(q, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_has_a_model_and_round_trips() {
        for (i, (name, sprite)) in BARREL.iter().enumerate() {
            assert!(voxels(sprite).is_some_and(|v| !v.is_empty()), "{sprite}");
            let id = crate::blocks::REGISTRY.id_of(name).expect("barrel block");
            assert_eq!(quarter(id), Some((i % 4) as u8));
            assert_eq!(state((i % 4) as u8, i >= 4), id);
        }
    }

    #[test]
    fn the_hatch_turns_to_the_player() {
        // Looking east puts the player west of the barrel, so the hatch faces west (quarter 1).
        assert_eq!(quarter(for_look([1.0, 0.0, 0.0])), Some(1));
        // Looking north puts the player south of the barrel: the hatch faces south (quarter 0).
        assert_eq!(quarter(for_look([0.0, 0.0, -1.0])), Some(0));
    }
}
