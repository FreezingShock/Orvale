//! The Your Profile page's data and pixel art. Every attribute number on the page is computed here from a skill's
//! level, so the page, its tooltips and the totals read from one place. The attribute names and per-level values
//! are placeholders until Nate sets the attribute model.

use crate::buttons::Skill;
use crate::gameplay::profile::Profile;
use crate::hub::sprites::Sprite;
use crate::theme::{self, Rgb};

/// One attribute line: its name, how much it adds per skill level, and whether it shows as a percent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attribute {
    pub name: &'static str,
    pub per_level: f32,
    pub percent: bool,
}

const fn line(name: &'static str, per_level: f32, percent: bool) -> Attribute {
    Attribute {
        name,
        per_level,
        percent,
    }
}

const COMBAT: &[Attribute] = &[
    line("Damage", 0.6, true),
    line("Attack Speed", 0.15, true),
    line("Knockback", 0.05, false),
];
/// Mining's four attributes. `pipeline::mining_mods` reads these by name, so keep the names in step with it.
const MINING: &[Attribute] = &[
    line("Mining Speed", 0.45, true),
    line("Breaking Power", 0.45, true),
    line("Mining Fortune", 4.0, true),
    line("Ore Luck", 0.2, true),
];
const FORAGING: &[Attribute] = &[
    line("Chop Power", 0.05, true),
    line("Wood Yield", 0.05, false),
    line("Sapling Luck", 0.05, true),
];
const FARMING: &[Attribute] = &[
    line("Crop Yield", 0.25, true),
    line("Harvest Speed", 0.1, true),
    line("Seed Luck", 0.05, true),
];
const FISHING: &[Attribute] = &[
    line("Bite Speed", 0.1, true),
    line("Catch Luck", 0.05, true),
    line("Line Strength", 0.05, false),
];

/// The stat an attribute stands for, so its tooltip row can show that stat's icon and colour. Names with no stat yet
/// return `None` and show the shared fallback icon.
pub fn stat_of(name: &str) -> Option<crate::stats::Stat> {
    use crate::stats::Stat;
    Some(match name {
        "Health" => Stat::Health,
        "Speed" => Stat::Speed,
        "Crit Chance" => Stat::CritChance,
        "Crit Damage" => Stat::CritDamage,
        "Damage" => Stat::Strength,
        "Attack Speed" => Stat::AttackSpeed,
        "Mining Speed" => Stat::MiningSpeed,
        "Breaking Power" => Stat::BreakingPower,
        "Mining Fortune" | "Ore Luck" => Stat::MiningFortune,
        "Chop Power" => Stat::ChopPower,
        "Sapling Luck" => Stat::ForagingFortune,
        "Crop Yield" => Stat::FarmingFortune,
        "Bite Speed" | "Catch Luck" => Stat::FishingSpeed,
        _ => return None,
    })
}

/// The colour an attribute's name shows in the hover list. Each name has its own hue, from the Orvale palette.
pub fn tint(name: &str) -> Rgb {
    crate::stats::REGISTRY
        .iter()
        .find(|row| row.name == name)
        .map_or(theme::CREAM, |row| crate::stats::colour(row.stat))
}

/// The attribute lines a skill's slot lists, in order.
pub fn lines(skill: Skill) -> &'static [Attribute] {
    match skill {
        // General lists the body and bonus stats: `stats::page_stats`, the same list its subpage shows.
        Skill::General => &[],
        Skill::Combat => COMBAT,
        Skill::Mining => MINING,
        Skill::Foraging => FORAGING,
        Skill::Farming => FARMING,
        Skill::Fishing => FISHING,
    }
}

/// The value of one attribute at a skill level.
pub fn value(attr: Attribute, level: u32) -> f32 {
    attr.per_level * level as f32
}

/// The attribute's value as the page shows it: `+12%` or `+4`.
pub fn text(attr: Attribute, level: u32) -> String {
    let v = value(attr, level);
    if attr.percent {
        format!("{v:.0}%")
    } else {
        format!("{v:.0}")
    }
}

/// The skill's level from the profile, the number a slot's header shows.
pub fn level(profile: &Profile, skill: Skill) -> u32 {
    profile.buttons.skill_level(skill)
}

/// The pixel art for each skill slot and each gear slot, by key. Each is 12 by 12, drawn in the Orvale palette.
pub const ICONS: &[(&str, Sprite)] = &[
    (
        "skill_general",
        [
            "......G.....",
            ".....cc.....",
            "....cccc....",
            "....cSSc....",
            "...cSSSSc...",
            "...SSSSSS...",
            "....ssss....",
            "...ssssss...",
            "..ssdddddd..",
            "..dddddddd..",
            "............",
            "............",
        ],
    ),
    (
        "skill_combat",
        [
            ".....SS.....",
            "....SSSS....",
            "....SSSS....",
            "....SSSS....",
            "....SSSS....",
            "..yyyyyyyy..",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            ".....nn.....",
            "............",
            "............",
        ],
    ),
    (
        "skill_mining",
        [
            "............",
            "..SSSSSSSS..",
            "..SSSSSSSS..",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            "............",
            "............",
        ],
    ),
    (
        "skill_foraging",
        [
            "....LLLL....",
            "...LLLLLL...",
            "..LLLLLLLL..",
            "..LLLLLLLL..",
            "...LLLLLL...",
            "....llll....",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            ".....ww.....",
            "............",
            "............",
        ],
    ),
    (
        "skill_farming",
        [
            ".....y......",
            "....yyy.....",
            ".....y......",
            "....yyy.....",
            ".....y......",
            ".....w......",
            ".....w......",
            ".....w......",
            ".....w......",
            "llllllllllll",
            "............",
            "............",
        ],
    ),
    (
        "skill_fishing",
        [
            "............",
            "...bbbbb....",
            "..bBBBBBb...",
            ".bBkBBBBBBb.",
            ".bBBBBBBBBb.",
            "..bBBBBBb...",
            "...bbbbb....",
            "............",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        "gear_helmet",
        [
            "...SSSSSS...",
            "..SSSSSSSS..",
            "..SSSSSSSS..",
            "..kkkkkkkk..",
            "..SSSSSSSS..",
            "...SSSSSS...",
            "............",
            "............",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        "gear_chestplate",
        [
            "..SSSS.SSSS.",
            ".SSSSSSSSSS.",
            ".SSSSSSSSSS.",
            ".SSSSSSSSSS.",
            ".SSSSkkSSSS.",
            ".SSSSSSSSSS.",
            ".SSSSSSSSSS.",
            "..SSSSSSSS..",
            "...SSSSSS...",
            "............",
            "............",
            "............",
        ],
    ),
    (
        "gear_leggings",
        [
            "..SSSSSSSS..",
            "..SSSSSSSS..",
            "..SSSSSSSS..",
            "..SSS..SSS..",
            "..SSS..SSS..",
            "..SSS..SSS..",
            "..SSS..SSS..",
            "..SSS..SSS..",
            "..ss....ss..",
            "............",
            "............",
            "............",
        ],
    ),
    (
        "gear_boots",
        [
            "............",
            "............",
            "............",
            "...wwww.....",
            "...wwww.....",
            "...wwww.....",
            "...wwwwwww..",
            "...wwwwwwww.",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        "trinket_necklace",
        [
            "............",
            "..S......S..",
            "...S....S...",
            "....S..S....",
            ".....SS.....",
            "....bBBb....",
            "....bBBb....",
            ".....bb.....",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        "trinket_cloak",
        [
            "............",
            "...cccccc...",
            "..vvvvvvvv..",
            "..vvvvvvvv..",
            "..vvvvvvvv..",
            ".vvvvvvvvvv.",
            ".vvvvvvvvvv.",
            ".vvvvvvvvvv.",
            ".vvvvvvvvvv.",
            "..vv....vv..",
            "............",
            "............",
        ],
    ),
    (
        "trinket_belt",
        [
            "............",
            "............",
            "............",
            "............",
            "............",
            "..wwwwwwww..",
            "..yyyyyyyy..",
            "..wwwwwwww..",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
    (
        "trinket_gloves",
        [
            "............",
            "............",
            "............",
            "...RRRRRR...",
            "..RRRRRRRR..",
            "..RRRRRRRR..",
            "..RRRRRRRR..",
            "...RRRRRR...",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
];

/// The art for `key`, or None when no icon has that name.
pub fn icon(key: &str) -> Option<&'static Sprite> {
    ICONS.iter().find(|(k, _)| *k == key).map(|(_, s)| s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_twelve_by_twelve() {
        for (key, rows) in ICONS {
            assert_eq!(rows.len(), 12, "{key}");
            for row in rows.iter() {
                assert_eq!(row.len(), 12, "{key}: {row:?}");
            }
        }
    }

    #[test]
    fn every_icon_pixel_is_in_the_palette() {
        for (key, rows) in ICONS {
            for row in rows.iter() {
                for c in row.chars().filter(|&c| c != '.') {
                    assert!(crate::hub::sprites::color(c).is_some(), "{key}: {c:?}");
                }
            }
        }
    }

    #[test]
    fn attribute_values_grow_with_level() {
        let mining_speed = lines(Skill::Mining)[0];
        assert_eq!(text(mining_speed, 0), "0%");
        assert_eq!(text(mining_speed, 20), "9%");
        assert!(value(mining_speed, 20) > value(mining_speed, 10));
    }

    #[test]
    fn every_skill_has_lines_and_unique_names() {
        for skill in Skill::ALL {
            // General's list is `stats::page_stats`, so only the skills have lines here.
            if skill == Skill::General {
                assert!(lines(skill).is_empty());
                continue;
            }
            let names: Vec<_> = lines(skill).iter().map(|a| a.name).collect();
            assert!(!names.is_empty());
            let mut sorted = names.clone();
            sorted.sort();
            sorted.dedup();
            assert_eq!(sorted.len(), names.len(), "{skill:?}");
        }
    }

    #[test]
    fn icon_lookup_finds_known_keys() {
        assert!(icon("skill_mining").is_some());
        assert!(icon("nope").is_none());
    }
}

/// One colour per skill for Your Profile: the slot edge, the wash behind the icon and the card's header. It is the
/// colour of the skill's attribute group, from the chat palette (`chat_palette.rs`), so the tile, its icon and the
/// attribute page behind it all agree (Nate, 10 Dec 2026).
pub fn skill_hue(skill: Skill) -> Rgb {
    use crate::chat_palette::Chat;
    match skill {
        Skill::General => Chat::White,
        Skill::Combat => Chat::Red,
        Skill::Mining => Chat::Gold,
        Skill::Foraging => Chat::DarkGreen,
        Skill::Farming => Chat::Yellow,
        Skill::Fishing => Chat::Aqua,
    }
    .rgb()
}
