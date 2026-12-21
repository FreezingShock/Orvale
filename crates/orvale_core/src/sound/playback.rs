//! Playback: plays the clips `sound` makes through the default output device with rodio.
//!
//! The rodio output is built only with the `playback` feature. Without it, `Audio` is a silent stub with the same
//! methods, so headless builds (capture runs, CI containers without ALSA) compile and run with no audio library.
//! The game's behaviour is the same either way; only the sound is missing.
//!
//! Each request does three things. It asks the voice limits (`sound::limit`) whether it may start now. If it may, it
//! takes one of the sound's cached clips (`sound::cache`, a variant picked at random, never the one this sound played
//! last). Then it varies the sound a little: the pitch by up to 4% either way and the level by up to 8%, so two plays
//! of one clip never match. The variation is drawn at play time from a seeded generator, so a run is repeatable.
//!
//! Output is stereo. A sound is placed in the field by its pan (-1 left, 0 centre, 1 right): the far side is turned
//! down and the near side kept, so the left and right feet sit a little apart and a centred sound is as loud as before.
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
        pub fn play_panned(&mut self, _sound: Sound, _gain: f32, _pan: f32) {}

        /// Does nothing: this build has no sound output.
        pub fn tick(&mut self) {}

        /// Does nothing: this build makes no clips.
        pub fn warm_up(&mut self, _ready: bool) {}
        /// Does nothing: this build has no sound output.
        pub fn set_muffle(&mut self, _amount: f32) {}

        /// Always 0: this build makes no clips.
        pub fn warmed(&self) -> usize {
            0
        }
    }
}

/// The rodio output. Built only with the `playback` feature.
#[cfg(feature = "playback")]
mod with_device {
    use super::super::cache::{self, Shared};
    use super::super::{limit::Limiter, limit::KEYS, synth::Rng, Sound, RATE};
    use rodio::{buffer::SamplesBuffer, DeviceSinkBuilder, MixerDeviceSink, Source};
    use std::num::NonZero;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    use std::time::Instant;

    /// The cutoff a full muffle brings every sound down to, in Hz: what is left of the world heard from under water.
    const MUFFLED_HZ: f32 = 520.0;
    /// The level a full muffle leaves: under water the world is quieter as well as duller.
    const MUFFLED_GAIN: f32 = 0.55;
    /// How fast a play's own muffle follows the shared target, per second: about a quarter second to cross over.
    const MUFFLE_RATE: f32 = 9.0;

    /// A play wrapped in a low-pass filter whose depth follows the shared muffle target (`Audio::set_muffle`) as it
    /// plays, so a sound already sounding dulls when the head goes under and clears when it comes up. Two one-pole
    /// stages per channel (12 dB an octave): soft and cheap, a handful of multiplies a sample.
    struct Muffled<S> {
        inner: S,
        target: Arc<AtomicU32>,
        /// This play's own eased muffle, 0 (open) to 1 (full).
        amount: f32,
        /// Filter state, two stages for each of two channels.
        state: [[f32; 2]; 2],
        channel: usize,
        rate: f32,
    }

    impl<S: Source> Muffled<S> {
        fn new(inner: S, target: Arc<AtomicU32>) -> Self {
            let amount = f32::from_bits(target.load(Ordering::Relaxed));
            let rate = inner.sample_rate().get() as f32;
            Self {
                inner,
                target,
                amount,
                state: [[0.0; 2]; 2],
                channel: 0,
                rate,
            }
        }
    }

    impl<S: Source> Iterator for Muffled<S> {
        type Item = f32;
        fn next(&mut self) -> Option<f32> {
            let x = self.inner.next()?;
            let ch = self.channel.min(1);
            self.channel = (self.channel + 1) % (self.inner.channels().get() as usize).max(1);
            if ch == 0 {
                let goal = f32::from_bits(self.target.load(Ordering::Relaxed));
                self.amount += (goal - self.amount) * (MUFFLE_RATE / self.rate).min(1.0);
            }
            if self.amount < 1e-3 {
                self.state[ch] = [x, x];
                return Some(x);
            }
            // The cutoff slides from the top of hearing down to MUFFLED_HZ on a log scale.
            let hz = 18_000.0 * (MUFFLED_HZ / 18_000.0).powf(self.amount);
            let a = 1.0 - (-std::f32::consts::TAU * hz / self.rate).exp();
            let st = &mut self.state[ch];
            st[0] += a * (x - st[0]);
            st[1] += a * (st[0] - st[1]);
            Some(st[1] * (1.0 - (1.0 - MUFFLED_GAIN) * self.amount))
        }
    }

    impl<S: Source> Source for Muffled<S> {
        fn current_span_len(&self) -> Option<usize> {
            self.inner.current_span_len()
        }
        fn channels(&self) -> rodio::ChannelCount {
            self.inner.channels()
        }
        fn sample_rate(&self) -> rodio::SampleRate {
            self.inner.sample_rate()
        }
        fn total_duration(&self) -> Option<std::time::Duration> {
            self.inner.total_duration()
        }
    }

    /// What a queued request carries: its level, its pitch as a playback speed, and its place left to right.
    #[derive(Clone, Copy)]
    pub struct Play {
        gain: f32,
        speed: f32,
        pan: f32,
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
        /// The variant each sound played last, so the next play picks another.
        last: Box<[u8; KEYS]>,
        /// The clock the limiter counts in: seconds since the audio opened.
        started: Instant,
        /// The warm-up is still to start (`warm_up` starts it once the world is ready, or after `WARM_LATEST`).
        warm_pending: bool,
        /// The muffle every play follows (f32 bits, 0 open to 1 under water), see `set_muffle`.
        muffle: Arc<AtomicU32>,
    }

    /// The latest the warm-up starts, in seconds after the audio opened, if the world is never ready.
    const WARM_LATEST: f32 = 25.0;

    impl Audio {
        /// Opens the default output device. A missing device is reported once on stderr and gives a silent `Audio`.
        /// With `prewarm`, every clip is rendered on a background thread once `warm_up` says the world is ready, so no
        /// sound waits for its first play.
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
            let sink_open = sink.is_some();
            Self {
                sink,
                limit: Limiter::new(),
                clips,
                rng: Rng::new(0x5EED_0A7D),
                last: Box::new([u8::MAX; KEYS]),
                started: Instant::now(),
                warm_pending: prewarm && sink_open,
                muffle: Arc::new(AtomicU32::new(0f32.to_bits())),
            }
        }

        /// Starts the clip warm-up on a background thread, once, when `ready` (the world's nearby chunks are in) or
        /// `WARM_LATEST` seconds after the audio opened. The warm-up renders about 800 clips (0.9 s of one core on the
        /// 4-core test box), so it waits until the world is loaded rather than competing with the chunk workers. A
        /// sound asked for before then is rendered on its first play, as without a warm-up.
        pub fn warm_up(&mut self, ready: bool) {
            if !self.warm_pending || !(ready || self.now() > WARM_LATEST) {
                return;
            }
            self.warm_pending = false;
            let warm = Arc::clone(&self.clips);
            // A background thread: the game never waits for it.
            let _ = std::thread::Builder::new()
                .name("sound-warm".into())
                .spawn(move || {
                    cache::warm(&warm);
                });
        }

        /// How muffled the world sounds, 0 (open air) to 1 (head under water). Every play, the ones already sounding
        /// too, eases to it over about a quarter second.
        pub fn set_muffle(&mut self, amount: f32) {
            self.muffle
                .store(amount.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }

        /// Asks for one sound at `gain`, the level of its category from the settings (0 to 1). The sound may start
        /// now, wait for a free voice, or be dropped by the limits; the caller does not wait on it. Nothing is asked
        /// for at a gain of 0, or with no device.
        pub fn play(&mut self, sound: Sound, gain: f32) {
            self.play_panned(sound, gain, 0.0);
        }

        /// As `play`, placed at `pan` from -1 (left) to 1 (right).
        pub fn play_panned(&mut self, sound: Sound, gain: f32, pan: f32) {
            if self.sink.is_none() || gain <= 0.0 {
                return;
            }
            let now = self.now();
            let play = Play {
                gain: gain * (1.0 - LEVEL_SPREAD * self.rng.unit()),
                speed: 1.0 + PITCH_SPREAD * self.rng.bipolar(),
                pan: pan.clamp(-1.0, 1.0),
            };
            let Self {
                sink,
                limit,
                clips,
                rng,
                last,
                muffle,
                ..
            } = self;
            limit.request(sound, play, now, &mut |s, p| {
                start(sink, clips, rng, last, muffle, s, p)
            });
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
                last,
                muffle,
                ..
            } = self;
            limit.pump(now, &mut |s, p| start(sink, clips, rng, last, muffle, s, p));
        }

        /// How many clips the background warm-up has made so far.
        pub fn warmed(&self) -> usize {
            self.clips.lock().map(|c| c.len()).unwrap_or(0)
        }

        /// Whether an output device is open.
        pub fn has_device(&self) -> bool {
            self.sink.is_some()
        }

        /// Adds a long-running stream (the music, `crate::music::stream`) straight to the mixer: outside the voice
        /// limits, the variation and the under-water muffle. False when there is no device.
        pub fn add_stream<S: Source + Send + 'static>(&self, source: S) -> bool {
            match self.sink.as_ref() {
                Some(sink) => {
                    sink.mixer().add(source);
                    true
                }
                None => false,
            }
        }

        fn now(&self) -> f32 {
            self.started.elapsed().as_secs_f32()
        }
    }

    /// Picks a variant of `sound`'s clip (not the one it played last) and adds it to the mixer at the play's level,
    /// pitch and pan.
    fn start(
        sink: &Option<MixerDeviceSink>,
        clips: &Shared,
        rng: &mut Rng,
        last: &mut [u8; KEYS],
        muffle: &Arc<AtomicU32>,
        sound: Sound,
        play: Play,
    ) {
        let Some(sink) = sink.as_ref() else {
            return;
        };
        let key = sound.key();
        // One of the other variants, at random: a pick in 0..n-1, moved past the last one.
        let n = cache::variants(sound);
        let mut variant = (rng.unit() * (n - 1) as f32) as u8 % (n - 1);
        if variant >= last[key] {
            variant += 1;
        }
        last[key] = variant;
        let clip = cache::fetch(clips, sound, variant);
        let channels = NonZero::new(2u16).expect("two channels");
        let rate = NonZero::new(RATE).expect("the sample rate is not zero");
        // The far side drops as the pan moves away from it and the near side stays full, so a centred sound plays at
        // full level on both sides, as the mono clips did.
        let (l, r) = ((1.0 - play.pan).min(1.0), (1.0 + play.pan).min(1.0));
        let mut samples: Vec<f32> = Vec::with_capacity(clip.len() * 2);
        for &x in clip.iter() {
            let x = cache::to_f32(x);
            samples.push(x * l);
            samples.push(x * r);
        }
        let source = SamplesBuffer::new(channels, rate, samples)
            .speed(play.speed)
            .amplify(play.gain.min(1.0));
        sink.mixer().add(Muffled::new(source, Arc::clone(muffle)));
    }
}
