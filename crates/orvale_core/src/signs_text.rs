//! What is written on signs: four short lines per sign, kept in `saves/seed_<n>/signs.dat` next to `containers.dat`.
//!
//! Its own file, so the player save format does not change. Text, one sign per group, in position order, so the same
//! writing always gives the same bytes:
//!
//! ```text
//! ORVALE-SIGNS 1
//! sign 12 64 -3 oak_sign
//! line 0 Welcome to
//! line 1 Cairn Hollow
//! end
//! ```
//!
//! Only non-empty lines are written, and a sign with nothing written is not kept. Reading is strict: a bad line is an
//! error, and the caller keeps the damaged file rather than dropping its writing.

use crate::save::store::write_atomic;
use std::{collections::BTreeMap, fs, io, path::Path};

/// Lines on a sign.
pub const LINES: usize = 4;
/// Letters on a line. The board is 14 voxels wide; this many of the display face fit across it.
pub const MAX_CHARS: usize = 15;

/// A block cell.
pub type Pos = [i32; 3];

/// The four lines of one sign, and which block it is (its name, so the writing can be drawn the way the board faces
/// without asking the world).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignText {
    pub block: String,
    pub lines: [String; LINES],
}

impl SignText {
    pub fn is_blank(&self) -> bool {
        self.lines.iter().all(|l| l.trim().is_empty())
    }
}

/// Every written sign of a world, by cell.
pub type SignTexts = BTreeMap<Pos, SignText>;

/// Whether `c` may be typed on a sign: letters, digits, punctuation and the space. No control characters.
pub fn allowed(c: char) -> bool {
    c == ' ' || (!c.is_control() && !c.is_whitespace())
}

/// Appends typed text to `line`, dropping what is not allowed and what does not fit. Returns whether anything went in.
pub fn type_into(line: &mut String, text: &str) -> bool {
    let mut any = false;
    for c in text.chars().filter(|&c| allowed(c)) {
        if line.chars().count() >= MAX_CHARS {
            break;
        }
        line.push(c);
        any = true;
    }
    any
}

/// Stores `text` for the sign at `pos` (trailing spaces trimmed), or forgets the sign when nothing is written.
pub fn set(signs: &mut SignTexts, pos: Pos, mut text: SignText) {
    for l in &mut text.lines {
        *l = l
            .chars()
            .take(MAX_CHARS)
            .collect::<String>()
            .trim_end()
            .to_owned();
    }
    if text.is_blank() {
        signs.remove(&pos);
    } else {
        signs.insert(pos, text);
    }
}

pub const FILE: &str = "signs.dat";
const MAGIC: &str = "ORVALE-SIGNS";
const VERSION: u32 = 1;

/// Writes the signs as text.
pub fn encode(signs: &SignTexts) -> String {
    let mut out = format!("{MAGIC} {VERSION}\n");
    for (pos, t) in signs {
        if t.is_blank() {
            continue;
        }
        out.push_str(&format!(
            "sign {} {} {} {}\n",
            pos[0], pos[1], pos[2], t.block
        ));
        for (i, l) in t.lines.iter().enumerate() {
            if !l.is_empty() {
                out.push_str(&format!("line {i} {l}\n"));
            }
        }
    }
    out.push_str("end\n");
    out
}

fn num<T: std::str::FromStr>(field: Option<&str>, line: &str) -> Result<T, String> {
    field
        .and_then(|f| f.parse().ok())
        .ok_or_else(|| format!("bad number in `{line}`"))
}

/// Reads the text written by `encode`. A wrong header, a bad line, or a missing `end` is an error.
pub fn decode(text: &str) -> Result<SignTexts, String> {
    let mut lines = text.lines();
    let mut head = lines.next().ok_or("empty file")?.split(' ');
    if head.next() != Some(MAGIC) {
        return Err("not a signs file".into());
    }
    match head.next().and_then(|v| v.parse::<u32>().ok()) {
        Some(VERSION) => {}
        Some(v) if v > VERSION => return Err(format!("written by a newer Orvale (version {v})")),
        _ => return Err("unknown signs version".into()),
    }
    let mut out = SignTexts::new();
    let mut current: Option<(Pos, SignText)> = None;
    let mut ended = false;
    for line in lines {
        let mut f = line.splitn(3, ' ');
        match f.next() {
            Some("sign") => {
                if let Some((p, t)) = current.take() {
                    set(&mut out, p, t);
                }
                let mut f = line.split(' ').skip(1);
                let pos = [
                    num(f.next(), line)?,
                    num(f.next(), line)?,
                    num(f.next(), line)?,
                ];
                let block = f.next().ok_or_else(|| format!("no block in `{line}`"))?;
                if f.next().is_some() {
                    return Err(format!("extra fields in `{line}`"));
                }
                let known = crate::blocks::REGISTRY
                    .id_of(block)
                    .is_some_and(crate::signs::is_sign);
                if !known {
                    return Err(format!("`{block}` is not a sign: `{line}`"));
                }
                current = Some((
                    pos,
                    SignText {
                        block: block.to_owned(),
                        ..SignText::default()
                    },
                ));
            }
            Some("line") => {
                let (_, t) = current
                    .as_mut()
                    .ok_or_else(|| format!("line before a sign: `{line}`"))?;
                let i: usize = num(f.next(), line)?;
                let body = f.next().unwrap_or("");
                let slot = t
                    .lines
                    .get_mut(i)
                    .ok_or_else(|| format!("line {i} is not on a sign: `{line}`"))?;
                *slot = body.to_owned();
            }
            Some("end") => {
                ended = true;
                break;
            }
            _ => return Err(format!("unreadable line `{line}`")),
        }
    }
    if let Some((p, t)) = current.take() {
        set(&mut out, p, t);
    }
    if !ended {
        return Err("cut short (no end line)".into());
    }
    Ok(out)
}

/// Reads the file in `world_folder`. A missing file is no writing.
pub fn read(world_folder: &Path) -> Result<SignTexts, String> {
    match fs::read_to_string(world_folder.join(FILE)) {
        Ok(text) => decode(&text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(SignTexts::new()),
        Err(e) => Err(format!("could not be read ({e})")),
    }
}

/// Writes a world's signs only when they changed since the last write. A world that must not be written (a capture
/// run, or a save from a newer Orvale) is opened with `writable` false.
#[derive(Default)]
pub struct SignSaver {
    writable: bool,
    last: Option<(std::path::PathBuf, String)>,
}

impl SignSaver {
    pub fn open(&mut self, writable: bool) {
        self.writable = writable;
        self.last = None;
    }

    /// Returns whether a file was written.
    pub fn save(&mut self, world_folder: &Path, signs: &SignTexts) -> io::Result<bool> {
        if !self.writable {
            return Ok(false);
        }
        let body = encode(signs);
        if self
            .last
            .as_ref()
            .is_some_and(|(dir, last)| dir == world_folder && *last == body)
        {
            return Ok(false);
        }
        write_atomic(&world_folder.join(FILE), body.as_bytes())?;
        self.last = Some((world_folder.to_path_buf(), body));
        Ok(true)
    }
}

// ---- the box being typed in -----------------------------------------------------------------------------------------
/// A sign being written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignEdit {
    /// The sign's cell.
    pub cell: [i32; 3],
    /// What is typed so far (the block name rides along so it is saved with the writing).
    pub text: SignText,
    /// The line the caret is on, 0 to 3.
    pub line: usize,
}

impl SignEdit {
    /// Starts on the sign at `cell` (block `block`), with what it already says, and the caret on the first empty line
    /// (or the last one when all four are full).
    pub fn new(cell: [i32; 3], block: &str, existing: Option<&SignText>) -> SignEdit {
        let mut text = existing.cloned().unwrap_or_default();
        text.block = block.to_owned();
        let line = text
            .lines
            .iter()
            .position(|l| l.is_empty())
            .unwrap_or(LINES - 1);
        SignEdit { cell, text, line }
    }

    /// Typed characters go on the end of the current line.
    pub fn type_text(&mut self, s: &str) {
        type_into(&mut self.text.lines[self.line], s);
    }

    /// Backspace takes the last letter; on an empty line it goes up to the end of the line above.
    pub fn backspace(&mut self) {
        if self.text.lines[self.line].pop().is_none() && self.line > 0 {
            self.line -= 1;
        }
    }

    /// Enter: the next line. On the last line it is the end of writing (`true`).
    pub fn enter(&mut self) -> bool {
        if self.line + 1 < LINES {
            self.line += 1;
            false
        } else {
            true
        }
    }

    pub fn up(&mut self) {
        self.line = self.line.saturating_sub(1);
    }

    pub fn down(&mut self) {
        self.line = (self.line + 1).min(LINES - 1);
    }
}

#[cfg(test)]
mod edit_tests {
    use super::*;

    #[test]
    fn typing_enter_and_backspace_walk_the_four_lines() {
        let mut e = SignEdit::new([1, 2, 3], "oak_sign", None);
        e.type_text("Hello");
        assert!(!e.enter());
        e.type_text("there");
        e.backspace();
        assert_eq!(e.text.lines[1], "ther");
        for _ in 0..4 {
            e.backspace();
        }
        assert_eq!((e.line, e.text.lines[1].as_str()), (1, ""));
        e.backspace();
        assert_eq!(
            (e.line, e.text.lines[0].as_str()),
            (0, "Hello"),
            "up a line, nothing lost"
        );
        e.down();
        e.down();
        e.down();
        assert_eq!(e.line, 3);
        assert!(e.enter(), "Enter on the last line finishes");
    }

    #[test]
    fn it_opens_on_the_first_empty_line_of_what_is_there() {
        let old = SignText {
            block: "oak_sign".into(),
            lines: ["a".into(), "b".into(), String::new(), String::new()],
        };
        assert_eq!(SignEdit::new([0; 3], "oak_sign", Some(&old)).line, 2);
        let full = SignText {
            lines: ["a", "b", "c", "d"].map(str::to_owned),
            ..old
        };
        assert_eq!(SignEdit::new([0; 3], "oak_sign", Some(&full)).line, 3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(lines: [&str; 4]) -> SignText {
        let id = crate::signs::base_of(0);
        SignText {
            block: crate::blocks::def(id).expect("a sign").name.to_owned(),
            lines: lines.map(str::to_owned),
        }
    }

    #[test]
    fn a_round_trip_keeps_every_line_and_inner_spaces() {
        let mut s = SignTexts::new();
        set(
            &mut s,
            [12, 64, -3],
            text(["Welcome to", "", "Cairn  Hollow", "~ ~"]),
        );
        set(&mut s, [1, 2, 3], text(["", "x", "", ""]));
        assert_eq!(decode(&encode(&s)).unwrap(), s);
        assert_eq!(encode(&s), encode(&s.clone()));
    }

    #[test]
    fn a_fresh_world_folder_has_no_signs_and_a_written_file_reads_back() {
        let dir = std::env::temp_dir().join(format!("orvale_signs_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // Missing file = no writing, not an error.
        assert_eq!(read(&dir).unwrap(), SignTexts::new());
        // An empty world encodes to a valid file that decodes empty.
        assert_eq!(
            decode(&encode(&SignTexts::new())).unwrap(),
            SignTexts::new()
        );
        let mut s = SignTexts::new();
        set(&mut s, [5, 70, -9], text(["Hello", "", "", "bye"]));
        fs::write(dir.join(FILE), encode(&s)).unwrap();
        assert_eq!(read(&dir).unwrap(), s);
        // A cut-short file is reported, not silently loaded.
        let cut = encode(&s).replace("end\n", "");
        assert!(decode(&cut).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_blank_sign_is_forgotten() {
        let mut s = SignTexts::new();
        set(&mut s, [0, 0, 0], text(["hi", "", "", ""]));
        set(&mut s, [0, 0, 0], text(["  ", "", "", ""]));
        assert!(s.is_empty());
    }

    #[test]
    fn typing_stops_at_the_line_length_and_drops_control_characters() {
        let mut l = String::new();
        type_into(&mut l, "abc\n\tdef");
        assert_eq!(l, "abcdef");
        type_into(&mut l, "0123456789ABCDEFGH");
        assert_eq!(l.chars().count(), MAX_CHARS);
        assert!(!type_into(&mut l, "z"), "a full line takes nothing");
    }

    #[test]
    fn a_damaged_file_is_an_error_not_an_empty_world() {
        let name = text(["", "", "", ""]).block;
        assert!(decode(&format!(
            "ORVALE-SIGNS 1\nsign 1 2 3 {name}\nline 9 x\nend\n"
        ))
        .is_err());
        assert!(decode(&format!("ORVALE-SIGNS 1\nsign 1 2 3 {name}\nline 0 x\n")).is_err());
        assert!(decode("ORVALE-SIGNS 1\nsign 1 2 3 stone\nline 0 x\nend\n").is_err());
        assert!(decode("ORVALE-SIGNS 2\nend\n").is_err());
        assert!(decode("ORVALE-CONTAINERS 1\nend\n").is_err());
    }
}
