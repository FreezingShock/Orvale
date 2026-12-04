//! Game modes: what the player may do. Survival is the normal game; Creative builds freely and flies; Adventure
//! explores a world it cannot change. Other parts read `GameMode` to gate their own actions (block breaking reads
//! `can_break` and `instant_break`), and `ModeLog` carries a "game mode changed" event for the chat to show.

/// The three modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum GameMode {
    #[default]
    Survival,
    Creative,
    Adventure,
}

impl GameMode {
    /// In the order the quick switcher shows them.
    pub const ALL: [GameMode; 3] = [GameMode::Survival, GameMode::Creative, GameMode::Adventure];

    pub fn name(self) -> &'static str {
        match self {
            GameMode::Survival => "Survival",
            GameMode::Creative => "Creative",
            GameMode::Adventure => "Adventure",
        }
    }

    /// A one-line note for the switcher.
    pub fn blurb(self) -> &'static str {
        match self {
            GameMode::Survival => "Stay alive.",
            GameMode::Creative => "Create.",
            GameMode::Adventure => "No touching.",
        }
    }

    /// The command word, for a `/gamemode` command later.
    pub fn key(self) -> &'static str {
        match self {
            GameMode::Survival => "survival",
            GameMode::Creative => "creative",
            GameMode::Adventure => "adventure",
        }
    }

    pub fn from_key(key: &str) -> Option<GameMode> {
        GameMode::ALL
            .into_iter()
            .find(|m| m.key().eq_ignore_ascii_case(key) || m.name().eq_ignore_ascii_case(key))
    }

    /// The next mode in switcher order, wrapping.
    pub fn next(self) -> GameMode {
        let i = GameMode::ALL.iter().position(|&m| m == self).unwrap_or(0);
        GameMode::ALL[(i + 1) % GameMode::ALL.len()]
    }

    /// May blocks be broken at all?
    pub fn can_break(self) -> bool {
        self != GameMode::Adventure
    }

    /// Does a block break on the first hit, with no mining time?
    pub fn instant_break(self) -> bool {
        self == GameMode::Creative
    }

    /// May blocks be placed?
    pub fn can_place(self) -> bool {
        self != GameMode::Adventure
    }

    /// May the player fly (F)?
    pub fn can_fly(self) -> bool {
        self == GameMode::Creative
    }

    /// Does sprinting cost stamina?
    pub fn uses_stamina(self) -> bool {
        self != GameMode::Creative
    }
}

/// One change of mode, for the chat's system messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModeChanged {
    pub from: GameMode,
    pub to: GameMode,
}

impl ModeChanged {
    /// The system line the chat shows.
    pub fn message(&self) -> String {
        format!("Game mode set to {}", self.to.name())
    }
}

/// The current mode and the changes not yet read.
#[derive(Clone, Debug, Default)]
pub struct ModeLog {
    mode: GameMode,
    pending: Vec<ModeChanged>,
}

impl ModeLog {
    pub fn new(mode: GameMode) -> Self {
        ModeLog {
            mode,
            pending: Vec::new(),
        }
    }

    pub fn mode(&self) -> GameMode {
        self.mode
    }

    /// Change mode. Records an event only when it really changes. Returns whether it did.
    pub fn set(&mut self, to: GameMode) -> bool {
        if to == self.mode {
            return false;
        }
        self.pending.push(ModeChanged {
            from: self.mode,
            to,
        });
        self.mode = to;
        true
    }

    /// Set the mode with no event, for a capture pose that starts from a known mode.
    pub fn reset(&mut self, to: GameMode) {
        self.mode = to;
    }

    /// Take the changes since the last call, oldest first.
    pub fn drain(&mut self) -> Vec<ModeChanged> {
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_per_mode() {
        assert!(GameMode::Creative.can_fly() && GameMode::Creative.instant_break());
        assert!(!GameMode::Survival.can_fly() && GameMode::Survival.can_break());
        assert!(!GameMode::Adventure.can_break() && !GameMode::Adventure.can_place());
    }

    #[test]
    fn reset_changes_mode_without_an_event() {
        let mut log = ModeLog::new(GameMode::Survival);
        log.reset(GameMode::Adventure);
        assert_eq!(log.mode(), GameMode::Adventure);
        assert!(log.drain().is_empty());
    }

    #[test]
    fn changes_are_logged_once() {
        let mut log = ModeLog::default();
        assert!(!log.set(GameMode::Survival));
        assert!(log.set(GameMode::Creative));
        let ev = log.drain();
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].message(), "Game mode set to Creative");
        assert!(log.drain().is_empty());
    }

    #[test]
    fn keys_round_trip_and_cycle() {
        for m in GameMode::ALL {
            assert_eq!(GameMode::from_key(m.key()), Some(m));
        }
        assert_eq!(GameMode::Adventure.next(), GameMode::Survival);
    }
}
