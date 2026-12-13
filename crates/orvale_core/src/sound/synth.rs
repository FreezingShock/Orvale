//! Clips made in code. Each sound is a few parts (band-passed noise, pitch-drop thumps, crackle grains, sine tones)
//! mixed from a seed, so the game ships no sound files. Nothing here touches an audio device: it returns samples.
use std::f32::consts::TAU;

/// Samples per second of every clip. The mixer converts to the device's rate.
pub const RATE: u32 = 44_100;

/// One part of a sound.
pub enum Part {
    /// A sine tone that decays.
    Tone { hz: f32, gain: f32, decay: f32 },
    /// A tone that starts `at` seconds in, so a few of them make a chime or an arpeggio from one clip.
    Ping {
        at: f32,
        hz: f32,
        gain: f32,
        decay: f32,
    },
    /// A burst of band-passed noise around `hz` (sharpness `q`), starting `at` seconds in, rising over `rise` seconds
    /// and then decaying. Most real sounds are this: a footfall is a low band, a click a high one, a rustle a slow
    /// swell. It has no pitch of its own, so it never sounds like a beep.
    Band {
        at: f32,
        hz: f32,
        q: f32,
        gain: f32,
        rise: f32,
        decay: f32,
    },
    /// A body hitting something: a sine whose pitch drops fast from `from` to `to` Hz, starting `at` seconds in. Gives
    /// weight under a footstep or a landing without a clear note.
    Thump {
        at: f32,
        from: f32,
        to: f32,
        gain: f32,
        decay: f32,
    },
    /// `count` short band-passed clicks around `hz` (each one moved up to 40% either way), scattered over `window`
    /// seconds from `at`. Dense and sharp, it is snow crunch or gravel; sparse and bright, dry leaves or debris.
    Crackle {
        at: f32,
        count: u32,
        hz: f32,
        q: f32,
        gain: f32,
        decay: f32,
        window: f32,
    },
    /// A sine that glides from `from` to `to` Hz over `glide` seconds and wobbles by `wobble` (a fraction of its
    /// pitch) at `rate` Hz, starting `at`, rising over `rise` and decaying over `decay`. Birdsong is a few of these.
    Warble {
        at: f32,
        from: f32,
        to: f32,
        glide: f32,
        rate: f32,
        wobble: f32,
        gain: f32,
        rise: f32,
        decay: f32,
    },
    /// `count` short tone pulses at `hz`, `rate` of them a second, from `at`, each decaying over `decay`, the whole train
    /// fading from full to `tail` of its level. A cricket's chirp, a frog's croak, a woodpecker's drum.
    Pulses {
        at: f32,
        hz: f32,
        gain: f32,
        decay: f32,
        count: u32,
        rate: f32,
        tail: f32,
    },
    /// A bed of band-passed noise `length` seconds long under a sine window, so two copies started half a length apart
    /// add up to a steady level: wind, water, a cave's hum. A slow wave at `rate` Hz moves its level by `depth` (0 to
    /// 1) and its centre by a fifth as much, so it gusts and breathes rather than hisses.
    Bed {
        hz: f32,
        q: f32,
        gain: f32,
        length: f32,
        rate: f32,
        depth: f32,
    },
}

impl Part {
    /// About how many seconds this part lasts before it is quiet (six decay times, or the grains' window too).
    fn tail(&self) -> f32 {
        match *self {
            Part::Tone { decay, .. } => decay * 6.0,
            Part::Ping { at, decay, .. } | Part::Thump { at, decay, .. } => at + decay * 6.0,
            Part::Band {
                at, rise, decay, ..
            } => at + rise + decay * 6.0,
            Part::Crackle {
                at, decay, window, ..
            } => at + window + decay * 6.0 * 1.4,
            Part::Warble {
                at, rise, decay, ..
            } => at + rise + decay * 6.0,
            Part::Pulses {
                at,
                decay,
                count,
                rate,
                ..
            } => at + count as f32 / rate.max(1.0) + decay * 6.0,
            // A bed is not stretched: its length is what makes two copies join.
            Part::Bed { length, .. } => length,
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
    let bed = parts.iter().any(|p| matches!(p, Part::Bed { .. }));
    // A bed keeps its exact length (it must join the next copy), so its clip is not stretched.
    let n = if bed {
        (tail(parts) * RATE as f32) as usize
    } else {
        (tail(parts) * stretch * RATE as f32) as usize
    };
    let mut out = vec![0.0_f32; n];
    // How many samples a part of `secs` covers; a part stops there, not at the end of the clip.
    let span = |secs: f32| (secs * stretch * RATE as f32) as usize + 1;
    for part in parts {
        let level = gain_k * (0.88 + 0.24 * rng.unit());
        match *part {
            Part::Tone { hz, gain, decay } => {
                let d = decay * stretch;
                let f = hz * pitch;
                for (i, s) in out.iter_mut().enumerate().take(span(decay * 6.0)) {
                    let t = i as f32 / RATE as f32;
                    *s += gain * level * (TAU * f * t).sin() * (-t / d).exp() * attack(i);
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
                let len = span(decay * 6.0);
                for (i, s) in out.iter_mut().enumerate().skip(start).take(len) {
                    let t = (i - start) as f32 / RATE as f32;
                    *s += gain * level * (TAU * f * t).sin() * (-t / d).exp() * attack(i - start);
                }
            }
            Part::Band {
                at,
                hz,
                q,
                gain,
                rise,
                decay,
            } => {
                let d = decay * stretch;
                let r = rise * stretch;
                let start = (at * stretch * RATE as f32) as usize;
                let mut f = Svf::new(hz * timbre * pitch, q);
                let len = span(rise + decay * 6.0);
                for (i, s) in out.iter_mut().enumerate().skip(start).take(len) {
                    let t = (i - start) as f32 / RATE as f32;
                    let x = rng.bipolar();
                    *s += gain * level * f.band(x) * swell(t, r, d) * attack(i - start);
                }
            }
            Part::Thump {
                at,
                from,
                to,
                gain,
                decay,
            } => {
                let d = decay * stretch;
                let start = (at * stretch * RATE as f32) as usize;
                let (f0, f1) = (from * pitch, to * pitch);
                let mut phase = 0.0_f32;
                let len = span(decay * 6.0);
                for (i, s) in out.iter_mut().enumerate().skip(start).take(len) {
                    let t = (i - start) as f32 / RATE as f32;
                    // The pitch falls most of the way within the first fifth of the decay.
                    let f = f1 + (f0 - f1) * (-t / (0.2 * d)).exp();
                    phase += TAU * f / RATE as f32;
                    *s += gain * level * phase.sin() * (-t / d).exp() * attack(i - start);
                }
            }
            Part::Warble {
                at,
                from,
                to,
                glide,
                rate,
                wobble,
                gain,
                rise,
                decay,
            } => {
                let start = (at * stretch * RATE as f32) as usize;
                let (f0, f1) = (from * pitch, to * pitch);
                let (r, d, g) = (rise * stretch, decay * stretch, glide.max(1e-3) * stretch);
                let mut phase = 0.0_f32;
                for (i, s) in out
                    .iter_mut()
                    .enumerate()
                    .skip(start)
                    .take(span(rise + decay * 6.0))
                {
                    let t = (i - start) as f32 / RATE as f32;
                    let u = (t / g).min(1.0);
                    let f = (f0 + (f1 - f0) * u) * (1.0 + wobble * (TAU * rate * t).sin());
                    phase += TAU * f / RATE as f32;
                    *s += gain * level * phase.sin() * swell(t, r, d) * attack(i - start);
                }
            }
            Part::Pulses {
                at,
                hz,
                gain,
                decay,
                count,
                rate,
                tail,
            } => {
                let f = hz * pitch;
                let d = decay * stretch;
                let len = span(decay * 6.0);
                for k in 0..count {
                    let start = ((at + k as f32 / rate.max(1.0)) * stretch * RATE as f32) as usize;
                    let fade = 1.0 + (tail - 1.0) * k as f32 / count.max(2) as f32;
                    let amp = gain * level * fade * (0.8 + 0.2 * rng.unit());
                    for (i, s) in out.iter_mut().enumerate().skip(start).take(len) {
                        let t = (i - start) as f32 / RATE as f32;
                        *s += amp * (TAU * f * t).sin() * (-t / d).exp() * attack(i - start);
                    }
                }
            }
            Part::Bed {
                hz,
                q,
                gain,
                length,
                rate,
                depth,
            } => {
                let len = ((length * RATE as f32) as usize).min(out.len());
                let phase0 = rng.unit() * TAU;
                let centre = hz * timbre;
                let mut f = Svf::new(centre, q);
                for (i, s) in out.iter_mut().enumerate().take(len) {
                    let t = i as f32 / RATE as f32;
                    let wave = (TAU * rate * t + phase0).sin();
                    // Retune every 64 samples: the wave is slow, and the filter's maths is the costly part.
                    if i % 64 == 0 {
                        f.retune(centre * (1.0 + 0.2 * depth * wave), q);
                    }
                    // A sine window: two copies of unrelated noise half a length apart add up in power to a steady
                    // level (a Hann window would dip 3 dB where they cross).
                    let window = (std::f32::consts::PI * t / length).sin();
                    let amp = 1.0 - 0.5 * depth * (1.0 - wave);
                    *s += gain * level * f.band(rng.bipolar()) * window * amp;
                }
            }
            Part::Crackle {
                at,
                count,
                hz,
                q,
                gain,
                decay,
                window,
            } => {
                let base = (at * stretch * RATE as f32) as usize;
                for _ in 0..count {
                    let start = base + (rng.unit() * window * stretch * RATE as f32) as usize;
                    let amp = gain * level * (0.35 + 0.65 * rng.unit());
                    let d = decay * stretch * (0.6 + 0.8 * rng.unit());
                    let len = (d * 6.0 * RATE as f32) as usize;
                    let mut f = Svf::new(hz * timbre * (0.6 + 0.8 * rng.unit()), q);
                    for k in 0..len {
                        let i = start + k;
                        if i >= n {
                            break;
                        }
                        let t = k as f32 / RATE as f32;
                        let x = rng.bipolar();
                        out[i] += amp * f.band(x) * (-t / d).exp() * attack_short(k);
                    }
                }
            }
        }
    }
    if bed {
        for s in out.iter_mut() {
            *s = soft_limit(*s);
        }
    } else {
        finish(&mut out);
    }
    out
}

/// Rounds off a rendered clip: a soft limit instead of a hard clip (loud peaks bend rather than crack), an 8 ms fade at
/// the end so no clip stops with a click, and the silent tail cut off so the cache holds only what can be heard.
fn finish(out: &mut Vec<f32>) {
    for s in out.iter_mut() {
        *s = soft_limit(*s);
    }
    // Cut the tail where it stays 40 dB under the clip's own peak: the decays run six time constants, and the last of
    // them is far under anything else playing.
    let peak = out.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    let quiet = (peak * 0.01).max(1e-4);
    let keep = out
        .iter()
        .rposition(|s| s.abs() > quiet)
        .map_or(0, |i| i + 1);
    out.truncate(keep.max(1));
    let fade = ((0.008 * RATE as f32) as usize).min(out.len());
    let len = out.len();
    for k in 0..fade {
        out[len - 1 - k] *= k as f32 / fade as f32;
    }
}

/// Linear below 0.6, then bends smoothly towards 1, so a loud mix never clips hard.
fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.6;
    let a = x.abs();
    if a <= KNEE {
        x
    } else {
        let over = (a - KNEE) / (1.0 - KNEE);
        x.signum() * (KNEE + (1.0 - KNEE) * over.tanh())
    }
}

/// A rise over `rise` seconds (a smooth curve, not a ramp), then an exponential decay over `decay`.
fn swell(t: f32, rise: f32, decay: f32) -> f32 {
    if rise > 0.0 && t < rise {
        let u = t / rise;
        u * u * (3.0 - 2.0 * u)
    } else {
        (-(t - rise).max(0.0) / decay).exp()
    }
}

/// A state-variable filter (the trapezoidal form): stable at any cutoff, and its band output keeps the level of the
/// band, so a filtered burst has the same loudness whatever its centre.
struct Svf {
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
    /// Makes up for the power a narrow band removes: the square root of (half the rate / the bandwidth), capped.
    norm: f32,
    ic1: f32,
    ic2: f32,
}

impl Svf {
    fn new(hz: f32, q: f32) -> Self {
        let hz = hz.clamp(20.0, RATE as f32 * 0.45);
        let g = (std::f32::consts::PI * hz / RATE as f32).tan();
        let k = 1.0 / q.max(0.3);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let width = (hz * k).max(1.0);
        let norm = (0.5 * RATE as f32 / width).sqrt().min(40.0);
        Self {
            a1,
            a2,
            a3,
            k,
            norm,
            ic1: 0.0,
            ic2: 0.0,
        }
    }

    /// Moves the filter to a new centre and sharpness, keeping its state, so a sweep has no clicks.
    fn retune(&mut self, hz: f32, q: f32) {
        let next = Svf::new(hz, q);
        *self = Svf {
            ic1: self.ic1,
            ic2: self.ic2,
            ..next
        };
    }

    /// The band-passed sample, scaled so white noise comes out at about the same loudness whatever the band's centre
    /// and width: a part's `gain` is its level, not a guess against the filter.
    fn band(&mut self, x: f32) -> f32 {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        v1 * self.k * self.norm
    }
}

/// A quarter-millisecond fade-in for crackle grains: short enough to keep them sharp, long enough not to click.
fn attack_short(i: usize) -> f32 {
    (i as f32 / (0.00025 * RATE as f32)).min(1.0)
}

/// A two-millisecond fade-in, so no sound starts with a click. `i` counts from the sound's own start.
fn attack(i: usize) -> f32 {
    (i as f32 / (0.002 * RATE as f32)).min(1.0)
}
