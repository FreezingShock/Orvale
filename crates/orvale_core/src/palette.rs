//! The build palette: the blocks a placement puts down, chosen with the number keys. Slot 1 is cobble, as it was
//! before the palette existed; slot 2 is glass. Engine code does not know about this list: the app asks for a
//! slot and sends the block with the place command.
use terrane_core::block::Block;

/// The placeable blocks, in key order: the key for slot `n` is `n + 1`.
pub const SLOTS: [Block; 2] = [Block::Cobble, Block::Glass];

/// The block for a palette slot, or None when the slot is past the palette.
pub fn block(slot: usize) -> Option<Block> {
    SLOTS.get(slot).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_one_is_cobble_and_slot_two_is_glass() {
        assert_eq!(block(0), Some(Block::Cobble));
        assert_eq!(block(1), Some(Block::Glass));
        assert_eq!(block(2), None);
    }
}
