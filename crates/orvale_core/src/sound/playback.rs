//! Playback: plays the clips `sound` makes through the default output device with rodio.
//!
//! The rodio output is built only with the `playback` feature. Without it, `Audio` is a silent stub with the same
//! methods, so headless builds (capture runs, CI containers without ALSA) compile and run with no audio library.
//! The game's behaviour is the same either way; only the sound is missing.
//!
//! Each request does three things. It asks the voice limits (`sound::limit`) whether it may start now. If it may, it
//! takes one of the sound's cached clips (`sound::cache`, one of three variants picked at random). Then it varies the
//! sound a little: the pitch by up to 4% either way and the level by up to 8%, so two plays of one clip never match.
//! The variation is drawn at play time from a seeded generator, so a run is repeatable.
//!
//! If there is no output device (a machine with no sound card), `Audio::open` returns a silent `Audio`, and every
//! call does nothing.

#[cfg(not(feature = "playback"))]
pub use silent::Audio;
#[cfg(feature = "playback")]
pub use with_device::Audio;

/// Silent stub, used when the `playback` feature is off. Nothing is opened and nothing plays.
#[cfg(not(feature = "playback"))]
mod silent {
    use super::super::Sound;

    pub struct Audio;

    impl Audio {
        pub fn open(_prewarm: bool) -> Self {
            Self
        }

        /// Does nothing: this build has no sound output.
        pub fn play(&mut self, _sound: Sound, _gain: f32) {}

        /// Does nothing: this build has no sound output.
        pub fn tick(&mut self) {}

        /// Always 0: this build makes no clips.
        pub fn warmed(&self) -> usize {
            0
        }
    }
}

/// The rodio output. Built only with the `playback` feature.
#[cfg(feature = "playback")]
mod with_device {
    use super::super::cache::{self, Shared, VARIANTS};
    use super::super::{limit::Limiter, synth::Rng, Sound, RATE};
    use rodio::{buffer::SamplesBuffer, DeviceSinkBuilder, MixerDeviceSink, Source};
    use std::num::NonZero;
    use std::sync::Arc;
    use std::time::Instant;

    /// What a queued request carries: its level, and its pitch as a playback speed.
    #[derive(Clone, Copy)]
    pub struct Play {
        gain: f32,
        speed: f32,
    }

    /// The most a play's pitch may move, either way (a speed of 1.04 is a semitone-ish, about 0.7 of a semitone).
    const PITCH_SPREAD: f32 = 0.04;
    /// The most a play's level may move down from the requested one.
    const LEVEL_SPREAD: f32 = 0.08;

    pub struct Audio {
        /// The open output, or None when no device could be opened. Kept alive: dropping it stops the sound.
        sink: Option<MixerDeviceSink>,
        /// Decides which requests start.
        limit: Limiter<Play>,
        /// The clips, shared with the background warm-up.
        clips: Shared,
        /// Draws each play's variant, pitch and level.
        rng: Rng,
        /// The clock the limiter counts in: seconds since the audio opened.
        started: Instant,
    }

    impl Audio {
        /// Opens the default output device. A missing device is reported once on stderr and gives a silent `Audio`.
        /// With `prewarm`, every clip is rendered on a background thread now, so no sound waits for its first play.
        pub fn open(prewarm: bool) -> Self {
            let sink = match DeviceSinkBuilder::open_default_sink() {
                Ok(mut sink) => {
                    sink.log_on_drop(false);
                    Some(sink)
                }
                Err(err) => {
                    eprintln!("sound is off: {err}");
                    None
                }
            };
            let clips = cache::shared();
            if prewarm && sink.is_some() {
                let warm = Arc::clone(&clips);
                // A background thread: the game never waits for it. A clip not yet made is made on its first play.
                let _ = std::thread::Builder::new()
                    .name("sound-warm".into())
                    .spawn(move || {
                        cache::warm(&warm);
                    });
            }
            Self {
                sink,
                limit: Limiter::new(),
                clips,
                rng: Rng::new(0x5EED_0A7D),
                started: Instant::now(),
            }
        }

        /// Asks for one sound at `gain`, the level of its category from the settings (0 to 1). The sound may start
        /// now, wait for a free voice, or be dropped by the limits; the caller does not wait on it. Nothing is asked
        /// for at a gain of 0, or with no device.
        pub fn play(&mut self, sound: Sound, gain: f32) {
            if self.sink.is_none() || gain <= 0.0 {
                return;
            }
            let now = self.now();
            let play = Play {
                gain: gain * (1.0 - LEVEL_SPREAD * self.rng.unit()),
                speed: 1.0 + PITCH_SPREAD * self.rng.bipolar(),
            };
            let Self {
                sink,
                limit,
                clips,
                rng,
                ..
            } = self;
            limit.request(sound, play, now, &mut |s, p| start(sink, clips, rng, s, p));
        }

        /// Starts the queued sounds that may now play, and drops the old ones. Call once a frame.
        pub fn tick(&mut self) {
            if self.sink.is_none() {
                return;
            }
            let now = self.now();
            let Self {
                sink,
                limit,
                clips,
                rng,
                ..
            } = self;
            limit.pump(now, &mut |s, p| start(sink, clips, rng, s, p));
        }

        /// How many clips the background warm-up has made so far.
        pub fn warmed(&self) -> usize {
            self.clips.lock().map(|c| c.len()).unwrap_or(0)
        }

        fn now(&self) -> f32 {
            self.started.elapsed().as_secs_f32()
        }
    }

    /// Picks a variant of `sound`'s clip and adds it to the mixer at the play's level and pitch.
    fn start(
        sink: &Option<MixerDeviceSink>,
        clips: &Shared,
        rng: &mut Rng,
        sound: Sound,
        play: Play,
    ) {
        let Some(sink) = sink.as_ref() else {
            return;
        };
        let variant = (rng.unit() * VARIANTS as f32) as u8 % VARIANTS;
        let clip = cache::fetch(clips, sound, variant);
        let channels = NonZero::<u16>::MIN;
        let rate = NonZero::new(RATE).expect("the sample rate is not zero");
        let samples: Vec<f32> = clip.to_vec();
        sink.mixer().add(
            SamplesBuffer::new(channels, rate, samples)
                .speed(play.speed)
                .amplify(play.gain.min(1.0)),
        );
    }
}
