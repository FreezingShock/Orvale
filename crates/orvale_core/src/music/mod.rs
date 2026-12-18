//! Music: an original, calm score made in code. No audio files ship.
//!
//! The pacing follows the way the classic sandbox soundtracks work: a track arrives slowly out of silence, plays a
//! few unhurried minutes of soft felt piano over warm pads in a large room, rings out, and then the world is left to
//! its own sounds for a while before the next one. Which track comes depends on where and when the player is: the
//! title screen has its own, night has its own, each biome family has one, creative has its own, dawn has one. A
//! biome or a mode change never cuts a track off; it only decides the next one. Leaving the title screen, dying or
//! a capture run fades the music out.
//!
//! - `theory`: note names, chord symbols and the melody text.
//! - `score`: how a track is written, and the arranger that performs it into notes.
//! - `tracks`: the compositions.
//! - `engine`: the instruments and the performer.
//! - `room`: the reverb and the tape.
//! - `Director`: picks the next track from the moment. `Music`: plays it all into a stereo stream.
//! - `stream`: the output thread and the mixer hook (only with the `playback` feature).
//!
//! This module holds no audio device and changes nothing in the game. `Music::render` can be run anywhere, which is
//! how the tests and `examples/music_render.rs` hear it.

pub mod engine;
pub mod room;
pub mod score;
pub mod stream;
pub mod theory;
pub mod tracks;

use engine::{Performer, BLOCK};
use room::{Reverb, Tape};
use score::{Track, When};
use terrane_core::terrain::Biome;

/// Samples per second, as every other sound.
pub const RATE: u32 = crate::sound::RATE;

/// Seconds of quiet before the first world track, so the music arrives after the player has settled in.
pub const FIRST_GAP: (f32, f32) = (12.0, 30.0);
/// Seconds of quiet between tracks in the world: long enough to hear the place, short enough that music is the
/// usual state (Nate, 5 Dec: music plays almost constantly).
pub const GAP: (f32, f32) = (25.0, 70.0);
/// Seconds of quiet after stepping into another dimension before its music begins: the arrival is its own moment.
pub const REALM_GAP: (f32, f32) = (4.0, 9.0);
/// Seconds of quiet between title tracks, and before the first.
pub const TITLE_GAP: (f32, f32) = (6.0, 14.0);
pub const TITLE_FIRST: f32 = 1.5;
/// Seconds of the fade when the music is asked to stop (title to world, death).
pub const FADE_OUT: f32 = 4.0;
/// Seconds of the extra fade-in laid over each track's own soft opening.
pub const FADE_IN: f32 = 6.0;
/// The music bus level: under the ambience and the world, never on top of them.
pub const LEVEL: f32 = 0.8;
/// Reverb in the mix.
pub const WET: f32 = 0.42;
/// Tracks remembered so the same few do not come round again.
pub const MEMORY: usize = 3;

/// Frames of quiet after which the room's tail is surely gone.
const IDLE: usize = ((room::DECAY + 1.0) * RATE as f32) as usize;

/// A tiny seeded generator (SplitMix64).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 0 to 1.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// -1 to 1.
    pub fn bipolar(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    fn range(&mut self, (lo, hi): (f32, f32)) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

/// Where the player is, as the music hears it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Place {
    /// No music: a capture run, the death screen, or music turned off.
    #[default]
    Off,
    Title,
    World,
}

/// The moment the director chooses for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub place: Place,
    /// Creative or spectator.
    pub creative: bool,
    pub biome: Biome,
    /// 0 to 24.
    pub hour: f32,
    /// 0 spring, 1 summer, 2 autumn, 3 winter.
    pub season: u32,
    pub raining: bool,
    /// The dimension the player is in: 0 the main world, else `thinway::dimension`'s id (`GARDEN`).
    pub realm: u32,
}

/// Ondra's Garden's dimension id (`thinway::dimension`).
pub const GARDEN: u32 = 1;

impl Default for Moment {
    fn default() -> Self {
        Moment {
            place: Place::Off,
            creative: false,
            biome: Biome::Meadow,
            hour: 10.0,
            season: 1,
            raining: false,
            realm: 0,
        }
    }
}

/// The part of the day an hour falls in, as the tracks know it.
fn time_of(hour: f32) -> When {
    let h = hour.rem_euclid(24.0);
    if (5.0..8.0).contains(&h) {
        When::Dawn
    } else if (8.0..19.5).contains(&h) {
        When::Day
    } else {
        When::Night
    }
}

/// How well a track fits the moment: 0 means not at all. Pure, so the tests can ask.
pub fn fit(t: &Track, m: &Moment) -> f32 {
    let f = &t.fits;
    match m.place {
        Place::Off => return 0.0,
        Place::Title if !f.title => return 0.0,
        Place::World if !f.world => return 0.0,
        _ => {}
    }
    if m.place == Place::Title {
        return 1.0;
    }
    let realm_hit = if f.realms.is_empty() {
        m.realm == 0
    } else {
        f.realms.contains(&m.realm)
    };
    if !realm_hit {
        return 0.0;
    }
    if f.creative && !m.creative {
        return 0.0;
    }
    let now = time_of(m.hour);
    let time_ok = match f.when {
        When::Any => true,
        When::Day => now != When::Night,
        When::Night => now == When::Night,
        When::Dawn => now == When::Dawn,
    };
    if !time_ok {
        return 0.0;
    }
    let mut w = 1.0;
    let biome_hit = f.biomes.contains(&m.biome);
    let season_hit = f.seasons.contains(&m.season);
    let rain_hit = f.rain && m.raining;
    if m.realm == 0 && !f.biomes.is_empty() && !biome_hit && !season_hit && !rain_hit {
        return 0.0;
    }
    if biome_hit {
        w += 3.0;
    }
    if season_hit || rain_hit {
        w += 1.5;
    }
    if f.when != When::Any {
        // A track written for this hour belongs here more than one written for any.
        w += 1.5;
    }
    if f.creative {
        w += 3.0;
    }
    w
}

/// Picks tracks: fitting the moment, never one of the last few.
pub struct Director {
    rng: Rng,
    recent: Vec<usize>,
}

impl Director {
    pub fn new(seed: u64) -> Self {
        Director {
            rng: Rng::new(seed ^ 0x0A1E),
            recent: Vec::new(),
        }
    }

    /// The index in `tracks::ALL` of the next track for `m`, or None in `Place::Off`.
    pub fn pick(&mut self, m: &Moment) -> Option<usize> {
        if m.place == Place::Off {
            return None;
        }
        let all = tracks::ALL;
        let weights = |skip: &[usize]| -> Vec<f32> {
            all.iter()
                .enumerate()
                .map(|(i, t)| if skip.contains(&i) { 0.0 } else { fit(t, m) })
                .collect()
        };
        let mut w = weights(&self.recent);
        if w.iter().all(|&x| x == 0.0) {
            // Everything fitting was heard lately: allow all but the last one.
            let last: Vec<usize> = self.recent.last().copied().into_iter().collect();
            w = weights(&last);
        }
        if w.iter().all(|&x| x == 0.0) {
            w = weights(&[]);
        }
        let total: f32 = w.iter().sum();
        if total <= 0.0 {
            return None;
        }
        let mut x = self.rng.unit() * total;
        let mut pick = 0;
        for (i, &wi) in w.iter().enumerate() {
            if wi > 0.0 {
                pick = i;
                if x < wi {
                    break;
                }
                x -= wi;
            }
        }
        self.recent.push(pick);
        if self.recent.len() > MEMORY {
            self.recent.remove(0);
        }
        Some(pick)
    }
}

enum Phase {
    /// Quiet, counting down to the next track.
    Waiting(f32),
    Playing,
    /// Fading out, then quiet.
    Stopping,
}

/// The whole score as one stereo stream: the director, the track playing, the room and the tape.
pub struct Music {
    director: Director,
    rng: Rng,
    playing: Option<(usize, Performer)>,
    phase: Phase,
    moment: Moment,
    place: Place,
    fade: f32,
    /// The wait to start once a fade-out ends.
    pending_wait: f32,
    /// Frames since anything last played.
    idle: usize,
    reverb: Reverb,
    tape: Tape,
    l: [f32; BLOCK],
    r: [f32; BLOCK],
    send: [f32; BLOCK],
}

impl Music {
    pub fn new(seed: u64) -> Self {
        Music {
            director: Director::new(seed),
            rng: Rng::new(seed ^ 0x6A9),
            playing: None,
            phase: Phase::Waiting(f32::INFINITY),
            moment: Moment::default(),
            place: Place::Off,
            fade: 0.0,
            pending_wait: f32::INFINITY,
            idle: IDLE + 1,
            reverb: Reverb::new(),
            tape: Tape::new(),
            l: [0.0; BLOCK],
            r: [0.0; BLOCK],
            send: [0.0; BLOCK],
        }
    }

    /// The moment to choose for. A change of place (title, world, off) or of dimension fades the track out and
    /// restarts the wait; stepping through a portal gets the new dimension's music after a short quiet.
    pub fn set(&mut self, m: Moment) {
        let realm_changed = m.realm != self.moment.realm && m.place == Place::World;
        self.moment = m;
        if m.place != self.place || realm_changed {
            self.place = m.place;
            let wait = match m.place {
                Place::Off => f32::INFINITY,
                Place::Title => TITLE_FIRST,
                Place::World if realm_changed => self.rng.range(REALM_GAP),
                Place::World => self.rng.range(FIRST_GAP),
            };
            if self.playing.is_some() {
                self.phase = Phase::Stopping;
                // The wait starts once the fade has finished.
                self.pending_wait = wait;
            } else {
                self.phase = Phase::Waiting(wait);
            }
        }
    }

    /// Starts `index` now, whatever the moment: used by the preview example.
    pub fn start(&mut self, index: usize) {
        self.start_only(index, |_| true);
    }

    /// Starts `index` with only the notes `keep` passes: the preview example uses it to hear one instrument alone.
    pub fn start_only(&mut self, index: usize, keep: impl Fn(&score::Note) -> bool) {
        let (mut notes, secs) = score::arrange(&tracks::ALL[index]);
        notes.retain(|n| keep(n));
        self.playing = Some((index, Performer::new(notes, secs)));
        self.fade = 0.0;
        self.phase = Phase::Playing;
    }

    /// The title of the track playing, if any.
    pub fn now_playing(&self) -> Option<&'static str> {
        self.playing.as_ref().map(|(i, _)| tracks::ALL[*i].title)
    }

    /// Whether nothing is sounding or about to.
    pub fn silent(&self) -> bool {
        self.playing.is_none()
    }

    fn step(&mut self, dt: f32) {
        match self.phase {
            Phase::Waiting(ref mut left) => {
                *left -= dt;
                if *left <= 0.0 {
                    match self.director.pick(&self.moment) {
                        Some(i) => self.start(i),
                        None => self.phase = Phase::Waiting(f32::INFINITY),
                    }
                }
            }
            Phase::Playing => {
                self.fade = (self.fade + dt / FADE_IN).min(1.0);
                if self.playing.as_ref().is_some_and(|(_, p)| p.done()) {
                    self.playing = None;
                    let gap = if self.place == Place::Title {
                        TITLE_GAP
                    } else {
                        GAP
                    };
                    self.phase = Phase::Waiting(self.rng.range(gap));
                }
            }
            Phase::Stopping => {
                self.fade -= dt / FADE_OUT;
                if self.fade <= 0.0 {
                    self.fade = 0.0;
                    self.playing = None;
                    self.phase = Phase::Waiting(self.pending_wait);
                }
            }
        }
    }

    /// Writes interleaved stereo samples (left, right) into `out`, overwriting it.
    pub fn render(&mut self, out: &mut [f32]) {
        let frames = out.len() / 2;
        let mut done = 0;
        while done < frames {
            let n = BLOCK.min(frames - done);
            self.step(n as f32 / RATE as f32);
            self.l[..n].fill(0.0);
            self.r[..n].fill(0.0);
            self.send[..n].fill(0.0);
            if self.playing.is_none() {
                self.idle += n;
            } else {
                self.idle = 0;
            }
            if self.idle > IDLE {
                // Nothing playing and the hall has died away: skip the room and the tape.
                out[2 * done..2 * (done + n)].fill(0.0);
                done += n;
                continue;
            }
            let fade = self.fade * self.fade; // an even curve to the ear
            if let Some((_, p)) = self.playing.as_mut() {
                p.render(&mut self.l[..n], &mut self.r[..n], &mut self.send[..n]);
            }
            for i in 0..n {
                let (wl, wr) = self.reverb.tick(self.send[i] * fade);
                let dl = self.l[i] * fade * (1.0 - WET * 0.5) + wl * WET;
                let dr = self.r[i] * fade * (1.0 - WET * 0.5) + wr * WET;
                let (ol, or) = self.tape.tick(dl * LEVEL, dr * LEVEL);
                out[2 * (done + i)] = ol;
                out[2 * (done + i) + 1] = or;
            }
            done += n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(biome: Biome, hour: f32, creative: bool) -> Moment {
        Moment {
            place: Place::World,
            creative,
            biome,
            hour,
            season: 1,
            raining: false,
            realm: 0,
        }
    }

    #[test]
    fn garden_has_its_own_music_at_every_hour() {
        for hour in [6.0, 12.0, 18.0, 23.0] {
            for creative in [false, true] {
                let m = Moment {
                    realm: GARDEN,
                    ..world(Biome::Meadow, hour, creative)
                };
                let fitting: Vec<_> = tracks::ALL.iter().filter(|t| fit(t, &m) > 0.0).collect();
                assert!(
                    fitting.len() >= 2,
                    "the Garden at {hour} has too little music"
                );
                assert!(fitting.iter().all(|t| t.fits.realms.contains(&GARDEN)));
            }
        }
        for t in tracks::ALL
            .iter()
            .filter(|t| t.fits.realms.contains(&GARDEN))
        {
            assert_eq!(
                fit(t, &world(Biome::Meadow, 12.0, false)),
                0.0,
                "{} leaks into the main world",
                t.title
            );
        }
        let garden = crate::thinway::HOLDS
            .iter()
            .find_map(|h| crate::thinway::dimension(h))
            .expect("the Garden is built");
        assert_eq!(garden.id, GARDEN);
    }

    #[test]
    fn a_portal_swaps_the_music() {
        let mut m = Music::new(5);
        let mut buf = vec![0.0f32; 2 * 4410];
        m.set(world(Biome::Meadow, 12.0, false));
        m.start(1);
        m.set(Moment {
            realm: GARDEN,
            ..world(Biome::Meadow, 12.0, false)
        });
        // The main-world track fades out, then a Garden track arrives within the realm gap.
        for _ in 0..((FADE_OUT + REALM_GAP.1 + 1.0) * 10.0) as usize {
            m.render(&mut buf);
        }
        let now = m.now_playing().expect("Garden music started");
        assert!(tracks::ALL
            .iter()
            .any(|t| t.title == now && t.fits.realms.contains(&GARDEN)));
    }

    #[test]
    fn every_track_reads_and_is_a_few_minutes() {
        for t in tracks::ALL {
            score::check(t).unwrap();
            let (notes, secs) = score::arrange(t);
            assert!(!notes.is_empty());
            assert!(
                (120.0..=260.0).contains(&secs),
                "{} is {secs:.0} s",
                t.title
            );
            assert!(notes
                .iter()
                .all(|n| n.at >= 0.0 && n.len > 0.0 && n.vel > 0.0));
        }
    }

    #[test]
    fn titles_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for t in tracks::ALL {
            assert!(seen.insert(t.title), "two tracks called {}", t.title);
        }
    }

    #[test]
    fn every_biome_day_and_night_has_music() {
        use Biome::*;
        for b in [
            Ocean,
            Beach,
            Meadow,
            Forest,
            PineForest,
            Autumn,
            Desert,
            Snow,
            Highland,
            Marsh,
            Steppe,
            MapleSpruce,
            Cherry,
            OldGrowth,
        ] {
            for hour in [6.0, 12.0, 23.0] {
                for creative in [false, true] {
                    let m = world(b, hour, creative);
                    assert!(
                        tracks::ALL.iter().any(|t| fit(t, &m) > 0.0),
                        "{b:?} at {hour} has no track"
                    );
                }
            }
        }
        let title = Moment {
            place: Place::Title,
            ..Moment::default()
        };
        assert!(tracks::ALL.iter().filter(|t| fit(t, &title) > 0.0).count() >= 2);
    }

    #[test]
    fn every_biome_has_its_own_day_track() {
        use Biome::*;
        for b in [
            Ocean,
            Beach,
            Meadow,
            Forest,
            PineForest,
            Autumn,
            Desert,
            Snow,
            Highland,
            Marsh,
            Steppe,
            MapleSpruce,
            Cherry,
            OldGrowth,
        ] {
            assert!(
                tracks::ALL
                    .iter()
                    .any(|t| t.fits.biomes.contains(&b) && fit(t, &world(b, 12.0, false)) > 0.0),
                "{b:?} has no track of its own"
            );
        }
    }

    #[test]
    fn creative_tracks_stay_in_creative() {
        for t in tracks::ALL.iter().filter(|t| t.fits.creative) {
            assert_eq!(fit(t, &world(Biome::Meadow, 12.0, false)), 0.0);
            assert!(fit(t, &world(Biome::Meadow, 12.0, true)) > 0.0);
        }
    }

    #[test]
    fn director_never_repeats_recent_tracks_and_is_repeatable() {
        let m = world(Biome::Meadow, 12.0, false);
        let mut a = Director::new(7);
        let mut b = Director::new(7);
        let picks: Vec<usize> = (0..30).map(|_| a.pick(&m).unwrap()).collect();
        let again: Vec<usize> = (0..30).map(|_| b.pick(&m).unwrap()).collect();
        assert_eq!(picks, again);
        for w in picks.windows(2) {
            assert_ne!(w[0], w[1]);
        }
        assert!(a.pick(&Moment::default()).is_none());
    }

    #[test]
    fn music_arrives_slowly_and_leaves_on_cue() {
        let mut m = Music::new(1);
        let mut buf = vec![0.0f32; 2 * 4410];
        // Off: silence.
        m.render(&mut buf);
        assert!(buf.iter().all(|&x| x == 0.0));
        // Title: the first track starts within two seconds and opens softly.
        m.set(Moment {
            place: Place::Title,
            ..Moment::default()
        });
        for _ in 0..20 {
            m.render(&mut buf);
        }
        assert!(m.now_playing().is_some());
        let soft = buf.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        assert!(soft < 0.2, "the opening is loud: {soft}");
        // Into the world: the title track fades out, then the world waits before its first track.
        m.set(world(Biome::Forest, 12.0, false));
        for _ in 0..((FADE_OUT + 0.5) * 10.0) as usize {
            m.render(&mut buf);
        }
        assert!(m.now_playing().is_none());
    }

    #[test]
    fn a_whole_track_stays_clean() {
        // The densest track, played through: finite, under the limit, and not silent.
        for i in [0, 8] {
            let mut m = Music::new(3);
            m.start(i);
            let mut buf = vec![0.0f32; 2 * 44_100];
            let mut peak = 0.0f32;
            let mut sum = 0.0f64;
            let mut count = 0usize;
            while !m.silent() {
                m.render(&mut buf);
                for &x in &buf {
                    assert!(x.is_finite());
                    peak = peak.max(x.abs());
                    sum += (x * x) as f64;
                    count += 1;
                }
            }
            let rms = (sum / count as f64).sqrt();
            assert!(peak < 0.9, "{} peaks at {peak}", tracks::ALL[i].title);
            assert!(rms > 0.01, "{} is too quiet: {rms}", tracks::ALL[i].title);
        }
    }
}
