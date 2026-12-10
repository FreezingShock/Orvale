//! Patch notes in player language, built from merged pull requests. The update feed (`history`) carries each merge
//! as its PR title; this turns it into a line a player would read, and picks up the author's own wording when the PR
//! body has a "Player notes" section. Pure text work with no dependencies, so the launcher and the game share it.
//!
//! Where a line comes from, best first:
//! 1. The PR body's `## Player notes` section (each `- ` bullet is one line, written for players).
//! 2. The PR title, tidied by `plain` ("Fix flat ocean islands" becomes "Fixed flat ocean islands.").
//!
//! Notes travel as a TSV (`hash<TAB>line`, one row per bullet): the launcher refreshes `notes.tsv` in the config
//! folder from `git log` bodies, and `data/notes.tsv` is the committed snapshot for builds with no history.
use std::collections::HashMap;

/// The `git log` format the launcher asks for to read PR bodies: short hash, unit separator, full message, record
/// separator.
pub const BODY_FORMAT: &str = "--format=%h%x1f%B%x1e";

/// The committed snapshot, used until the launcher has fetched fresh bodies. `scripts/write_updates.sh` refreshes it.
pub const BUNDLED: &str = include_str!("../data/notes.tsv");

/// Player notes by short commit hash.
pub type Notes = HashMap<String, Vec<String>>;

/// The bullets under a `## Player notes` heading (or a `Player notes:` line) in a PR body, cleaned for display.
/// The section ends at the next heading or the first blank line after its bullets. Empty when there is none.
pub fn from_body(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for raw in body.lines() {
        let line = raw.trim();
        let lower = line.trim_start_matches('#').trim().to_ascii_lowercase();
        if !inside {
            let is_head = lower.starts_with("player notes") || lower.starts_with("player note");
            if is_head && (line.starts_with('#') || line.ends_with(':')) {
                inside = true;
            } else if let Some(rest) = lower.strip_prefix("player note:") {
                // "Player note: one line" on a single line.
                let rest = line[line.len() - rest.len()..].trim();
                if !rest.is_empty() {
                    out.push(sentence(&clean(rest)));
                }
            }
            continue;
        }
        if line.starts_with('#') || line.starts_with("---") {
            break;
        }
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let item = clean(item);
            if !item.is_empty() {
                out.push(sentence(&item));
            }
        } else if line.is_empty() {
            if !out.is_empty() {
                break;
            }
        } else if let Some(last) = out.last_mut() {
            // A bullet wrapped onto the next line.
            let more = clean(line);
            let joined = format!("{} {}", last.trim_end_matches('.'), more);
            *last = sentence(&joined);
        }
    }
    out
}

/// Read `git log` text in `BODY_FORMAT` and collect each commit's player notes, as TSV rows `hash<TAB>line`.
pub fn tsv_from_log(log: &str) -> String {
    let mut rows = String::new();
    for record in log.split('\x1e') {
        let Some((hash, body)) = record.trim_start().split_once('\x1f') else {
            continue;
        };
        for note in from_body(body) {
            rows.push_str(hash.trim());
            rows.push('\t');
            rows.push_str(&note.replace(['\t', '\n'], " "));
            rows.push('\n');
        }
    }
    rows
}

/// Parse `notes.tsv` rows. Lines that do not fit are skipped.
pub fn parse_tsv(text: &str) -> Notes {
    let mut map = Notes::new();
    for line in text.lines() {
        if let Some((hash, note)) = line.split_once('\t') {
            let (hash, note) = (hash.trim(), note.trim());
            if !hash.is_empty() && !note.is_empty() {
                map.entry(hash.to_string())
                    .or_default()
                    .push(note.to_string());
            }
        }
    }
    map
}

/// The bundled notes, parsed once (the game's Updates screen reads this).
pub fn bundled_static() -> &'static Notes {
    static NOTES: std::sync::OnceLock<Notes> = std::sync::OnceLock::new();
    NOTES.get_or_init(bundled)
}

/// The notes in the bundled snapshot.
pub fn bundled() -> Notes {
    parse_tsv(BUNDLED)
}

/// Where the launcher keeps the fetched notes.
pub fn cache_path() -> Option<std::path::PathBuf> {
    crate::settings::config_dir().map(|dir| dir.join("notes.tsv"))
}

/// The cached notes layered over the bundled ones (a fetched note wins). Empty-handed cache is fine.
pub fn load() -> Notes {
    let mut notes = bundled();
    if let Some(text) = cache_path().and_then(|p| std::fs::read_to_string(p).ok()) {
        notes.extend(parse_tsv(&text));
    }
    notes
}

/// Save fetched notes text. A failure only means the notes are not cached.
pub fn save_cache(text: &str) -> std::io::Result<()> {
    let path = cache_path().ok_or_else(|| std::io::Error::other("no user config folder found"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text)
}

/// The lines a player reads for one merge: its own notes when it has them, else the tidied title. Empty when the
/// change is not one a player would read (tooling, docs, session logs).
pub fn lines(title: &str, hash: &str, notes: &Notes) -> Vec<String> {
    if let Some(own) = notes.get(hash) {
        return own.clone();
    }
    if !readable(title) {
        return Vec::new();
    }
    vec![plain(title)]
}

/// Whether a title reads as a player-facing change. Stricter than `updates::player_facing`: it also hides engineering
/// words (digests, clippy, refactors) that a player has no use for.
pub fn readable(title: &str) -> bool {
    const HIDDEN: [&str; 14] = [
        "digest",
        "clippy",
        "fmt",
        "refactor",
        "lint",
        "audit",
        "audits",
        "benchmark",
        "profile",
        "profiling",
        "baseline",
        "ratchet",
        "drift",
        "pitfall",
    ];
    if !crate::updates::player_facing(title)
        || title.contains("TERRANE_")
        || title.contains("::")
        || title.contains('`')
    {
        return false;
    }
    !title
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| HIDDEN.iter().any(|h| w.eq_ignore_ascii_case(h)))
}

/// A merge title as a player line: version markers and code quoting dropped, a leading verb moved to the past tense
/// ("Fix X" to "Fixed X"), a capital first letter and a full stop. An area prefix ("Hearthbook: ...") is kept.
pub fn plain(title: &str) -> String {
    let t = title.replace("[minor]", "").replace("[major]", "");
    let t = drop_measurements(&clean(&t));
    // Keep an area prefix ("Hearthbook: ") and rewrite the verb after it.
    let (area, rest) = match t.split_once(": ") {
        Some((a, r)) if a.len() <= 24 && a.split(' ').count() <= 3 => {
            (Some(a.to_string()), r.to_string())
        }
        _ => (None, t.clone()),
    };
    let rest = past_tense(&rest);
    let line = match area {
        Some(a) => format!("{a}: {rest}"),
        None => rest,
    };
    sentence(&line)
}

/// "Fix x" to "Fixed x", and so on for the verbs PR titles open with.
fn past_tense(text: &str) -> String {
    let mut chars = text.chars();
    let capital: String = match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => return String::new(),
    };
    let text = capital.as_str();
    const VERBS: [(&str, &str); 21] = [
        ("Add ", "Added "),
        ("Fix ", "Fixed "),
        ("Remove ", "Removed "),
        ("Move ", "Moved "),
        ("Change ", "Changed "),
        ("Make ", "Made "),
        ("Stop ", "Stopped "),
        ("Show ", "Now shows "),
        ("Use ", "Now uses "),
        ("Hold ", "Now holds "),
        ("Keep ", "Now keeps "),
        ("Give ", "Gave "),
        ("Put ", "Put "),
        ("Tag ", "Tagged "),
        ("Replace ", "Replaced "),
        ("Rename ", "Renamed "),
        ("Widen ", "Widened "),
        ("Speed up ", "Sped up "),
        ("Turn ", "Turned "),
        ("Build ", "Built "),
        ("Draw ", "Now draws "),
    ];
    if let Some(rest) = text.strip_prefix("Let ") {
        return let_clause(rest);
    }
    for (from, to) in VERBS {
        if let Some(rest) = text.strip_prefix(from) {
            return format!("{to}{rest}");
        }
    }
    text.to_string()
}

/// "hoes till forest floor" (from "Let hoes till forest floor") to "Hoes can now till forest floor". The subject ends
/// at the first word that is a known action; with none, the line falls back to "Now lets ...".
fn let_clause(rest: &str) -> String {
    const ACTIONS: [&str; 16] = [
        "till", "break", "mine", "place", "drop", "plant", "craft", "carry", "wear", "equip",
        "pick", "open", "swim", "climb", "dig", "stack",
    ];
    let words: Vec<&str> = rest.split(' ').collect();
    match words.iter().skip(1).position(|w| ACTIONS.contains(w)) {
        Some(i) => format!(
            "{} can now {}",
            words[..=i].join(" "),
            words[i + 1..].join(" ")
        ),
        None => format!("Now lets {rest}"),
    }
}

/// Drop a closing parenthetical that holds measurements or machine notes: "(PC: 4 to 7% slower)", "(-8.5% Ir)".
fn drop_measurements(text: &str) -> String {
    if let Some(open) = text.rfind(" (") {
        let tail = &text[open..];
        if tail.ends_with(')')
            && tail.contains(|c: char| c == '%' || c == ':' || c.is_ascii_digit())
        {
            return text[..open].trim().to_string();
        }
    }
    text.to_string()
}

/// Drop `#123`-style references, backticks and doubled spaces.
fn clean(text: &str) -> String {
    let no_ticks = text.replace('`', "");
    let words: Vec<&str> = no_ticks
        .split_whitespace()
        .filter(|w| {
            !(w.starts_with('#') && w[1..].chars().all(|c| c.is_ascii_digit()) && w.len() > 1)
        })
        .collect();
    words.join(" ").trim().to_string()
}

/// Capital first letter and a closing full stop.
fn sentence(text: &str) -> String {
    let text = text.trim();
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut s: String = first.to_uppercase().chain(chars).collect();
    if !s.ends_with(['.', '!', '?']) {
        s.push('.');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_become_plain_lines() {
        assert_eq!(
            plain("Fix flat ocean islands: domes with beaches"),
            "Fixed flat ocean islands: domes with beaches."
        );
        assert_eq!(
            plain("Hearthbook: short main-page names at 14 px"),
            "Hearthbook: Short main-page names at 14 px."
        );
        assert_eq!(plain("Add glass panes [minor]"), "Added glass panes.");
        assert_eq!(
            plain("Hearthbook: add pets page"),
            "Hearthbook: Added pets page."
        );
        assert_eq!(
            plain("Surface memo off by default (PC: 4 to 7% slower)"),
            "Surface memo off by default."
        );
        assert_eq!(
            plain("Add glass panes (thin, joins neighbours)"),
            "Added glass panes (thin, joins neighbours)."
        );
        assert_eq!(
            plain("Let hoes till forest floor"),
            "Hoes can now till forest floor."
        );
        assert_eq!(
            plain("Let players carry two tools"),
            "Players can now carry two tools."
        );
        assert_eq!(plain("Let the sun set"), "Now lets the sun set.");
        assert_eq!(plain("Show Pack tabs #12"), "Now shows Pack tabs.");
    }

    #[test]
    fn engineering_titles_stay_out() {
        assert!(!readable("Add TERRANE_SURFACE_MEMO toggle"));
        assert!(!readable("Run clippy on every crate"));
        assert!(!readable("Load speed: Memo Terrain::surface (-8.5% Ir)"));
        assert!(!readable("Session log: water work"));
        assert!(readable("Add glass panes"));
    }

    #[test]
    fn reads_the_player_notes_section() {
        let body = "Summary here.\n\n## Player notes\n- Trees now have bushy crowns\n  that look fuller.\n- Fixed a crash on `world load`\n\n## Verified\n- tests";
        assert_eq!(
            from_body(body),
            vec![
                "Trees now have bushy crowns that look fuller.",
                "Fixed a crash on world load."
            ]
        );
        assert!(from_body("No section here\n- a bullet").is_empty());
        assert_eq!(
            from_body("Player note: Doors open faster"),
            vec!["Doors open faster."]
        );
    }

    #[test]
    fn own_notes_win_over_the_title() {
        let mut notes = Notes::new();
        notes.insert("abc1234".into(), vec!["Doors open faster.".into()]);
        assert_eq!(
            lines("Tune door swing curve", "abc1234", &notes),
            vec!["Doors open faster."]
        );
        assert_eq!(
            lines("Fix door swing", "zzz", &notes),
            vec!["Fixed door swing."]
        );
        assert!(lines("Run clippy", "zzz", &notes).is_empty());
    }

    #[test]
    fn log_bodies_round_trip_through_the_tsv() {
        let log = "abc1234\x1fTitle\n\n## Player notes\n- One\n- Two\n\x1e\ndef5678\x1fTitle\n\nNothing\n\x1e";
        let tsv = tsv_from_log(log);
        let notes = parse_tsv(&tsv);
        assert_eq!(notes["abc1234"], vec!["One.", "Two."]);
        assert!(!notes.contains_key("def5678"));
    }
}
