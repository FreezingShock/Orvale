//! The patch notes behind the title screen's Versions cards. The text lives in `data/changelog.txt`, so a release
//! is added by editing that file; no code changes. The format is in the file's own header.
use std::sync::OnceLock;

/// The file's text, built into the binary.
const TEXT: &str = include_str!("../data/changelog.txt");

/// One release: its version, its date, a headline and the notes, in plain language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub date: String,
    pub headline: String,
    pub notes: Vec<String>,
}

/// Every release in the file, newest first.
pub fn releases() -> &'static [Release] {
    static RELEASES: OnceLock<Vec<Release>> = OnceLock::new();
    RELEASES.get_or_init(|| parse(TEXT))
}

/// Read releases from text in the file's format. A release header needs all three fields, separated by `|`; a note
/// line starts with `- `. Anything else is a comment or blank and is skipped.
pub fn parse(text: &str) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(head) = line.strip_prefix("## ") {
            let parts: Vec<&str> = head.split('|').map(str::trim).collect();
            if let [version, date, headline] = parts[..] {
                if !version.is_empty() && !headline.is_empty() {
                    out.push(Release {
                        version: version.to_owned(),
                        date: date.to_owned(),
                        headline: headline.to_owned(),
                        notes: Vec::new(),
                    });
                }
            }
        } else if let Some(note) = line.strip_prefix("- ") {
            if let Some(release) = out.last_mut() {
                release.notes.push(note.trim().to_owned());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_has_a_version_date_headline_and_notes() {
        let r = parse("## 1.2.3 | 5 Dec 2026 | A headline\n- first\n- second\n");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].version, "1.2.3");
        assert_eq!(r[0].date, "5 Dec 2026");
        assert_eq!(r[0].headline, "A headline");
        assert_eq!(r[0].notes, vec!["first", "second"]);
    }

    #[test]
    fn comments_and_broken_headers_are_skipped() {
        let r = parse("# a comment\n## no fields here\n## 1.0 | date | ok\n- kept\n");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].notes, vec!["kept"]);
    }

    #[test]
    fn the_shipped_file_has_newest_first_and_unique_versions() {
        let all = releases();
        assert!(!all.is_empty());
        for r in all {
            assert!(!r.notes.is_empty(), "{} has no notes", r.version);
            assert!(!r.date.is_empty());
        }
        let mut versions: Vec<&str> = all.iter().map(|r| r.version.as_str()).collect();
        let before = versions.len();
        versions.sort();
        versions.dedup();
        assert_eq!(versions.len(), before, "a version appears twice");
        assert_eq!(
            all[0].version,
            crate::version::VERSION,
            "the newest release is the game's version"
        );
    }
}
