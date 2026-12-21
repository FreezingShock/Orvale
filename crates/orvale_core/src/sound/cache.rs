//! The clip cache. Each sound is rendered once per variant and kept, so a sound that plays often costs nothing after
//! its first time. A sound has `VARIANTS` clips, each from its own seed, and playback picks one at random: the same
//! sound never repeats one exact waveform. Footsteps and landings have `BUCKETS` loudness steps, so a cached clip
//! never has to be rendered for every exact loudness.
//!
//! A clip is made from a `Sound` snapped to its bucket (`Sound::quantized`). Seeds are fixed per (slot, variant), so a
//! cache filled in a background thread holds the same clips as one filled on demand: the output does not depend on
//! the order the sounds were asked for.
use super::{clip, Sound, Ui};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// Loudness steps for a footstep or a landing.
pub const BUCKETS: usize = 4;
/// Clips per sound, at most. Playback picks one of them at random, never the last one played.
pub const VARIANTS: u8 = 4;

/// Clips kept for `sound`: `VARIANTS` for most, three for the long ambience beds (3 s each). Two were too few: since
/// playback never repeats the last clip, two variants alternate A B A B and the bed repeats every 3 s, which the ear
/// can catch (sound mix audit, 12 Dec). Three break the cycle for about 0.4 MB a bed.
pub fn variants(sound: Sound) -> u8 {
    match sound {
        Sound::Bed(_) => 3,
        _ => VARIANTS,
    }
}

/// One rendered clip, mono at `super::RATE`, shared between the cache and any sound playing it. Kept as 16-bit samples
/// (as a WAV file would be): half the memory of floats, and no difference anyone can hear at these levels.
pub type Clip = Arc<[i16]>;

/// A float sample in [-1, 1] as a 16-bit one, and back.
pub fn to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// A 16-bit sample as a float in [-1, 1].
pub fn to_f32(x: i16) -> f32 {
    x as f32 / 32767.0
}

/// The clips kept so far, by (slot, variant). A slot is a sound's key and bucket.
#[derive(Default)]
pub struct Cache {
    clips: HashMap<(usize, u8), Clip>,
}

impl Cache {
    /// How many clips are kept.
    pub fn len(&self) -> usize {
        self.clips.len()
    }
}

/// A cache shared by the game's thread and the background warm-up.
pub type Shared = Arc<Mutex<Cache>>;

/// The cache slot of a sound: its key, then its bucket.
pub fn slot(sound: Sound) -> usize {
    sound.key() * BUCKETS + sound.bucket()
}

/// The seed of a clip. Fixed per (slot, variant): the same clip every time, on every machine.
fn seed(slot: usize, variant: u8) -> u64 {
    slot as u64 * VARIANTS as u64 + variant as u64 + 1
}

/// Renders one variant of `sound`, from its bucket's form. This does no locking and no caching.
pub fn render(sound: Sound, variant: u8) -> Clip {
    let q = sound.quantized();
    clip(q, seed(slot(q), variant))
        .into_iter()
        .map(to_i16)
        .collect()
}

/// Returns the clip for one variant of `sound`, rendering and keeping it if it is not cached yet.
pub fn fetch(shared: &Shared, sound: Sound, variant: u8) -> Clip {
    let key = (slot(sound.quantized()), variant);
    if let Some(found) = lock(shared).clips.get(&key) {
        return found.clone();
    }
    let made = render(sound, variant);
    lock(shared).clips.insert(key, made.clone());
    made
}

/// Renders every sound in every bucket and variant, and keeps them. Meant for a background thread at start-up. Returns
/// how many clips it made.
pub fn warm(shared: &Shared) -> usize {
    let mut made = 0;
    for sound in every() {
        for variant in 0..variants(sound) {
            let key = (slot(sound.quantized()), variant);
            if lock(shared).clips.contains_key(&key) {
                continue;
            }
            // Render without the lock, so the game's thread is never kept waiting for a whole sound.
            let clip = render(sound, variant);
            lock(shared).clips.insert(key, clip);
            made += 1;
        }
    }
    made
}

/// Every distinct sound the game can make: blocks, footsteps and landings in each bucket, the body, buttons and the
/// interface.
pub fn every() -> Vec<Sound> {
    use super::{Matter, Surface};
    let mut out = Vec::new();
    for m in Matter::ALL {
        out.push(Sound::Place(m));
        out.push(Sound::Hit(m));
        out.push(Sound::Break(m));
    }
    out.extend((0..8).map(Sound::Crop));
    for surface in Surface::ALL {
        for b in 0..BUCKETS {
            let x = (b as f32 + 0.5) / BUCKETS as f32;
            out.push(Sound::Step { surface, loud: x });
            out.push(Sound::Land { surface, force: x });
        }
        out.push(Sound::Slide(surface));
    }
    out.extend([
        Sound::Brush,
        Sound::Litter,
        Sound::Petals,
        Sound::Puddle,
        Sound::Reeds,
        Sound::Wade,
        Sound::Jingle,
        Sound::Whoosh,
    ]);
    for b in 0..BUCKETS {
        out.push(Sound::Splash {
            force: (b as f32 + 0.5) / BUCKETS as f32,
        });
    }
    out.extend(super::Bed::ALL.iter().map(|&b| Sound::Bed(b)));
    out.extend(super::Spot::ALL.iter().map(|&sp| Sound::Spot(sp)));
    for i in 0..6u8 {
        out.push(Sound::Press(i));
    }
    out.push(Sound::Refused);
    out.extend(Ui::ALL.iter().map(|&u| Sound::Ui(u)));
    out.extend(
        super::creatures::Creature::ALL
            .iter()
            .map(|&c| Sound::Creature(c)),
    );
    out.extend(super::Act::ALL.iter().map(|&a| Sound::Act(a)));
    out
}

/// A new, empty cache.
pub fn shared() -> Shared {
    Arc::new(Mutex::new(Cache::default()))
}

fn lock(shared: &Shared) -> MutexGuard<'_, Cache> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cached_clip_is_the_same_as_a_rendered_one() {
        let shared = shared();
        let s = Sound::Step {
            surface: super::super::Surface::Snow,
            loud: 0.6,
        };
        let a = fetch(&shared, s, 1);
        let b = render(s, 1);
        assert_eq!(&a[..], &b[..]);
        assert!(
            Arc::ptr_eq(&a, &fetch(&shared, s, 1)),
            "the second fetch must reuse the clip"
        );
    }

    #[test]
    fn warming_fills_every_slot_once() {
        let shared = shared();
        let n = warm(&shared);
        assert_eq!(
            n,
            every().iter().map(|&s| variants(s) as usize).sum::<usize>()
        );
        assert_eq!(
            warm(&shared),
            0,
            "a second warm-up has nothing left to make"
        );
    }

    #[test]
    fn every_sound_has_its_own_slot() {
        let mut seen = std::collections::HashSet::new();
        for s in every() {
            assert!(seen.insert(slot(s.quantized())), "{s:?} shares a slot");
        }
    }
}
