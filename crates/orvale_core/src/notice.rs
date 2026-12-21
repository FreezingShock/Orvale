//! The game's notices: the kinds of toast Orvale shows, and the label, colour and glyph each one wears. All
//! colours come from the 16 chat colours. The stack's rules are in `terrane_core::toast`; the drawing is in
//! `terrane_app`.
use crate::chat_palette::{Chat, ALL};

/// What a notice is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Something for everyone: a notice from the game.
    Announcement,
    /// The player reached a new level.
    LevelUp,
    /// The player reached a milestone, such as a first build or a first season.
    Milestone,
    /// The play style changed (creative, survival, adventure). Wears the mode's own colour and glyph.
    ModeChange,
    /// Magic Find gave a second copy of a drop (`gameplay/bestiary.rs`).
    LuckyFind,
    /// A talisman or companion was equipped with a right click (`gameplay/quick_equip.rs`).
    Equipped,
    /// A right-click equip was refused.
    EquipRefused,
    /// A Thinway was walked through (`thinway.rs`). Wears the Hold's colour.
    Thinway,
    /// A meal was finished.
    Food,
    /// News from the rod.
    Fishing,
    /// The action cannot happen right now (no arrows, too many foods).
    CantDo,
    /// Something is wrong and needs a look (a save that failed).
    Warning,
    /// A save works again.
    Saved,
    /// The player was knocked out.
    Defeat,
    /// A step of the guided first hour (`hub::first_hour`).
    Guide,
}

impl Kind {
    pub const ALL: [Kind; 15] = [
        Kind::Announcement,
        Kind::LevelUp,
        Kind::Milestone,
        Kind::ModeChange,
        Kind::LuckyFind,
        Kind::Equipped,
        Kind::EquipRefused,
        Kind::Thinway,
        Kind::Food,
        Kind::Fishing,
        Kind::CantDo,
        Kind::Warning,
        Kind::Saved,
        Kind::Defeat,
        Kind::Guide,
    ];

    /// The label above the text, in capitals.
    pub fn tag(self) -> &'static str {
        match self {
            Kind::Announcement => "ANNOUNCEMENT",
            Kind::LevelUp => "LEVEL UP",
            Kind::Milestone => "MILESTONE",
            Kind::ModeChange => "GAME MODE",
            Kind::LuckyFind => "LUCKY FIND!",
            Kind::Equipped => "EQUIPPED",
            Kind::EquipRefused => "CAN'T EQUIP",
            Kind::Thinway => "THINWAY",
            Kind::Food => "WELL FED",
            Kind::Fishing => "FISHING",
            Kind::CantDo => "NOT YET",
            Kind::Warning => "WARNING",
            Kind::Saved => "SAVED",
            Kind::Defeat => "KNOCKED OUT",
            Kind::Guide => "FIRST STEPS",
        }
    }

    /// The colour the notice wears.
    pub fn colour(self) -> Chat {
        match self {
            Kind::Announcement => Chat::Yellow,
            Kind::LevelUp | Kind::Saved => Chat::Green,
            Kind::Milestone | Kind::Guide => Chat::Gold,
            Kind::ModeChange | Kind::Equipped => Chat::Aqua,
            Kind::LuckyFind | Kind::Thinway => Chat::LightPurple,
            Kind::Food => Chat::DarkGreen,
            Kind::Fishing => Chat::DarkAqua,
            Kind::EquipRefused | Kind::CantDo | Kind::Warning | Kind::Defeat => Chat::Red,
        }
    }

    /// The glyph in the notice's mark (a code of `glyphs`).
    pub fn glyph(self) -> &'static str {
        match self {
            Kind::Announcement => "E049",
            Kind::LevelUp => "E062",
            Kind::Milestone => "E01A",
            Kind::ModeChange => "E048",
            Kind::LuckyFind => "E01C",
            Kind::Equipped => "E042",
            Kind::EquipRefused => "2716",
            Kind::Thinway => "E067",
            Kind::Food => "E04F",
            Kind::Fishing => "E052",
            Kind::CantDo => "2716",
            Kind::Warning => "E03E",
            Kind::Saved => "2714",
            Kind::Defeat => "E081",
            Kind::Guide => "E03D",
        }
    }
}

/// The darker partner of a chat colour, for fills behind it.
pub fn deep(c: Chat) -> Chat {
    match c {
        Chat::Yellow => Chat::Gold,
        Chat::Green => Chat::DarkGreen,
        Chat::Aqua => Chat::DarkAqua,
        Chat::Red => Chat::DarkRed,
        Chat::LightPurple => Chat::DarkPurple,
        Chat::Blue => Chat::DarkBlue,
        Chat::White => Chat::Gray,
        other => other,
    }
}

/// The bright chat colour nearest `rgb`, so a colour from elsewhere (a Hold's rim) stays in the palette.
/// The blacks, greys and dark blue are left out: they do not read on the plate.
pub fn nearest(rgb: [u8; 3]) -> Chat {
    let far = |c: Chat| -> u32 {
        let o = c.rgb();
        (0..3)
            .map(|i| (i32::from(rgb[i]) - i32::from(o[i])).pow(2) as u32)
            .sum()
    };
    ALL.into_iter()
        .filter(|c| {
            !matches!(
                c,
                Chat::Black | Chat::DarkGray | Chat::DarkBlue | Chat::Gray
            )
        })
        .min_by_key(|&c| far(c))
        .unwrap_or(Chat::Yellow)
}

/// `text` broken into at most `max` lines of about `width` characters, at spaces. When it does not fit, the
/// last line ends in an ellipsis (the chat has the rest).
pub fn wrap(text: &str, width: usize, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        // A word longer than a line (a path) is cut to fit.
        let word: String = if word.chars().count() > width {
            word.chars().take(width - 1).chain(['…']).collect()
        } else {
            word.to_string()
        };
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(&word);
            }
            _ => lines.push(word),
        }
    }
    if lines.len() > max {
        lines.truncate(max);
        if let Some(last) = lines.last_mut() {
            while last.chars().count() >= width {
                last.pop();
            }
            last.push('…');
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_tag_and_a_glyph_of_its_own_code() {
        for k in Kind::ALL {
            assert!(!k.tag().is_empty());
            assert_eq!(k.tag(), k.tag().to_uppercase());
            assert!(
                crate::glyphs::GLYPHS.iter().any(|g| g.0 == k.glyph()),
                "{k:?}"
            );
        }
    }

    #[test]
    fn colours_from_elsewhere_land_in_the_palette() {
        assert_eq!(nearest([250, 90, 80]), Chat::Red);
        assert_eq!(nearest([0xAA, 0, 0xA0]), Chat::DarkPurple);
    }

    #[test]
    fn long_details_wrap_and_say_when_there_is_more() {
        let lines = wrap(&"word ".repeat(60), 20, 3);
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|l| l.chars().count() <= 20));
        assert!(lines[2].ends_with('…'));
        assert_eq!(wrap("short", 20, 3), vec!["short".to_string()]);
    }
}
