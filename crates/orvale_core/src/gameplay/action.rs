//! The six core actions, and the timing judge that grades each press of one.

/// One of the six actions the player presses for. Each trains a stat family (`Family::trained_by`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Chop,
    Mine,
    Forage,
    Fish,
    Fight,
    Craft,
}

impl Action {
    pub const ALL: [Action; 6] = [
        Action::Chop,
        Action::Mine,
        Action::Forage,
        Action::Fish,
        Action::Fight,
        Action::Craft,
    ];

    /// Position in `ALL`, for per-action arrays.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The stable key a save file names this action by. Never change one that has shipped.
    pub const fn key(self) -> &'static str {
        match self {
            Action::Chop => "chop",
            Action::Mine => "mine",
            Action::Forage => "forage",
            Action::Fish => "fish",
            Action::Fight => "fight",
            Action::Craft => "craft",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Action::Chop => "Chop",
            Action::Mine => "Mine",
            Action::Forage => "Forage",
            Action::Fish => "Fish",
            Action::Fight => "Fight",
            Action::Craft => "Craft",
        }
    }
}

/// How one press landed on the timing ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judge {
    Perfect,
    Good,
    Miss,
}

/// Half-width of the inner band. A press this close to the band's centre is Perfect (pixels).
pub const PERFECT_PX: f32 = 3.0;
/// Half-width of the outer band. A press this close is Good; further out is a Miss.
pub const GOOD_PX: f32 = 9.0;

/// Grades a press by its distance in pixels from the centre of the ring's bright band.
pub fn judge_offset(offset_px: f32) -> Judge {
    let distance = offset_px.abs();
    if distance <= PERFECT_PX {
        Judge::Perfect
    } else if distance <= GOOD_PX {
        Judge::Good
    } else {
        Judge::Miss
    }
}

/// Most Perfect presses in a row that still add XP.
pub const MAX_STREAK: u32 = 10;
/// XP bonus for each Perfect in the streak, as a fraction (0.05 is 5%).
pub const STREAK_STEP: f32 = 0.05;

/// The run of Perfect presses. Good holds it; Miss resets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Streak {
    perfects: u32,
}

impl Streak {
    /// A run of `count` Perfects, capped at `MAX_STREAK`. Used when a save is read back.
    pub fn from_count(count: u32) -> Self {
        Streak {
            perfects: count.min(MAX_STREAK),
        }
    }

    pub fn record(&mut self, judge: Judge) {
        match judge {
            Judge::Perfect => self.perfects = (self.perfects + 1).min(MAX_STREAK),
            Judge::Good => {}
            Judge::Miss => self.perfects = 0,
        }
    }

    pub fn count(self) -> u32 {
        self.perfects
    }

    /// Extra XP as a fraction: 0.05 per Perfect in the run, up to 0.5 at `MAX_STREAK`.
    pub fn xp_bonus(self) -> f32 {
        self.perfects as f32 * STREAK_STEP
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_are_inclusive_and_symmetric() {
        assert_eq!(judge_offset(0.0), Judge::Perfect);
        assert_eq!(judge_offset(-3.0), Judge::Perfect);
        assert_eq!(judge_offset(3.1), Judge::Good);
        assert_eq!(judge_offset(-9.0), Judge::Good);
        assert_eq!(judge_offset(9.1), Judge::Miss);
    }

    #[test]
    fn good_holds_the_streak_and_miss_resets_it() {
        let mut s = Streak::default();
        s.record(Judge::Perfect);
        s.record(Judge::Perfect);
        s.record(Judge::Good);
        assert_eq!(s.count(), 2);
        s.record(Judge::Miss);
        assert_eq!(s.count(), 0);
    }

    #[test]
    fn streak_bonus_caps_at_half() {
        let mut s = Streak::default();
        for _ in 0..25 {
            s.record(Judge::Perfect);
        }
        assert_eq!(s.count(), MAX_STREAK);
        assert!((s.xp_bonus() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn action_indexes_follow_all() {
        for (i, action) in Action::ALL.iter().enumerate() {
            assert_eq!(action.index(), i);
        }
    }
}
