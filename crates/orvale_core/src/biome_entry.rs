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
