//! The chain (16 Dec 2026): a model block that hangs a lantern. Iron links alternate, each turned a quarter turn from
//! the one before (one lies in the north-south plane, the next in the east-west plane), and thread through each
//! other the way real links do. One group of six states, picked by the face a click lands on (`model::choose`):
//!
//! - `chain` (the item) hangs from the block above: click the underside of a block;
//! - `chain_floor` stands on the block below: click the top of a block;
//! - `chain_wall_e`/`_w` run east-west and `chain_wall_s`/`_n` run north-south, held by the block at that end: click
//!   the side of a block and the chain reaches out from it, drawn along the BOTTOM of its cell, so a lantern hung
//!   from it (`models::supports`) sits flush under it.
//!
//! An upright chain is four voxels across and fills the cell from bottom to top, so a lantern's handle meets its
//! lower end exactly, and a chain hangs from the bottom of another. The links are one pattern that repeats every four
//! voxels, so a stack of chains has no seam.
use crate::models::Canvas;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;
use terrane_core::model::{Attach, Dir};

type Rgb = [u8; 3];

/// The link facing the camera from north and south, its lit upper bar, and the link turned a quarter. Blue-slate
/// iron (the lantern's frame family, a step lighter so it reads against dark wall); never black.
const IRON: Rgb = [0x2C, 0x35, 0x54];

/// The chain's states: block name, how it is held, sprite name. The first is the base: the id the item places.
pub const CHAIN: [(&str, Attach, &str); 6] = [
    ("chain", Attach::Ceiling, "model_chain_hanging"),
    ("chain_floor", Attach::Floor, "model_chain_floor"),
    (
        "chain_wall_e",
        Attach::Wall(Dir::East),
        "model_chain_wall_e",
    ),
    (
        "chain_wall_w",
        Attach::Wall(Dir::West),
        "model_chain_wall_w",
    ),
    (
        "chain_wall_s",
        Attach::Wall(Dir::South),
        "model_chain_wall_s",
    ),
    (
        "chain_wall_n",
        Attach::Wall(Dir::North),
        "model_chain_wall_n",
    ),
];

/// The upright chain, drawn the way a real chain hangs: open rectangular links, seven rows tall and four across
/// (cells 6 to 9, centred on the cell like the lantern), bars one voxel thick, each turned a quarter turn from the
/// last. A link's bottom bar passes through the hole of the next link: the hole is two wide and five tall, the bar one
/// thick, so it has a clear row above and below and touches a side only along one voxel (two wide leaves no room
/// to spare).
///
/// Links start every four rows and alternate: A (a ring in the plane z = 7) at rows 0 and 8, B (a ring in the
/// plane x = 8) at rows 4 and 12. The pattern repeats every 16 rows and wraps, so a stack of chains is seamless
/// and the lowest link of a hanging chain starts on the cell's bottom edge, where the lantern's handle is. `phase`
/// slides it by whole links, so the standing chain differs from the hanging one.
fn upright(phase: i32) -> Canvas {
    let mut c = Canvas::default();
    for (base, a_link) in [(0, true), (4, false), (8, true), (12, false)] {
        for k in 0..7 {
            let y = (base + k - phase).rem_euclid(16);
            let bar = k == 0 || k == 6;
            if a_link {
                if bar {
                    c.fill((6, 9), (y, y), (7, 7), IRON);
                } else {
                    for x in [6, 9] {
                        c.fill((x, x), (y, y), (7, 7), IRON);
                    }
                }
            } else if bar {
                c.fill((8, 8), (y, y), (6, 9), IRON);
            } else {
                for z in [6, 9] {
                    c.fill((8, 8), (y, y), (z, z), IRON);
                }
            }
        }
    }
    c
}

/// The upright chain laid along an axis, at the bottom of its cell: (x, y, z) -> along, across, across.
fn lying(along_x: bool, phase: i32) -> Canvas {
    let up = upright(phase).done();
    let mut c = Canvas::default();
    for v in up {
        let (x, y, z) = (v.x as i32, v.y as i32, v.z as i32);
        let (nx, ny, nz) = if along_x {
            (y, x - 6, z)
        } else {
            (x, z - 6, y)
        };
        c.set(nx, ny, nz, v.rgb);
    }
    c
}

/// The model of one chain state, by sprite name (`models::voxels_of` calls this for the chain's sprites).
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let (_, attach, _) = CHAIN.iter().find(|(_, _, s)| *s == sprite)?;
    Some(
        match attach {
            Attach::Ceiling => upright(0),
            Attach::Floor => upright(4),
            Attach::Wall(Dir::East) => lying(true, 0),
            Attach::Wall(Dir::West) => lying(true, 4),
            Attach::Wall(Dir::South) => lying(false, 0),
            Attach::Wall(Dir::North) => lying(false, 4),
        }
        .done(),
    )
}

/// How a chain state is held, if the block is one.
pub fn attach_of(id: BlockId) -> Option<Attach> {
    let name = crate::blocks::def(id)?.name;
    CHAIN
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|&(_, a, _)| a)
}

/// Whether a block is a chain state.
pub fn is_chain(id: BlockId) -> bool {
    attach_of(id).is_some()
}

/// Whether a chain held as `held` runs the same way as one that a wall toward `d` would hold (both along x, or both
/// along z).
pub fn same_axis(held: Attach, d: Dir) -> bool {
    let along_x = |dir: Dir| matches!(dir, Dir::East | Dir::West);
    matches!(held, Attach::Wall(h) if along_x(h) == along_x(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_has_a_model_inside_the_grid() {
        for (_, _, sprite) in CHAIN {
            let v = voxels(sprite).expect("chain sprite");
            assert!(!v.is_empty());
            assert!(v.iter().all(|p| p.x < 16 && p.y < 16 && p.z < 16));
        }
    }

    #[test]
    fn the_states_are_blocks() {
        for (name, _, _) in CHAIN {
            assert!(crate::blocks::REGISTRY.id_of(name).is_some(), "{name}");
        }
    }

    #[test]
    fn an_upright_chain_fills_the_cell_so_a_lantern_meets_it_flush() {
        let b = crate::models::bounds_of_sprite("model_chain_hanging");
        assert_eq!((b[1], b[4]), (0.0, 1.0));
        // A lying chain runs the cell's length and sits on the bottom of the cell.
        let b = crate::models::bounds_of_sprite("model_chain_wall_e");
        assert_eq!((b[0], b[3], b[1]), (0.0, 1.0, 0.0));
        assert!(b[4] <= 0.3);
    }

    #[test]
    fn links_alternate_planes() {
        let v = voxels("model_chain_hanging").unwrap();
        // Links never touch: no two voxels of different links share a face (the two planes meet only at bars' ends
        // that are a row apart).
        let at = |x: u8, y: u8, z: u8| v.iter().any(|p| (p.x, p.y, p.z) == (x, y, z));
        // A's bar at row 6 passes through B's hole: B's sides stand at z = 5 and 10, the bar spans z 7..8.
        assert!(at(6, 6, 7) && at(9, 6, 7) && at(8, 4, 6) && at(8, 4, 9));
        assert!(v.iter().any(|p| p.z < 7) && v.iter().any(|p| p.x < 7));
    }

    #[test]
    fn a_chain_holds_a_hanging_lantern_and_the_next_chain() {
        use crate::models::supports;
        let id = |n| crate::blocks::REGISTRY.id_of(n).unwrap();
        for n in ["chain", "chain_floor", "chain_wall_e", "chain_wall_n"] {
            assert!(supports(id(n), Attach::Ceiling), "{n}");
        }
        assert!(supports(id("chain"), Attach::Floor));
        assert!(!supports(id("chain_wall_e"), Attach::Floor));
        assert!(supports(id("chain_wall_e"), Attach::Wall(Dir::West)));
        assert!(!supports(id("chain_wall_e"), Attach::Wall(Dir::South)));
    }
}
