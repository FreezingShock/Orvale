//! World seeds from what the player types. Pure functions, so they are tested without a window.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// The seed the typed text stands for. Text that is a whole number up to 2^64 - 1 is that number,
/// so `7` gives the world Orvale has always opened with. Any other text is hashed (FNV-1a), so the
/// same words always give the same world. Blank text picks a random seed.
pub fn from_text(text: &str) -> u64 {
    let text = text.trim();
    if text.is_empty() {
        return random();
    }
    if text.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(n) = text.parse::<u64>() {
            return n;
        }
    }
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// A random seed: the clock, a counter, and a mix step so two picks in a row differ.
pub fn random() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut z = nanos ^ COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    // splitmix64 finaliser
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_the_seed() {
        assert_eq!(from_text("7"), 7);
        assert_eq!(from_text("  42  "), 42);
        assert_eq!(from_text("18446744073709551615"), u64::MAX);
    }

    #[test]
    fn words_always_give_the_same_seed() {
        assert_eq!(from_text("farcairn"), from_text("farcairn"));
        assert_ne!(from_text("farcairn"), from_text("orvale"));
    }

    #[test]
    fn a_number_too_big_for_u64_is_hashed_not_wrapped() {
        let big = from_text("18446744073709551616");
        assert_ne!(big, 0);
        assert_eq!(big, from_text("18446744073709551616"));
    }

    #[test]
    fn random_picks_differ() {
        assert_ne!(random(), random());
    }
}
