//! What the launcher needs to know about the git checkout it was built from: where the checkout is, how far
//! it is behind `origin/main`, and how far a build has got. The launcher runs git and cargo; this module holds
//! the parsing and decisions, so they can be tested without a window or a network.
use std::path::{Path, PathBuf};

/// The launcher's view of `origin/main`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not checked yet, or a check is running.
    Checking,
    /// The checkout already contains `origin/main`.
    UpToDate,
    /// `origin/main` has this many commits the checkout lacks. Play is locked until Update runs.
    Behind(u32),
    /// origin could not be reached, or git failed. Play is allowed on the current build, with this reason shown.
    Offline(String),
    /// The checkout has `origin/main`, but the last build of it failed, so the game on disk is an older build.
    /// Play is locked until Update runs again.
    NeedsBuild,
    /// The user turned update checks off in settings.
    Skipped,
    /// The program is not inside a git checkout (for example, a copied exe). Updates are not available.
    NoRepo,
    /// An installed copy: this newer version is ready to download (see `install`).
    NewVersion(String),
    /// An installed copy: this version was downloaded or tried and did not install. Play stays open, and the player is
    /// sent to the download page, so a failing updater can never lock anyone out.
    UpdateStuck(String),
}

impl Status {
    /// Play is locked when the checkout is behind, or when its newest build failed.
    pub fn locks_play(&self) -> bool {
        matches!(self, Status::Behind(_) | Status::NeedsBuild)
    }
}

/// Read the output of `git rev-list --count HEAD..origin/main`.
pub fn status_from_count(output: &str) -> Status {
    match output.trim().parse::<u32>() {
        Ok(0) => Status::UpToDate,
        Ok(n) => Status::Behind(n),
        Err(_) => Status::Offline(format!("unexpected git output: {}", output.trim())),
    }
}

/// The checkout that holds `exe`: the nearest folder above it with a `.git` entry and a `Cargo.toml`.
/// A worktree has `.git` as a file, so both forms count.
pub fn repo_root(exe: &Path) -> Option<PathBuf> {
    let mut dir = exe.parent()?;
    loop {
        if dir.join(".git").exists() && dir.join("Cargo.toml").is_file() {
            return Some(dir.to_path_buf());
        }
        dir = dir.parent()?;
    }
}

/// File under `target/` holding the commit the game was last built from. Written by the updater scripts and the launcher.
pub const BUILT_HEAD_FILE: &str = "built_head.txt";

/// File under `target/` holding the commit whose build failed most recently. Removed by a successful build.
pub const FAILED_HEAD_FILE: &str = "build_failed.txt";

/// True when the newest recorded build attempt for `head` failed: a failure is recorded for `head` and no
/// successful build of `head` is. A checkout that was never built by the launcher has neither file, so it is not
/// treated as failed.
pub fn build_failed_for(built: Option<&str>, failed: Option<&str>, head: &str) -> bool {
    let head = head.trim();
    !head.is_empty() && failed.map(str::trim) == Some(head) && built.map(str::trim) != Some(head)
}

/// Whether a git error text looks like a network problem (worth a retry) rather than a repository problem.
pub fn is_network_error(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    [
        "timed out",
        "could not resolve",
        "unable to access",
        "connection",
        "network is unreachable",
        "early eof",
        "the remote end hung up",
        "rpc failed",
        "transfer closed",
        "ssl",
        "tls",
        "proxy",
        "http/2 stream",
        "gnutls",
        "operation too slow",
        "temporary failure",
    ]
    .iter()
    .any(|k| t.contains(k))
}

/// One short line a player can read for a git failure: network trouble is named as such, anything else keeps git's
/// own first line.
pub fn friendly_error(text: &str) -> String {
    if is_network_error(text) {
        "the connection dropped. Check your Wi-Fi or VPN and press Update again; nothing was lost."
            .into()
    } else {
        text.lines()
            .next()
            .unwrap_or("unknown error")
            .trim()
            .to_string()
    }
}

/// Whether a line of cargo output says a crate was compiled.
pub fn is_compiling_line(line: &str) -> bool {
    line.trim_start().starts_with("Compiling ")
}

/// Estimated fraction (0 to 1) of a build after `compiled` crates. Cargo does not say how many crates are
/// left, so this only rises smoothly and is capped at 0.99 until the build reports it has finished.
pub fn build_fraction(compiled: u32) -> f32 {
    (1.0 - (-(compiled as f32) / 80.0).exp()).min(0.99)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_errors_are_told_from_repo_errors() {
        for e in [
            "fatal: unable to access 'https://github.com/x/': Could not resolve host: github.com",
            "error: RPC failed; curl 56 OpenSSL SSL_read: Connection was reset",
            "fatal: the remote end hung up unexpectedly\nfatal: early EOF",
            "timed out: the network stopped answering",
            "error: HTTP/2 stream 1 was not closed cleanly",
            "fatal: unable to access: Operation too slow. Less than 1000 bytes/sec transferred",
        ] {
            assert!(is_network_error(e), "{e}");
        }
        for e in [
            "fatal: Not possible to fast-forward, aborting.",
            "fatal: Unable to create '.git/index.lock': File exists.",
            "error: Your local changes would be overwritten",
        ] {
            assert!(!is_network_error(e), "{e}");
        }
        assert!(friendly_error("early EOF").contains("connection dropped"));
        assert_eq!(friendly_error("fatal: nope\nmore"), "fatal: nope");
    }

    #[test]
    fn counts_become_status() {
        assert_eq!(status_from_count("0\n"), Status::UpToDate);
        assert_eq!(status_from_count(" 3 \n"), Status::Behind(3));
        assert!(matches!(
            status_from_count("fatal: nope"),
            Status::Offline(_)
        ));
        assert!(Status::Behind(1).locks_play());
        assert!(!Status::Offline("x".into()).locks_play());
        assert!(!Status::Skipped.locks_play());
    }

    #[test]
    fn finds_the_checkout_above_the_exe() {
        let base = std::env::temp_dir().join(format!("orvale-test-{}", std::process::id()));
        let root = base.join("Orvale");
        let exe = root.join("target").join("release").join("orvale_launcher");
        std::fs::create_dir_all(&exe).unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
        assert_eq!(repo_root(&exe), Some(root.clone()));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn progress_rises_and_stays_below_one() {
        assert_eq!(build_fraction(0), 0.0);
        let mut last = 0.0;
        for n in [1, 5, 20, 80, 300] {
            let f = build_fraction(n);
            assert!(f > last && f <= 0.99, "{n} gave {f}");
            last = f;
        }
    }

    #[test]
    fn failed_build_of_head_is_recorded_until_a_build_succeeds() {
        assert!(build_failed_for(None, Some("abc\n"), "abc"));
        assert!(!build_failed_for(Some("abc"), Some("abc"), "abc"));
        assert!(!build_failed_for(None, Some("old"), "abc"));
        assert!(!build_failed_for(None, None, "abc"));
        assert!(!build_failed_for(None, Some(""), ""));
        assert!(Status::NeedsBuild.locks_play());
    }

    #[test]
    fn recognises_compile_lines() {
        assert!(is_compiling_line("   Compiling serde v1.0.0"));
        assert!(!is_compiling_line("    Finished `release` profile"));
    }
}

/// Whether every changed path is documentation or memory, so a pull of them needs no rebuild: a `.md` file or
/// anything under `docs/`, `memory/` or `tools/`. An empty list counts as docs-only, since nothing changed.
pub fn docs_only(paths: &[&str]) -> bool {
    paths.iter().all(|p| {
        p.ends_with(".md")
            || p.starts_with("docs/")
            || p.starts_with("memory/")
            || p.starts_with("tools/")
    })
}

#[cfg(test)]
mod docs_only_tests {
    use super::docs_only;

    #[test]
    fn docs_and_memory_skip_the_build_and_code_does_not() {
        assert!(docs_only(&[
            "docs/INDEX.md",
            "memory/sessions/x.md",
            "PITFALLS.md"
        ]));
        assert!(docs_only(&[]));
        assert!(!docs_only(&[
            "docs/INDEX.md",
            "crates/orvale_game/src/main.rs"
        ]));
        assert!(!docs_only(&["Cargo.lock"]));
        assert!(!docs_only(&["crates/orvale_shell/data/updates.tsv"]));
    }
}
