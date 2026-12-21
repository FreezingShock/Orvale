//! The ladder (15 Dec 2026): a climbable wall model. It hangs on the side of a block, one state for each of the four
//! walls it can lie against (`ladder`, the item and the north wall, then `ladder_wall_e`, `_s`, `_w`), the same way a
//! wall lantern does (`models::LANTERN`). Two rails stand a voxel off the wall with rungs between them; the body
//! walks through it, and while the body is in its cell it climbs (`terrane_core::player`, `block::mark_climb_block`).
//!
//! The model is drawn on the 16 grid with its wall on the low-z edge, so `Canvas::turned` gives the other walls, as it
//! does for the lantern.
use crate::models::Canvas;
use terrane_core::fine::Voxel;
use terrane_core::model::{Attach, Dir};

type Rgb = [u8; 3];

const WOOD: Rgb = [150, 100, 58];
const WOOD_D: Rgb = [112, 74, 44];
const RUNG: Rgb = [186, 140, 88];
const IRON: Rgb = [104, 96, 120];

/// The ladder's states: block name, the wall it lies on, sprite name. The first is the base: the id the item places.
pub const LADDER: [(&str, Attach, &str); 4] = [
    ("ladder", Attach::Wall(Dir::North), "model_ladder_wall_n"),
    (
        "ladder_wall_e",
        Attach::Wall(Dir::East),
        "model_ladder_wall_e",
    ),
    (
        "ladder_wall_s",
        Attach::Wall(Dir::South),
        "model_ladder_wall_s",
    ),
    (
        "ladder_wall_w",
        Attach::Wall(Dir::West),
        "model_ladder_wall_w",
    ),
];

/// The ladder against the north wall: two rails a voxel off the wall, rungs every four voxels, and a bracket where
/// each rail meets the wall.
fn wall_north() -> Canvas {
    let mut c = Canvas::default();
    for (x0, x1) in [(3, 4), (11, 12)] {
        c.fill((x0, x1), (0, 15), (1, 2), WOOD);
        c.fill((x0, x1), (0, 0), (0, 0), IRON);
        c.fill((x0, x1), (15, 15), (0, 0), IRON);
    }
    for y in [2, 6, 10, 14] {
        c.fill((5, 10), (y, y), (1, 1), RUNG);
        c.fill((5, 10), (y - 1, y - 1), (2, 2), WOOD_D);
    }
    c
}

/// The model of one ladder state, by sprite name (`models::voxels_of` calls this for the ladder's sprites).
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let (_, attach, _) = LADDER.iter().find(|(_, _, s)| *s == sprite)?;
    let quarter = match attach {
        Attach::Wall(Dir::North) => 0,
        Attach::Wall(Dir::East) => 1,
        Attach::Wall(Dir::South) => 2,
        _ => 3,
    };
    Some(wall_north().turned(quarter).done())
}

/// Whether a block is a ladder state (any wall).
pub fn is_ladder(id: terrane_core::block::BlockId) -> bool {
    crate::blocks::def(id).is_some_and(|d| LADDER.iter().any(|(n, _, _)| *n == d.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wall_has_a_model_inside_the_grid() {
        for (_, _, sprite) in LADDER {
            let v = voxels(sprite).expect("ladder sprite");
            assert!(!v.is_empty());
            assert!(v.iter().all(|p| p.x < 16 && p.y < 16 && p.z < 16));
        }
    }

    #[test]
    fn the_wall_states_are_blocks() {
        for (name, _, _) in LADDER {
            assert!(crate::blocks::REGISTRY.id_of(name).is_some(), "{name}");
        }
    }
}
