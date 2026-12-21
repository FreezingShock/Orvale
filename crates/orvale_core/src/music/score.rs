//! How a track is written, and the arranger that turns it into notes.
//!
//! A track is a few short motifs and a list of sections. A section names its chords (one symbol a bar, `-` to hold
//! the last chord, `X,Y` for two chords in one bar), an optional melody line, and the textures that play under it:
//! a held pad, a low bass, a rolled piano chord, a slow broken-chord arpeggio, a soft pulse, sparse bells, a drone,
//! and an echo of the melody an octave up. The arranger plays those textures over the chords with a seeded
//! generator, so a track is the same piece every time it plays: the motifs are composed, the accompaniment is
//! performed from the chords. The melodies are original and written here by hand.

use super::theory::{self, Chord};
use super::Rng;
use terrane_core::terrain::Biome;

/// The instruments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inst {
    /// A soft felt piano: the main voice.
    Piano,
    /// A warm held pad with a slow swell.
    Pad,
    /// A round low bass under the pad.
    Bass,
    /// A small glassy bell, like a celesta.
    Bell,
}

/// One note of a performance: when it starts and how long it is held, in seconds, its key, its strength (0 to 1),
/// its instrument and its place left to right (-1 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub at: f32,
    pub len: f32,
    pub key: i32,
    pub vel: f32,
    pub inst: Inst,
    pub pan: f32,
}

/// Textures a section plays, as bit flags.
pub type Tex = u16;
/// The chord held on a slow-swelling pad.
pub const PAD: Tex = 1;
/// The chord's bass note, low and long.
pub const BASS: Tex = 1 << 1;
/// The chord rolled upward on the piano at its start, low bass to open upper tones.
pub const ROLL: Tex = 1 << 2;
/// A slow broken chord on the piano, with gaps.
pub const ARP: Tex = 1 << 3;
/// One soft chord tone on every beat, like a slow heartbeat.
pub const PULSE: Tex = 1 << 4;
/// Now and then a high chord tone on the bell.
pub const BELLS: Tex = 1 << 5;
/// The root and fifth held low through the whole section.
pub const DRONE: Tex = 1 << 6;
/// The melody's long notes come back an octave up on the bell, two beats later.
pub const ECHO: Tex = 1 << 7;
/// The melody plays on the bell instead of the piano.
pub const MEL_BELL: Tex = 1 << 8;
/// The melody plays an octave higher.
pub const MEL_HIGH: Tex = 1 << 9;

/// Part of the day, for which tracks fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Any,
    /// From dawn to dusk.
    Day,
    /// From dusk to dawn.
    Night,
    /// The first hours of light.
    Dawn,
}

/// Where and when a track may play.
#[derive(Clone, Copy, Debug)]
pub struct Fits {
    /// On the title screen.
    pub title: bool,
    /// In the world.
    pub world: bool,
    /// Only in creative (and spectator), where it is also preferred.
    pub creative: bool,
    pub when: When,
    /// The biomes it belongs to. Empty: any biome.
    pub biomes: &'static [Biome],
    /// Seasons (0 spring .. 3 winter) in which it fits anywhere.
    pub seasons: &'static [u32],
    /// It fits any biome while it rains.
    pub rain: bool,
    /// The dimensions it plays in (`Moment::realm`). Empty: the main world only. A track for another dimension
    /// ignores biomes there: the dimension is its place.
    pub realms: &'static [u32],
}

impl Fits {
    /// Fits anywhere in the world, any time.
    pub const WORLD: Fits = Fits {
        title: false,
        world: true,
        creative: false,
        when: When::Any,
        biomes: &[],
        seasons: &[],
        rain: false,
        realms: &[],
    };

    /// Plays in these dimensions instead of the main world.
    pub const fn realms(mut self, realms: &'static [u32]) -> Fits {
        self.realms = realms;
        self
    }

    /// From dawn to dusk only.
    pub const fn day(self) -> Fits {
        self.at(When::Day)
    }

    /// From dusk to dawn only.
    pub const fn night(self) -> Fits {
        self.at(When::Night)
    }

    /// At this part of the day only.
    pub const fn at(mut self, when: When) -> Fits {
        self.when = when;
        self
    }

    /// Belongs to these biomes (and is preferred there).
    pub const fn biomes(mut self, biomes: &'static [Biome]) -> Fits {
        self.biomes = biomes;
        self
    }

    /// Also fits anywhere in these seasons (0 spring .. 3 winter).
    pub const fn seasons(mut self, seasons: &'static [u32]) -> Fits {
        self.seasons = seasons;
        self
    }

    /// Also on the title screen.
    pub const fn title(mut self) -> Fits {
        self.title = true;
        self
    }
}

/// One section of a track.
#[derive(Clone, Copy, Debug)]
pub struct Sec {
    pub chords: &'static str,
    pub melody: &'static str,
    pub tex: Tex,
    /// Times the section plays in a row.
    pub reps: u8,
    /// Loudness, 0 to 1.
    pub level: f32,
}

/// A track.
#[derive(Clone, Copy, Debug)]
pub struct Track {
    pub title: &'static str,
    pub fits: Fits,
    pub bpm: f32,
    /// Beats in a bar.
    pub beats: u32,
    /// Beats between the arpeggio's notes.
    pub arp: f32,
    pub seed: u64,
    pub motifs: &'static [(&'static str, &'static str)],
    pub sections: &'static [Sec],
}

/// A chord sounding from `at` for `len` beats, from the start of its section.
struct Seg {
    at: f32,
    len: f32,
    chord: Chord,
}

/// Reads a section's chord line into segments, holding a chord across `-` bars. Errors name the bad symbol.
fn segments(line: &str, beats: f32) -> Result<(Vec<Seg>, usize), String> {
    let mut segs: Vec<Seg> = Vec::new();
    let mut bars = 0;
    for (bar, tok) in line.split_whitespace().enumerate() {
        bars += 1;
        let at = bar as f32 * beats;
        if tok == "-" {
            match segs.last_mut() {
                Some(s) => s.len += beats,
                None => return Err("a chord line starts with -".into()),
            }
            continue;
        }
        let parts: Vec<&str> = tok.split(',').collect();
        let each = beats / parts.len() as f32;
        for (i, p) in parts.iter().enumerate() {
            let chord = theory::chord(p).ok_or_else(|| format!("bad chord {p}"))?;
            segs.push(Seg {
                at: at + i as f32 * each,
                len: each,
                chord,
            });
        }
    }
    Ok((segs, bars))
}

/// The key of pitch class `pc` in the octave starting at `low`.
fn place(pc: i32, low: i32) -> i32 {
    low + (pc - low).rem_euclid(12)
}

/// Checks a track: its chords and melodies read, and no melody runs past its section. Used by the tests.
pub fn check(t: &Track) -> Result<(), String> {
    let motif = |n: &str| t.motifs.iter().find(|m| m.0 == n).map(|m| m.1);
    for (i, s) in t.sections.iter().enumerate() {
        let (_, bars) =
            segments(s.chords, t.beats as f32).map_err(|e| format!("{} §{i}: {e}", t.title))?;
        let line =
            theory::melody(s.melody, &motif).map_err(|e| format!("{} §{i}: {e}", t.title))?;
        let len: f32 = line.iter().map(|s| s.1).sum();
        let room = bars as f32 * t.beats as f32;
        if len > room + 1e-3 {
            return Err(format!(
                "{} §{i}: melody is {len} beats, the section {room}",
                t.title
            ));
        }
    }
    Ok(())
}

/// Seconds the last chord is left to ring after the final bar.
pub const RING_OUT: f32 = 7.0;

/// The notes of a performance of `t`, in start order, and its length in seconds (the last bar plus its ring-out).
/// Panics on a malformed track: the tests read every track with `check` first.
pub fn arrange(t: &Track) -> (Vec<Note>, f32) {
    let spb = 60.0 / t.bpm;
    let beats = t.beats as f32;
    let mut rng = Rng::new(t.seed);
    let motif = |n: &str| t.motifs.iter().find(|m| m.0 == n).map(|m| m.1);
    let mut out: Vec<Note> = Vec::new();
    let mut start = 0.0f32; // beats from the top
    let mut last_bar_notes = 0usize;
    let n_sections = t.sections.len();
    for (si, s) in t.sections.iter().enumerate() {
        let (segs, bars) = segments(s.chords, beats).expect("chords read");
        let line = theory::melody(s.melody, &motif).expect("melody reads");
        let room = bars as f32 * beats;
        for rep in 0..s.reps.max(1) {
            let last = si + 1 == n_sections && rep + 1 == s.reps.max(1);
            let lv = s.level;
            let push = |out: &mut Vec<Note>,
                        at_beats: f32,
                        len_beats: f32,
                        key: i32,
                        vel: f32,
                        inst: Inst,
                        pan: f32| {
                out.push(Note {
                    at: (start + at_beats) * spb,
                    len: len_beats * spb,
                    key,
                    vel: (vel * lv).clamp(0.0, 1.0),
                    inst,
                    pan,
                });
            };
            if last {
                last_bar_notes = out.len();
            }
            if s.tex & DRONE != 0 {
                if let Some(first) = segs.first() {
                    let r = place(first.chord.bass, 38);
                    push(&mut out, 0.0, room + 1.0, r, 0.55, Inst::Pad, -0.1);
                    push(&mut out, 0.0, room + 1.0, r + 7, 0.4, Inst::Pad, 0.1);
                }
            }
            for seg in &segs {
                let c = &seg.chord;
                if s.tex & PAD != 0 {
                    // Close voicing: the root in the third octave, every tone stacked above it.
                    let root = place(c.root, 48);
                    for (i, step) in c.tones.iter().enumerate() {
                        let pan = if i % 2 == 0 { -0.35 } else { 0.35 };
                        push(
                            &mut out,
                            seg.at,
                            seg.len + 0.5,
                            root + step,
                            0.5,
                            Inst::Pad,
                            pan,
                        );
                    }
                }
                if s.tex & BASS != 0 {
                    push(
                        &mut out,
                        seg.at,
                        seg.len,
                        place(c.bass, 36),
                        0.6,
                        Inst::Bass,
                        0.0,
                    );
                }
                if s.tex & ROLL != 0 {
                    // Low bass and its fifth, then the upper tones in the fourth octave, rolled upward.
                    let b = place(c.bass, 36);
                    let mut keys = vec![b, b + 7];
                    for step in c.tones.iter().skip(1) {
                        keys.push(place(c.root + step, 60));
                    }
                    keys.sort_unstable();
                    keys.dedup();
                    let roll = 0.09 / spb; // seconds between rolled notes, in beats
                    for (i, k) in keys.iter().enumerate() {
                        let vel = if i == 0 { 0.27 } else { 0.34 - 0.03 * i as f32 }
                            + 0.03 * rng.bipolar();
                        let pan = -0.2 + 0.4 * (i as f32 / keys.len().max(2) as f32);
                        push(
                            &mut out,
                            seg.at + i as f32 * roll,
                            seg.len,
                            *k,
                            vel,
                            Inst::Piano,
                            pan,
                        );
                    }
                }
                if s.tex & ARP != 0 {
                    // Chord tones over two octaves, played in a gentle up-and-back shape with gaps.
                    let root = place(c.root, 48);
                    let mut pool: Vec<i32> = c.tones.iter().map(|st| root + st).collect();
                    pool.push(root + 12);
                    pool.push(root + 12 + c.tones.get(1).copied().unwrap_or(7));
                    pool.sort_unstable();
                    pool.dedup();
                    const SHAPE: [usize; 8] = [0, 2, 1, 3, 2, 4, 3, 1];
                    let steps = (seg.len / t.arp).round() as usize;
                    for i in 0..steps {
                        if i > 0 && rng.unit() < 0.22 {
                            continue;
                        }
                        let k = pool[SHAPE[i % SHAPE.len()] % pool.len()];
                        let accent = if (i as f32 * t.arp) % beats < 1e-3 {
                            0.06
                        } else {
                            0.0
                        };
                        let vel = 0.22 + accent + 0.04 * rng.bipolar();
                        let pan = ((k - 60) as f32 / 30.0).clamp(-0.4, 0.4);
                        push(
                            &mut out,
                            seg.at + i as f32 * t.arp,
                            t.arp * 3.0,
                            k,
                            vel,
                            Inst::Piano,
                            pan,
                        );
                    }
                }
                if s.tex & PULSE != 0 {
                    let fifth = c
                        .tones
                        .iter()
                        .find(|&&st| st == 7)
                        .copied()
                        .unwrap_or(c.tones[0]);
                    let k = place(c.root + fifth, 60);
                    let n = seg.len.round() as usize;
                    for i in 0..n {
                        let vel = 0.15 + 0.02 * rng.bipolar();
                        push(&mut out, seg.at + i as f32, 1.0, k, vel, Inst::Piano, 0.15);
                    }
                }
                if s.tex & BELLS != 0 {
                    let n = seg.len.round() as usize;
                    for i in 0..n {
                        if rng.unit() < 0.16 {
                            let st = c.tones
                                [(rng.unit() * c.tones.len() as f32) as usize % c.tones.len()];
                            let k = place(c.root + st, 79);
                            let vel = 0.22 + 0.06 * rng.unit();
                            push(
                                &mut out,
                                seg.at + i as f32 + 0.5 * (rng.unit() < 0.3) as u8 as f32,
                                2.0,
                                k,
                                vel,
                                Inst::Bell,
                                0.5 * rng.bipolar(),
                            );
                        }
                    }
                }
            }
            // The melody: phrased by height and length, held a little past its written end as on a sustain pedal.
            let mut at = 0.0f32;
            let inst = if s.tex & MEL_BELL != 0 {
                Inst::Bell
            } else {
                Inst::Piano
            };
            let lift = if s.tex & MEL_HIGH != 0 { 12 } else { 0 };
            for &(key, len) in &line {
                if let Some(k) = key {
                    let k = k + lift;
                    let height = ((k - 64) as f32 / 18.0).clamp(-1.0, 1.0);
                    let down = if (at % beats) < 1e-3 { 0.05 } else { 0.0 };
                    let long = (len / 4.0).min(1.0) * 0.06;
                    let vel = 0.46 + 0.08 * height + down + long + 0.03 * rng.bipolar();
                    let held = (len * 1.25 + 0.3).min(len + 2.0);
                    let nudge = 0.02 * rng.bipolar() / spb; // a breath of rubato, in beats
                    push(
                        &mut out,
                        (at + nudge).max(0.0),
                        held,
                        k,
                        vel,
                        inst,
                        0.05 * rng.bipolar(),
                    );
                    if s.tex & ECHO != 0 && len >= 1.0 && at + 2.0 < room {
                        push(
                            &mut out,
                            at + 2.0,
                            len,
                            k + 12,
                            vel * 0.42,
                            Inst::Bell,
                            0.35,
                        );
                    }
                }
                at += len;
            }
            start += room;
        }
    }
    // The final chord rings out instead of stopping at the bar line.
    let end_beat = start;
    for n in &mut out[last_bar_notes..] {
        let ends = n.at + n.len;
        if ends >= end_beat * spb - 0.5 * beats * spb {
            n.len += RING_OUT * 0.6;
        }
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    (out, end_beat * spb + RING_OUT)
}
