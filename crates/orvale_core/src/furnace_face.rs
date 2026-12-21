//! The furnace's facing (15 Dec 2026). A furnace is placed with its front toward the player, and only that front
//! shows the glowing mouth; the other three sides are plain stone. There are four facings and two states (shut and
//! lit), so eight block ids: `furnace` (front south), `furnace_w`, `furnace_n`, `furnace_e`, and the same four with
//! `lit` in the name (`furnace_lit`, `furnace_lit_w`, `_n`, `_e`). The lit ones are swapped in by the app while the
//! furnace burns (`containers::Kind::busy_block`). The turn is the same quarter the chest uses: 0 south, 1 west, 2
//! north, 3 east, the way the front faces.
//!
//! The mouth is drawn by `block_art` (`Art::front`), which names the front face by its index in the shader's order.
use crate::blocks;
use terrane_core::block::BlockId;

/// The suffix of each facing's block name, by quarter.
const SUFFIX: [&str; 4] = ["", "_w", "_n", "_e"];

/// The shader face index of the front when the furnace faces `quarter`: +z for south, -x for west, -z for north, +x
/// for east (0 +x, 1 -x, 4 +z, 5 -z).
pub fn front_face(quarter: u8) -> u8 {
    [4, 1, 5, 0][(quarter % 4) as usize]
}

/// The block id of the furnace facing `quarter`, shut or lit.
pub fn state(quarter: u8, lit: bool) -> BlockId {
    let q = (quarter % 4) as usize;
    let name = if lit {
        format!("furnace_lit{}", SUFFIX[q])
    } else {
        format!("furnace{}", SUFFIX[q])
    };
    blocks::REGISTRY
        .id_of(&name)
        .unwrap_or_else(|| panic!("furnace block {name}"))
}

/// Which way a furnace block faces (0 south, 1 west, 2 north, 3 east), and `None` for any other block (a lit furnace
/// counts too).
pub fn quarter(id: BlockId) -> Option<u8> {
    let name = blocks::def(id)?.name;
    let rest = name.strip_prefix("furnace")?;
    let rest = rest.strip_prefix("_lit").unwrap_or(rest);
    match rest {
        "" => Some(0),
        "_w" => Some(1),
        "_n" => Some(2),
        "_e" => Some(3),
        _ => None,
    }
}

/// Whether a block is any furnace: a facing, shut or lit.
pub fn is_furnace(id: BlockId) -> bool {
    quarter(id).is_some()
}

/// Whether a block is lit (burning).
pub fn is_lit(id: BlockId) -> bool {
    blocks::def(id).is_some_and(|d| d.name.starts_with("furnace_lit"))
}

/// The quarter a block placed while looking along `look` faces: its front turns to the player (the chest's rule).
pub fn quarter_for_look(look: [f32; 3]) -> u8 {
    if look[0].abs() >= look[2].abs() {
        if look[0] > 0.0 {
            1
        } else {
            3
        }
    } else if look[2] > 0.0 {
        2
    } else {
        0
    }
}

/// The shut furnace a player places while looking along `look`: its front turns to the player, as the chest's clasp
/// does (`models::chest_for_look`).
pub fn for_look(look: [f32; 3]) -> BlockId {
    state(quarter_for_look(look), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_facing_and_state_round_trips() {
        for q in 0..4u8 {
            for lit in [false, true] {
                let id = state(q, lit);
                assert_eq!(quarter(id), Some(q));
                assert_eq!(is_lit(id), lit);
            }
        }
    }

    #[test]
    fn the_front_faces_the_player() {
        // Looking east puts the player west of the furnace, so the front is the west quarter.
        let west = for_look([1.0, 0.0, 0.0]);
        assert_eq!(quarter(west), Some(1));
        assert_eq!(front_face(1), 1);
        // Looking south puts the player north of it: the north quarter, front on the -z face.
        let north = for_look([0.0, 0.0, 1.0]);
        assert_eq!(quarter(north), Some(2));
        assert_eq!(front_face(2), 5);
    }

    #[test]
    fn other_blocks_are_not_furnaces() {
        let chest = blocks::REGISTRY.id_of("chest").unwrap();
        assert_eq!(quarter(chest), None);
        assert!(!is_furnace(chest));
    }
}
