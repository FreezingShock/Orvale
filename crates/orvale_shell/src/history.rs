//! The update feed: recent commits on origin/main, as the launcher shows them. The launcher asks git for the
//! log and keeps the text in the config folder, so the feed still shows when origin cannot be reached.
use std::path::PathBuf;

/// One commit on origin/main.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// The subject with any trailing ` (#N)` removed.
    pub title: String,
    /// The pull request number, when the subject ends with ` (#N)`.
    pub pr: Option<u32>,
    /// The version tag on this commit (`v0.2.9`), when it has one. Every merge to main gets a tag.
    pub tag: Option<String>,
}

/// The `git log` format the launcher asks for: hash, short date, subject, ref decorations (which carry the
/// version tag), separated by tabs, one commit per line.
pub const LOG_FORMAT: &str = "--format=%h%x09%ad%x09%s%x09%D";

/// The update history in `LOG_FORMAT`, newest first: the git log of the build when it had full history and tags, else
/// the committed snapshot `data/updates.tsv`. `build.rs` picks one; `scripts/write_updates.sh` refreshes the snapshot.
pub const BUNDLED: &str = include_str!(concat!(env!("OUT_DIR"), "/updates.tsv"));

/// Name of the run-time history file, next to the running program. The launcher writes it after each pull.
pub const HISTORY_FILE: &str = "updates.tsv";

/// The update history for this run: `updates.tsv` next to the running program when there is one, else `BUNDLED`.
pub fn bundled_text() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(HISTORY_FILE)))
        .and_then(|path| std::fs::read_to_string(path).ok())
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| BUNDLED.to_string())
}

/// Parse text in `LOG_FORMAT` (with `--date=format:%Y-%m-%d %H:%M`, the time in the author's zone, 24-hour). Lines that do not fit are skipped. A line without the
/// decorations column (an older cache) parses with no tag.
pub fn parse_log(text: &str) -> Vec<Commit> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(4, '\t');
            let hash = parts.next()?.trim();
            let date = parts.next()?.trim();
            let subject = parts.next()?.trim();
            let refs = parts.next().unwrap_or("").trim();
            if hash.is_empty() || date.is_empty() {
                return None;
            }
            let (title, pr) = split_pr(subject);
            Some(Commit {
                hash: hash.to_string(),
                date: date.to_string(),
                title,
                pr,
                tag: version_tag(refs),
            })
        })
        .collect()
}

/// The version tag in a ref decoration list such as `HEAD -> main, tag: v0.2.9, origin/main`. Only `vX.Y.Z`
/// tags count.
pub fn version_tag(refs: &str) -> Option<String> {
    refs.split(',').find_map(|r| {
        let tag = r.trim().strip_prefix("tag: ")?.trim();
        let digits = tag.strip_prefix('v')?;
        let parts: Vec<&str> = digits.split('.').collect();
        (parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())))
        .then(|| tag.to_string())
    })
}

/// `"Add launcher (#17)"` becomes `("Add launcher", Some(17))`. Anything else is returned unchanged.
pub fn split_pr(subject: &str) -> (String, Option<u32>) {
    if let Some(open) = subject.rfind(" (#") {
        if let Some(number) = subject[open + 3..].strip_suffix(')') {
            if let Ok(n) = number.parse::<u32>() {
                return (subject[..open].trim().to_string(), Some(n));
            }
        }
    }
    (subject.trim().to_string(), None)
}

/// The cache file: the last `git log` text the launcher got from origin.
pub fn cache_path() -> Option<PathBuf> {
    crate::settings::config_dir().map(|dir| dir.join("history.tsv"))
}

/// The commits in the cache, newest first. Empty when there is no cache yet.
pub fn load_cache() -> Vec<Commit> {
    cache_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|text| parse_log(&text))
        .unwrap_or_default()
}

/// Write the `git log` text to the cache. A failure only means the feed is not cached.
pub fn save_cache(text: &str) -> std::io::Result<()> {
    let path = cache_path().ok_or_else(|| std::io::Error::other("no user config folder found"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_the_pull_request_number() {
        assert_eq!(
            split_pr("Add launcher, shared settings (#17)"),
            ("Add launcher, shared settings".to_string(), Some(17))
        );
        assert_eq!(split_pr("Plain commit"), ("Plain commit".to_string(), None));
        assert_eq!(
            split_pr("Ends with (#x)"),
            ("Ends with (#x)".to_string(), None)
        );
    }

    #[test]
    fn parses_git_log_lines() {
        let text = "79fad23\t2026-11-29\tGround grass and leaves share one color (#14)\nbad line\n\n3b8d58d\t2026-11-30\tAdd launcher\n";
        let commits = parse_log(text);
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].hash, "79fad23");
        assert_eq!(commits[0].pr, Some(14));
        assert_eq!(commits[1].title, "Add launcher");
        assert_eq!(commits[1].pr, None);
        assert_eq!(commits[1].tag, None);
    }

    #[test]
    fn reads_the_version_tag_from_the_decorations() {
        let text = "659167c\t2026-12-06\tPut the Hearthbook inside the Pack (#394)\tHEAD -> main, tag: v0.2.8, origin/main";
        let commits = parse_log(text);
        assert_eq!(commits[0].tag.as_deref(), Some("v0.2.8"));
        assert_eq!(version_tag("tag: v0.2.10"), Some("v0.2.10".to_string()));
        assert_eq!(version_tag("tag: latest, origin/main"), None);
        assert_eq!(version_tag("tag: v1.2"), None);
    }
}
