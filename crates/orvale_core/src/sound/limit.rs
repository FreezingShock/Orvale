//! Voice limits for sound: how many sounds may play at once, and how soon the same sound may start again.
//!
//! This is audio only. A request that is dropped, or that waits, changes nothing in the game: the block still breaks
//! or goes down, and the body still steps or lands. Only the extra sound is skipped or merged.
//!
//! The limits, all checked when a sound would start:
//! - a cooldown per sound (`cooldown`): the same sound starts again only after this long, so a sweep that breaks
//!   fifty plants in one frame plays one break;
//! - at most `MAX_PER_SOUND` of the same sound at once;
//! - at most `MAX_VOICES` sounds at once, in all;
//! - a queue of at most `QUEUE_MAX` requests that wait for a free voice. A waiting request that is still blocked
//!   after `MAX_WAIT` seconds is dropped, so an old sound never plays late. A full queue drops the new request.
use super::Sound;

/// Most sounds that may play at once, in all.
pub const MAX_VOICES: usize = 32;
/// Most sounds of one kind (one key) that may play at once.
pub const MAX_PER_SOUND: usize = 2;
/// Most requests that may wait for a free voice.
pub const QUEUE_MAX: usize = 24;
/// Seconds a waiting request may stay in the queue before it is dropped.
pub const MAX_WAIT: f32 = 0.15;
/// How many distinct keys there are (`Sound::key` is below this).
pub const KEYS: usize = 270;

/// How long a sound must wait after one of its kind starts before it may start again, in seconds.
pub fn cooldown(sound: Sound) -> f32 {
    match sound {
        Sound::Place(_) | Sound::Break(_) => 0.03,
        // A sweep cuts a crop every tenth of a second or so; every cut is heard, but two in one frame are one sound.
        Sound::Crop(_) => 0.04,
        // Mining strikes come once per crack stage; this only stops two blocks striking in the same instant.
        Sound::Hit(_) => 0.05,
        Sound::Step { .. } => 0.09,
        Sound::Land { .. } => 0.12,
        Sound::Slide(_) => 0.3,
        // Layers come with a step, so they follow a step's pace.
        Sound::Brush
        | Sound::Litter
        | Sound::Petals
        | Sound::Wade
        | Sound::Puddle
        | Sound::Reeds
        | Sound::Jingle => 0.09,
        Sound::Whoosh => 0.15,
        // A spreading spill lands cell after cell; a splash a fifth of a second is plenty.
        Sound::Splash { .. } => 0.2,
        // Bed copies start every 1.5 s by design; spots are spaced by the ambience itself.
        Sound::Bed(_) => 1.0,
        Sound::Spot(_) => 0.3,
        // A herd can call together; this only stops one key stacking within a frame or two.
        Sound::Creature(_) => 0.06,
        // Wide Sow works three cells at once: one sound.
        Sound::Act(_) => 0.08,
        // Presses come at most every 0.25 s (buttons::COOLDOWN); this only guards a double request.
        Sound::Press(_) | Sound::Refused | Sound::Ui(_) => 0.1,
    }
}

#[derive(Clone, Copy)]
struct Voice {
    key: usize,
    ends: f32,
}

#[derive(Clone, Copy)]
struct Waiting<T: Copy> {
    sound: Sound,
    item: T,
    asked: f32,
}

/// Decides which requested sounds start. `T` is what the player carries with a request (its gain, say), so a queued
/// request can start with it later. Times are in seconds from any fixed start.
pub struct Limiter<T: Copy> {
    voices: Vec<Voice>,
    queue: Vec<Waiting<T>>,
    /// When each key last started, in seconds; negative infinity until it has.
    last: [f32; KEYS],
}

impl<T: Copy> Default for Limiter<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy> Limiter<T> {
    pub fn new() -> Self {
        Self {
            voices: Vec::with_capacity(MAX_VOICES),
            queue: Vec::with_capacity(QUEUE_MAX),
            last: [f32::NEG_INFINITY; KEYS],
        }
    }

    /// Asks for `sound` at time `now`. Calls `start` at once if it may play. A request that must wait joins the
    /// queue, and one that cannot wait (cooling down, or the queue is full) is dropped.
    pub fn request(&mut self, sound: Sound, item: T, now: f32, start: &mut impl FnMut(Sound, T)) {
        self.settle(now);
        if self.cooling(sound, now) {
            return;
        }
        if self.free_for(sound) {
            self.begin(sound, item, now, start);
        } else if self.queue.len() < QUEUE_MAX {
            self.queue.push(Waiting {
                sound,
                item,
                asked: now,
            });
        }
    }

    /// Starts the queued requests that may now play, and drops those that are too old or cooling down. Call once a
    /// frame, so a queued sound starts as soon as a voice frees up.
    pub fn pump(&mut self, now: f32, start: &mut impl FnMut(Sound, T)) {
        self.settle(now);
        self.queue.retain(|w| now - w.asked <= MAX_WAIT);
        let mut i = 0;
        while i < self.queue.len() {
            let w = self.queue[i];
            if self.cooling(w.sound, now) {
                self.queue.remove(i);
            } else if self.free_for(w.sound) {
                self.queue.remove(i);
                self.begin(w.sound, w.item, now, start);
            } else {
                i += 1;
            }
        }
    }

    /// Sounds playing now (as of the last request or pump).
    pub fn voices(&self) -> usize {
        self.voices.len()
    }

    /// Requests waiting for a voice.
    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    /// Frees the voices whose sound has ended by `now`.
    fn settle(&mut self, now: f32) {
        self.voices.retain(|v| v.ends > now);
    }

    fn cooling(&self, sound: Sound, now: f32) -> bool {
        now - self.last[sound.key()] < cooldown(sound)
    }

    fn free_for(&self, sound: Sound) -> bool {
        let key = sound.key();
        self.voices.len() < MAX_VOICES
            && self.voices.iter().filter(|v| v.key == key).count() < MAX_PER_SOUND
    }

    fn begin(&mut self, sound: Sound, item: T, now: f32, start: &mut impl FnMut(Sound, T)) {
        let key = sound.key();
        self.voices.push(Voice {
            key,
            ends: now + sound.length(),
        });
        self.last[key] = now;
        start(sound, item);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Matter, Surface};
    use super::*;

    const MATERIALS: [Matter; 15] = Matter::ALL;

    /// A mix of requests from a fixed pattern (no random crate), spread over every sound kind and key.
    fn sound_for(i: u64) -> Sound {
        let k = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
        let m = MATERIALS[(k % 14) as usize];
        let surface = Surface::ALL[((k / 14) % 11) as usize];
        match (k / 154) % 5 {
            0 => Sound::Place(m),
            1 => Sound::Break(m),
            2 => Sound::Hit(m),
            3 => Sound::Step { surface, loud: 0.5 },
            _ => Sound::Land {
                surface,
                force: 0.6,
            },
        }
    }

    #[test]
    fn a_frame_of_requests_never_exceeds_the_limits() {
        let mut lim: Limiter<()> = Limiter::new();
        let mut played: Vec<(Sound, f32)> = Vec::new();
        // 500 requests in one frame. Only one of each sound may start at that instant, and the queue stays bounded.
        for i in 0..500 {
            lim.request(sound_for(i), (), 0.0, &mut |s, _| played.push((s, 0.0)));
        }
        assert!(lim.voices() <= MAX_VOICES);
        assert!(lim.queued() <= QUEUE_MAX);
        let mut keys: Vec<usize> = played.iter().map(|(s, _)| s.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(
            keys.len(),
            played.len(),
            "a sound started twice in one instant"
        );
        assert!(played.len() <= MAX_VOICES);
    }

    #[test]
    fn over_time_the_voice_counts_stay_within_the_limits() {
        let mut lim: Limiter<()> = Limiter::new();
        let mut played: Vec<(Sound, f32)> = Vec::new();
        let mut t = 0.0_f32;
        let mut i = 0;
        while t < 4.0 {
            for _ in 0..20 {
                lim.request(sound_for(i), (), t, &mut |s, _| played.push((s, t)));
                i += 1;
            }
            lim.pump(t, &mut |s, _| played.push((s, t)));
            // The sounds still playing at `t`, from the record of starts.
            let live: Vec<&(Sound, f32)> = played
                .iter()
                .filter(|(s, at)| *at <= t && t < at + s.length())
                .collect();
            assert!(live.len() <= MAX_VOICES, "{} sounds at {t}", live.len());
            for (s, _) in &live {
                let same = live.iter().filter(|(o, _)| o.key() == s.key()).count();
                assert!(same <= MAX_PER_SOUND, "{same} of one sound at {t}");
            }
            t += 0.01;
        }
        // Two starts of one key never come closer than its cooldown.
        for (a, (sa, ta)) in played.iter().enumerate() {
            for (sb, tb) in played.iter().skip(a + 1) {
                if sa.key() == sb.key() {
                    assert!(tb - ta >= cooldown(*sa) - 1e-4, "{sa:?} at {ta} and {tb}");
                }
            }
        }
    }

    #[test]
    fn a_sweep_of_one_block_plays_one_break() {
        let mut lim: Limiter<()> = Limiter::new();
        let mut count = 0;
        for _ in 0..50 {
            lim.request(Sound::Break(Matter::Plant), (), 1.0, &mut |_, _| count += 1);
        }
        assert_eq!(count, 1);
        assert_eq!(lim.queued(), 0);
    }

    #[test]
    fn a_request_that_waits_too_long_is_dropped_not_played_late() {
        let mut lim: Limiter<f32> = Limiter::new();
        let mut played = Vec::new();
        // Fill every voice with a different sound at time 0: 15 placed, 15 broken and 2 struck blocks is 32 keys.
        let mut fill: Vec<Sound> = MATERIALS.iter().map(|m| Sound::Place(*m)).collect();
        fill.extend(MATERIALS.iter().map(|m| Sound::Break(*m)));
        fill.extend(MATERIALS.iter().take(2).map(|m| Sound::Hit(*m)));
        for s in &fill {
            lim.request(*s, 1.0, 0.0, &mut |s, g| played.push((s, g)));
        }
        assert_eq!(lim.voices(), MAX_VOICES);
        // A thirty-third, a footstep: no voice is free, so it waits.
        let waiting = Sound::Step {
            surface: Surface::Grass,
            loud: 0.5,
        };
        lim.request(waiting, 0.5, 0.0, &mut |s, g| played.push((s, g)));
        assert_eq!(lim.queued(), 1);
        // Still blocked a moment later, and still within its wait: it stays queued.
        lim.pump(0.05, &mut |s, g| played.push((s, g)));
        assert_eq!(lim.queued(), 1);
        // Long after: the voices have ended, but the request is too old, so it is dropped and never plays.
        lim.pump(3.0, &mut |s, g| played.push((s, g)));
        assert_eq!(lim.queued(), 0);
        assert!(played.iter().all(|(s, _)| *s != waiting));
    }
}
