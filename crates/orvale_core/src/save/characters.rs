//! Characters: the player's heroes, kept apart from the worlds so one character plays in any world. Each lives in its
//! own folder, `saves/characters/char_<id>/`, with two files:
//!
//! - `character.txt`: a small plain-text card the launcher and the character screen read without the save codec.
//!   Lines are `key value`; unknown keys are ignored, so the format can grow.
//!   ```text
//!   orvale-character 1
//!   id 3
//!   name Brann
//!   race delver
//!   level 14          (Hearth level)
//!   xp 820 1200       (XP into the level, XP the next level needs)
//!   skills mining=12 foraging=3 combat=1 farming=1 fishing=1 enchanting=1 carpentry=1
//!   created 1765843200
//!   played 1765850000 (Unix seconds of the last time it was played)
//!   ```
//! - `profile.sav`: the character's whole profile (skills, bag, hotbar, gear, collections), written with the player
//!   save codec so it keeps its checksum and migrations.
//!
//! Pure file and data logic, no graphics. The world's own `player.sav` keeps the pose, mode, crafting grid and drops.
use super::{
    codec,
    store::{read_backed, write_atomic},
    Snapshot,
};
use crate::character::Kind;
use crate::gameplay::profile::Profile;
use crate::hub::skills::HubSkill;
use crate::mode::GameMode;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// The folder that holds every character, inside the saves folder.
pub const FOLDER: &str = "characters";
pub const CARD_FILE: &str = "character.txt";
pub const PROFILE_FILE: &str = "profile.sav";
/// Longest character name, in characters.
pub const NAME_MAX: usize = 16;

/// What the card says about one character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meta {
    pub id: u64,
    pub name: String,
    pub kind: Kind,
    /// Hearth level.
    pub level: u32,
    /// XP into the level, and what the next level needs.
    pub xp: (u32, u32),
    /// Skill levels in `HubSkill::ALL` order.
    pub skills: Vec<(String, u32)>,
    pub created: u64,
    pub played: u64,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn dir_of(root: &Path, id: u64) -> PathBuf {
    root.join(FOLDER).join(format!("char_{id}"))
}

fn kind_of(name: &str) -> Option<Kind> {
    Kind::ALL
        .into_iter()
        .find(|k| k.name().eq_ignore_ascii_case(name))
}

impl Meta {
    pub fn encode(&self) -> String {
        let skills: Vec<String> = self
            .skills
            .iter()
            .map(|(k, l)| format!("{k}={l}"))
            .collect();
        format!(
            "orvale-character 1\nid {}\nname {}\nrace {}\nlevel {}\nxp {} {}\nskills {}\ncreated {}\nplayed {}\n",
            self.id,
            self.name,
            self.kind.name().to_ascii_lowercase(),
            self.level,
            self.xp.0,
            self.xp.1,
            skills.join(" "),
            self.created,
            self.played,
        )
    }

    pub fn parse(text: &str) -> Option<Meta> {
        let mut lines = text.lines();
        if !lines.next()?.starts_with("orvale-character") {
            return None;
        }
        let (mut id, mut name, mut kind) = (None, None, None);
        let (mut level, mut xp, mut skills, mut created, mut played) =
            (1, (0, 1), Vec::new(), 0, 0);
        for line in lines {
            let (k, v) = line.split_once(' ').unwrap_or((line, ""));
            match k {
                "id" => id = v.trim().parse().ok(),
                "name" => name = Some(v.trim().to_owned()),
                "race" => kind = kind_of(v.trim()),
                "level" => level = v.trim().parse().unwrap_or(1),
                "xp" => {
                    let mut p = v.split_whitespace().filter_map(|n| n.parse().ok());
                    xp = (p.next().unwrap_or(0), p.next().unwrap_or(1));
                }
                "skills" => {
                    skills = v
                        .split_whitespace()
                        .filter_map(|s| s.split_once('='))
                        .filter_map(|(k, l)| Some((k.to_owned(), l.parse().ok()?)))
                        .collect();
                }
                "created" => created = v.trim().parse().unwrap_or(0),
                "played" => played = v.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
        Some(Meta {
            id: id?,
            name: name.filter(|n| !n.is_empty())?,
            kind: kind?,
            level,
            xp,
            skills,
            created,
            played,
        })
    }

    /// The card for `profile`: its race and name are the profile's own.
    fn of(id: u64, profile: &Profile, created: u64, played: u64) -> Option<Meta> {
        let h = crate::hub::hearth::hearth_level(profile);
        Some(Meta {
            id,
            name: profile.name.clone(),
            kind: profile.race?,
            level: h.level,
            xp: (h.into, h.need),
            skills: HubSkill::ALL
                .iter()
                .map(|&s| (s.key().to_owned(), crate::hub::skills::level(profile, s)))
                .collect(),
            created,
            played,
        })
    }
}

/// Every character, the one played last first. A folder with no readable card is skipped.
pub fn list(root: &Path) -> Vec<Meta> {
    let mut out: Vec<Meta> = fs::read_dir(root.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let card = e.path().join(CARD_FILE);
            read_backed(&card, "Your character cards", |t| {
                Meta::parse(t).ok_or_else(|| "not a card".to_owned())
            })
            .value
        })
        .collect();
    out.sort_by(|a, b| b.played.cmp(&a.played).then(a.id.cmp(&b.id)));
    out
}

fn next_id(root: &Path) -> u64 {
    // Folder names count too, so a character whose card is damaged is never written over.
    let folders = fs::read_dir(root.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten();
    let used = folders.filter_map(|e| {
        let name = e.file_name();
        name.to_str()?.strip_prefix("char_")?.parse::<u64>().ok()
    });
    list(root)
        .iter()
        .map(|m| m.id)
        .chain(used)
        .max()
        .unwrap_or(0)
        + 1
}

/// Reads a character's profile. None when the file is missing or cannot be read (the card then still lists it).
pub fn read_profile(root: &Path, id: u64) -> Option<Profile> {
    let path = dir_of(root, id).join(PROFILE_FILE);
    read_backed(&path, "Your character", |t| {
        match codec::decode(t.as_bytes()) {
            Ok(d) => Ok(d.snapshot.profile),
            Err(codec::DecodeError::Newer(_)) => Err("newer".to_owned()),
            Err(codec::DecodeError::Corrupt(why)) => Err(why),
        }
    })
    .value
}

/// The profile as a standalone save: no world, so seed 0 and no pose.
fn snapshot_of(profile: &Profile) -> Snapshot {
    Snapshot {
        seed: 0,
        mode: GameMode::Survival,
        pose: None,
        profile: profile.clone(),
        grid: [None; 4],
        drops: Vec::new(),
    }
}

/// A cheap stand-in for "has this profile changed": the checksum of its encoded save.
pub fn fingerprint(profile: &Profile) -> u32 {
    codec::crc32(codec::encode_body(&snapshot_of(profile)).as_bytes())
}

/// Writes the profile and refreshes the card, keeping `created`. `played` is stamped now.
pub fn write(root: &Path, id: u64, profile: &Profile) -> io::Result<()> {
    let dir = dir_of(root, id);
    let created = fs::read_to_string(dir.join(CARD_FILE))
        .ok()
        .and_then(|t| Meta::parse(&t))
        .map_or_else(now, |m| m.created);
    let meta = Meta::of(id, profile, created, now())
        .ok_or_else(|| io::Error::other("a character needs a race"))?;
    write_atomic(
        &dir.join(PROFILE_FILE),
        &codec::encode(&snapshot_of(profile), now()),
    )?;
    write_atomic(&dir.join(CARD_FILE), meta.encode().as_bytes())
}

/// Makes a new character from `profile` (its race and name set) and returns its id.
pub fn create(root: &Path, profile: &Profile) -> io::Result<u64> {
    let id = next_id(root);
    write(root, id, profile)?;
    Ok(id)
}

/// Deletes a character's folder. The worlds it played in are untouched.
pub fn remove(root: &Path, id: u64) -> io::Result<()> {
    fs::remove_dir_all(dir_of(root, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orvale_chars_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn hero(name: &str, kind: Kind) -> Profile {
        let mut p = Profile::default();
        p.name = name.into();
        p.race = Some(kind);
        crate::race::give_kit(&mut p, kind);
        p
    }

    #[test]
    fn a_character_is_written_listed_and_read_back() {
        let root = scratch("round");
        let id = create(&root, &hero("Brann", Kind::Delver)).unwrap();
        let id2 = create(&root, &hero("Tess", Kind::Tidewalker)).unwrap();
        assert_ne!(id, id2);
        let list = list(&root);
        assert_eq!(list.len(), 2);
        let m = list.iter().find(|m| m.id == id).unwrap();
        assert_eq!((m.name.as_str(), m.kind), ("Brann", Kind::Delver));
        assert_eq!(m.skills.len(), HubSkill::ALL.len());
        let back = read_profile(&root, id).unwrap();
        assert_eq!(back.name, "Brann");
        assert_eq!(back.race, Some(Kind::Delver));
        assert_eq!(
            back.inventory.slots(),
            hero("x", Kind::Delver).inventory.slots()
        );
        remove(&root, id).unwrap();
        assert_eq!(super::list(&root).len(), 1);
    }

    #[test]
    fn the_card_survives_unknown_lines_and_rejects_nonsense() {
        let m =
            Meta::parse("orvale-character 1\nid 4\nname Odo\nrace elder\nfuture thing\nlevel 9\n")
                .unwrap();
        assert_eq!((m.id, m.level, m.kind), (4, 9, Kind::Elder));
        assert!(Meta::parse("hello").is_none());
        assert_eq!(Meta::parse(&m.encode()).unwrap(), m);
    }
}
