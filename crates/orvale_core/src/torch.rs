//! The torch (13 Dec 2026): a small flame on a stick that lights the cells round it.
//!
//! It is a model block like the lantern (`models`): one id per state, the floor state is the item, and a break in any
//! state drops it. It stands on the top of a solid block or leans on the side of one (four wall states, the flame
//! pushed out from the wall), but never hangs. The light is the engine's block light (`terrane_core::light`): every
//! state is marked a lamp (`register`), so the flood fill treats it like a lantern.
//!
//! Art: a 2 by 2 stick of warm wood with a charred tip, and a four-wide flame of orange with a pale gold core. The
//! core is drawn unlit (`models::CORE`), so it stays bright in a dark hand and in the dark. Shade is blue-purple.
use crate::blocks;
use crate::models::Canvas;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;
use terrane_core::model::{Attach, Dir};

type Rgb = [u8; 3];

const WOOD: Rgb = [0x9A, 0x6E, 0x44];
const WOOD_D: Rgb = [0x78, 0x54, 0x42];
const CHAR: Rgb = [0x4E, 0x42, 0x5A];
const FLAME: Rgb = [0xE8, 0x84, 0x2E];
const FLAME_H: Rgb = [0xF7, 0xB4, 0x5A];
const CORE: Rgb = crate::models::CORE;

/// The torch's states: block name, how it is held, sprite name. The first is the base: the id the item places.
pub const TORCH: [(&str, Attach, &str); 5] = [
    ("torch", Attach::Floor, "model_torch_floor"),
    (
        "torch_wall_e",
        Attach::Wall(Dir::East),
        "model_torch_wall_e",
    ),
    (
        "torch_wall_w",
        Attach::Wall(Dir::West),
        "model_torch_wall_w",
    ),
    (
        "torch_wall_s",
        Attach::Wall(Dir::South),
        "model_torch_wall_s",
    ),
    (
        "torch_wall_n",
        Attach::Wall(Dir::North),
        "model_torch_wall_n",
    ),
];

/// Whether `id` is any state of the torch.
pub fn is_torch(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| TORCH.iter().any(|(n, _, _)| *n == d.name))
}

/// The flame with its stick top at `(zc, y)`: a four-wide shell of orange round a pale core, two layers, then a
/// two-wide core and a one-cell tip. `zc` is the flame's low z cell; x is always 7 and 8 at the centre.
fn flame(c: &mut Canvas, zc: i32, y: i32) {
    // Shell, two layers; the corners of the upper layer are cut so the flame reads round.
    c.fill((6, 9), (y, y), (zc - 1, zc + 2), FLAME);
    c.fill((6, 9), (y + 1, y + 1), (zc - 1, zc + 2), FLAME);
    for (x, z) in [(6, zc - 1), (9, zc - 1), (6, zc + 2), (9, zc + 2)] {
        c.set(x, y + 1, z, FLAME_H);
    }
    c.fill((7, 8), (y, y + 1), (zc, zc + 1), CORE);
    c.fill((7, 8), (y + 2, y + 2), (zc, zc + 1), CORE);
    c.set(7, y + 3, zc, FLAME_H);
}

/// The torch standing on a block: a stick on cells 7 and 8, y 0 to 9, a charred tip, the flame above.
fn floor() -> Canvas {
    let mut c = Canvas::default();
    c.fill((7, 8), (0, 8), (7, 8), WOOD);
    c.fill((8, 8), (0, 8), (7, 8), WOOD_D);
    c.fill((7, 8), (9, 9), (7, 8), CHAR);
    flame(&mut c, 7, 10);
    c
}

/// The torch on a wall, drawn against the wall at the low-z edge (north): the stick leans out and up from the wall,
/// two cells up for every cell out, the flame over its end.
fn wall_north() -> Canvas {
    let mut c = Canvas::default();
    for (z, y) in [(0, 3), (1, 4), (2, 5), (3, 6), (4, 7), (5, 8)] {
        c.fill((7, 7), (y, y + 1), (z, z), WOOD);
        c.fill((8, 8), (y, y + 1), (z, z), WOOD_D);
    }
    c.fill((7, 8), (9, 9), (5, 5), CHAR);
    flame(&mut c, 5, 10);
    c
}

/// The model of one state, by sprite name.
pub fn voxels_of(sprite: &str) -> Option<Vec<Voxel>> {
    Some(match sprite {
        "model_torch_floor" => floor().done(),
        "model_torch_wall_n" => wall_north().done(),
        "model_torch_wall_e" => wall_north().turned(1).done(),
        "model_torch_wall_s" => wall_north().turned(2).done(),
        "model_torch_wall_w" => wall_north().turned(3).done(),
        _ => return None,
    })
}

/// Every torch sprite, for the sprite table (`sprites::all`).
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    TORCH
        .iter()
        .map(|&(_, _, s)| (s, voxels_of(s).expect("torch sprite")))
        .collect()
}

/// The sprite of a torch state block, if it is one.
pub fn sprite_of(id: BlockId) -> Option<&'static str> {
    let name = blocks::def(id)?.name;
    TORCH
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|&(_, _, s)| s)
}

/// The torch as one model group for the engine's table (`models::register`): the floor state is the base.
pub fn group() -> Vec<terrane_core::model::StateDef> {
    TORCH
        .iter()
        .map(|&(name, attach, sprite)| {
            terrane_core::model::StateDef::held(
                blocks::REGISTRY.id_of(name).expect("torch block"),
                attach,
                crate::models::bounds(&voxels_of(sprite).expect("torch sprite")),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_has_a_model_inside_the_cell() {
        for (name, _, sprite) in TORCH {
            let v = voxels_of(sprite).unwrap_or_else(|| panic!("{name}"));
            assert!(!v.is_empty(), "{name}");
        }
    }

    #[test]
    fn the_floor_state_is_first_and_the_states_are_distinct_blocks() {
        let ids: Vec<_> = TORCH
            .iter()
            .map(|(n, _, _)| blocks::REGISTRY.id_of(n).expect(n))
            .collect();
        let mut s = ids.clone();
        s.sort();
        s.dedup();
        assert_eq!(s.len(), 5);
        assert!(is_torch(ids[0]) && is_torch(ids[4]));
    }

    #[test]
    fn a_torch_is_a_light_source_in_every_state() {
        crate::ground::mark_prop_blocks();
        for (n, _, _) in TORCH {
            let id = blocks::REGISTRY.id_of(n).unwrap();
            assert!(terrane_core::block::is_lamp(id), "{n}");
        }
    }
}
