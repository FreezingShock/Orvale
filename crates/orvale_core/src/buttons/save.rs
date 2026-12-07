//! The button ledger as text: `key=value` lines. The player save writes each as a `button` line (see
//! `save::codec`). Unknown lines are skipped and missing ones stay zero, so old and new saves both load.
//!
//! Before the ledger moved into the player save it had its own file, `buttons/<seed>.txt` in the config folder.
//! `load_legacy` reads that file only when a player save has no ledger of its own, and `retire` renames it once
//! the values are saved, so it is never read again.

use super::{Ledger, Skill, Stat};
use std::{fs, path::PathBuf};

/// Where world `seed`'s old ledger file lived.
pub fn path(seed: u64) -> Option<PathBuf> {
    crate::settings::config_dir().map(|d| d.join("buttons").join(format!("{seed}.txt")))
}

pub fn to_text(l: &Ledger) -> String {
    let mut out = String::new();
    for s in Stat::ALL {
        out += &format!("stat.{}={}\n", s.key(), l.stats[s.index()]);
    }
    for k in Skill::ALL {
        let key = k.name().to_ascii_lowercase();
        out += &format!("xp.{key}={}\n", l.skill_xp[k.index()]);
        out += &format!("presses.{key}={}\n", l.presses[k.index()]);
    }
    out
}

pub fn from_text(text: &str) -> Ledger {
    let mut l = Ledger::default();
    for line in text.lines() {
        let Some((k, v)) = line.trim().split_once('=') else {
            continue;
        };
        let Ok(v) = v.trim().parse::<u64>() else {
            continue;
        };
        if let Some(key) = k.strip_prefix("stat.") {
            if let Some(s) = Stat::ALL.iter().find(|s| s.key() == key) {
                l.stats[s.index()] = v;
            }
        } else if let Some((kind, key)) = k.split_once('.') {
            let Some(sk) = Skill::ALL
                .iter()
                .find(|s| s.name().eq_ignore_ascii_case(key))
            else {
                continue;
            };
            match kind {
                "xp" => l.skill_xp[sk.index()] = v,
                "presses" => l.presses[sk.index()] = v,
                _ => {}
            }
        }
    }
    l
}

/// World `seed`'s old ledger file, read once when its player save has no ledger of its own. None when the file is
/// missing or unreadable.
pub fn load_legacy(seed: u64) -> Option<Ledger> {
    path(seed)
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|t| from_text(&t))
}

/// Renames world `seed`'s old ledger file to `<seed>.txt.imported` once its values are in the player save. The file
/// is kept, not deleted, so a player's old numbers are never lost. A failed rename is ignored: the save already
/// holds the ledger, so the file is not read again either way.
pub fn retire(seed: u64) {
    if let Some(p) = path(seed) {
        let mut kept = p.clone().into_os_string();
        kept.push(".imported");
        let _ = fs::rename(&p, kept);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let l = Ledger {
            stats: [1, 2, 3, 4, 5, u64::MAX],
            skill_xp: [6, 7, 8, 9, 10, 11],
            presses: [12, 13, 14, 15, 16, 17],
        };
        assert_eq!(from_text(&to_text(&l)), l);
    }

    #[test]
    fn junk_is_skipped() {
        let l = from_text("stat.grain=4\nnonsense\nstat.knot=abc\nxp.fishing=9\nxp.nope=3\n");
        assert_eq!(l.stats[Stat::Grain.index()], 4);
        assert_eq!(l.stats[Stat::Knot.index()], 0);
        assert_eq!(l.skill_xp[Skill::Fishing.index()], 9);
    }
}
