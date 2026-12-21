//! Records the short git hash of this build (with a `+` when the tree has changes) so the launcher can
//! show it next to the version. Outside a git checkout the hash is empty and only the version shows.
//!
//! It also writes the update history the game's Updates screen reads (`OUT_DIR/updates.tsv`): the git log of HEAD
//! with its version tags when this is a full checkout with tags, else the committed snapshot in `data/updates.tsv`.
//! CI checks out shallow and without tags, so it builds from the snapshot.
use std::path::PathBuf;
use std::process::Command;

fn main() {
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
    // Rebuild the label when HEAD moves. Without this, a checkout to another commit keeps the hash of the first
    // build in that tree (the PC's worktree showed a stale label for this reason). `--git-path` finds the real file
    // in a worktree, where .git is a file, and is relative to `dir`.
    // On a branch, HEAD names a ref file that moves on each commit; watch it too when it is a loose file (a
    // packed ref has no file, and a missing path would make cargo rerun this script on every build).
    let mut watch = Vec::new();
    if let Some(head) = git(&["rev-parse", "--git-path", "HEAD"]) {
        watch.push(head);
    }
    // The index is deliberately not watched: `git status`, `git add` and a CI checkout rewrite it, and each rewrite
    // rebuilt this crate and everything above it. So the '+' dirty mark is only as fresh as the last commit or checkout.
    if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"]) {
        if let Some(path) = git(&["rev-parse", "--git-path", &r]) {
            watch.push(path);
        }
    }
    for p in watch {
        let full = PathBuf::from(&dir).join(&p);
        if full.exists() {
            println!("cargo:rerun-if-changed={}", full.display());
        }
    }
    let dirty =
        git(&["--no-optional-locks", "status", "--porcelain"]).is_some_and(|s| !s.is_empty());
    let label = match (hash.is_empty(), dirty) {
        (true, _) => String::new(),
        (false, true) => format!("{hash}+"),
        (false, false) => hash,
    };
    println!("cargo:rustc-env=ORVALE_GIT={label}");

    // The newest version tag reachable from HEAD (`v0.1.1` becomes `0.1.1`), set by tag-main.yml (a tag per release, about every 25 merges). Empty when
    // there is no checkout with tags (CI checks out without them), so the version falls back to Cargo.toml.
    let tag = git(&["describe", "--tags", "--match", "v[0-9]*", "--abbrev=0"])
        .map(|t| t.trim_start_matches('v').to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=ORVALE_TAG_VERSION={tag}");

    // The update history: the fallback for a build with no `updates.tsv` beside it. It is not rebuilt on each commit
    // (git's refs are not watched), so a code change does not relink for a new commit or tag. The launcher writes the
    // live history at run time (`history::bundled_text`).
    println!("cargo:rerun-if-changed=data/updates.tsv");
    let bundled =
        std::fs::read_to_string(PathBuf::from(&dir).join("data/updates.tsv")).unwrap_or_default();
    let log = git(&[
        "log",
        "-n",
        "1000",
        "--no-merges",
        "--date=format:%Y-%m-%d %H:%M",
        "--format=%h%x09%ad%x09%s%x09%D",
    ]);
    // A full checkout with tags has many lines and at least one `tag: v`; anything less uses the snapshot.
    let text = match log {
        Some(l) if l.lines().count() >= 50 && l.contains("tag: v") => format!("{l}\n"),
        _ => bundled,
    };
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default()).join("updates.tsv");
    std::fs::write(out, text).expect("write the update history for the build");
}
