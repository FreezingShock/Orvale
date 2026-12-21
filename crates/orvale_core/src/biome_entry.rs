//! The biome entry card: the popup that names the biome the player has just walked into. This module holds the
//! rules (when a biome counts as entered, and how often a card may show) and the card's timeline (how long it
//! lives and how far each part of it has come). It has no graphics. The drawing is in `terrane_app`
//! (`hud/biome_card.rs`), and the names and colours are in `biome_names`.
use terrane_core::terrain::Biome;

/// Seconds the player must stay in a new biome before it counts as entered. Walking along a border and back
/// inside this time shows nothing.
pub const DWELL: f32 = 2.0;
/// Seconds before the same biome can announce itself again. DWELL already stops a brief border crossing, so this only
/// stops a player pacing back and forth inside one biome's edge from getting a card every few seconds.
pub const COOLDOWN: f32 = 15.0;

/// Seconds the name takes to reveal.
pub const REVEAL: f32 = 0.55;
/// Seconds the flanking lines take to reach full length, starting after a short beat.
pub const LINES_AT: f32 = 0.15;
pub const LINES_FOR: f32 = 0.7;
/// Seconds the plate takes to fade in.
pub const FADE_IN: f32 = 0.25;
/// Seconds the card stays fully shown before it leaves. Long enough to read the name at a walk.
pub const HOLD: f32 = 3.4;
/// Seconds the card takes to fade out.
pub const FADE_OUT: f32 = 0.6;
/// The whole life of one card.
pub const LIFE: f32 = FADE_IN + HOLD + FADE_OUT;

/// The biome entry rules. Feed it the biome under the player at a steady sample rate. It returns a biome when a
/// card should show.
#[derive(Clone, Debug, Default)]
pub struct BiomeEntry {
    /// The biome the player is in, once it has counted.
    current: Option<Biome>,
    /// A biome the player has just stepped into, and the time it was first seen.
    candidate: Option<(Biome, f32)>,
    /// When each biome last showed a card.
    shown: Vec<(Biome, f32)>,
}

impl BiomeEntry {
    /// One sample: the biome under the player at `now` (seconds on the app's clock). Returns the biome to announce.
    ///
    /// The first sample only sets the starting biome, so a new world does not announce the place it starts in.
    /// A biome that is still inside its cooldown is counted as entered without a card.
    pub fn observe(&mut self, biome: Biome, now: f32) -> Option<Biome> {
        let Some(current) = self.current else {
            self.current = Some(biome);
            return None;
        };
        if biome == current {
            self.candidate = None;
            return None;
        }
        let since = match self.candidate {
            Some((b, t)) if b == biome => t,
            _ => {
                self.candidate = Some((biome, now));
                now
            }
        };
        if now - since < DWELL {
            return None;
        }
        self.current = Some(biome);
        self.candidate = None;
        if self
            .shown
            .iter()
            .any(|&(b, t)| b == biome && now - t < COOLDOWN)
        {
            return None;
        }
        match self.shown.iter_mut().find(|(b, _)| *b == biome) {
            Some(entry) => entry.1 = now,
            None => self.shown.push((biome, now)),
        }
        Some(biome)
    }
}

/// A card on screen: its biome and when it started, on the app's clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub biome: Biome,
    pub shown_at: f32,
}

/// Seconds a card takes to get out of the way when something else needs the top middle.
pub const YIELD: f32 = 0.2;
/// A card cut off before it was this old has not been read, so it shows again once the top middle is free.
pub const SEEN: f32 = FADE_IN + 1.2;

/// The biome card's turn at the top middle of the screen. Level-up cards and popups go first: the biome card waits
/// for them, gets out of their way if one arrives, and is dropped if the player has moved on to another biome.
#[derive(Clone, Debug, Default)]
pub struct Turn {
    entry: BiomeEntry,
    /// The biome of the latest sample.
    here: Option<Biome>,
    waiting: Option<Biome>,
    card: Option<Card>,
    /// When the card showing was told to leave early.
    cut: Option<f32>,
}

impl Turn {
    /// One biome sample (see `BiomeEntry::observe`).
    pub fn sampled(&mut self, biome: Biome, now: f32) {
        self.here = Some(biome);
        if let Some(b) = self.entry.observe(biome, now) {
            self.waiting = Some(b);
        }
    }

    /// Once a frame. `busy` is true while anything else holds the top middle.
    pub fn step(&mut self, now: f32, busy: bool) {
        if self.waiting.is_some() && self.waiting != self.entry.current {
            self.waiting = None;
        }
        if let Some(c) = self.card {
            let gone = self.cut.is_some_and(|at| now - at >= YIELD);
            if gone || timeline(now - c.shown_at).is_none() {
                self.card = None;
                self.cut = None;
            } else if busy && self.cut.is_none() {
                self.cut = Some(now);
                if now - c.shown_at < SEEN && self.waiting.is_none() {
                    self.waiting = Some(c.biome);
                }
            }
        }
        if busy || self.waiting.is_none() || self.waiting != self.here {
            return;
        }
        // The card already up (a different biome) is replaced at once, as before.
        if let Some(biome) = self.waiting.take() {
            self.card = Some(Card {
                biome,
                shown_at: now,
            });
            self.cut = None;
        }
    }

    /// The card to draw at `now` and how far it has come.
    pub fn live(&self, now: f32) -> Option<(Card, Timeline)> {
        let c = self.card?;
        let mut t = timeline(now - c.shown_at)?;
        if let Some(at) = self.cut {
            t.alpha *= 1.0 - ((now - at) / YIELD).clamp(0.0, 1.0);
        }
        Some((c, t))
    }

    /// Puts `biome` in line, as if the player had just walked into it (capture presets).
    pub fn queue(&mut self, biome: Biome) {
        self.card = None;
        self.entry.current = Some(biome);
        self.here = Some(biome);
        self.waiting = Some(biome);
    }

    /// Puts a card up by hand (capture presets).
    pub fn set(&mut self, card: Card) {
        self.card = Some(card);
        self.cut = None;
    }
}

/// How far each part of a card has come at one moment. Every value is 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timeline {
    /// The plate's opacity: fades in, holds, fades out.
    pub alpha: f32,
    /// How much of the name is revealed, growing from the centre outward.
    pub reveal: f32,
    /// How far the flanking lines have reached out from the name.
    pub lines: f32,
}

/// The timeline of a card `age` seconds old. None once the card is over (or before it starts).
pub fn timeline(age: f32) -> Option<Timeline> {
    if !(0.0..LIFE).contains(&age) {
        return None;
    }
    let fade_in = (age / FADE_IN).clamp(0.0, 1.0);
    let fade_out = ((LIFE - age) / FADE_OUT).clamp(0.0, 1.0);
    Some(Timeline {
        alpha: smooth(fade_in) * smooth(fade_out),
        reveal: ease_out((age / REVEAL).clamp(0.0, 1.0)),
        lines: ease_out(((age - LINES_AT) / LINES_FOR).clamp(0.0, 1.0)),
    })
}

/// Smoothstep: eased at both ends.
fn smooth(t: f32) -> f32 {
    terrane_core::noise::smoothstep(0.0, 1.0, t)
}

/// Ease out: fast start, soft stop.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feed a steady stream of samples (every 0.5 s, as the sky samples) and collect what it announces.
    fn run(entry: &mut BiomeEntry, samples: &[(Biome, f32)]) -> Vec<(Biome, f32)> {
        samples
            .iter()
            .filter_map(|&(b, t)| entry.observe(b, t).map(|b| (b, t)))
            .collect()
    }

    fn walk(biome: Biome, from: f32, to: f32) -> Vec<(Biome, f32)> {
        let mut out = Vec::new();
        let mut t = from;
        while t <= to + 1e-4 {
            out.push((biome, t));
            t += 0.5;
        }
        out
    }

    #[test]
    fn the_starting_biome_is_not_announced() {
        let mut e = BiomeEntry::default();
        assert!(run(&mut e, &walk(Biome::Meadow, 0.0, 10.0)).is_empty());
    }

    #[test]
    fn a_new_biome_announces_after_the_dwell() {
        let mut e = BiomeEntry::default();
        let mut s = walk(Biome::Meadow, 0.0, 5.0);
        s.extend(walk(Biome::Forest, 5.5, 9.0));
        let got = run(&mut e, &s);
        assert_eq!(got, vec![(Biome::Forest, 5.5 + DWELL)]);
    }

    #[test]
    fn a_border_crossed_and_recrossed_quickly_shows_nothing() {
        let mut e = BiomeEntry::default();
        let mut s = walk(Biome::Meadow, 0.0, 5.0);
        // Forest for one sample only, then back to Meadow.
        s.push((Biome::Forest, 5.5));
        s.extend(walk(Biome::Meadow, 6.0, 12.0));
        assert!(run(&mut e, &s).is_empty());
    }

    #[test]
    fn a_biome_cannot_announce_again_within_its_cooldown() {
        let mut e = BiomeEntry::default();
        let mut s = walk(Biome::Meadow, 0.0, 5.0);
        s.extend(walk(Biome::Forest, 5.5, 8.0)); // announces at 7.5
        s.extend(walk(Biome::Meadow, 8.5, 12.0)); // Meadow was never shown, so its dwell at 10.5 announces
        s.extend(walk(Biome::Forest, 12.5, 20.0)); // Forest again at 14.5: inside 15 s of 7.5, so no card
        let got = run(&mut e, &s);
        assert_eq!(
            got.iter().map(|g| g.0).collect::<Vec<_>>(),
            vec![Biome::Forest, Biome::Meadow],
            "{got:?}"
        );
    }

    #[test]
    fn a_biome_announces_again_after_its_cooldown() {
        let mut e = BiomeEntry::default();
        let mut s = walk(Biome::Meadow, 0.0, 5.0);
        s.extend(walk(Biome::Forest, 5.5, 8.0)); // Forest at 7.5
        s.extend(walk(Biome::Meadow, 8.5, 100.0)); // Meadow at 10.5
        s.extend(walk(Biome::Forest, 100.5, 105.0)); // dwell passes at 102.5, 95 s after the first card
        let got = run(&mut e, &s);
        assert_eq!(
            got.iter().map(|g| g.0).collect::<Vec<_>>(),
            vec![Biome::Forest, Biome::Meadow, Biome::Forest]
        );
    }

    #[test]
    fn two_new_biomes_in_quick_succession_both_show() {
        let mut e = BiomeEntry::default();
        let mut s = walk(Biome::Meadow, 0.0, 5.0);
        s.extend(walk(Biome::Forest, 5.5, 7.5)); // announces at 7.5
        s.extend(walk(Biome::Desert, 8.0, 12.0)); // announces at 10.0: the second card replaces the first
        let got = run(&mut e, &s);
        assert_eq!(
            got.iter().map(|g| g.0).collect::<Vec<_>>(),
            vec![Biome::Forest, Biome::Desert],
            "{got:?}"
        );
    }

    #[test]
    fn a_border_pacing_inside_the_cooldown_shows_one_card() {
        let mut e = BiomeEntry::default();
        let mut s = walk(Biome::Meadow, 0.0, 5.0);
        // Forest held for 2.5 s, then back, then Forest again 6 s later: only the first counts within 15 s.
        s.extend(walk(Biome::Forest, 5.5, 8.0)); // announces at 7.5
        s.extend(walk(Biome::Meadow, 8.5, 12.0));
        s.extend(walk(Biome::Forest, 13.0, 16.0)); // dwell passes at 15.0, 7.5 s after the first card
        let got = run(&mut e, &s);
        let forests = got.iter().filter(|g| g.0 == Biome::Forest).count();
        assert_eq!(forests, 1, "{got:?}");
    }

    /// Samples `biome` until it counts, stepping with the top middle `busy`.
    fn enter(t: &mut Turn, biome: Biome, from: f32, busy: bool) {
        for s in walk(biome, from, from + DWELL) {
            t.sampled(s.0, s.1);
            t.step(s.1, busy);
        }
    }

    fn started() -> Turn {
        let mut t = Turn::default();
        t.sampled(Biome::Meadow, 0.0);
        t
    }

    #[test]
    fn a_card_waits_for_the_top_middle_and_then_shows() {
        let mut t = started();
        enter(&mut t, Biome::Forest, 1.0, true);
        assert!(t.live(3.0).is_none());
        t.step(9.0, false);
        assert_eq!(t.live(9.0).map(|c| c.0.biome), Some(Biome::Forest));
    }

    #[test]
    fn a_waiting_card_is_dropped_once_the_player_has_moved_on() {
        let mut t = started();
        enter(&mut t, Biome::Forest, 1.0, true);
        enter(&mut t, Biome::Meadow, 4.0, true);
        enter(&mut t, Biome::Forest, 7.0, true); // inside the cooldown: no new card
        t.step(10.0, false);
        assert!(t.live(10.0).is_none());
    }

    #[test]
    fn a_card_yields_and_comes_back_only_if_it_was_not_read() {
        let mut t = started();
        enter(&mut t, Biome::Forest, 1.0, false); // shows at 3.0
        t.step(3.5, true);
        assert!(t.live(3.5 + YIELD * 0.5).is_some_and(|c| c.1.alpha < 1.0));
        t.step(3.5 + YIELD, true);
        assert!(t.live(3.5 + YIELD).is_none());
        t.step(6.0, false);
        assert!(t.live(6.0).is_some());
        t.step(6.1 + SEEN, true);
        t.step(20.0, false);
        assert!(t.live(20.0).is_none());
    }

    #[test]
    fn the_card_timeline_runs_from_nothing_to_nothing() {
        assert!(timeline(-0.1).is_none());
        assert!(timeline(LIFE).is_none());
        let start = timeline(0.0).unwrap();
        assert_eq!(start.alpha, 0.0);
        assert_eq!(start.reveal, 0.0);
        let mid = timeline(FADE_IN + HOLD * 0.5).unwrap();
        assert!((mid.alpha - 1.0).abs() < 1e-6);
        assert!((mid.reveal - 1.0).abs() < 1e-6);
        assert!((mid.lines - 1.0).abs() < 1e-6);
        let end = timeline(LIFE - 1e-3).unwrap();
        assert!(end.alpha < 0.01);
    }

    #[test]
    fn the_lines_grow_after_the_name_starts_to_show() {
        let early = timeline(0.05).unwrap();
        assert_eq!(early.lines, 0.0);
        let later = timeline(0.5).unwrap();
        assert!(later.lines > 0.0 && later.lines < 1.0);
    }
}
