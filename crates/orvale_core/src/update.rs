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
    /// The user turned update checks off in settings.
    Skipped,
    /// The program is not inside a git checkout (for example, a copied exe). Updates are not available.
    NoRepo,
}

impl Status {
    /// Play is locked only when the checkout is known to be behind.
    pub fn locks_play(&self) -> bool {
        matches!(self, Status::Behind(_))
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
    fn recognises_compile_lines() {
        assert!(is_compiling_line("   Compiling serde v1.0.0"));
        assert!(!is_compiling_line("    Finished `release` profile"));
    }
}
