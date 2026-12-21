//! The game's notices: the kinds of toast Orvale shows, and the label and tone each one wears. A notice is
//! short on screen. A longer breakdown can go to the chat as well. The stack's rules are in
//! `terrane_core::toast`; the drawing is in `terrane_app`.
use terrane_core::toast::Tone;

/// What a notice is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Something for everyone: a notice from the game.
    Announcement,
    /// The player reached a new level.
    LevelUp,
    /// The player reached a milestone, such as a first build or a first season.
    Milestone,
    /// The play style changed (creative, survival, adventure).
    ModeChange,
    /// Magic Find gave a second copy of a drop (`gameplay/bestiary.rs`).
    LuckyFind,
    /// A talisman or companion was equipped with a right click (`gameplay/quick_equip.rs`).
    Equipped,
    /// A right-click equip was refused.
    EquipRefused,
    /// A Thinway was walked through (`thinway.rs`).
    Thinway,
    /// A step of the guided first hour (`hub::first_hour`).
    Guide,
}

impl Kind {
    /// The label before the text, in capitals.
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
            Kind::Guide => "FIRST STEPS",
        }
    }

    /// The accent the notice wears.
    pub fn tone(self) -> Tone {
        match self {
            Kind::Announcement | Kind::ModeChange | Kind::Thinway => Tone::Plain,
            Kind::LevelUp | Kind::Milestone | Kind::Equipped | Kind::Guide => Tone::Gain,
            Kind::EquipRefused => Tone::Warn,
            Kind::LuckyFind => Tone::Rare,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_tag_and_a_tone() {
        for k in [
            Kind::Announcement,
            Kind::LevelUp,
            Kind::Milestone,
            Kind::ModeChange,
        ] {
            assert!(!k.tag().is_empty());
            assert_eq!(k.tag(), k.tag().to_uppercase());
        }
        assert_eq!(Kind::LevelUp.tone(), Tone::Gain);
        assert_eq!(Kind::ModeChange.tone(), Tone::Plain);
    }
}
