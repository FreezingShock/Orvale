//! What the cheat commands `/attribute`, `/skill` and `/level` do to a profile. The commands parse in `commands.rs`;
//! the app calls these and shows the line they return. Attribute amounts go into the real stat totals
//! (`Source::Cheat`), so they take effect in play. They are not saved: a load starts clean.
use crate::buttons::{self, Skill};
use crate::gameplay::profile::Profile;
use crate::gameplay::xp;
use crate::stats::{self, Stat};

/// What a cheat does to its number. `Give` adds, `Set` replaces, `Clear` resets, `Xp` adds raw XP points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Give,
    Set,
    Clear,
    Xp,
}

/// Largest attribute amount one line takes, either sign.
pub const ATTRIBUTE_MAX: f64 = 1_000_000.0;

/// The bare name a stat is typed as: its name in lower case, spaces as underscores ("crit_chance").
pub fn stat_key(stat: Stat) -> String {
    stat.name().to_lowercase().replace(' ', "_")
}

/// The stat a typed name stands for.
pub fn stat_from_key(key: &str) -> Option<Stat> {
    stats::REGISTRY
        .iter()
        .map(|i| i.stat)
        .find(|s| stat_key(*s) == key.to_lowercase())
}

/// Every skill `/skill` takes: the six button skills and Enchanting.
pub const SKILLS: &[&str] = &[
    "general",
    "farming",
    "foraging",
    "mining",
    "combat",
    "fishing",
    "enchanting",
];

/// The chat colour a skill is shown in (the same hues the profile uses; Enchanting is purple).
pub fn skill_chat(key: &str) -> crate::chat_palette::Chat {
    use crate::chat_palette::Chat;
    match key {
        "combat" => Chat::Red,
        "mining" => Chat::Gold,
        "foraging" => Chat::DarkGreen,
        "farming" => Chat::Yellow,
        "fishing" => Chat::Aqua,
        "enchanting" => Chat::LightPurple,
        _ => Chat::White,
    }
}

/// The inline icon and colour for the last word of a suggestion row such as `/attribute give strength` or
/// `/skill set mining`: the stat's or skill's glyph and its colour. None for any other row.
pub fn row_accent(label: &str) -> Option<(&'static crate::glyphs::Glyph, crate::theme::Rgb)> {
    let mut words = label.split_whitespace();
    let command = words.next()?;
    let last = label.split_whitespace().last()?;
    match command {
        "/attribute" => {
            let stat = stat_from_key(last)?;
            Some((stat.icon(), stats::colour(stat)))
        }
        "/skill" if SKILLS.contains(&last) => Some((
            crate::glyphs::skill_glyph(&format!("skill_{last}"))?,
            skill_chat(last).rgb(),
        )),
        _ => None,
    }
}

/// A chat line that starts with `\u{2}<kind>:<key>\u{2}` wants that stat's (`a:`) or skill's (`s:`) glyph in front of
/// it, in its colour. This splits the marker off: the glyph and colour, and the text that remains.
pub fn split_icon(
    line: &str,
) -> (
    Option<(&'static crate::glyphs::Glyph, crate::theme::Rgb)>,
    &str,
) {
    let Some(rest) = line.strip_prefix('\u{2}') else {
        return (None, line);
    };
    let Some((tag, text)) = rest.split_once('\u{2}') else {
        return (None, line);
    };
    let accent = match tag.split_once(':') {
        Some(("a", key)) => row_accent(&format!("/attribute give {key}")),
        Some(("s", key)) => row_accent(&format!("/skill set {key}")),
        _ => None,
    };
    (accent, text)
}

fn icon_a(stat: Stat) -> String {
    format!("\u{2}a:{}\u{2}", stat_key(stat))
}

/// The amount a cheat added to `stat` so far.
pub fn cheat_amount(profile: &Profile, stat: Stat) -> f32 {
    profile
        .cheat_stats
        .iter()
        .filter(|(s, _)| *s == stat)
        .map(|(_, v)| v)
        .sum()
}

/// A number with thousands separators and its sign (`stats::grouped` drops the sign).
fn signed(v: f32) -> String {
    if v < 0.0 {
        format!("-{}", stats::grouped(-v))
    } else {
        stats::grouped(v)
    }
}

/// A stat's name in its own chat colour, back to white-grey after.
fn tagged(stat: Stat) -> String {
    format!("&{}{}&r", stats::chat(stat).code(), stat.name())
}

fn set_cheat(profile: &mut Profile, stat: Stat, value: f32) {
    profile.cheat_stats.retain(|(s, _)| *s != stat);
    if value != 0.0 {
        profile.cheat_stats.push((stat, value));
    }
}

/// `/attribute give|set|clear <stat> [amount]`, `clear` with no stat for all. `give` adds (negative takes away), `set`
/// makes the cheat part exactly `amount`.
pub fn attribute(profile: &mut Profile, op: Op, stat: Option<Stat>, amount: f64) -> String {
    let amount = amount.clamp(-ATTRIBUTE_MAX, ATTRIBUTE_MAX) as f32;
    match (op, stat) {
        (Op::Clear, None) => {
            profile.cheat_stats.clear();
            "Cleared every cheat attribute.".to_string()
        }
        (Op::Clear, Some(s)) => {
            set_cheat(profile, s, 0.0);
            format!("{}{} cleared (cheat).", icon_a(s), tagged(s))
        }
        (Op::Set, Some(s)) => {
            set_cheat(profile, s, amount);
            format!(
                "{}{} set to {} (cheat).",
                icon_a(s),
                tagged(s),
                signed(amount)
            )
        }
        (_, Some(s)) => {
            let now = cheat_amount(profile, s) + amount;
            set_cheat(profile, s, now);
            format!(
                "{}{} {} (cheat total {}).",
                icon_a(s),
                tagged(s),
                signed(amount),
                signed(now)
            )
        }
        (_, None) => "Name an attribute.".to_string(),
    }
}

/// The lines `/attribute list` shows: every cheat attribute with its amount and the stat's real total.
pub fn attribute_list(profile: &Profile) -> Vec<String> {
    if profile.cheat_stats.is_empty() {
        return vec!["No cheat attributes. Try /attribute give <stat> <amount>.".to_string()];
    }
    let totals = stats::totals(profile);
    profile
        .cheat_stats
        .iter()
        .map(|(s, v)| {
            format!(
                "{}{}: {} from cheats, {} in all",
                icon_a(*s),
                tagged(*s),
                signed(*v),
                signed(totals.get(*s))
            )
        })
        .collect()
}

fn skill_xp_mut<'a>(profile: &'a mut Profile, key: &str) -> Option<&'a mut u64> {
    if key == "enchanting" {
        return Some(&mut profile.enchanting.xp);
    }
    let skill = Skill::ALL.iter().find(|s| s.name().to_lowercase() == key)?;
    Some(&mut profile.buttons.skill_xp[skill.index()])
}

/// `/skill give|set|clear|xp <skill> [n]`: `give` adds levels, `set` goes to a level, `clear` goes back to zero XP,
/// `xp` adds raw XP points. The levels and notices follow from the XP, as in play.
pub fn skill(profile: &mut Profile, op: Op, key: &str, n: u64) -> Result<String, String> {
    let cap = u64::from(buttons::MAX_SKILL_LEVEL);
    let xp_ref = skill_xp_mut(profile, key).ok_or_else(|| format!("No skill named {key}."))?;
    let shown = u64::from(buttons::shown_level(buttons::level_for(*xp_ref)));
    match op {
        Op::Clear => *xp_ref = 0,
        Op::Set => *xp_ref = buttons::xp_for(n.min(cap) as u32),
        Op::Give => *xp_ref = buttons::xp_for((shown + n).min(cap) as u32).max(*xp_ref),
        Op::Xp => *xp_ref = xp_ref.saturating_add(n),
    }
    let level = buttons::shown_level(buttons::level_for(*xp_ref));
    let name = format!("&{}{}&r", skill_chat(key).code(), key);
    Ok(format!(
        "\u{2}s:{key}\u{2}{name} is Lv {level} ({} XP).",
        *xp_ref
    ))
}

/// `/level give|set|clear|xp [n]` on the player's XP level (the bar right of the hotbar).
pub fn level(profile: &mut Profile, op: Op, n: u64) -> String {
    let now = profile.xp.level();
    match op {
        Op::Clear => profile.xp.total = 0,
        Op::Set => profile.xp.total = xp::total_for(n.min(1000) as u32),
        Op::Give => profile.xp.total = xp::total_for((u64::from(now) + n).min(1000) as u32),
        Op::Xp => profile.xp.total = profile.xp.total.saturating_add(n),
    }
    format!("XP level {}.", profile.xp.level())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_attribute_feeds_totals_and_clears() {
        let mut p = Profile::new();
        let base = stats::totals(&p).get(Stat::Strength);
        attribute(&mut p, Op::Give, Some(Stat::Strength), 25.0);
        attribute(&mut p, Op::Give, Some(Stat::Strength), -5.0);
        assert_eq!(stats::totals(&p).get(Stat::Strength), base + 20.0);
        assert!(stats::breakdown(&p, Stat::Strength).contains(&(stats::Source::Cheat, 20.0)));
        attribute(&mut p, Op::Set, Some(Stat::Strength), 3.0);
        assert_eq!(stats::totals(&p).get(Stat::Strength), base + 3.0);
        attribute(&mut p, Op::Clear, None, 0.0);
        assert_eq!(stats::totals(&p).get(Stat::Strength), base);
    }

    #[test]
    fn suggestion_rows_get_an_icon_and_colour() {
        assert!(row_accent("/attribute give strength").is_some());
        assert!(row_accent("/skill set mining").is_some());
        assert!(row_accent("/skill set enchanting").is_some());
        assert!(row_accent("/attribute give").is_none());
        assert!(row_accent("/tp 1 2 3").is_none());
    }

    #[test]
    fn icon_marker_splits_off() {
        let mut p = Profile::new();
        let line = attribute(&mut p, Op::Give, Some(Stat::Strength), 5.0);
        let (accent, text) = split_icon(&line);
        assert!(accent.is_some());
        assert!(text.starts_with("&"));
        let line = skill(&mut p, Op::Set, "mining", 3).unwrap();
        assert!(split_icon(&line).0.is_some());
        assert!(split_icon("plain").0.is_none());
    }

    #[test]
    fn stat_keys_round_trip() {
        for i in stats::REGISTRY {
            assert_eq!(stat_from_key(&stat_key(i.stat)), Some(i.stat));
        }
    }

    #[test]
    fn skills_and_level_move() {
        let mut p = Profile::new();
        skill(&mut p, Op::Set, "mining", 10).unwrap();
        assert_eq!(p.buttons.skill_level(Skill::Mining), 10);
        skill(&mut p, Op::Give, "mining", 2).unwrap();
        assert_eq!(p.buttons.skill_level(Skill::Mining), 12);
        skill(&mut p, Op::Set, "enchanting", 5).unwrap();
        assert_eq!(p.enchanting.level(), 5);
        skill(&mut p, Op::Clear, "mining", 0).unwrap();
        assert_eq!(p.buttons.skill_level(Skill::Mining), 0);
        assert!(skill(&mut p, Op::Give, "nope", 1).is_err());
        level(&mut p, Op::Set, 30);
        level(&mut p, Op::Give, 5);
        assert_eq!(p.xp.level(), 35);
    }
}
