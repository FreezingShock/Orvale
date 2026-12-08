//! The worlds saved next to the game: `saves/seed_<n>/`, each with a `time.txt` the game writes (`terrane_app`, `app/sky.rs`).
//! The launcher only lists the folders, for the "Your worlds" panel, and does not show the clock. A world has
//! no name of its own yet, so it is shown by its seed.
//!
//! The launcher starts the game in its own working folder, so the saves are read from the same place.

use std::time::{Duration, SystemTime};

/// The folder the game keeps its worlds in, relative to the working folder.
const SAVES: &str = "saves";

/// One saved world.
#[derive(Clone)]
pub struct World {
    /// The seed the game starts this world with (the number in its folder name).
    pub seed: u64,
    /// When the world was last written, if the file system says.
    pub played: Option<SystemTime>,
}

/// Every saved world, most recently played first. A missing saves folder gives an empty list.
pub fn load() -> Vec<World> {
    let Ok(entries) = std::fs::read_dir(SAVES) else {
        return Vec::new();
    };
    let mut worlds: Vec<World> = entries
        .flatten()
        .filter_map(|entry| {
            let seed: u64 = entry
                .file_name()
                .to_str()?
                .strip_prefix("seed_")?
                .parse()
                .ok()?;
            let dir = entry.path();
            let clock = dir.join("time.txt");
            let played = std::fs::metadata(&clock)
                .or_else(|_| std::fs::metadata(&dir))
                .and_then(|m| m.modified())
                .ok();
            Some(World { seed, played })
        })
        .collect();
    // Newest first; a world with no known time goes last. Ties fall back to the seed, so the order is stable.
    worlds.sort_by(|a, b| b.played.cmp(&a.played).then(a.seed.cmp(&b.seed)));
    worlds
}

/// How long ago a world was played, in words: "just now", "12 min ago", "3 h ago", "2 days ago".
pub fn ago(played: Option<SystemTime>) -> String {
    let Some(at) = played else {
        return String::new();
    };
    let secs = SystemTime::now()
        .duration_since(at)
        .unwrap_or(Duration::ZERO)
        .as_secs();
    match secs {
        0..=59 => "just now".to_owned(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=86_399 => format!("{} h ago", secs / 3600),
        _ => match secs / 86_400 {
            1 => "1 day ago".to_owned(),
            days => format!("{days} days ago"),
        },
    }
}
