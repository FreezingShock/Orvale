//! Boundary guard: the engine crates (`terrane_core`, `terrane_app`, `terrane_ui`, `terrane_props`) must not name
//! the game (CLAUDE.md, "Engine vs game"). Every file that still does is listed in `KNOWN_BREAKS`, and the list may
//! only shrink. A listed file that is fixed must be removed from the list, and a new file may not name the game.
//! Adding a line to the list is a decision: write it up in `memory/decisions/` first.
//!
//! This is a text check. It runs in `core-tests` (CI), so it guards every PR on both platforms.
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The engine crates, as folder names under `crates/`.
const ENGINE_CRATES: [&str; 4] = ["terrane_core", "terrane_app", "terrane_ui", "terrane_props"];

/// The word the engine may not contain, in any case. It is the game's name in code, crate names and text.
const GAME_WORD: &str = "orvale";

/// Engine files that still name the game, as of 4 Dec 2026 (CLAUDE.md, "Known breaks of the rule").
/// Paths are relative to `crates/`, with forward slashes. Remove a line when its file is fixed.
const KNOWN_BREAKS: &[&str] = &[
    "terrane_app/Cargo.toml",
    "terrane_app/src/app/character.rs",
    "terrane_app/src/app/chat_keys.rs",
    "terrane_app/src/app/frame.rs",
    "terrane_app/src/app/hand.rs",
    "terrane_app/src/app/mod.rs",
    "terrane_app/src/app/notify.rs",
    "terrane_app/src/app/sky.rs",
    "terrane_app/src/app/switcher.rs",
    "terrane_app/src/capture.rs",
    "terrane_app/src/chat.rs",
    "terrane_app/src/hud/craft.rs",
    // Item tooltips moved to orvale_game (hud_tip.rs) behind TipSource; the rest of the HUD (bag, creative, sample data) still names the game.
    "terrane_app/src/hud/mod.rs",
    "terrane_app/src/hud/model.rs",
    "terrane_app/src/hud/pack.rs",
    "terrane_app/src/keys.rs",
    "terrane_app/src/menu/liquid.rs",
    "terrane_app/src/menu/look.rs",
    "terrane_app/src/menu/plate.rs",
    "terrane_app/src/menu/widgets.rs",
    "terrane_app/src/player.rs",
    "terrane_app/src/render/mod.rs",
    "terrane_app/src/render/setup.rs",
    "terrane_app/src/seed.rs",
    "terrane_app/src/shader.wgsl", // tolerated until the leaves lane frees it: memory/decisions/2026/2026-12-06-wgsl-guard.md
    "terrane_app/src/toast.rs",
    "terrane_app/src/worker.rs",
];

/// This file names the game in its own text, so the scan skips it.
const SELF_PATH: &str = "terrane_core/tests/boundaries.rs";

/// Collects the Rust sources and manifests under `dir`, skipping build output.
fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs" || e == "wgsl")
            || path.file_name().is_some_and(|n| n == "Cargo.toml")
        {
            out.push(path);
        }
    }
}

#[test]
fn engine_crates_do_not_name_the_game_outside_known_breaks() {
    let crates =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).expect("crates folder");
    let mut files = Vec::new();
    for name in ENGINE_CRATES {
        collect(&crates.join(name), &mut files);
    }

    let mut named: Vec<String> = Vec::new();
    for path in &files {
        let rel = path
            .strip_prefix(&crates)
            .expect("inside crates")
            .to_string_lossy()
            .replace('\\', "/");
        if rel == SELF_PATH {
            continue;
        }
        let text = fs::read_to_string(path).unwrap_or_default();
        if text.to_lowercase().contains(GAME_WORD) {
            named.push(rel);
        }
    }
    named.sort();

    let new: Vec<&String> = named
        .iter()
        .filter(|r| !KNOWN_BREAKS.contains(&r.as_str()))
        .collect();
    assert!(
        new.is_empty(),
        "engine files that name the game and are not in KNOWN_BREAKS: {new:?}. \
         Move the game code to crates/orvale_core (or the game crate), or write the break up in memory/decisions/ first."
    );

    let fixed: Vec<&str> = KNOWN_BREAKS
        .iter()
        .copied()
        .filter(|k| !named.iter().any(|n| n.as_str() == *k))
        .collect();
    assert!(
        fixed.is_empty(),
        "these files no longer name the game, so remove them from KNOWN_BREAKS: {fixed:?}"
    );
}

/// Game content names the engine may not use either, besides `GAME_WORD`: the spawn village, the landmarks and the
/// character's names, and the look's font and mark. Lowercase, matched anywhere in a line, in any case.
const GAME_WORDS: &[&str] = &[
    "village",
    "hearth",
    "cairn",
    "dwarf",
    "talisman",
    "marcellus",
    "farcairn",
];

/// The S2 work list (`memory/decisions/2026/2026-12-04-engine-game-split.md`): engine files outside `KNOWN_BREAKS` that use a
/// game name from `GAME_WORDS`, as (file, word). They are tracked, not known breaks: a new pair fails the test, and a pair
/// that no longer matches must come off this list. Each line goes when its move lands.
const S2_TRACKED: &[(&str, &str)] = &[
    ("terrane_app/src/actor.rs", "dwarf"),
    ("terrane_app/src/app/input.rs", "hearth"),
    ("terrane_app/src/hud/preview.rs", "dwarf"),
    ("terrane_app/src/mesh.rs", "village"),
    ("terrane_app/src/render/draw.rs", "dwarf"),
    ("terrane_core/src/bin/lodsheet.rs", "village"),
    ("terrane_core/src/gen.rs", "village"),
    ("terrane_core/src/plan.rs", "village"),
    ("terrane_core/src/salt.rs", "cairn"),
    ("terrane_core/src/salt.rs", "village"),
    ("terrane_core/src/terrain.rs", "village"),
];

#[test]
fn game_names_outside_known_breaks_are_tracked_for_s2() {
    let crates =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).expect("crates folder");
    let mut files = Vec::new();
    for name in ENGINE_CRATES {
        collect(&crates.join(name), &mut files);
    }

    // (file, word) for every game name found in an engine file that is not a known break.
    let mut hits: Vec<(String, &str)> = Vec::new();
    for path in &files {
        let rel = path
            .strip_prefix(&crates)
            .expect("inside crates")
            .to_string_lossy()
            .replace('\\', "/");
        if rel == SELF_PATH || KNOWN_BREAKS.contains(&rel.as_str()) {
            continue;
        }
        let text = fs::read_to_string(path).unwrap_or_default().to_lowercase();
        for word in GAME_WORDS {
            if text.contains(word) {
                hits.push((rel.clone(), word));
            }
        }
    }

    let untracked: Vec<&(String, &str)> = hits
        .iter()
        .filter(|(f, w)| !S2_TRACKED.iter().any(|(tf, tw)| tf == f && tw == w))
        .collect();
    assert!(
        untracked.is_empty(),
        "engine files that name a game word and are not tracked for S2: {untracked:?}. Move the game code out, \
         or add the pair to S2_TRACKED with the split stage that moves it."
    );

    let stale: Vec<&(&str, &str)> = S2_TRACKED
        .iter()
        .filter(|(f, w)| !hits.iter().any(|(hf, hw)| hf == f && hw == w))
        .collect();
    assert!(
        stale.is_empty(),
        "these S2_TRACKED pairs no longer match, so remove them: {stale:?}"
    );
}
