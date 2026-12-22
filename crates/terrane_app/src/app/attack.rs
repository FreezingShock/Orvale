//! The arm's keyed moves as the player plays them: which set is live, the combo chain, a held guard, and an air dive
//! waiting for the ground. Generic: the game picks the set for each press (what is held, how the body stands) and
//! this keeps it playing. `terrane_core::moves` does the timing; the pose offset (`beat`) goes to both the figure
//! (`Motion::beat`) and the first-person item (`hud::model::draw_held`).

use terrane_core::moves::{Beat, Chain, Events, Move, REST};

/// The playing set of moves and its chain.
pub(crate) struct Attack {
    chain: Chain,
    set: &'static [Move],
    /// The live set is a held stance (a guard) that ends when its button is let go.
    guarding: bool,
    /// Seconds the guard has been up, and seconds it had been down before this raise.
    guard_up: f32,
    guard_down: f32,
    /// Hostile blows and arrows that reached the player, the ones turned aside whole, and the last one's share of
    /// damage that got through. Scripted input reads them.
    pub(crate) blows: u32,
    pub(crate) parried: u32,
    pub(crate) last_share: f32,
}

/// Seconds of a move during which the figure's own carry pose (the item held up and forward) hands over to the
/// move's keys, and back at the end, so neither pops.
const HAND_OVER: f32 = 0.25;

fn same(a: &[Move], b: &[Move]) -> bool {
    std::ptr::eq(a.as_ptr(), b.as_ptr()) && a.len() == b.len()
}

impl Attack {
    pub(crate) fn new() -> Attack {
        Attack {
            chain: Chain::new(),
            set: &[],
            guarding: false,
            guard_up: 0.0,
            guard_down: 1.0,
            blows: 0,
            parried: 0,
            last_share: 0.0,
        }
    }

    /// A press of the attack button that plays from `set`. A press for the set that is playing chains (kept until the
    /// move may chain); a press for another set starts it once the current move is over, or at once when `cut` (an air
    /// slam cuts a slash short). `cap` is the input cap and `link` the combo link time, in seconds.
    pub(crate) fn press(
        &mut self,
        set: &'static [Move],
        cap: f32,
        link: f32,
        cut: bool,
    ) -> Option<usize> {
        if set.is_empty() {
            return None;
        }
        if !same(self.set, set) {
            if self.chain.playing && !cut {
                return None;
            }
            self.guarding = false;
            self.set = set;
            if self.chain.playing {
                self.chain.begin(set, 0);
                return Some(0);
            }
            self.chain.restart_combo();
        }
        self.chain.press(set, cap, link)
    }

    /// Raise a held stance (the guard) from `set`, cutting whatever plays.
    pub(crate) fn hold(&mut self, set: &'static [Move]) {
        if self.guarding && same(self.set, set) {
            return;
        }
        self.set = set;
        self.guarding = true;
        self.guard_up = 0.0;
        self.chain.begin(set, 0);
    }

    /// The held stance's button was let go: the guard lowers. Nothing else is touched.
    /// True while a guard is raised.
    pub(crate) fn guarding(&self) -> bool {
        self.guarding
    }

    pub(crate) fn release_guard(&mut self) {
        if self.guarding {
            self.guard_down = 0.0;
            self.guarding = false;
            self.chain.release();
        }
    }

    /// The body landed: a move waiting for the ground (a slam's dive) goes on into its impact.
    pub(crate) fn land(&mut self) {
        self.chain.release();
    }

    /// Stop at once (the selected item changed).
    pub(crate) fn cancel(&mut self) {
        self.guarding = false;
        self.chain.cancel();
    }

    /// Freeze the move for a moment: a stroke connected or a slam landed.
    pub(crate) fn hit_stop(&mut self, secs: f32) {
        self.chain.hit_stop(secs);
    }

    pub(crate) fn update(&mut self, dt: f32, cap: f32) -> Events {
        if self.guarding {
            self.guard_up += dt;
        } else {
            self.guard_down += dt;
        }
        self.chain.update(self.set, dt, cap)
    }

    /// Whether the guard went up within `window` seconds, after at least `rest` seconds down.
    pub(crate) fn fresh_guard(&self, window: f32, rest: f32) -> bool {
        self.guarding && self.guard_up <= window && self.guard_down >= rest
    }

    /// The pose offset to draw this frame.
    pub(crate) fn beat(&self) -> Beat {
        if self.set.is_empty() {
            return REST;
        }
        self.chain.beat(self.set)
    }

    /// True while a move plays.
    pub(crate) fn playing(&self) -> bool {
        self.chain.playing
    }

    /// True while the playing move waits at its hold (a guard up, a slam diving).
    pub(crate) fn holding(&self) -> bool {
        self.chain.playing && self.chain.holding()
    }

    /// True while the playing set is `set`.
    pub(crate) fn is(&self, set: &[Move]) -> bool {
        self.chain.playing && same(self.set, set)
    }

    /// The playing move and how far through it is (share 0 to 1); none at rest.
    pub(crate) fn share(&self) -> Option<(&'static Move, f32)> {
        let set = self.set;
        set.get(self.chain.step)
            .filter(|_| self.chain.playing)
            .map(|mv| (mv, self.chain.t))
    }

    /// True while the playing move is inside its hit window (the stroke itself).
    pub(crate) fn striking(&self) -> bool {
        self.share()
            .is_some_and(|(mv, t)| t >= mv.hit.0 && t <= mv.hit.1)
    }

    /// The beats of a slash trail behind the playing move (see `trail_beats`); none outside a stroke.
    pub(crate) fn trail(&self) -> Vec<(Beat, u8)> {
        match self.set.get(self.chain.step).filter(|_| self.chain.playing) {
            Some(mv) => trail_beats(mv, self.chain.t),
            None => Vec::new(),
        }
    }

    /// How far the move has taken over from the figure's carry pose: 0 at rest, 1 through the middle of a move.
    pub(crate) fn weight(&self) -> f32 {
        let Some(mv) = self.set.get(self.chain.step).filter(|_| self.chain.playing) else {
            return 0.0;
        };
        weight_at(mv, self.chain.t)
    }
}

/// How far move `mv` has taken over from the carry pose at share `t` (see `Attack::weight`).
pub(crate) fn weight_at(mv: &Move, t: f32) -> f32 {
    let share = (HAND_OVER / mv.seconds.max(1e-3)).min(0.45);
    let k = (t / share).min((1.0 - t) / share).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::moves::{Ease, Key};

    const KEYS: [Key; 3] = [
        Key {
            at: 0.0,
            ease: Ease::Linear,
            beat: REST,
        },
        Key {
            at: 0.5,
            ease: Ease::In,
            beat: Beat { lean: 1.0, ..REST },
        },
        Key {
            at: 1.0,
            ease: Ease::Smooth,
            beat: REST,
        },
    ];
    static A: [Move; 2] = [
        Move {
            seconds: 0.4,
            keys: &KEYS,
            hit: (0.4, 0.6),
            chain_from: 0.6,
            hold_at: None,
        },
        Move {
            seconds: 0.4,
            keys: &KEYS,
            hit: (0.4, 0.6),
            chain_from: 0.6,
            hold_at: None,
        },
    ];
    static B: [Move; 1] = [Move {
        seconds: 0.4,
        keys: &KEYS,
        hit: (0.4, 0.6),
        chain_from: 2.0,
        hold_at: Some(0.5),
    }];

    #[test]
    fn another_set_waits_unless_it_cuts() {
        let mut a = Attack::new();
        assert_eq!(a.press(&A, 0.25, 0.45, false), Some(0));
        a.update(0.05, 0.25);
        assert_eq!(a.press(&B, 0.25, 0.45, false), None);
        assert!(a.is(&A));
        assert_eq!(a.press(&B, 0.25, 0.45, true), Some(0));
        assert!(a.is(&B));
        for _ in 0..40 {
            a.update(0.02, 0.25);
        }
        assert!(a.holding(), "the dive waits for the ground");
        a.release_guard();
        assert!(a.holding(), "a guard release does not end a dive");
        a.land();
        for _ in 0..40 {
            a.update(0.02, 0.25);
        }
        assert!(!a.playing());
    }

    #[test]
    fn weight_hands_over_without_a_pop() {
        let mut a = Attack::new();
        assert_eq!(a.weight(), 0.0);
        a.press(&A, 0.25, 0.45, false);
        assert!(a.weight() < 0.01);
        a.update(0.2, 0.25);
        assert!(a.weight() > 0.9);
        for _ in 0..20 {
            a.update(0.02, 0.25);
        }
        assert_eq!(a.weight(), 0.0);
    }
}

/// Seconds between the ghosts of a slash trail, and how many there are.
const TRAIL_STEP: f32 = 0.03;
const TRAIL_GHOSTS: usize = 3;

/// A slash trail for move `mv` at share `t`: the beats the move had a moment ago, each with its opacity, newest first.
/// Only through the hit window and a little after, so the trail shows on the stroke and not on the wind-up.
pub(crate) fn trail_beats(mv: &Move, t: f32) -> Vec<(Beat, u8)> {
    if t < mv.hit.0 || t > mv.hit.1 + 0.08 {
        return Vec::new();
    }
    let fade = 1.0 - ((t - mv.hit.1) / 0.08).clamp(0.0, 1.0);
    (1..=TRAIL_GHOSTS)
        .map(|i| {
            let back = (t - TRAIL_STEP * i as f32 / mv.seconds.max(1e-3)).max(mv.hit.0 - 0.05);
            let a = 80.0 * (1.0 - (i - 1) as f32 / TRAIL_GHOSTS as f32) * fade;
            (mv.sample(back), a as u8)
        })
        .filter(|&(_, a)| a > 4)
        .collect()
}
