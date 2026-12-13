//! The instruments, and the performer that plays a track's notes on them.
//!
//! Everything is made in code, a block of samples at a time:
//! - **Piano**: a soft felt piano. Each note is a set of damped resonators, one per partial (overtone), slightly
//!   stretched as real strings are, the low partials doubled by a second string a hair out of tune so the tone beats
//!   and decays in two stages. A soft note has fewer high partials, and every voice runs through a gentle low-pass, so
//!   the sound is felt, never a bright attack. A resonator costs two multiplies a sample and needs no sine call.
//! - **Pad**: three slightly detuned soft-saw oscillators read from one small table, through a low-pass that drifts
//!   slowly, with a swell of seconds in and out.
//! - **Bass**: the same engine with a rounder table, lower and slower.
//! - **Bell**: a few near-harmonic damped partials, like a small celesta.

use super::score::{Inst, Note};
use super::theory::hz;
use super::RATE;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// Frames rendered at a time. Notes start on a block boundary (1.5 ms apart), finer than any player's hands.
pub const BLOCK: usize = 64;

const FS: f32 = RATE as f32;

/// Samples in each oscillator table.
const TABLE: usize = 2048;

/// Seconds for a value to fall by 60 dB, as a per-sample factor.
fn t60(seconds: f32) -> f32 {
    (-6.907_755 / (seconds.max(0.005) * FS)).exp()
}

/// A damped resonator: rings as a decaying sine from the moment it is struck.
#[derive(Clone, Copy, Default)]
struct Mode {
    cw: f32,
    r: f32,
    c: f32,
    d: f32,
    y1: f32,
    y2: f32,
}

impl Mode {
    /// Struck at amplitude `a`, starting from zero (no click), at `f` Hz, with the given per-sample decay.
    fn new(f: f32, a: f32, r: f32) -> Self {
        let w = TAU * f / FS;
        let cw = w.cos();
        // y[-1] and y[-2] of a A·r^n·sin(wn) that is 0 at n = 0.
        let y1 = a / r * (-w).sin();
        let y2 = a / (r * r) * (-2.0 * w).sin();
        Mode {
            cw,
            r,
            c: 2.0 * r * cw,
            d: r * r,
            y1,
            y2,
        }
    }

    /// Changes the decay without a jump in level.
    fn damp(&mut self, r: f32) {
        if r < self.r {
            // Keep the last sample, and set the one before it as the new decay would have had it.
            self.y2 *= self.r / r;
            self.r = r;
            self.c = 2.0 * r * self.cw;
            self.d = r * r;
        }
    }

    #[inline]
    fn tick(&mut self) -> f32 {
        let y = self.c * self.y1 - self.d * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// The most partials a piano or bell note keeps.
const MODES: usize = 14;

/// A voice built from struck resonators: the piano and the bell.
struct Struck {
    modes: [Mode; MODES],
    n: usize,
    /// The soft attack, rising to 1.
    env: f32,
    attack_k: f32,
    /// The felt: a one-pole low-pass.
    lp: f32,
    lp_k: f32,
    /// Samples until the damper falls; then the release decay.
    off_in: i64,
    release: f32,
    /// Samples left before the voice is surely silent.
    life: i64,
    /// The felt hammer's soft knock: a few milliseconds of noise under the tone, and its decay per sample.
    knock: f32,
    knock_k: f32,
    noise: u32,
}

impl Struck {
    fn piano(key: i32, vel: f32, len: f32) -> Self {
        let f0 = hz(key as f32);
        // Low strings ring longer than high ones.
        let ring = (16.0 * 2f32.powf(-(key as f32 - 36.0) / 20.0)).clamp(2.2, 16.0);
        let stretch = 0.000_15 * 2f32.powf((key as f32 - 60.0) / 24.0);
        let tilt = 2.3 - 1.0 * vel; // soft notes lose their upper partials
        let mut modes = [Mode::default(); MODES];
        let mut n = 0;
        let mut total = 0.0;
        for p in 1..=10usize {
            let pf = p as f32;
            let f = f0 * pf * (1.0 + stretch * pf * pf).sqrt();
            if f > 9_000.0 || n + 2 > MODES {
                break;
            }
            // The hammer strikes about a seventh of the way along: that partial is weak.
            let hammer = (PI * pf / 7.3).sin().abs() * 0.85 + 0.15;
            let a = hammer / pf.powf(tilt);
            let decay = ring / (1.0 + 0.45 * (pf - 1.0));
            modes[n] = Mode::new(f, a, t60(decay));
            n += 1;
            total += a;
            if p <= 3 {
                // The second string: a little sharp, dying sooner, so the tone beats and falls in two stages.
                let cents = 0.8 + 0.3 * pf;
                modes[n] = Mode::new(f * 2f32.powf(cents / 1200.0), a * 0.55, t60(decay * 0.3));
                n += 1;
                total += a * 0.55;
            }
        }
        let gain = vel / total.max(1e-6);
        for m in &mut modes[..n] {
            m.y1 *= gain;
            m.y2 *= gain;
        }
        let cutoff = 1_600.0 + 5_200.0 * vel * vel + f0 * 1.5;
        Struck {
            modes,
            n,
            env: 0.0,
            attack_k: 1.0 - (-1.0 / (0.004 * FS)).exp(),
            lp: 0.0,
            lp_k: 1.0 - (-TAU * cutoff / FS).exp(),
            off_in: (len * FS) as i64,
            release: if key < 48 { 1.2 } else { 0.7 },
            life: ((ring * 1.1).max(len + 1.5) * FS) as i64,
            knock: 0.07 * vel * vel,
            knock_k: t60(0.035),
            noise: (key as u32).wrapping_mul(0x9E37_79B9) | 1,
        }
    }

    fn bell(key: i32, vel: f32, len: f32) -> Self {
        let f0 = hz(key as f32);
        const PARTS: [(f32, f32, f32); 5] = [
            (1.0, 1.0, 3.4),
            (2.0, 0.28, 1.6),
            (3.0, 0.1, 0.9),
            (4.07, 0.07, 0.55),
            (5.9, 0.025, 0.35),
        ];
        let mut modes = [Mode::default(); MODES];
        let mut n = 0;
        let mut total = 0.0;
        for (ratio, a, decay) in PARTS {
            let f = f0 * ratio;
            if f > 12_000.0 {
                break;
            }
            let decay = decay * (1.0 - (key as f32 - 72.0) / 60.0).clamp(0.5, 1.3);
            modes[n] = Mode::new(f, a, t60(decay));
            total += a;
            n += 1;
        }
        let gain = vel / total;
        for m in &mut modes[..n] {
            m.y1 *= gain;
            m.y2 *= gain;
        }
        Struck {
            modes,
            n,
            env: 0.0,
            attack_k: 1.0 - (-1.0 / (0.002 * FS)).exp(),
            lp: 0.0,
            lp_k: 1.0 - (-TAU * 7_000.0 / FS).exp(),
            off_in: ((len + 2.0) * FS) as i64,
            release: 1.0,
            life: (4.0f32.max(len + 3.0) * FS) as i64,
            knock: 0.0,
            knock_k: 0.0,
            noise: 1,
        }
    }

    fn render(&mut self, out: &mut [f32]) {
        if self.off_in <= 0 && self.off_in > -(out.len() as i64) {
            let r = t60(self.release);
            for m in &mut self.modes[..self.n] {
                m.damp(r);
            }
            self.life = self.life.min((self.release * 1.1 * FS) as i64);
        }
        for o in out.iter_mut() {
            let mut s = 0.0;
            for m in &mut self.modes[..self.n] {
                s += m.tick();
            }
            if self.knock > 1e-5 {
                // xorshift noise, low-passed with the tone below
                self.noise ^= self.noise << 13;
                self.noise ^= self.noise >> 17;
                self.noise ^= self.noise << 5;
                s += self.knock * ((self.noise >> 8) as f32 / 8_388_608.0 - 1.0);
                self.knock *= self.knock_k;
            }
            self.env += (1.0 - self.env) * self.attack_k;
            self.lp += (s * self.env - self.lp) * self.lp_k;
            *o = self.lp;
        }
        self.off_in -= out.len() as i64;
        self.life -= out.len() as i64;
    }

    /// Lets the note go now, fast: used when too many notes sound at once.
    fn choke(&mut self) {
        self.release = 0.12;
        self.off_in = 0;
    }
}

/// The oscillator tables, made once.
struct Tables {
    soft_saw: Vec<f32>,
    round: Vec<f32>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let make = |amp: &dyn Fn(usize) -> f32, parts: usize| {
            let mut t = vec![0.0f32; TABLE + 1];
            for (i, v) in t.iter_mut().enumerate() {
                let ph = TAU * i as f32 / TABLE as f32;
                *v = (1..=parts).map(|n| amp(n) * (ph * n as f32).sin()).sum();
            }
            let peak = t.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            t.iter_mut().for_each(|v| *v /= peak);
            t
        };
        Tables {
            soft_saw: make(&|n| (1.0 / n as f32) * (-(n as f32) / 7.0).exp(), 24),
            round: make(&|n| [1.0, 0.22, 0.06][n - 1], 3),
        }
    })
}

/// A swelling voice: the pad and the bass.
struct Swell {
    table: &'static [f32],
    phase: [f32; 3],
    inc: [f32; 3],
    osc: usize,
    gain: f32,
    /// Samples since the start, the sample the release begins, and the swell times in samples.
    t: i64,
    off_at: i64,
    attack: f32,
    release: f32,
    lp: [f32; 2],
    cutoff: f32,
    lfo: f32,
    lfo_inc: f32,
    /// The level when the release began.
    held: f32,
}

impl Swell {
    fn pad(key: i32, vel: f32, len: f32, seed: u32) -> Self {
        let f = hz(key as f32);
        let detune = [-6.0f32, 0.0, 6.5];
        let mut inc = [0.0; 3];
        let mut phase = [0.0; 3];
        for i in 0..3 {
            inc[i] = f * 2f32.powf(detune[i] / 1200.0) / FS * TABLE as f32;
            phase[i] = ((seed
                .wrapping_mul(2_654_435_761)
                .wrapping_add(i as u32 * 40_503))
                % TABLE as u32) as f32;
        }
        Swell {
            table: &tables().soft_saw,
            phase,
            inc,
            osc: 3,
            gain: 0.055 * vel,
            t: 0,
            off_at: (len * FS) as i64,
            attack: 3.2 * FS,
            release: 4.5 * FS,
            lp: [0.0; 2],
            cutoff: 900.0 + 900.0 * vel + f * 0.6,
            lfo: (seed % 628) as f32 / 100.0,
            lfo_inc: TAU * 0.07 / FS * BLOCK as f32,
            held: 0.0,
        }
    }

    fn bass(key: i32, vel: f32, len: f32) -> Self {
        let f = hz(key as f32);
        Swell {
            table: &tables().round,
            phase: [0.0; 3],
            inc: [f / FS * TABLE as f32, 0.0, 0.0],
            osc: 1,
            gain: 0.2 * vel,
            t: 0,
            off_at: (len * FS) as i64,
            attack: 1.4 * FS,
            release: 3.0 * FS,
            lp: [0.0; 2],
            cutoff: 500.0,
            lfo: 0.0,
            lfo_inc: 0.0,
            held: 0.0,
        }
    }

    /// The swell's level at sample `t`: a raised-cosine rise, and a smooth fall after the release.
    #[inline]
    fn level(&mut self, t: i64) -> f32 {
        if t < self.off_at {
            let x = (t as f32 / self.attack).min(1.0);
            self.held = 0.5 - 0.5 * (PI * x).cos();
            self.held
        } else {
            let x = ((t - self.off_at) as f32 / self.release).min(1.0);
            self.held * (0.5 + 0.5 * (PI * x).cos())
        }
    }

    fn done(&self) -> bool {
        self.t >= self.off_at + self.release as i64
    }

    fn render(&mut self, out: &mut [f32]) {
        // The filter drifts a little, once a block.
        self.lfo += self.lfo_inc;
        let hz = self.cutoff * (1.0 + 0.18 * self.lfo.sin());
        let k = 1.0 - (-TAU * hz / FS).exp();
        let tab = self.table;
        let n = TABLE as f32;
        for o in out.iter_mut() {
            let mut s = 0.0;
            for i in 0..self.osc {
                let p = self.phase[i];
                let j = p as usize;
                let fr = p - j as f32;
                s += tab[j] + (tab[j + 1] - tab[j]) * fr;
                let mut q = p + self.inc[i];
                if q >= n {
                    q -= n;
                }
                self.phase[i] = q;
            }
            let lvl = self.level(self.t);
            self.t += 1;
            let x = s * self.gain * lvl;
            self.lp[0] += (x - self.lp[0]) * k;
            self.lp[1] += (self.lp[0] - self.lp[1]) * k;
            *o = self.lp[1];
        }
    }

    fn choke(&mut self) {
        if self.t < self.off_at {
            self.level(self.t);
            self.off_at = self.t;
        }
        self.release = self.release.min(0.3 * FS);
    }
}

enum Body {
    Struck(Struck),
    Swell(Swell),
}

struct Voice {
    body: Body,
    pan_l: f32,
    pan_r: f32,
    /// How much of the voice goes to the reverb.
    send: f32,
    age: u32,
}

impl Voice {
    fn new(n: &Note, id: u32) -> Self {
        let (body, send) = match n.inst {
            Inst::Piano => (Body::Struck(Struck::piano(n.key, n.vel, n.len)), 0.5),
            Inst::Bell => (Body::Struck(Struck::bell(n.key, n.vel, n.len)), 0.8),
            Inst::Pad => (Body::Swell(Swell::pad(n.key, n.vel, n.len, id)), 0.65),
            Inst::Bass => (Body::Swell(Swell::bass(n.key, n.vel, n.len)), 0.2),
        };
        // Equal-power pan.
        let a = (n.pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
        Voice {
            body,
            pan_l: a.cos() * std::f32::consts::SQRT_2,
            pan_r: a.sin() * std::f32::consts::SQRT_2,
            send,
            age: 0,
        }
    }

    fn done(&self) -> bool {
        match &self.body {
            Body::Struck(s) => s.life <= 0,
            Body::Swell(s) => s.done(),
        }
    }
}

/// The most notes that sound at once. Past it the oldest is let go quickly.
pub const VOICES: usize = 48;

/// Plays one track's notes: dry stereo out, plus a mono send for the reverb.
pub struct Performer {
    notes: Vec<Note>,
    next: usize,
    /// Samples since the start.
    pos: u64,
    length: u64,
    voices: Vec<Voice>,
    scratch: [f32; BLOCK],
    started: u32,
}

impl Performer {
    pub fn new(notes: Vec<Note>, seconds: f32) -> Self {
        Performer {
            notes,
            next: 0,
            pos: 0,
            length: (seconds * FS) as u64,
            voices: Vec::with_capacity(VOICES + 8),
            scratch: [0.0; BLOCK],
            started: 0,
        }
    }

    /// Whether the track has played out, ring-out included.
    pub fn done(&self) -> bool {
        self.pos >= self.length && self.voices.is_empty()
    }

    /// Seconds played.
    pub fn elapsed(&self) -> f32 {
        self.pos as f32 / FS
    }

    /// Notes sounding now.
    pub fn sounding(&self) -> usize {
        self.voices.len()
    }

    /// Adds one block (at most `BLOCK` frames) of the track to `l`, `r` and `send`.
    pub fn render(&mut self, l: &mut [f32], r: &mut [f32], send: &mut [f32]) {
        let n = l.len().min(BLOCK);
        let end = self.pos + n as u64;
        while self.next < self.notes.len() && (self.notes[self.next].at * FS) as u64 <= end {
            let note = self.notes[self.next];
            self.next += 1;
            if self.voices.len() >= VOICES {
                // Let the oldest sounding note go fast.
                if let Some(v) = self.voices.iter_mut().max_by_key(|v| v.age) {
                    match &mut v.body {
                        Body::Struck(s) => s.choke(),
                        Body::Swell(s) => s.choke(),
                    }
                    v.age = 0;
                }
            }
            self.started = self.started.wrapping_add(1);
            self.voices.push(Voice::new(&note, self.started));
        }
        let buf = &mut self.scratch[..n];
        for v in &mut self.voices {
            match &mut v.body {
                Body::Struck(s) => s.render(buf),
                Body::Swell(s) => s.render(buf),
            }
            for i in 0..n {
                let x = buf[i];
                l[i] += x * v.pan_l;
                r[i] += x * v.pan_r;
                send[i] += x * v.send;
            }
            v.age += 1;
        }
        self.voices.retain(|v| !v.done());
        self.pos = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(inst: Inst, key: i32, secs: f32) -> Vec<f32> {
        let note = Note {
            at: 0.0,
            len: 1.0,
            key,
            vel: 0.6,
            inst,
            pan: 0.0,
        };
        let mut p = Performer::new(vec![note], secs);
        let frames = (secs * FS) as usize;
        let mut out = vec![0.0; frames];
        let mut r = vec![0.0; frames];
        let mut s = vec![0.0; frames];
        let mut i = 0;
        while i < frames {
            let n = BLOCK.min(frames - i);
            p.render(&mut out[i..i + n], &mut r[i..i + n], &mut s[i..i + n]);
            i += n;
        }
        out
    }

    #[test]
    fn every_instrument_sounds_and_settles() {
        for (inst, key) in [
            (Inst::Piano, 60),
            (Inst::Piano, 36),
            (Inst::Bell, 84),
            (Inst::Pad, 57),
            (Inst::Bass, 40),
        ] {
            let x = one(inst, key, 9.0);
            let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "{inst:?} not finite");
            assert!(peak > 0.01 && peak < 1.0, "{inst:?} peak {peak}");
            // It starts from silence: no click on the first sample.
            assert!(x[0].abs() < 1e-3, "{inst:?} clicks");
            let tail = x[x.len() - 2000..]
                .iter()
                .fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(
                tail < peak * 0.05,
                "{inst:?} still loud at the end: {tail} of {peak}"
            );
        }
    }
}
