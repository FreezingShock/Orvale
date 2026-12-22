//! The launcher's panoramas: a set of pictures of the game itself, baked once per milestone.
//!
//! The carousel shows the newest complete set in `target/panoramas/<major>.<minor>/`. A set is made by running the game
//! headless with capture presets (the same path as `TERRANE_CAPTURE`), so it shows the game as it looks now. A set is
//! baked only when there is none for the current milestone: a normal pull reuses it at no cost. A `[minor]` or
//! `[major]` merge changes the milestone, so the next launch bakes a new set. `--refresh-panoramas` bakes on demand.
//! A failed bake keeps the last good set. Before any set exists, the carousel shows the PNGs built into the launcher.
//!
//! Everything here is generated on the machine that runs it, under `target/` (git-ignored), so no image is committed.

use crate::process::{quiet, Event};
use orvale_shell::version;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

/// The views in the carousel, in order: the capture preset that makes each picture, and its caption. The files are
/// named `<preset>.png`, so a set is complete when all five exist.
pub const PRESETS: [(&str, &str); 5] = [
    ("plaza", "Village plaza"),
    ("far_view", "Far view over the coast"),
    ("ring_water", "The bay at dusk"),
    ("leaves_close", "Leaves up close"),
    ("shore_band", "The shore"),
];

/// Picture size of a baked set. Same 880 by 600 ratio the carousel crops to, at a larger size for sharpness.
const BAKE_SIZE: &str = "1320x900";

/// True while a bake is running. The graphics test waits for it, so the bake's game does not share the card.
pub static BAKING: AtomicBool = AtomicBool::new(false);

/// Set when the player presses Play while a bake runs. The bake's game is stopped, so two game windows never share
/// the card and the memory (on an 8 GB Mac that can freeze the whole machine). The next launch bakes again.
static STOP: AtomicBool = AtomicBool::new(false);

/// Stop a bake in progress because the game is starting or an update is about to replace it. Does nothing when no bake is
/// running. Waits for the bake's game to be gone (the bake looks every half second): a launcher that closes on Play
/// would otherwise end first and leave that second game running behind the player's.
pub fn stop_for_play() {
    if !BAKING.load(Ordering::Relaxed) {
        return;
    }
    STOP.store(true, Ordering::Relaxed);
    let asked = Instant::now();
    while BAKING.load(Ordering::Relaxed) && asked.elapsed() < Duration::from_secs(3) {
        thread::sleep(Duration::from_millis(20));
    }
}

/// A bake that runs longer than this is stopped, and the last good set stays.
const BAKE_LIMIT: Duration = Duration::from_secs(15 * 60);

/// The milestone this launcher was built for, as (major, minor). `release()` reads `X.Y.Z`.
pub fn milestone() -> (u32, u32) {
    let mut parts = version::release()
        .split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

/// Where sets live: `target/panoramas` under the repo, or next to the launcher when there is no repo. An installed copy
/// keeps them in the player's Orvale folder, because its program folder is replaced by updates or read-only.
pub fn base(root: Option<&Path>, exe_dir: Option<&Path>) -> PathBuf {
    if orvale_shell::install::PACKAGED {
        if let Some(dir) = orvale_shell::settings::config_dir() {
            return dir.join("panoramas");
        }
    }
    match root {
        Some(root) => root.join("target").join("panoramas"),
        None => exe_dir.unwrap_or(Path::new(".")).join("panoramas"),
    }
}

fn set_dir(base: &Path, (major, minor): (u32, u32)) -> PathBuf {
    base.join(format!("{major}.{minor}"))
}

/// The bake's recipe version, written into every set as `bake.txt`. Bump it when the pictures change (for example the
/// clean capture that hides the season panel). A set without the current number is not complete, so it is rebaked.
const BAKE_REV: &str = "2";
const BAKE_MARK: &str = "bake.txt";

/// True when every preset's picture is in `dir` and the set was baked with the current recipe.
pub fn complete(dir: &Path) -> bool {
    fs::read_to_string(dir.join(BAKE_MARK)).is_ok_and(|rev| rev.trim() == BAKE_REV)
        && PRESETS
            .iter()
            .all(|(preset, _)| dir.join(format!("{preset}.png")).is_file())
}

/// The set to show: the current milestone's if it is complete, otherwise the newest complete one. None when no set
/// has been baked yet.
pub fn newest(base: &Path) -> Option<PathBuf> {
    let current = set_dir(base, milestone());
    if complete(&current) {
        return Some(current);
    }
    let mut sets: Vec<((u32, u32), PathBuf)> = fs::read_dir(base)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = entry.file_name().into_string().ok()?;
            let (major, minor) = name.split_once('.')?;
            let key = (major.parse().ok()?, minor.parse().ok()?);
            (path.is_dir() && complete(&path)).then_some((key, path))
        })
        .collect();
    sets.sort_by_key(|(key, _)| *key);
    sets.pop().map(|(_, path)| path)
}

/// Start a bake in the background when this milestone has no complete set yet. The result comes back as
/// `Event::Panoramas`. Does nothing when the game is not built or a set already exists.
pub fn ensure(base: PathBuf, game: PathBuf, tx: Sender<Event>) {
    if complete(&set_dir(&base, milestone())) || !game.is_file() {
        return;
    }
    STOP.store(false, Ordering::Relaxed);
    BAKING.store(true, Ordering::Relaxed);
    thread::spawn(move || {
        let result = bake(&base, &game);
        BAKING.store(false, Ordering::Relaxed);
        let _ = tx.send(Event::Panoramas(result));
    });
}

/// `orvale_launcher --refresh-panoramas`: bake now, print the result, and exit.
pub fn refresh_cli(base: &Path, game: &Path) -> i32 {
    match bake(base, game) {
        Ok(dir) => {
            println!("Panoramas baked: {}", dir.display());
            0
        }
        Err(e) => {
            eprintln!("Panorama bake failed: {e}");
            1
        }
    }
}

/// Run the game in capture mode in a scratch folder, then move its pictures into the milestone's set. Replaces the
/// old set only after the new one is complete, and drops older sets so they do not pile up.
pub fn bake(base: &Path, game: &Path) -> Result<PathBuf, String> {
    let key = milestone();
    let target = set_dir(base, key);
    let scratch = base.join(format!("bake-{}.{}", key.0, key.1));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(&scratch)
        .map_err(|e| format!("Could not make {}: {e}", scratch.display()))?;

    let presets: Vec<&str> = PRESETS.iter().map(|(p, _)| *p).collect();
    let mut cmd = Command::new(game);
    quiet(&mut cmd)
        .current_dir(&scratch)
        .env("TERRANE_CAPTURE", format!("preset:{}", presets.join(",")))
        .env("TERRANE_CAPTURE_SIZE", BAKE_SIZE)
        // No UI in the pictures: no HUD, overlay, chat or sprint bar (see `Capture::clean`).
        .env("TERRANE_CAPTURE_CLEAN", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not start the game for panoramas: {e}"))?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let _ = fs::remove_dir_all(&scratch);
                    return Err(format!("The game's capture run ended with {status}"));
                }
                break;
            }
            Ok(None) if STOP.load(Ordering::Relaxed) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = fs::remove_dir_all(&scratch);
                return Err("The panorama bake was stopped so the game could start".to_string());
            }
            Ok(None) if started.elapsed() > BAKE_LIMIT => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = fs::remove_dir_all(&scratch);
                return Err("The panorama bake took too long and was stopped".to_string());
            }
            Ok(None) => thread::sleep(Duration::from_millis(500)),
            Err(e) => return Err(format!("Could not wait for the panorama bake: {e}")),
        }
    }

    // The game writes into `captures/` under the scratch folder.
    let shots = scratch.join("captures");
    let partial = base.join(format!("{}.{}.partial", key.0, key.1));
    let _ = fs::remove_dir_all(&partial);
    fs::create_dir_all(&partial)
        .map_err(|e| format!("Could not make {}: {e}", partial.display()))?;
    for (preset, _) in PRESETS {
        let file = format!("{preset}.png");
        fs::rename(shots.join(&file), partial.join(&file)).map_err(|e| {
            let _ = fs::remove_dir_all(&partial);
            format!("The bake did not make {file}: {e}")
        })?;
    }
    fs::write(partial.join(BAKE_MARK), BAKE_REV)
        .map_err(|e| format!("Could not mark the bake: {e}"))?;
    if !complete(&partial) {
        let _ = fs::remove_dir_all(&partial);
        let _ = fs::remove_dir_all(&scratch);
        return Err("The bake did not make every picture".to_string());
    }

    let _ = fs::remove_dir_all(&target);
    fs::rename(&partial, &target).map_err(|e| format!("Could not save the panoramas: {e}"))?;
    let _ = fs::remove_dir_all(&scratch);
    prune(base, key);
    Ok(target)
}

/// Delete every set except the one for `keep`.
fn prune(base: &Path, keep: (u32, u32)) {
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    let keep_name = format!("{}.{}", keep.0, keep.1);
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // Only `<major>.<minor>` folders are sets; scratch and partial folders are left alone.
        let is_set = name.split_once('.').is_some_and(|(a, b)| {
            !a.is_empty()
                && !b.is_empty()
                && a.chars().all(|c| c.is_ascii_digit())
                && b.chars().all(|c| c.is_ascii_digit())
        });
        if is_set && name != keep_name && entry.path().is_dir() {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(BAKE_MARK), BAKE_REV).unwrap();
        for (preset, _) in PRESETS {
            fs::write(dir.join(format!("{preset}.png")), b"x").unwrap();
        }
    }

    #[test]
    fn newest_prefers_the_current_milestone_then_the_highest_complete_set() {
        let base =
            std::env::temp_dir().join(format!("orvale-panorama-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fill(&base.join("0.9"));
        fill(&base.join("0.10"));
        // An incomplete set is never chosen.
        fs::create_dir_all(base.join("0.11")).unwrap();
        assert_eq!(newest(&base), Some(base.join("0.10")));
        fill(&base.join(format!("{}.{}", milestone().0, milestone().1)));
        assert_eq!(
            newest(&base),
            Some(base.join(format!("{}.{}", milestone().0, milestone().1)))
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn the_carousel_has_one_picture_per_preset() {
        assert_eq!(PRESETS.len(), 5);
        assert!(PRESETS
            .iter()
            .all(|(preset, caption)| !preset.is_empty() && !caption.is_empty()));
    }
}
