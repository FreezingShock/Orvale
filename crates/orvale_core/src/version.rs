//! The version shown in the launcher and on the title screen.

/// The game's version, from `crates/orvale_core/Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Short git hash of this build, with `+` when the tree had changes. Empty outside a git checkout.
pub const GIT: &str = env!("ORVALE_GIT");

/// The label to show, for example `v0.1.0 · 3f2a9c1`. The hash part is left out when it is empty.
pub fn label() -> String {
    if GIT.is_empty() {
        format!("v{VERSION}")
    } else {
        format!("v{VERSION} · {GIT}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_starts_with_the_version() {
        assert!(label().starts_with(&format!("v{VERSION}")));
    }
}
