//! Music output: a thread renders the score a little ahead, and a stream on the mixer plays it.
//!
//! The game thread only hands over the moment and the volume (`Player::set`), a lock and a store each frame; it
//! never waits on the music. The music thread renders blocks of about 46 ms and keeps at most `AHEAD` of them queued,
//! so a moment change is heard within about half a second, which is far inside every fade. The volume is applied in
//! the stream itself, so the slider answers at once. If the thread ever falls behind, the stream plays silence for
//! the gap rather than stalling the mixer.
//!
//! Without the `playback` feature, `Player` is a stub with the same methods and no thread.

use super::Moment;

/// Frames in a rendered block.
pub const FRAMES: usize = 2048;
/// Blocks queued ahead of the device (about 0.37 s).
pub const AHEAD: usize = 8;

/// Whether the music is turned off for this run (`TERRANE_MUSIC=off`). The slider at 0 turns it off too.
pub fn disabled() -> bool {
    std::env::var("TERRANE_MUSIC").is_ok_and(|v| v == "off" || v == "0")
}

#[cfg(not(feature = "playback"))]
pub use silent::Player;
#[cfg(feature = "playback")]
pub use with_device::Player;

#[cfg(not(feature = "playback"))]
mod silent {
    use super::Moment;
    use crate::sound::playback::Audio;

    /// No output in this build: every call does nothing.
    pub struct Player;

    impl Player {
        pub fn start(_audio: &Audio, _seed: u64) -> Self {
            Player
        }
        pub fn set(&mut self, _m: Moment, _gain: f32) {}
        pub fn now_playing(&self) -> Option<&'static str> {
            None
        }
    }
}

#[cfg(feature = "playback")]
mod with_device {
    use super::super::{Music, Place, RATE};
    use super::{Moment, AHEAD, FRAMES};
    use crate::sound::playback::Audio;
    use rodio::Source;
    use std::num::NonZero;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError};
    use std::sync::{Arc, Mutex};

    /// What the game shares with the music thread.
    struct Shared {
        moment: Mutex<Moment>,
        playing: Mutex<Option<&'static str>>,
        /// Set when the moment changed, so the thread reads it.
        fresh: AtomicBool,
    }

    /// The handle the game keeps. Dropping it stops the thread and the stream.
    pub struct Player {
        shared: Option<Arc<Shared>>,
        gain: Arc<AtomicU32>,
        last: Moment,
    }

    /// Plays the rendered blocks, at the shared volume, eased so a slider move never clicks.
    struct Stream {
        rx: Receiver<Vec<f32>>,
        back: SyncSender<Vec<f32>>,
        block: Vec<f32>,
        at: usize,
        gain: Arc<AtomicU32>,
        level: f32,
    }

    impl Iterator for Stream {
        type Item = f32;
        fn next(&mut self) -> Option<f32> {
            if self.at >= self.block.len() {
                match self.rx.try_recv() {
                    Ok(b) => {
                        let old = std::mem::replace(&mut self.block, b);
                        let _ = self.back.try_send(old);
                        self.at = 0;
                    }
                    // Behind: a sample of silence, and try again next sample.
                    Err(TryRecvError::Empty) => return Some(0.0),
                    Err(TryRecvError::Disconnected) => return None,
                }
            }
            let x = self.block[self.at];
            if self.at.is_multiple_of(2) {
                let goal = f32::from_bits(self.gain.load(Ordering::Relaxed));
                self.level += (goal - self.level) * 0.0005;
            }
            self.at += 1;
            Some(x * self.level)
        }
    }

    impl Source for Stream {
        fn current_span_len(&self) -> Option<usize> {
            None
        }
        fn channels(&self) -> rodio::ChannelCount {
            NonZero::new(2u16).expect("two channels")
        }
        fn sample_rate(&self) -> rodio::SampleRate {
            NonZero::new(RATE).expect("rate")
        }
        fn total_duration(&self) -> Option<std::time::Duration> {
            None
        }
    }

    impl Player {
        /// Starts the music thread and adds its stream to `audio`'s mixer. Silent, with no thread, when there is no
        /// device or the music is turned off for this run.
        pub fn start(audio: &Audio, seed: u64) -> Self {
            let gain = Arc::new(AtomicU32::new(0f32.to_bits()));
            let off = Player {
                shared: None,
                gain: Arc::clone(&gain),
                last: Moment::default(),
            };
            if super::disabled() || !audio.has_device() {
                return off;
            }
            let shared = Arc::new(Shared {
                moment: Mutex::new(Moment::default()),
                playing: Mutex::new(None),
                fresh: AtomicBool::new(false),
            });
            let (tx, rx) = sync_channel::<Vec<f32>>(AHEAD);
            let (back_tx, back_rx) = sync_channel::<Vec<f32>>(AHEAD + 2);
            let stream = Stream {
                rx,
                back: back_tx,
                block: Vec::new(),
                at: 0,
                gain: Arc::clone(&gain),
                level: 0.0,
            };
            if !audio.add_stream(stream) {
                return off;
            }
            let sh = Arc::clone(&shared);
            let spawned = std::thread::Builder::new()
                .name("music".into())
                .spawn(move || run(sh, seed, tx, back_rx));
            if spawned.is_err() {
                return off;
            }
            Player {
                shared: Some(shared),
                gain,
                last: Moment::default(),
            }
        }

        /// The moment and the music volume (0 to 1) for this frame. Cheap: a compare, and a lock only on a change.
        pub fn set(&mut self, m: Moment, gain: f32) {
            let gain = if gain <= 0.0 { 0.0 } else { gain };
            self.gain.store(gain.to_bits(), Ordering::Relaxed);
            let m = if gain <= 0.0 {
                Moment {
                    place: Place::Off,
                    ..m
                }
            } else {
                m
            };
            // Small drifts (the hour) need not wake the thread every frame.
            let changed = m.place != self.last.place
                || m.creative != self.last.creative
                || m.biome != self.last.biome
                || m.season != self.last.season
                || m.raining != self.last.raining
                || m.realm != self.last.realm
                || (m.hour - self.last.hour).abs() > 0.1;
            if !changed {
                return;
            }
            self.last = m;
            if let Some(sh) = &self.shared {
                if let Ok(mut g) = sh.moment.lock() {
                    *g = m;
                    sh.fresh.store(true, Ordering::Release);
                }
            }
        }

        /// The title of the track playing, for the debug overlay.
        pub fn now_playing(&self) -> Option<&'static str> {
            self.shared
                .as_ref()
                .and_then(|s| s.playing.lock().ok().and_then(|g| *g))
        }
    }

    fn run(sh: Arc<Shared>, seed: u64, tx: SyncSender<Vec<f32>>, back: Receiver<Vec<f32>>) {
        let mut music = Music::new(seed);
        loop {
            if sh.fresh.swap(false, Ordering::Acquire) {
                if let Ok(m) = sh.moment.lock() {
                    music.set(*m);
                }
            }
            let mut block = back.try_recv().unwrap_or_default();
            block.resize(FRAMES * 2, 0.0);
            music.render(&mut block);
            if let Ok(mut p) = sh.playing.lock() {
                *p = music.now_playing();
            }
            // Blocks here while the queue is full: that is the pacing. An error means the stream was dropped.
            if tx.send(block).is_err() {
                return;
            }
            if Arc::strong_count(&sh) == 1 {
                // The game dropped its Player.
                return;
            }
        }
    }
}
