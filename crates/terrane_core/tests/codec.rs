//! The chunk codec must refuse damaged bytes without panicking or allocating what a bad header asks for.
use terrane_core::block::BlockId;
use terrane_core::{
    chunk::Chunk,
    region::{decode, encode},
    CS3,
};

fn sample() -> Chunk {
    let dense: Vec<BlockId> = (0..CS3).map(|i| ((i / 97) % 9) as BlockId).collect();
    Chunk::from_dense(&dense)
}

#[test]
fn every_truncation_of_a_chunk_decodes_to_none_or_to_something_valid() {
    let bytes = encode(&sample());
    for cut in 0..bytes.len() {
        // Must not panic. A cut inside the final run can still decode if the header is satisfied; it must
        // never decode to a chunk with the wrong number of cells.
        if let Some(c) = decode(&bytes[..cut]) {
            assert_eq!(c.to_dense().len(), CS3, "cut at {cut}");
        }
    }
    // Cutting one byte off the last run leaves it incomplete, so the whole chunk is refused.
    assert!(decode(&bytes[..bytes.len() - 1]).is_none());
    assert!(decode(&bytes).is_some());
}

#[test]
fn a_header_that_promises_more_words_than_the_bytes_hold_is_refused() {
    // One palette entry, a word count of u32::MAX, then a single run. Used to abort the process
    // with an allocation failure; now it is refused.
    let mut b = vec![1u8, 1, 0, 5];
    b.extend_from_slice(&u32::MAX.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&0u64.to_le_bytes());
    assert!(decode(&b).is_none());
}

#[test]
fn empty_and_tiny_inputs_are_refused() {
    assert!(decode(&[]).is_none());
    assert!(decode(&[1]).is_none());
    assert!(decode(&[1, 0]).is_none());
}
