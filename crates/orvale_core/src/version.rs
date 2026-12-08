//! The version shown in the launcher and on the title screen.

/// The milestone version, from `crates/orvale_core/Cargo.toml`. The Versions cards match it to their newest
/// release, so it moves only when a card is written for a new milestone.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The version from the newest `vX.Y.Z` git tag reachable from this build (tag-main.yml makes one for every merge).
/// Empty when the checkout has no tags, such as CI's shallow clone.
pub const TAG_VERSION: &str = env!("ORVALE_TAG_VERSION");

/// Short git hash of this build, with `+` when the tree had changes. Empty outside a git checkout.
pub const GIT: &str = env!("ORVALE_GIT");

/// The version to show: the newest git tag when there is one, otherwise the milestone version.
pub fn release() -> &'static str {
    if TAG_VERSION.is_empty() {
        VERSION
    } else {
        TAG_VERSION
    }
}

/// The label to show, for example `v0.1.1 · 3f2a9c1`. A build with no version tag (a shallow or tagless checkout)
/// shows `dev` instead of the Cargo milestone, so an old number is never mistaken for the current release.
/// The hash part is left out when it is empty.
pub fn label() -> String {
    let name = if TAG_VERSION.is_empty() {
        "dev".to_string()
    } else {
        format!("v{}", release())
    };
    if GIT.is_empty() {
        name
    } else {
        format!("{name} · {GIT}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_starts_with_the_release_version() {
        if TAG_VERSION.is_empty() {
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
