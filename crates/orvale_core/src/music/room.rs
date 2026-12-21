//! The room the music plays in, and the tape it is heard from.
//!
//! - **Reverb**: a feedback delay network (eight delay lines feeding each other through a mixing matrix, each with a
//!   gentle low-pass), a large soft hall of about five seconds. Most of the calm comes from here: notes bloom and
//!   linger after the hand has left them.
//! - **Tape**: a short delay whose length drifts very slowly, so the whole mix wavers in pitch by a couple of cents,
//!   as an old tape does, then a soft top end and a gentle limit that keeps every peak under 0.9.

use super::RATE;
use std::f32::consts::TAU;

const FS: f32 = RATE as f32;

/// Delay line lengths in samples: spread, unrelated lengths of about 50 to 90 ms.
const LENGTHS: [usize; 8] = [2203, 2459, 2683, 2909, 3163, 3407, 3613, 3851];

/// Seconds for the hall to fall by 60 dB.
pub const DECAY: f32 = 5.2;

pub struct Reverb {
    lines: Vec<Vec<f32>>,
    at: [usize; 8],
    gain: [f32; 8],
    lp: [f32; 8],
    damp: f32,
    pre: Vec<f32>,
    pre_at: usize,
    /// Low cut on the way in, so the bass does not muddy the hall.
    hp: f32,
    hp_k: f32,
}

impl Default for Reverb {
    fn default() -> Self {
        Self::new()
    }
}

impl Reverb {
    pub fn new() -> Self {
        let mut gain = [0.0; 8];
        for (g, &len) in gain.iter_mut().zip(LENGTHS.iter()) {
            *g = 10f32.powf(-3.0 * len as f32 / (DECAY * FS));
        }
        Reverb {
            lines: LENGTHS.iter().map(|&n| vec![0.0; n]).collect(),
            at: [0; 8],
            gain,
            lp: [0.0; 8],
            damp: 1.0 - (-TAU * 3_800.0 / FS).exp(),
            pre: vec![0.0; (0.03 * FS) as usize],
            pre_at: 0,
            hp: 0.0,
            hp_k: 1.0 - (-TAU * 180.0 / FS).exp(),
        }
    }

    /// One sample in, a stereo pair out.
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        // Pre-delay, then the low cut.
        let d = self.pre[self.pre_at];
        self.pre[self.pre_at] = x;
        self.pre_at = (self.pre_at + 1) % self.pre.len();
        self.hp += (d - self.hp) * self.hp_k;
        let input = d - self.hp;
        let mut sum = 0.0;
        for i in 0..8 {
            let s = self.lines[i][self.at[i]];
            self.lp[i] += (s - self.lp[i]) * self.damp;
            sum += self.lp[i];
        }
        // Householder mixing: every line hears every other, energy kept.
        let mix = sum * 0.25;
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..8 {
            let y = self.lp[i];
            let sign = if i % 3 == 0 { -1.0 } else { 1.0 };
            let at = self.at[i];
            self.lines[i][at] = input * sign + self.gain[i] * (y - mix);
            self.at[i] = (at + 1) % LENGTHS[i];
            if i % 2 == 0 {
                l += y;
            } else {
                r += y;
            }
        }
        (l * 0.3, r * 0.3)
    }
}

/// Samples in the tape's delay line.
const TAPE: usize = 1024;

pub struct Tape {
    buf: [Vec<f32>; 2],
    at: usize,
    t: f32,
    tone: [f32; 2],
    tone_k: f32,
}

impl Default for Tape {
    fn default() -> Self {
        Self::new()
    }
}

/// Where the soft limit starts to bend, and the most it gives.
const KNEE: f32 = 0.6;
const CEILING: f32 = 0.9;

/// A limit that leaves quiet signals alone and bends loud ones smoothly under `CEILING`.
#[inline]
pub fn soft_limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= KNEE {
        x
    } else {
        let room = CEILING - KNEE;
        x.signum() * (KNEE + room * ((a - KNEE) / room).tanh())
    }
}

impl Tape {
    pub fn new() -> Self {
        Tape {
            buf: [vec![0.0; TAPE], vec![0.0; TAPE]],
            at: 0,
            t: 0.0,
            tone: [0.0; 2],
            tone_k: 1.0 - (-TAU * 10_500.0 / FS).exp(),
        }
    }

    /// One stereo pair through the tape: wow, a soft top and the limit.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.buf[0][self.at] = l;
        self.buf[1][self.at] = r;
        // About 5 ms, drifting by well under a millisecond: two slow waves, never in step.
        self.t += 1.0 / FS;
        if self.t > 1000.0 {
            self.t -= 1000.0;
        }
        let delay =
            220.0 + 16.0 * (TAU * 0.29 * self.t).sin() + 7.0 * (TAU * 0.77 * self.t + 1.3).sin();
        let read = self.at as f32 + TAPE as f32 - delay;
        let i = read as usize;
        let fr = read - i as f32;
        let mut out = [0.0; 2];
        for (c, o) in out.iter_mut().enumerate() {
            let a = self.buf[c][i % TAPE];
            let b = self.buf[c][(i + 1) % TAPE];
            let x = a + (b - a) * fr;
            self.tone[c] += (x - self.tone[c]) * self.tone_k;
            *o = soft_limit(self.tone[c]);
        }
        self.at = (self.at + 1) % TAPE;
        (out[0], out[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hall_rings_then_fades() {
        let mut rv = Reverb::new();
        let mut early = 0.0f32;
        let mut late = 0.0f32;
        for n in 0..(FS as usize * 8) {
            let (l, r) = rv.tick(if n == 0 { 1.0 } else { 0.0 });
            assert!(l.is_finite() && r.is_finite());
            if n < FS as usize {
                early = early.max(l.abs().max(r.abs()));
            } else if n > FS as usize * 7 {
                late = late.max(l.abs().max(r.abs()));
            }
        }
        assert!(early > 0.005, "no reverb: {early}");
        assert!(
            late < early * 0.01,
            "reverb does not fade: {late} vs {early}"
        );
    }

    #[test]
    fn limit_bends_under_the_ceiling() {
        assert_eq!(soft_limit(0.3), 0.3);
        assert!(soft_limit(5.0) <= CEILING);
        assert!(soft_limit(-5.0) >= -CEILING);
        assert!(soft_limit(0.7) > 0.6 && soft_limit(0.7) < 0.7);
    }
}
