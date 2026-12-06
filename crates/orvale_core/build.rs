//! Records the short git hash of this build (with a `+` when the tree has changes) so the launcher can
//! show it next to the version. Outside a git checkout the hash is empty and only the version shows.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/index");
    println!("cargo:rerun-if-changed=../../.git/packed-refs");
    println!("cargo:rerun-if-changed=../../.git/refs/tags");
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(&dir)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let hash = git(&["rev-parse", "--short=7", "HEAD"]).unwrap_or_default();
    let dirty = git(&["status", "--porcelain"]).is_some_and(|s| !s.is_empty());
    let label = match (hash.is_empty(), dirty) {
        (true, _) => String::new(),
        (false, true) => format!("{hash}+"),
        (false, false) => hash,
    };
    println!("cargo:rustc-env=ORVALE_GIT={label}");

    // The newest version tag reachable from HEAD (`v0.1.1` becomes `0.1.1`), set by tag-main.yml. Empty when
    // there is no checkout with tags (CI checks out without them), so the version falls back to Cargo.toml.
    let tag = git(&["describe", "--tags", "--match", "v[0-9]*", "--abbrev=0"])
        .map(|t| t.trim_start_matches('v').to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=ORVALE_TAG_VERSION={tag}");
}
