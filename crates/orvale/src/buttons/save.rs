//! The button ledger on disk: one small text file per world seed, `buttons/<seed>.txt` in the config folder.
//! Lines are `key=value`. Unknown lines are skipped and missing ones stay zero, so old and new files both load.

use super::{Ledger, Skill, Stat};
use std::{fs, io, path::PathBuf};

/// Where world `seed`'s ledger lives.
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

/// Read world `seed`'s ledger. A missing or broken file gives a fresh ledger.
pub fn load(seed: u64) -> Ledger {
    path(seed)
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|t| from_text(&t))
        .unwrap_or_default()
}

/// Write world `seed`'s ledger, through a temporary file so a crash mid-write keeps the old one.
pub fn save(seed: u64, l: &Ledger) -> io::Result<()> {
    let p = path(seed).ok_or_else(|| io::Error::other("no user config folder found"))?;
    if let Some(dir) = p.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, to_text(l))?;
    fs::rename(tmp, p)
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
