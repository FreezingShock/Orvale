//! Playback: plays the clips `sound` makes through the default output device with rodio.
//!
//! The rodio output is built only with the `playback` feature. Without it, `Audio` is a silent stub with the same
//! methods, so headless builds (capture runs, CI containers without ALSA) compile and run with no audio library.
//! The game's behaviour is the same either way; only the sound is missing.
//!
//! Which sounds play, and when, is decided by the voice limits in `sound::limit`: a cooldown per sound, a cap per
//! sound, a cap on all sounds, and a short queue whose old requests are dropped. This module only opens the device,
//! asks the limiter, and adds the samples it is given to the mixer. It never blocks, and it never changes what the
//! game does.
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
        pub fn open() -> Self {
            Self
        }

        /// Does nothing: this build has no sound output.
        pub fn play(&mut self, _sound: Sound, _gain: f32) {}

        /// Does nothing: this build has no sound output.
        pub fn tick(&mut self) {}
    }
}

/// The rodio output. Built only with the `playback` feature.
#[cfg(feature = "playback")]
mod with_device {
    use super::super::{clip, limit::Limiter, Sound, RATE};
    use rodio::{buffer::SamplesBuffer, DeviceSinkBuilder, MixerDeviceSink, Source};
    use std::num::NonZero;
    use std::time::Instant;

    pub struct Audio {
        /// The open output, or None when no device could be opened. Kept alive: dropping it stops the sound.
        sink: Option<MixerDeviceSink>,
        /// Decides which requests start. Each request carries its gain, so a queued one plays at its own level.
        limit: Limiter<f32>,
        /// Counts the clips made, so each one gets its own seed and sounds vary.
        count: u64,
        /// The clock the limiter counts in: seconds since the audio opened.
        started: Instant,
    }

    impl Audio {
        /// Opens the default output device. A missing device is reported once on stderr and gives a silent `Audio`.
        pub fn open() -> Self {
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
            Self {
                sink,
                limit: Limiter::new(),
                count: 0,
                started: Instant::now(),
            }
        }

        /// Asks for one sound. `gain` is the world-sound level from 0 to 1 (the master level times the effects
        /// level). The sound may start now, wait for a free voice, or be dropped by the limits; the caller does not
        /// wait on it. Nothing is asked for at a gain of 0, or with no device.
        pub fn play(&mut self, sound: Sound, gain: f32) {
            if self.sink.is_none() || gain <= 0.0 {
                return;
            }
            let now = self.now();
            let Self {
                sink, limit, count, ..
            } = self;
            limit.request(sound, gain, now, &mut |s, g| start(sink, count, s, g));
        }

        /// Starts the queued sounds that may now play, and drops the old ones. Call once a frame.
        pub fn tick(&mut self) {
            if self.sink.is_none() {
                return;
            }
            let now = self.now();
            let Self {
                sink, limit, count, ..
            } = self;
            limit.pump(now, &mut |s, g| start(sink, count, s, g));
        }

        fn now(&self) -> f32 {
            self.started.elapsed().as_secs_f32()
        }
    }

    /// Makes the clip for `sound` and adds it to the mixer at `gain`.
    fn start(sink: &Option<MixerDeviceSink>, count: &mut u64, sound: Sound, gain: f32) {
        let Some(sink) = sink.as_ref() else {
            return;
        };
        *count = count.wrapping_add(1);
        let samples = clip(sound, *count);
        let channels = NonZero::<u16>::MIN;
        let rate = NonZero::new(RATE).expect("the sample rate is not zero");
        sink.mixer()
            .add(SamplesBuffer::new(channels, rate, samples).amplify(gain.min(1.0)));
    }
}
