//! The saves next to the game, read for the launcher's "Your saves" card: the worlds in `saves/worlds.txt` and the
//! characters found in their `player.sav` files. The game writes both; the launcher only reads. The launcher cannot
//! compute levels (that lives in `orvale_core`), so the game writes one `peek` line into each save with the seven
//! skill levels and the Hearth Level; a save from before that line shows level 1 until it is played again.
//!
//! Characters have no file of their own yet (the "Build the character select and races" work will move them out of
//! the world save). Until then a character is read from each world save that names one, and the same name and race
//! in two worlds is listed once, from the more advanced save. `characters()` is the one place to change then.

use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// The folder the game keeps its worlds in, relative to the working folder.
const SAVES: &str = "saves";
/// The seven skills in `HubSkill::ALL` order: glyph code and accent colour (`hub::accent`).
pub const SKILLS: [(&str, &str, [u8; 3]); 7] = [
    ("Combat", "E050", [196, 96, 64]),
    ("Mining", "E053", [124, 114, 166]),
    ("Foraging", "E054", [126, 150, 86]),
    ("Farming", "E051", [222, 180, 92]),
    ("Fishing", "E052", [86, 160, 158]),
    ("Enchanting", "E055", [170, 112, 150]),
    ("Carpentry", "E057", [152, 108, 88]),
];
/// Each race's skill (an index into `SKILLS`): its glyph and colour. From `orvale_core::race::RACES`.
const RACES: [(&str, usize); 5] = [
    ("Delver", 1),
    ("Forgewright", 2),
    ("Warden", 0),
    ("Elder", 3),
    ("Tidewalker", 4),
];

/// What a save's `peek` line says.
#[derive(Clone, Copy, Default)]
pub struct Peek {
    pub skills: [u32; 7],
    pub hearth: u32,
    /// Fill toward the next Hearth Level, 0 to 1.
    pub fill: f32,
}

/// One saved world.
#[derive(Clone)]
pub struct World {
    pub name: String,
    pub seed: u64,
    pub size: String,
    pub favorite: bool,
    /// Unix seconds of the last play, 0 if never.
    pub played: u64,
    /// Seconds spent playing, 0 if the list has no such column yet.
    pub playtime: u64,
    /// The glyph code the game gives this world (see `glyph_code`).
    pub glyph: &'static str,
    /// The colour of the glyph: one of the 16 chat colours (the game's `worlds::hue_rgb`).
    pub hue: [u8; 3],
    pub peek: Peek,
}

/// One character.
#[derive(Clone)]
pub struct Character {
    pub name: String,
    pub race: &'static str,
    /// The race's skill: an index into `SKILLS`. Its glyph and colour mark the race.
    pub skill: usize,
    pub peek: Peek,
}

/// Everything the card shows.
#[derive(Clone, Default)]
pub struct Saves {
    pub worlds: Vec<World>,
    pub characters: Vec<Character>,
}

/// The glyph code a world wears. The same pick as the game's world list (`menu/worlds.rs`): the attribute and skill
/// glyphs `E000` to `E054`, chosen from the world's id by a fixed hash, so it never changes.
fn glyph_code(id: u64) -> &'static str {
    let pool: Vec<&'static str> = orvale_shell::glyph_set::GLYPHS
        .iter()
        .map(|g| g.0)
        .filter(|c| *c >= "E000" && *c <= "E054")
        .collect();
    let mut z = id.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    pool[((z ^ (z >> 31)) % pool.len() as u64) as usize]
}

/// How many glyph colours there are, and the colour of hue `i`: the chat palette without Black, as in the game.
const HUE_COUNT: usize = 15;
fn hue_rgb(i: usize) -> [u8; 3] {
    orvale_shell::chat_palette::ALL[1 + i % HUE_COUNT].rgb()
}

/// The hue an unchosen world gets; the same hash as `orvale_core::save::worlds::default_hue`.
fn default_hue(id: u64) -> usize {
    let mut z = id.wrapping_add(0x7F4A_7C15_9E37_79B9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) % HUE_COUNT as u64) as usize
}

/// What the lines of one `player.sav` say that the launcher shows.
fn read_save(path: &Path) -> (Option<String>, Option<&'static str>, Peek) {
    let mut name = None;
    let mut race = None;
    let mut peek = Peek::default();
    peek.skills = [1; 7];
    let Ok(text) = std::fs::read_to_string(path) else {
        return (name, race, peek);
    };
    for line in text.lines() {
        if let Some(n) = line.strip_prefix("character ") {
            name = Some(n.trim().to_owned()).filter(|n| !n.is_empty());
        } else if let Some(r) = line.strip_prefix("race ") {
            race = RACES
                .iter()
                .find(|x| x.0.eq_ignore_ascii_case(r.trim()))
                .map(|x| x.0);
        } else if let Some(p) = line.strip_prefix("peek ") {
            let mut f = p.split(' ');
            if let Some(levels) = f.next() {
                for (slot, v) in peek.skills.iter_mut().zip(levels.split(',')) {
                    *slot = v.parse().unwrap_or(1);
                }
            }
            peek.hearth = f.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            peek.fill = f.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0) / 1000.0;
        }
    }
    (name, race, peek)
}

/// Every saved world, most recently played first (favourites on top), and the characters in them.
pub fn load() -> Saves {
    let root = Path::new(SAVES);
    let mut worlds = Vec::new();
    let mut characters: HashMap<(String, &'static str), Character> = HashMap::new();
    let list = std::fs::read_to_string(root.join("worlds.txt")).unwrap_or_default();
    // id, seed, size, favourite, created, played, [playtime,] folder, name. The playtime column is newer, so a
    // line with eight fields is the older layout.
    for line in list.lines() {
        let f: Vec<&str> = line.splitn(10, '\t').collect();
        let (playtime, folder, name) = match f.len() {
            9 | 10 => (f[6].parse().unwrap_or(0), f[7], f[8]),
            8 => (0, f[6], f[7]),
            _ => continue,
        };
        let (Ok(id), Ok(seed)) = (f[0].parse::<u64>(), f[1].parse::<u64>()) else {
            continue;
        };
        let (who, race, peek) = read_save(&root.join(folder).join("player.sav"));
        if let (Some(who), Some(race)) = (who.clone(), race) {
            let skill = RACES.iter().find(|r| r.0 == race).map_or(0, |r| r.1);
            let better = |old: &Character| peek.hearth > old.peek.hearth;
            let entry = characters.entry((who.clone(), race));
            let c = Character {
                name: who,
                race,
                skill,
                peek,
            };
            entry
                .and_modify(|old| {
                    if better(old) {
                        *old = c.clone();
                    }
                })
                .or_insert(c);
        }
        worlds.push(World {
            name: name.to_owned(),
            seed,
            size: match f[2] {
                "small" => "Small",
                "medium" => "Medium",
                "large" => "Large",
                _ => "",
            }
            .to_owned(),
            favorite: f[3] == "1",
            played: f[5].parse().unwrap_or(0),
            playtime,
            glyph: glyph_code(id),
            hue: hue_rgb(
                f.get(9)
                    .and_then(|h| h.trim().parse::<usize>().ok())
                    .filter(|h| *h < HUE_COUNT)
                    .unwrap_or_else(|| default_hue(id)),
            ),
            peek,
        });
    }
    // Worlds from before the list (`seed_<n>` folders) are adopted by the game on first read; show them the same way.
    if let Ok(entries) = std::fs::read_dir(root) {
        for e in entries.flatten() {
            let folder = e.file_name().to_string_lossy().into_owned();
            let Some(seed) = folder
                .strip_prefix("seed_")
                .and_then(|n| n.parse::<u64>().ok())
            else {
                continue;
            };
            if list.lines().any(|l| l.split('\t').any(|c| c == folder)) {
                continue;
            }
            let played = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            let (_, _, peek) = read_save(&e.path().join("player.sav"));
            worlds.push(World {
                name: format!("World {seed}"),
                seed,
                size: String::new(),
                favorite: false,
                played,
                playtime: 0,
                glyph: glyph_code(seed),
                hue: hue_rgb(default_hue(seed)),
                peek,
            });
        }
    }
    worlds.sort_by(|a, b| {
        b.favorite
            .cmp(&a.favorite)
            .then(b.played.cmp(&a.played))
            .then(a.seed.cmp(&b.seed))
    });
    let mut characters: Vec<Character> = characters.into_values().collect();
    // Characters with their own card (`saves/characters/char_<id>/character.txt`) win over the ones guessed from
    // world saves. The card is plain "key value" lines; unknown keys are ignored, and only this file is read.
    let cards = read_cards(&root.join("characters"));
    if !cards.is_empty() {
        characters = cards;
    }
    characters.sort_by(|a, b| b.peek.hearth.cmp(&a.peek.hearth).then(a.name.cmp(&b.name)));
    Saves { worlds, characters }
}

/// How long ago, in words: "just now", "12 min ago", "3 h ago", "2 days ago". Empty for never.
pub fn ago_unix(played: u64) -> String {
    if played == 0 {
        return "never played".to_owned();
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let secs = now.saturating_sub(played);
    match secs {
        0..=59 => "just now".to_owned(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=86_399 => format!("{} h ago", secs / 3600),
        _ => match secs / 86_400 {
            1 => "1 day ago".to_owned(),
            days => format!("{days} days ago"),
        },
    }
}

/// Playtime in words: "12 min", "3 h 20 min", "0 min" for none.
pub fn playtime(secs: u64) -> String {
    let m = secs / 60;
    if m < 60 {
        format!("{m} min")
    } else if m % 60 == 0 {
        format!("{} h", m / 60)
    } else {
        format!("{} h {} min", m / 60, m % 60)
    }
}

/// The race's colour and glyph.
pub fn race_mark(c: &Character) -> (&'static str, [u8; 3]) {
    (SKILLS[c.skill].1, SKILLS[c.skill].2)
}

/// `ago_unix` for a file time (the graphics test's report).
pub fn ago(played: Option<SystemTime>) -> String {
    let secs = played
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    ago_unix(secs)
}

/// The character cards in `dir`, most recently played first.
fn read_cards(dir: &Path) -> Vec<Character> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut cards: Vec<(u64, Character)> = Vec::new();
    for e in entries.flatten() {
        let Ok(text) = std::fs::read_to_string(e.path().join("character.txt")) else {
            continue;
        };
        if let Some(card) = parse_card(&text) {
            cards.push(card);
        }
    }
    cards.sort_by(|a, b| b.0.cmp(&a.0));
    cards.into_iter().map(|c| c.1).collect()
}

/// One card's text: the played time and the character, or None if it is not a card or lacks a name or race.
fn parse_card(text: &str) -> Option<(u64, Character)> {
    if !text.starts_with("orvale-character") {
        return None;
    }
    let (mut name, mut race, mut played) = (String::new(), None, 0u64);
    let mut peek = Peek {
        skills: [1; 7],
        ..Peek::default()
    };
    for line in text.lines().skip(1) {
        let (key, value) = line.split_once(' ').unwrap_or((line, ""));
        match key {
            "name" => name = value.trim().to_owned(),
            "race" => {
                race = RACES
                    .iter()
                    .find(|r| r.0.eq_ignore_ascii_case(value.trim()))
            }
            "level" => peek.hearth = value.trim().parse().unwrap_or(0),
            "xp" => {
                let mut n = value
                    .split_whitespace()
                    .map(|v| v.parse::<f32>().unwrap_or(0.0));
                let (into, need) = (n.next().unwrap_or(0.0), n.next().unwrap_or(1.0));
                peek.fill = (into / need.max(1.0)).clamp(0.0, 1.0);
            }
            "skills" => {
                for pair in value.split_whitespace() {
                    let Some((k, v)) = pair.split_once('=') else {
                        continue;
                    };
                    if let Some(i) = SKILLS.iter().position(|s| s.0.eq_ignore_ascii_case(k)) {
                        peek.skills[i] = v.parse().unwrap_or(1);
                    }
                }
            }
            "played" => played = value.trim().parse().unwrap_or(0),
            _ => {}
        }
    }
    match (name.is_empty(), race) {
        (false, Some(r)) => Some((
            played,
            Character {
                name,
                race: r.0,
                skill: r.1,
                peek,
            },
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card as `orvale_core::save::characters::Meta::encode` writes it (copied from its doc comment).
    const CARD: &str = "orvale-character 1\nid 3\nname Brann\nrace delver\nlevel 14\nxp 600 1200\nskills mining=12 foraging=3 combat=1 farming=1 fishing=1 enchanting=1 carpentry=1\ncreated 1765843200\nplayed 1765850000\n";

    #[test]
    fn reads_the_core_card() {
        let (played, c) = parse_card(CARD).unwrap();
        assert_eq!(played, 1765850000);
        assert_eq!((c.name.as_str(), c.race, c.skill), ("Brann", "Delver", 1));
        assert_eq!(c.peek.hearth, 14);
        assert!((c.peek.fill - 0.5).abs() < 1e-6);
        // Skills land in the launcher's order: combat, mining, foraging, farming, fishing, enchanting, carpentry.
        assert_eq!(c.peek.skills, [1, 12, 3, 1, 1, 1, 1]);
    }

    #[test]
    fn refuses_other_text() {
        assert!(parse_card("hello").is_none());
        assert!(parse_card("orvale-character 1\nid 1\nrace delver\n").is_none());
    }
}
