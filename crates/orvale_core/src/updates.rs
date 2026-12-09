//! The Updates screens, shared by the launcher and the game. Both draw from here, so they show the same groups in the
//! same order with the same theme for each one. The commits come from `history` (the launcher's live `git log`, or the
//! bundled snapshot in the game); the milestone headlines come from `changelog`.
//!
//! A milestone is a minor version, such as 0.2 (its card is `0.2.0`). Every patch tag under it (`v0.2.1` to `v0.2.10`)
//! is one group entry. Commits after the newest tag are `Unreleased`, shown first.
use crate::changelog;
use crate::history::Commit;

/// An RGB colour as three bytes. The UIs convert it to their own colour type.
pub type Rgb = [u8; 3];

/// The code-drawn motif on a group's header. The shapes are in `icon_prims`, so both UIs draw the same mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Cairn,
    Ember,
    Leaf,
    Wave,
    Lantern,
    Anvil,
    Star,
    Hourglass,
}

/// One group's look: its accent colour, its motif and its name (for the capture notes). The header and the entry
/// rules take the accent, so each milestone reads as its own release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub accent: Rgb,
    pub icon: Icon,
}

/// The milestone themes in the order they are used. A minor version picks one by its place in this list, so two
/// neighbouring milestones never share a look.
const THEMES: [Theme; 6] = [
    Theme {
        name: "Ember",
        accent: [0xE0, 0x8A, 0x3C],
        icon: Icon::Ember,
    },
    Theme {
        name: "Moss",
        accent: [0x9C, 0xB8, 0x6E],
        icon: Icon::Leaf,
    },
    Theme {
        name: "Dusk",
        accent: [0x9A, 0x86, 0xD8],
        icon: Icon::Star,
    },
    Theme {
        name: "Tide",
        accent: [0x6A, 0xB8, 0xBE],
        icon: Icon::Wave,
    },
    Theme {
        name: "Lantern",
        accent: [0xE2, 0xBE, 0x62],
        icon: Icon::Lantern,
    },
    Theme {
        name: "Anvil",
        accent: [0xC0, 0x84, 0x6C],
        icon: Icon::Anvil,
    },
];

/// The look of the Unreleased group: pale gold with an hourglass, so new work reads as not yet tagged.
const UNRELEASED: Theme = Theme {
    name: "Next",
    accent: [0xF0, 0xE6, 0xCC],
    icon: Icon::Hourglass,
};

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
    let index = (minor.0 as usize * 5 + minor.1 as usize) % THEMES.len();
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
        match out.last_mut() {
            Some(group) if group.minor == minor && minor.is_some() => group.patches.push(patch),
            _ => out.push(new_group(minor, patch)),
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
    let milestone = format!("{major}.{minor_no}.0");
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
        theme: theme_for((major, minor_no)),
        patches: vec![patch],
    }
}

/// The shapes of an icon, in a unit square (0 to 1 on both axes, y down). A polygon is a closed shape; a line is
/// `[x0, y0, x1, y1]`; a dot is a filled circle `[x, y, radius]`. Both UIs paint these, scaled to the header.
#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
    Poly(Vec<[f32; 2]>),
    Line([f32; 4]),
    Dot([f32; 3]),
}

/// The shapes for `icon`.
pub fn icon_prims(icon: Icon) -> Vec<Prim> {
    match icon {
        Icon::Cairn => vec![
            Prim::Dot([0.5, 0.78, 0.2]),
            Prim::Dot([0.5, 0.48, 0.16]),
            Prim::Dot([0.5, 0.24, 0.11]),
        ],
        Icon::Ember => vec![
            Prim::Poly(vec![[0.5, 0.08], [0.8, 0.6], [0.5, 0.92], [0.2, 0.6]]),
            Prim::Dot([0.5, 0.62, 0.12]),
        ],
        Icon::Leaf => vec![
            Prim::Poly(vec![[0.18, 0.82], [0.14, 0.34], [0.82, 0.14], [0.86, 0.66]]),
            Prim::Line([0.18, 0.82, 0.82, 0.18]),
        ],
        Icon::Wave => vec![
            Prim::Line([0.08, 0.36, 0.5, 0.22]),
            Prim::Line([0.5, 0.22, 0.92, 0.36]),
            Prim::Line([0.08, 0.7, 0.5, 0.56]),
            Prim::Line([0.5, 0.56, 0.92, 0.7]),
        ],
        Icon::Lantern => vec![
            Prim::Poly(vec![[0.3, 0.3], [0.7, 0.3], [0.7, 0.82], [0.3, 0.82]]),
            Prim::Line([0.5, 0.08, 0.5, 0.3]),
            Prim::Dot([0.5, 0.56, 0.1]),
        ],
        Icon::Anvil => vec![Prim::Poly(vec![
            [0.08, 0.32],
            [0.92, 0.32],
            [0.7, 0.52],
            [0.6, 0.52],
            [0.6, 0.72],
            [0.8, 0.86],
            [0.2, 0.86],
            [0.4, 0.72],
            [0.4, 0.52],
            [0.3, 0.52],
        ])],
        Icon::Star => vec![Prim::Poly(vec![
            [0.5, 0.05],
            [0.61, 0.38],
            [0.95, 0.38],
            [0.68, 0.58],
            [0.79, 0.92],
            [0.5, 0.72],
            [0.21, 0.92],
            [0.32, 0.58],
            [0.05, 0.38],
            [0.39, 0.38],
        ])],
        Icon::Hourglass => vec![
            Prim::Poly(vec![[0.25, 0.1], [0.75, 0.1], [0.5, 0.5]]),
            Prim::Poly(vec![[0.5, 0.5], [0.75, 0.9], [0.25, 0.9]]),
        ],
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
    fn a_milestone_without_a_card_gets_a_plain_headline() {
        let log = vec![commit("a", "x", Some("v0.9.3"))];
        let g = groups(&log);
        assert_eq!(g[0].headline, "Patch releases");
        assert_eq!(g[0].milestone.as_deref(), Some("0.9.0"));
    }

    #[test]
    fn minor_of_reads_major_and_minor() {
        assert_eq!(minor_of("0.2.10"), Some((0, 2)));
        assert_eq!(minor_of("nope"), None);
    }

    #[test]
    fn every_icon_has_shapes() {
        for icon in [
            Icon::Cairn,
            Icon::Ember,
            Icon::Leaf,
            Icon::Wave,
            Icon::Lantern,
            Icon::Anvil,
            Icon::Star,
            Icon::Hourglass,
        ] {
            assert!(!icon_prims(icon).is_empty());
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
