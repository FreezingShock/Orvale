//! Sound for the world: placing, breaking, walking and landing on blocks. Clips are made in `synth`, and this
//! module plays them through the default output device with rodio.
//!
//! If there is no output device (headless capture, CI, a machine with no sound card), `Audio::open` returns a
//! silent `Audio`, and every call does nothing. The game runs the same either way.
pub mod synth;

use rodio::{buffer::SamplesBuffer, DeviceSinkBuilder, MixerDeviceSink, Source};
use std::num::NonZero;
use terrane_core::registry::Material;

pub use synth::Kind;

pub struct Audio {
    /// The open output, or None when no device could be opened. Kept alive: dropping it stops the sound.
    sink: Option<MixerDeviceSink>,
    /// Counts the sounds played, so each one gets its own seed and sounds vary.
    count: u64,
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
        Self { sink, count: 0 }
    }

    /// Plays one sound for a block of this material. `gain` is the world-sound level from 0 to 1 (the master
    /// level times the effects level). Nothing plays at a gain of 0, or with no device.
    pub fn play(&mut self, material: Material, kind: Kind, gain: f32) {
        let Some(sink) = self.sink.as_ref() else {
            return;
        };
        if gain <= 0.0 {
            return;
        }
        self.count = self.count.wrapping_add(1);
        let samples = synth::clip(material, kind, self.count);
        let channels = NonZero::<u16>::MIN;
        let rate = NonZero::new(synth::RATE).expect("the sample rate is not zero");
        sink.mixer()
            .add(SamplesBuffer::new(channels, rate, samples).amplify(gain.min(1.0)));
    }
}
