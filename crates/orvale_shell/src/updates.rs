//! The Updates screens, shared by the launcher and the game. Both draw from here, so they show the same groups in the
//! same order with the same theme for each one. The commits come from `history` (the launcher's live `git log`, or the
//! bundled snapshot in the game); the milestone headlines come from `changelog`.
//!
//! A milestone is a minor version, such as 0.2 (its card is `0.2.0`). Every patch tag under it (`v0.2.1` to `v0.2.10`)
//! is one group entry. From `BATCHED_FROM` on, releases are batches of about 25 merges (`.github/workflows/tag-main.yml`),
//! so each tag is its own group with its own name; a milestone would otherwise pile 100+ changes into one card.
//! Commits after the newest tag are `Unreleased`, shown first.
use crate::changelog;
use crate::chat_palette::Chat;
use crate::history::Commit;
use crate::theme;

/// An RGB colour as three bytes. The UIs convert it to their own colour type.
pub type Rgb = [u8; 3];

/// One group's look: its accent colour (a palette colour), its Orvale glyph and its name, the name of a game
/// material. The header and the entry rules take the accent, so each milestone reads as its own release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub accent: Rgb,
    /// The glyph code in `glyph_set` (`"E012"`), drawn in the accent.
    pub glyph: &'static str,
}

const fn mat(name: &'static str, glyph: &'static str, accent: Rgb) -> Theme {
    Theme {
        name,
        accent,
        glyph,
    }
}

/// The release names: game materials, one for each readable colour of the 16-colour chat palette (the Codex's
/// palette), each with the glyph that reads as it. Black, Dark Blue and Dark Gray are left out: they vanish on the
/// dark panel. A minor version picks one by a fixed scramble (`theme_for`), so a version always keeps its name and
/// neighbouring versions differ.
const THEMES: [Theme; 13] = [
    mat("Kelp", "E052", Chat::DarkAqua.rgb()),
    mat("Timber", "E054", Chat::DarkGreen.rgb()),
    mat("Forge", "E057", Chat::DarkRed.rgb()),
    mat("Dusk", "E031", Chat::DarkPurple.rgb()),
    mat("Sunbrass", "E005", Chat::Gold.rgb()),
    mat("Steel", "E050", Chat::Gray.rgb()),
    mat("Azure", "E01D", Chat::Blue.rgb()),
    mat("Verdant", "E051", Chat::Green.rgb()),
    mat("Rime", "E006", Chat::Aqua.rgb()),
    mat("Ember", "E012", Chat::Red.rgb()),
    mat("Amethyst", "E01C", Chat::LightPurple.rgb()),
    mat("Citrine", "E029", Chat::Yellow.rgb()),
    mat("Pearl", "E030", Chat::White.rgb()),
];

/// The look of the Unreleased group: pale gold with an hourglass, so new work reads as not yet tagged.
const UNRELEASED: Theme = mat("Next", "E020", theme::FIRST_LIGHT);

/// One patch tag and the commits it carries, newest first. `version` is `None` for the Unreleased changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    /// `0.2.9`, without the `v`.
    pub version: Option<String>,
    /// `YYYY-MM-DD` of the tagged commit (or of the newest change, for Unreleased).
    pub date: String,
    pub changes: Vec<Commit>,
}

/// A milestone: every patch under one minor version, newest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The minor version (`(0, 2)`), or `None` for the Unreleased group.
    pub minor: Option<(u32, u32)>,
    /// The milestone's version as a card title: `0.2.0`. `None` for Unreleased.
    pub milestone: Option<String>,
    /// The headline from `changelog`, or a plain line when the milestone has no card yet.
    pub headline: String,
    /// The milestone's date from `changelog`, or the newest change's date.
    pub date: String,
    pub theme: Theme,
    pub patches: Vec<Patch>,
}

/// The major and minor of `0.2.9`, as `(0, 2)`. `None` if the text is not a version.
pub fn minor_of(version: &str) -> Option<(u32, u32)> {
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// The theme for a minor version. Neighbouring milestones get neighbouring entries in `THEMES`.
pub fn theme_for(minor: (u32, u32)) -> Theme {
    let index = (minor.0 as usize * 7 + minor.1 as usize * 5) % THEMES.len();
    THEMES[index]
}

/// The first release made by the batching workflow. Every tag from here on is its own group and takes the next name in
/// the rotation. Older tags keep grouping by minor version, as the one-tag-per-merge era needs.
pub const BATCHED_FROM: (u32, u32, u32) = (0, 28, 0);

fn triple(version: &str) -> Option<(u32, u32, u32)> {
    let mut p = version.split('.').map(|n| n.parse::<u32>().ok());
    Some((p.next()??, p.next()??, p.next()??))
}

/// The theme for one batched release: the minor's theme stepped by three per patch, so a release keeps its name
/// and neighbours differ. Patch 0 is the minor's own theme.
pub fn theme_for_release(version: (u32, u32, u32)) -> Theme {
    let index =
        (version.0 as usize * 7 + version.1 as usize * 5 + version.2 as usize * 3) % THEMES.len();
    THEMES[index]
}

/// Group commits (newest first, as `git log` lists them) into milestones. Each tag closes the changes since the one
/// before it, so a patch holds the commits that came with that tag.
pub fn groups(commits: &[Commit]) -> Vec<Group> {
    // Walk oldest first: every tagged commit closes the changes gathered since the last tag.
    let mut tagged: Vec<Patch> = Vec::new();
    let mut open: Vec<Commit> = Vec::new();
    for commit in commits.iter().rev() {
        open.push(commit.clone());
        if let Some(tag) = &commit.tag {
            let changes: Vec<Commit> = std::mem::take(&mut open).into_iter().rev().collect();
            tagged.push(Patch {
                version: Some(tag.trim_start_matches('v').to_string()),
                date: commit.date.clone(),
                changes,
            });
        }
    }
    // Newest first from here on.
    tagged.reverse();
    let loose: Vec<Commit> = open.into_iter().rev().collect();

    let mut out: Vec<Group> = Vec::new();
    if !loose.is_empty() {
        let date = loose[0].date.clone();
        out.push(Group {
            minor: None,
            milestone: None,
            headline: "Changes not tagged yet".to_string(),
            date: date.clone(),
            theme: UNRELEASED,
            patches: vec![Patch {
                version: None,
                date,
                changes: loose,
            }],
        });
    }
    for patch in tagged {
        let minor = patch.version.as_deref().and_then(minor_of);
        let batched = patch
            .version
            .as_deref()
            .and_then(triple)
            .filter(|t| *t >= BATCHED_FROM);
        if batched.is_some() {
            out.push(new_group(minor, patch));
            continue;
        }
        match out.last_mut() {
            Some(group) if group.minor == minor && minor.is_some() => group.patches.push(patch),
            _ => out.push(new_group(minor, patch)),
        }
    }
    out
}

/// `2026-12-17 16:05` as `December 17th, 2026 4:05pm`. A date with no time (a milestone card's) drops the time. Text that
/// does not parse is returned unchanged.
pub fn pretty_date(raw: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut parts = raw.trim().split_whitespace();
    let (Some(day), time) = (parts.next(), parts.next()) else {
        return raw.to_string();
    };
    let nums: Vec<u32> = day.split('-').filter_map(|n| n.parse().ok()).collect();
    let [y, m, d] = nums[..] else {
        return raw.to_string();
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return raw.to_string();
    }
    let suffix = match (d % 10, d) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    let mut out = format!("{} {d}{suffix}, {y}", MONTHS[m as usize - 1]);
    if let Some(t) = time {
        let hm: Vec<u32> = t.split(':').filter_map(|n| n.parse().ok()).collect();
        if let [h, min, ..] = hm[..] {
            let h12 = if h % 12 == 0 { 12 } else { h % 12 };
            out.push_str(&format!(
                " {h12}:{min:02}{}",
                if h < 12 { "am" } else { "pm" }
            ));
        }
    }
    out
}

/// The bundled snapshot grouped once: the game's Updates screen reads this. The launcher groups its live feed
/// with `groups` instead.
pub fn bundled() -> &'static [Group] {
    static GROUPS: std::sync::OnceLock<Vec<Group>> = std::sync::OnceLock::new();
    GROUPS.get_or_init(|| groups(&crate::history::parse_log(&crate::history::bundled_text())))
}

/// The newest commit on the history, for the Updates screens' "latest update" line. `None` when there are no commits.
pub fn latest(groups: &[Group]) -> Option<&Commit> {
    groups.first()?.patches.first()?.changes.first()
}

/// A group started by its newest patch. The milestone card supplies the headline and date when it exists.
fn new_group(minor: Option<(u32, u32)>, patch: Patch) -> Group {
    let (major, minor_no) = minor.unwrap_or((0, 0));
    let release = patch
        .version
        .as_deref()
        .and_then(triple)
        .filter(|t| *t >= BATCHED_FROM);
    let milestone = match release {
        Some((a, b, c)) => format!("{a}.{b}.{c}"),
        None => format!("{major}.{minor_no}.0"),
    };
    let card = changelog::releases()
        .iter()
        .find(|r| r.version == milestone);
    let (headline, date) = match card {
        Some(r) => (r.headline.clone(), r.date.clone()),
        None => ("Patch releases".to_string(), patch.date.clone()),
    };
    Group {
        minor,
        milestone: Some(milestone),
        headline,
        date,
        theme: release.map_or_else(|| theme_for((major, minor_no)), theme_for_release),
        patches: vec![patch],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(hash: &str, title: &str, tag: Option<&str>) -> Commit {
        Commit {
            hash: hash.to_string(),
            date: "2026-12-06".to_string(),
            title: title.to_string(),
            pr: None,
            tag: tag.map(str::to_string),
        }
    }

    #[test]
    fn patches_group_under_their_milestone_newest_first() {
        // Newest first, as git lists them: two untagged changes, then v0.2.1, then the 0.2.0 tag, then 0.1.7.
        let log = vec![
            commit("e", "new one", None),
            commit("d", "fix", Some("v0.2.1")),
            commit("c", "more", None),
            commit("b", "milestone", Some("v0.2.0")),
            commit("a", "old", Some("v0.1.7")),
        ];
        let g = groups(&log);
        assert_eq!(g.len(), 3, "unreleased, 0.2, 0.1");
        assert_eq!(g[0].minor, None);
        assert_eq!(g[0].patches[0].changes.len(), 1);
        assert_eq!(g[1].minor, Some((0, 2)));
        assert_eq!(g[1].patches.len(), 2);
        assert_eq!(g[1].patches[0].version.as_deref(), Some("0.2.1"));
        assert_eq!(g[1].patches[0].changes.len(), 2, "fix and more");
        assert_eq!(g[2].minor, Some((0, 1)));
    }

    #[test]
    fn neighbouring_milestones_get_different_themes() {
        assert_ne!(theme_for((0, 1)), theme_for((0, 2)));
        assert_ne!(theme_for((0, 2)), theme_for((0, 3)));
    }

    #[test]
    fn dates_read_long_with_12_hour_time() {
        assert_eq!(
            pretty_date("2026-12-17 04:05"),
            "December 17th, 2026 4:05am"
        );
        assert_eq!(pretty_date("2026-12-02 16:30"), "December 2nd, 2026 4:30pm");
        assert_eq!(
            pretty_date("2026-12-11 00:00"),
            "December 11th, 2026 12:00am"
        );
        assert_eq!(pretty_date("2026-12-06"), "December 6th, 2026");
    }

    #[test]
    fn a_milestone_without_a_card_gets_a_plain_headline() {
        let log = vec![commit("a", "x", Some("v0.9.3"))];
        let g = groups(&log);
        assert_eq!(g[0].headline, "Patch releases");
        assert_eq!(g[0].milestone.as_deref(), Some("0.9.0"));
    }

    #[test]
    fn batched_releases_are_each_their_own_group() {
        let log = vec![
            commit("e", "e", Some("v0.28.2")),
            commit("d", "d", Some("v0.28.1")),
            commit("c", "c", Some("v0.28.0")),
            commit("b", "b", Some("v0.27.3")),
            commit("a", "a", Some("v0.27.2")),
        ];
        let g = groups(&log);
        assert_eq!(
            g.len(),
            4,
            "0.28.2, 0.28.1, 0.28.0 and the older 0.27 group"
        );
        assert_eq!(g[0].milestone.as_deref(), Some("0.28.2"));
        assert_eq!(g[3].patches.len(), 2);
        assert_ne!(g[0].theme, g[1].theme);
        assert_ne!(g[1].theme, g[2].theme);
        assert_eq!(g[2].theme, theme_for((0, 28)));
    }

    #[test]
    fn minor_of_reads_major_and_minor() {
        assert_eq!(minor_of("0.2.10"), Some((0, 2)));
        assert_eq!(minor_of("nope"), None);
    }

    #[test]
    fn every_theme_glyph_exists_and_neighbours_differ() {
        for t in THEMES.iter().chain([&UNRELEASED]) {
            assert!(
                crate::glyph_set::GLYPHS.iter().any(|g| g.0 == t.glyph),
                "{}",
                t.name
            );
        }
        for m in 0..40 {
            assert_ne!(theme_for((0, m)), theme_for((0, m + 1)));
        }
    }

    #[test]
    fn the_bundled_snapshot_groups_into_milestones() {
        // The snapshot is regenerated by each release, so no fixed minor is named here: only that some group is a
        // milestone (a minor line) and that every milestone line is a real version pair.
        let milestones: Vec<_> = bundled().iter().filter_map(|g| g.minor).collect();
        assert!(
            !milestones.is_empty(),
            "the snapshot has at least one milestone"
        );
        assert!(milestones.iter().all(|&(major, _)| major < 1000));
    }
}

/// Whether a commit is a change a player would read. Session logs, retros, docs, formatting, merges and tooling
/// (scripts, benches, labs, CI, the GPU check, stream logs) stay in the feed for the record, but the update log and
/// the Updates page do not show them.
pub fn player_facing(title: &str) -> bool {
    const DEV_PREFIXES: [&str; 5] = ["Session log", "Retro", "Docs:", "Merge", "Format "];
    const DEV_WORDS: [&str; 10] = [
        "script", "scripts", "bench", "lab", "CI", "GPU", "check", "stream", "env", "tooling",
    ];
    if DEV_PREFIXES.iter().any(|p| title.starts_with(p)) {
        return false;
    }
    let words: Vec<&str> = title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    !words
        .iter()
        .any(|w| DEV_WORDS.iter().any(|d| w.eq_ignore_ascii_case(d)))
}

#[cfg(test)]
mod player_facing_tests {
    use super::player_facing;

    #[test]
    fn tooling_is_hidden_and_player_changes_show() {
        assert!(!player_facing(
            "GPU check: env header for scripts, fix door_double on the PC"
        ));
        assert!(!player_facing("Stream log: wait clock runs in the queue"));
        assert!(!player_facing(
            "Stair script: set up the lab before the aims"
        ));
        assert!(!player_facing("Session log: seed 6947 water work"));
        assert!(player_facing(
            "Hold the stair break until the aim leaves the stair"
        ));
        assert!(player_facing(
            "Add glass panes (thin glass block that joins neighbours)"
        ));
    }
}
