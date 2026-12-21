//! World seeds from what the player types. Pure functions, so they are tested without a window.

use std::path::Path;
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

/// Builds the world plans of these seeds on a background thread, so opening a world of one of them finds its plan
/// ready (about 200 ms saved on the frame that opens it). Plans already built are kept, so asking twice costs nothing.
pub fn prefetch_plans(seeds: Vec<u64>) {
    crate::worker::prefetch_plans(seeds);
}

/// The largest random seed. Random worlds are 0 to this, inclusive, so a player can type one back in.
pub const RANDOM_MAX: u64 = 10_000;

/// A random seed in 0 to `RANDOM_MAX`: the clock, a counter, and a mix step so two picks in a row differ.
pub fn random() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    // TERRANE_SWITCH_SEEDS=5,2026,99: each random pick takes the next seed of the list, then starts over. For
    // repeatable switch checks (the F6 key and the Random seed button both come here).
    if let Ok(list) = std::env::var("TERRANE_SWITCH_SEEDS") {
        let seeds: Vec<u64> = list
            .split(',')
            .filter_map(|t| t.trim().parse().ok())
            .collect();
        if !seeds.is_empty() {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            return seeds[NEXT.fetch_add(1, Ordering::Relaxed) as usize % seeds.len()];
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut z = nanos ^ COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    // splitmix64 finaliser
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) % (RANDOM_MAX + 1)
}

/// The file in the saves folder that names the world Orvale opens: the seed of the last world played.
const LAST_WORLD: &str = "last_world.txt";

/// The seed Orvale opens with when no seed is typed: the last world played. A folder from before random
/// seeds (`seed_7`, the old default) counts too, so an old save still opens. With neither, a random seed.
pub fn launch_in(saves: &Path) -> u64 {
    let last = std::fs::read_to_string(saves.join(LAST_WORLD))
        .ok()
        .and_then(|text| text.trim().parse::<u64>().ok());
    if let Some(seed) = last {
        return seed;
    }
    if saves.join("seed_7").is_dir() {
        return 7;
    }
    random()
}

/// Writes `seed` as the last world played, so the next launch opens it.
pub fn remember_in(saves: &Path, seed: u64) -> std::io::Result<()> {
    std::fs::create_dir_all(saves)?;
    // A torn write here would make the next launch open a different world, so it is written whole or not at all.
    orvale_core::save::store::write_atomic(&saves.join(LAST_WORLD), format!("{seed}\n").as_bytes())
}

/// `launch_in` for the game's own saves folder, `saves/` next to the working directory.
pub fn launch() -> u64 {
    launch_in(saves_dir())
}

/// Where worlds are saved. Normally `saves` next to the game. A capture or scripted-input run
/// (`TERRANE_CAPTURE`, `TERRANE_INPUT`) gets its own empty folder under the system temp dir instead, made fresh at
/// start, so a test run never reads the player's worlds and never writes into them (14 Dec 2026: a script left a
/// picked bush in `saves/seed_7` and the next run started from it). `TERRANE_SAVES_DIR=<folder>` names the folder
/// instead and keeps it between runs, so a script can quit and relaunch to test that progress was saved.
pub fn saves_dir() -> &'static Path {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(own) = std::env::var_os("TERRANE_SAVES_DIR").filter(|v| !v.is_empty()) {
            return std::path::PathBuf::from(own);
        }
        let test_run = std::env::var_os("TERRANE_CAPTURE").is_some()
            || std::env::var_os("TERRANE_INPUT").is_some();
        if !test_run {
            return std::path::PathBuf::from(SAVES);
        }
        let dir = std::env::temp_dir()
            .join(format!("terrane_run_{}", std::process::id()))
            .join(SAVES);
        let _ = std::fs::remove_dir_all(&dir);
        dir
    })
}

/// `remember_in` for the game's own saves folder. A failed write is printed, never fatal.
pub fn remember(seed: u64) {
    if let Err(e) = remember_in(saves_dir(), seed) {
        eprintln!("could not remember the world seed: {e}");
    }
}

/// The saves folder: one `seed_<n>` folder per world, next to this file.
const SAVES: &str = "saves";

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder under the system temp dir, named for the test so parallel tests do not share it.
    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("orvale_seed_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn launch_opens_the_last_world_played() {
        let dir = scratch("last");
        remember_in(&dir, 424_242).unwrap();
        assert_eq!(launch_in(&dir), 424_242);
        remember_in(&dir, 9).unwrap();
        assert_eq!(launch_in(&dir), 9);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_old_seed_7_save_still_opens() {
        let dir = scratch("old");
        std::fs::create_dir_all(dir.join("seed_7")).unwrap();
        assert_eq!(launch_in(&dir), 7);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_fresh_folder_gets_a_random_world() {
        let dir = scratch("fresh");
        let seed = launch_in(&dir);
        assert!(seed <= RANDOM_MAX);
    }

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
    fn random_seeds_stay_in_range_and_vary() {
        let picks: Vec<u64> = (0..500).map(|_| random()).collect();
        assert!(picks.iter().all(|&s| s <= RANDOM_MAX));
        assert!(picks.iter().any(|&s| s != picks[0]));
    }
}
