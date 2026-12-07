//! Game modes: what the player may do. Survival is the normal game; Creative builds freely and flies; Adventure
//! explores a world it cannot change; Spectator flies through blocks as a free camera, with no body, hand or hotbar
//! and nothing to interact with. Other parts read `GameMode` to gate their own actions (block breaking reads
//! `can_break` and `instant_break`), and `ModeLog` carries a "game mode changed" event for the chat to show.

/// The four modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum GameMode {
    #[default]
    Survival,
    Creative,
    Adventure,
    Spectator,
}

impl GameMode {
    /// In the order the quick switcher shows them.
    pub const ALL: [GameMode; 4] = [
        GameMode::Survival,
        GameMode::Creative,
        GameMode::Adventure,
        GameMode::Spectator,
    ];

    pub fn name(self) -> &'static str {
        match self {
            GameMode::Survival => "Survival",
            GameMode::Creative => "Creative",
            GameMode::Adventure => "Adventure",
            GameMode::Spectator => "Spectator",
        }
    }

    /// A one-line note for the switcher.
    pub fn blurb(self) -> &'static str {
        match self {
            GameMode::Survival => "Stay alive.",
            GameMode::Creative => "Create.",
            GameMode::Adventure => "No touching.",
            GameMode::Spectator => "Fly through walls.",
        }
    }

    /// The command word, for a `/gamemode` command later.
    pub fn key(self) -> &'static str {
        match self {
            GameMode::Survival => "survival",
            GameMode::Creative => "creative",
            GameMode::Adventure => "adventure",
            GameMode::Spectator => "spectator",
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
    /// Creative: builds freely and opens the creative window (E) in place of the Pack's gear face.
    pub fn is_creative(self) -> bool {
        self == GameMode::Creative
    }

    pub fn can_break(self) -> bool {
        !matches!(self, GameMode::Adventure | GameMode::Spectator)
    }

    /// Does a block break on the first hit, with no mining time?
    pub fn instant_break(self) -> bool {
        self == GameMode::Creative
    }

    /// May blocks be placed?
    pub fn can_place(self) -> bool {
        !matches!(self, GameMode::Adventure | GameMode::Spectator)
    }

    /// Does placing a block use up one unit of its stack? Survival does; Creative builds freely.
    pub fn stocks_blocks(self) -> bool {
        self != GameMode::Creative
    }

    /// May the player fly (F)? Spectator always flies, see `flight_locked`.
    pub fn can_fly(self) -> bool {
        matches!(self, GameMode::Creative | GameMode::Spectator)
    }

    /// Is flight fixed on, so F and a double tap of jump do nothing? Only Spectator: its body never walks.
    pub fn flight_locked(self) -> bool {
        self == GameMode::Spectator
    }

    /// Does the body fly through blocks (no collision)? Only Spectator.
    pub fn no_clip(self) -> bool {
        self == GameMode::Spectator
    }

    /// May the player use the world (pick up drops, open the Pack, drop items)? Not in Spectator.
    pub fn can_interact(self) -> bool {
        self != GameMode::Spectator
    }

    /// Is the player's own body drawn, with its hand and hotbar? Not in Spectator, which is only a camera.
    pub fn shows_body(self) -> bool {
        self != GameMode::Spectator
    }

    /// Does sprinting cost stamina?
    pub fn uses_stamina(self) -> bool {
        !matches!(self, GameMode::Creative | GameMode::Spectator)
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
    fn spectator_flies_through_blocks_and_touches_nothing() {
        let s = GameMode::Spectator;
        assert!(s.can_fly() && s.flight_locked() && s.no_clip());
        assert!(!s.can_break() && !s.can_place() && !s.instant_break());
        assert!(!s.can_interact() && !s.shows_body() && !s.uses_stamina());
        // The other modes keep their bodies, walk on the ground and stay solid.
        for m in [GameMode::Survival, GameMode::Creative, GameMode::Adventure] {
            assert!(m.shows_body() && m.can_interact() && !m.no_clip() && !m.flight_locked());
        }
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
        assert_eq!(GameMode::Adventure.next(), GameMode::Spectator);
        assert_eq!(GameMode::Spectator.next(), GameMode::Survival);
    }
}
