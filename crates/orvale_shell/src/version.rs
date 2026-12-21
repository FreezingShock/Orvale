//! The version shown in the launcher and on the title screen.
//!
//! The version is read at run time, from `version.txt` next to the running program (`target/release/`). The launcher
//! writes it after every update, so a pull that changes only docs needs no rebuild and still shows the right version.
//! Without the file (a first build, or a checkout that was never updated) the values baked in at build time are used.

use std::sync::OnceLock;

/// The milestone version, from `crates/orvale_shell/Cargo.toml`. The Versions cards match it to their newest
/// release, so it moves only when a card is written for a new milestone.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Name of the version file, next to the running program. Line one is the tag (`0.6.150`, or empty), line two the hash.
pub const VERSION_FILE: &str = "version.txt";

/// The tag and hash in effect for this run: the version file if it exists, else the values baked at build time.
fn current() -> &'static (String, String) {
    static NOW: OnceLock<(String, String)> = OnceLock::new();
    NOW.get_or_init(|| {
        let from_file = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join(VERSION_FILE)))
            .and_then(|path| std::fs::read_to_string(path).ok())
            .map(|text| parse(&text));
        from_file.unwrap_or_else(|| {
            (
                env!("ORVALE_TAG_VERSION").to_string(),
                env!("ORVALE_GIT").to_string(),
            )
        })
    })
}

/// Read a version file: the tag on line one, the hash on line two. Missing lines are empty.
pub fn parse(text: &str) -> (String, String) {
    let mut lines = text.lines().map(|l| l.trim().to_string());
    let tag = lines.next().unwrap_or_default();
    let git = lines.next().unwrap_or_default();
    (tag, git)
}

/// The text to write to `version.txt` for a tag and hash.
pub fn file_text(tag: &str, git: &str) -> String {
    format!("{tag}\n{git}\n")
}

/// The newest version tag in this run (empty when there is none). Read from the version file when there is one.
pub fn tag() -> &'static str {
    &current().0
}

/// The short hash in this run, with `+` when the tree had changes. Empty outside a git checkout.
pub fn git() -> &'static str {
    &current().1
}

/// The version to show: the newest git tag when there is one, otherwise the milestone version.
pub fn release() -> &'static str {
    if tag().is_empty() {
        VERSION
    } else {
        tag()
    }
}

/// The label to show, for example `v0.1.1 · 3f2a9c1`. A build with no version tag (a shallow or tagless checkout)
/// shows `dev` instead of the Cargo milestone, so an old number is never mistaken for the current release.
/// The hash part is left out when it is empty.
pub fn label() -> String {
    let name = if tag().is_empty() {
        "dev".to_string()
    } else {
        format!("v{}", release())
    };
    if git().is_empty() {
        name
    } else {
        format!("{name} · {}", git())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_starts_with_the_release_version() {
        if tag().is_empty() {
            assert!(label().starts_with("dev"));
        } else {
            assert!(label().starts_with(&format!("v{}", release())));
        }
    }

    #[test]
    fn the_release_is_a_dotted_number() {
        let parts: Vec<&str> = release().split('.').collect();
        assert_eq!(parts.len(), 3, "release {} is not X.Y.Z", release());
        assert!(parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())));
    }
}
