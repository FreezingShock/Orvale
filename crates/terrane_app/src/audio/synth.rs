//! Procedural sounds for blocks. Each material is a few sine tones and filtered noise bursts, made in code when
//! played, so the game ships no sound files. Each sound picks a small random pitch, so repeats do not sound the same.
//! Nothing here touches an audio device: it returns samples, and `audio` plays them.
use std::f32::consts::TAU;
use terrane_core::registry::Material;

/// Samples per second of every clip. The mixer converts to the device's rate.
pub const RATE: u32 = 44_100;

/// What happened to the block: put down, broken, walked on, or landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Place,
    Break,
    Step,
    Land,
}

/// One part of a sound: a tone that decays, or a burst of noise that decays. A noise burst is low-passed at
/// `cutoff` Hz, or high-passed when `high` is set.
enum Part {
    Tone {
        hz: f32,
        gain: f32,
        decay: f32,
    },
    Noise {
        gain: f32,
        decay: f32,
        cutoff: f32,
        high: bool,
    },
}

/// The parts that make a material's sound, before the kind of event changes their level and length.
fn parts(m: Material) -> &'static [Part] {
    use Part::{Noise, Tone};
    match m {
        Material::Stone => &[
            Noise {
                gain: 0.5,
                decay: 0.05,
                cutoff: 3500.0,
                high: false,
            },
            Tone {
                hz: 180.0,
                gain: 0.4,
                decay: 0.09,
            },
        ],
        Material::Wood => &[
            Tone {
                hz: 320.0,
                gain: 0.5,
                decay: 0.10,
            },
            Tone {
                hz: 640.0,
                gain: 0.15,
                decay: 0.05,
            },
            Noise {
                gain: 0.15,
                decay: 0.02,
                cutoff: 6000.0,
                high: true,
            },
        ],
        Material::Earth => &[Noise {
            gain: 0.6,
            decay: 0.12,
            cutoff: 700.0,
            high: false,
        }],
        Material::Sand => &[Noise {
            gain: 0.35,
            decay: 0.10,
            cutoff: 2500.0,
            high: true,
        }],
        Material::Leaf | Material::Plant => &[Noise {
            gain: 0.3,
            decay: 0.16,
            cutoff: 4000.0,
            high: true,
        }],
        Material::Glass => &[
            Tone {
                hz: 2400.0,
                gain: 0.35,
                decay: 0.25,
            },
            Tone {
                hz: 3600.0,
                gain: 0.2,
                decay: 0.18,
            },
            Noise {
                gain: 0.1,
                decay: 0.01,
                cutoff: 8000.0,
                high: true,
            },
        ],
        Material::Metal => &[
            Tone {
                hz: 880.0,
                gain: 0.35,
                decay: 0.35,
            },
            Tone {
                hz: 1320.0,
                gain: 0.2,
                decay: 0.25,
            },
            Tone {
                hz: 2110.0,
                gain: 0.1,
                decay: 0.12,
            },
        ],
        Material::Water => &[
            Noise {
                gain: 0.5,
                decay: 0.22,
                cutoff: 2000.0,
                high: true,
            },
            Noise {
                gain: 0.3,
                decay: 0.3,
                cutoff: 500.0,
                high: false,
            },
        ],
    }
}

/// How loud and how long a kind of event is, as multipliers on the material's parts.
fn kind_scale(kind: Kind) -> (f32, f32) {
    match kind {
        Kind::Place => (0.6, 0.7),
        Kind::Break => (1.0, 1.0),
        Kind::Step => (0.45, 0.6),
        Kind::Land => (0.8, 1.0),
    }
}

/// A small xorshift generator. Enough for noise and pitch, and it makes each seed's sound repeatable.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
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
    fn bipolar(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }
    /// A value in [0, 1).
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// The samples of one sound, mono at `RATE`, in [-1, 1]. `seed` picks the random pitch and noise, so two
/// sounds with different seeds differ.
pub fn clip(m: Material, kind: Kind, seed: u64) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    // Pitch varies by up to 8% either way, so repeated breaks do not sound identical.
    let pitch = 0.92 + 0.16 * rng.unit();
    let (gain_k, decay_k) = kind_scale(kind);
    let parts = parts(m);
    // Long enough for the slowest part to fall to about 0.25% of its level (six decay times).
    let longest = parts
        .iter()
        .map(|p| match p {
            Part::Tone { decay, .. } | Part::Noise { decay, .. } => decay * decay_k,
        })
        .fold(0.0_f32, f32::max);
    let n = (longest * 6.0 * RATE as f32) as usize;
    let mut out = vec![0.0_f32; n];
    for part in parts {
        match *part {
            Part::Tone { hz, gain, decay } => {
                let d = decay * decay_k;
                let f = hz * pitch;
                for (i, s) in out.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    *s += gain * gain_k * (TAU * f * t).sin() * (-t / d).exp() * attack(i);
                }
            }
            Part::Noise {
                gain,
                decay,
                cutoff,
                high,
            } => {
                let d = decay * decay_k;
                // One-pole low-pass coefficient for the cutoff, at this clip's pitch.
                let a = 1.0 - (-TAU * cutoff * pitch / RATE as f32).exp();
                let mut low = 0.0_f32;
                for (i, s) in out.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    let x = rng.bipolar();
                    low += a * (x - low);
                    let y = if high { x - low } else { low };
                    *s += gain * gain_k * y * (-t / d).exp() * attack(i);
                }
            }
        }
    }
    for s in &mut out {
        *s = s.clamp(-1.0, 1.0);
    }
    out
}

/// A two-millisecond fade-in, so no sound starts with a click.
fn attack(i: usize) -> f32 {
    (i as f32 / (0.002 * RATE as f32)).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Material; 9] = [
        Material::Stone,
        Material::Wood,
        Material::Earth,
        Material::Sand,
        Material::Leaf,
        Material::Plant,
        Material::Glass,
        Material::Metal,
        Material::Water,
    ];

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|s| s * s).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn every_material_and_kind_makes_a_bounded_finite_clip() {
        for m in ALL {
            for k in [Kind::Place, Kind::Break, Kind::Step, Kind::Land] {
                let c = clip(m, k, 7);
                assert!(!c.is_empty(), "{m:?} {k:?} is empty");
                assert!(c.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
                assert!(rms(&c) > 0.0, "{m:?} {k:?} is silent");
            }
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_sound_and_another_seed_differs() {
        let a = clip(Material::Stone, Kind::Break, 3);
        assert_eq!(a, clip(Material::Stone, Kind::Break, 3));
        assert_ne!(a, clip(Material::Stone, Kind::Break, 4));
    }

    #[test]
    fn a_break_is_louder_than_a_step_and_glass_rings_longer_than_dirt() {
        assert!(
            rms(&clip(Material::Stone, Kind::Break, 1))
                > rms(&clip(Material::Stone, Kind::Step, 1))
        );
        assert!(
            clip(Material::Glass, Kind::Break, 1).len()
                > clip(Material::Earth, Kind::Break, 1).len()
        );
    }
}
