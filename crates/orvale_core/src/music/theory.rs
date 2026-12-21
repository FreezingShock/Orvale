//! Note names, chord symbols and the small score text the tracks are written in.
//!
//! A note is a MIDI key: `C4` is 60, `A4` is 69 (440 Hz). A chord symbol is a root, a quality and an optional slash
//! bass: `Fmaj7`, `C#m9`, `Bbadd9`, `D/F#`, `Asus2`. A melody is a line of `note:beats` tokens, `r:beats` for a
//! rest, `|` as a bar line the reader skips, and `$A` (or `$A+12`, `$A-12`) to play a named motif from the track.

/// Hz of a MIDI key, fractional keys allowed (A4 = 69 = 440 Hz).
pub fn hz(key: f32) -> f32 {
    440.0 * 2f32.powf((key - 69.0) / 12.0)
}

/// The letter's key in octave -1 (C = 0 .. B = 11), the sharps minus flats after it, and how many bytes they took.
fn spell(s: &str) -> Option<(i32, i32, usize)> {
    let b = s.as_bytes();
    let base = match *b.first()? {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let mut shift = 0;
    let mut used = 1;
    while let Some(&c) = b.get(used) {
        match c {
            b'#' => shift += 1,
            b'b' => shift -= 1,
            _ => break,
        }
        used += 1;
    }
    Some((base, shift, used))
}

/// The pitch class (0 = C) of a letter and its accidentals, and how many bytes they took.
fn pitch_class(s: &str) -> Option<(i32, usize)> {
    let (base, shift, used) = spell(s)?;
    Some(((base + shift).rem_euclid(12), used))
}

/// The MIDI key of a note name such as `C4`, `F#3` or `Bb5`. Cb and B# cross the octave line: Cb4 is B3.
pub fn note(name: &str) -> Option<i32> {
    let (base, shift, used) = spell(name)?;
    let octave: i32 = name[used..].parse().ok()?;
    Some((octave + 1) * 12 + base + shift)
}

/// A chord: its root and bass as pitch classes, and its tones as steps up from the root (0 first).
#[derive(Clone, Debug, PartialEq)]
pub struct Chord {
    pub root: i32,
    pub bass: i32,
    pub tones: Vec<i32>,
}

/// The steps of each chord quality, from the root.
fn quality(q: &str) -> Option<&'static [i32]> {
    Some(match q {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "5" => &[0, 7],
        "sus2" => &[0, 2, 7],
        "sus4" => &[0, 5, 7],
        "add9" => &[0, 4, 7, 14],
        "madd9" => &[0, 3, 7, 14],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "69" => &[0, 4, 7, 9, 14],
        "7" => &[0, 4, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "m7" => &[0, 3, 7, 10],
        "7sus4" => &[0, 5, 7, 10],
        "9" => &[0, 4, 7, 10, 14],
        "maj9" => &[0, 4, 7, 11, 14],
        "m9" => &[0, 3, 7, 10, 14],
        "m11" => &[0, 3, 7, 10, 14, 17],
        "maj7#11" => &[0, 4, 7, 11, 18],
        _ => return None,
    })
}

/// Reads a chord symbol such as `Gmaj9`, `F#m7`, `Bbadd9` or `C/E`.
pub fn chord(sym: &str) -> Option<Chord> {
    let (head, slash) = match sym.split_once('/') {
        Some((h, b)) => (h, Some(b)),
        None => (sym, None),
    };
    let (root, used) = pitch_class(head)?;
    let tones = quality(&head[used..])?.to_vec();
    let bass = match slash {
        Some(b) => {
            let (pc, n) = pitch_class(b)?;
            if n != b.len() {
                return None;
            }
            pc
        }
        None => root,
    };
    Some(Chord { root, bass, tones })
}

/// One event of a melody line: a key (None for a rest) and its length in beats.
pub type Step = (Option<i32>, f32);

/// Reads a melody line. `motif` looks up `$name` tokens. Returns None (with the bad token) on a typo, so a test can
/// name it.
pub fn melody(
    line: &str,
    motif: &dyn Fn(&str) -> Option<&'static str>,
) -> Result<Vec<Step>, String> {
    let mut out = Vec::new();
    for tok in line.split_whitespace() {
        if tok == "|" {
            continue;
        }
        if let Some(rest) = tok.strip_prefix('$') {
            let (name, shift) = match rest.find(['+', '-']) {
                Some(i) => (
                    &rest[..i],
                    rest[i..].parse::<i32>().map_err(|_| tok.to_string())?,
                ),
                None => (rest, 0),
            };
            let body = motif(name).ok_or_else(|| format!("no motif {tok}"))?;
            for (k, beats) in melody(body, motif)? {
                out.push((k.map(|k| k + shift), beats));
            }
            continue;
        }
        let (n, d) = tok.split_once(':').ok_or_else(|| tok.to_string())?;
        let beats: f32 = d.parse().map_err(|_| tok.to_string())?;
        if beats.is_nan() || beats <= 0.0 {
            return Err(tok.to_string());
        }
        let key = if n == "r" {
            None
        } else {
            Some(note(n).ok_or_else(|| tok.to_string())?)
        };
        out.push((key, beats));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(note("C4"), Some(60));
        assert_eq!(note("A4"), Some(69));
        assert_eq!(note("F#3"), Some(54));
        assert_eq!(note("Bb2"), Some(46));
        assert_eq!(note("Cb4"), Some(59));
        assert!((hz(69.0) - 440.0).abs() < 1e-3);
    }

    #[test]
    fn chords() {
        let c = chord("Bbmaj7").unwrap();
        assert_eq!((c.root, c.bass), (10, 10));
        assert_eq!(c.tones, vec![0, 4, 7, 11]);
        let s = chord("D/F#").unwrap();
        assert_eq!((s.root, s.bass), (2, 6));
        assert!(chord("Hmaj7").is_none());
        assert!(chord("Cmaj13").is_none());
    }

    #[test]
    fn lines() {
        let m = |n: &str| if n == "A" { Some("C4:1 r:1") } else { None };
        let v = melody("$A | $A+12 D4:2", &m).unwrap();
        assert_eq!(
            v,
            vec![
                (Some(60), 1.0),
                (None, 1.0),
                (Some(72), 1.0),
                (None, 1.0),
                (Some(62), 2.0)
            ]
        );
        assert!(melody("Q4:1", &m).is_err());
        assert!(melody("$B", &m).is_err());
    }
}
