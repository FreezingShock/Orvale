//! Clips made in code. Each sound is a few parts (sine tones, filtered noise bursts and grains) mixed from a seed, so
//! the game ships no sound files. Nothing here touches an audio device: it returns samples.
use std::f32::consts::TAU;

/// Samples per second of every clip. The mixer converts to the device's rate.
pub const RATE: u32 = 44_100;

/// One part of a sound.
pub enum Part {
    /// A sine tone that decays.
    Tone { hz: f32, gain: f32, decay: f32 },
    /// A burst of noise that decays. It is low-passed at `cutoff` Hz, or high-passed when `high` is set.
    Noise {
        gain: f32,
        decay: f32,
        cutoff: f32,
        high: bool,
    },
    /// `count` tiny clicks (grains), each a short burst of noise, scattered at random over `window` seconds. They
    /// make crunch, gravel and rustle.
    Grains {
        count: u32,
        gain: f32,
        decay: f32,
        cutoff: f32,
        window: f32,
    },
    /// A tone that sweeps from `from` Hz to `to` Hz over its decay, for menu opens and closes and drops.
    Chirp {
        from: f32,
        to: f32,
        gain: f32,
        decay: f32,
    },
    /// A tone that starts `at` seconds in, so a few of them make a chime or an arpeggio from one clip.
    Ping {
        at: f32,
        hz: f32,
        gain: f32,
        decay: f32,
    },
}

impl Part {
    /// About how many seconds this part lasts before it is quiet (six decay times, or the grains' window too).
    fn tail(&self) -> f32 {
        match *self {
            Part::Tone { decay, .. } | Part::Noise { decay, .. } => decay * 6.0,
            Part::Grains { decay, window, .. } => window + decay * 6.0 * 1.4,
            Part::Chirp { decay, .. } => decay * 6.0,
            Part::Ping { at, decay, .. } => at + decay * 6.0,
        }
    }
}

/// How long the slowest part of `parts` lasts, in seconds, before any random stretch.
pub fn tail(parts: &[Part]) -> f32 {
    parts.iter().map(Part::tail).fold(0.0_f32, f32::max)
}

/// A small xorshift generator. Enough for noise and variation, and the same seed always gives the same numbers.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // A zero state would stick at zero, so mix the seed in with a fixed odd constant.
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// A value in [-1, 1).
    pub fn bipolar(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }
    /// A value in [0, 1).
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Renders `parts` into samples in [-1, 1]. `gain_k` scales the level and `decay_k` the length of the whole sound.
///
/// Each clip varies from its seed, so no two sounds match: the pitch by up to 8% either way, the timbre (the filter
/// cutoffs) by about 25%, the length by 15%, and each part's level by 12%.
pub fn render(parts: &[Part], rng: &mut Rng, gain_k: f32, decay_k: f32) -> Vec<f32> {
    let pitch = 0.92 + 0.16 * rng.unit();
    let timbre = 0.8 + 0.45 * rng.unit();
    let stretch = decay_k * (0.85 + 0.3 * rng.unit());
    let n = (tail(parts) * stretch * RATE as f32) as usize;
    let mut out = vec![0.0_f32; n];
    for part in parts {
        let level = gain_k * (0.88 + 0.24 * rng.unit());
        match *part {
            Part::Tone { hz, gain, decay } => {
                let d = decay * stretch;
                let f = hz * pitch;
                for (i, s) in out.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    *s += gain * level * (TAU * f * t).sin() * (-t / d).exp() * attack(i);
                }
            }
            Part::Noise {
                gain,
                decay,
                cutoff,
                high,
            } => {
                let d = decay * stretch;
                let a = low_pass(cutoff * timbre * pitch);
                let mut low = 0.0_f32;
                for (i, s) in out.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    let x = rng.bipolar();
                    low += a * (x - low);
                    let y = if high { x - low } else { low };
                    *s += gain * level * y * (-t / d).exp() * attack(i);
                }
            }
            Part::Chirp {
                from,
                to,
                gain,
                decay,
            } => {
                let d = decay * stretch;
                let (f0, f1) = (from * pitch, to * pitch);
                let mut phase = 0.0_f32;
                for (i, s) in out.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    let f = f0 + (f1 - f0) * (t / d).min(1.0);
                    phase += TAU * f / RATE as f32;
                    *s += gain * level * phase.sin() * (-t / d).exp() * attack(i);
                }
            }
            Part::Ping {
                at,
                hz,
                gain,
                decay,
            } => {
                let d = decay * stretch;
                let f = hz * pitch;
                let start = (at * RATE as f32) as usize;
                for (i, s) in out.iter_mut().enumerate().skip(start) {
                    let t = (i - start) as f32 / RATE as f32;
                    *s += gain * level * (TAU * f * t).sin() * (-t / d).exp() * attack(i - start);
                }
            }
            Part::Grains {
                count,
                gain,
                decay,
                cutoff,
                window,
            } => {
                let a = low_pass(cutoff * timbre);
                for _ in 0..count {
                    let start = (rng.unit() * window * RATE as f32) as usize;
                    let amp = gain * level * (0.4 + 0.6 * rng.unit());
                    let d = decay * stretch * (0.6 + 0.8 * rng.unit());
                    let len = (d * 6.0 * RATE as f32) as usize;
                    let mut low = 0.0_f32;
                    for k in 0..len {
                        let i = start + k;
                        if i >= n {
                            break;
                        }
                        let t = k as f32 / RATE as f32;
                        let x = rng.bipolar();
                        low += a * (x - low);
                        out[i] += amp * (x - low) * (-t / d).exp() * attack(k);
                    }
                }
            }
        }
    }
    for s in &mut out {
        *s = s.clamp(-1.0, 1.0);
    }
    out
}

/// The one-pole low-pass coefficient for a cutoff in Hz.
fn low_pass(hz: f32) -> f32 {
    1.0 - (-TAU * hz / RATE as f32).exp()
}

/// A two-millisecond fade-in, so no sound starts with a click. `i` counts from the sound's own start.
fn attack(i: usize) -> f32 {
    (i as f32 / (0.002 * RATE as f32)).min(1.0)
}
