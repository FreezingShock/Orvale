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

/// The label to show, for example `v0.1.1 · 3f2a9c1`. The hash part is left out when it is empty.
pub fn label() -> String {
    if GIT.is_empty() {
        format!("v{}", release())
    } else {
        format!("v{} · {GIT}", release())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_starts_with_the_release_version() {
        assert!(label().starts_with(&format!("v{}", release())));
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
