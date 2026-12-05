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
}

/// The `git log` format the launcher asks for: hash, short date, subject, separated by tabs, one commit per line.
pub const LOG_FORMAT: &str = "--format=%h%x09%ad%x09%s";

/// Parse text in `LOG_FORMAT` (with `--date=short`). Lines that do not fit are skipped.
pub fn parse_log(text: &str) -> Vec<Commit> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let hash = parts.next()?.trim();
            let date = parts.next()?.trim();
            let subject = parts.next()?.trim();
            if hash.is_empty() || date.is_empty() {
                return None;
            }
            let (title, pr) = split_pr(subject);
            Some(Commit {
                hash: hash.to_string(),
                date: date.to_string(),
                title,
                pr,
            })
        })
        .collect()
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
    }
}
