//! The chat's data: the log of lines, how long each line stays on screen, and the text the player is
//! typing with its history. Plain data and math, no window, so `cargo test` checks it.

use std::collections::VecDeque;

/// Seconds a line takes to fade in.
pub const FADE_IN: f32 = 0.2;
/// Seconds a line stays fully visible after it is written.
pub const HOLD: f32 = 8.0;
/// Seconds a line takes to fade out after `HOLD`.
pub const FADE_OUT: f32 = 1.0;
/// Lines kept in the log. The oldest go first.
pub const LOG_CAP: usize = 100;
/// Commands kept for Up and Down recall.
pub const HISTORY_CAP: usize = 50;

/// Where a line came from. It sets the tag shown before the text and its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The game speaking: a mode changed, a seed was set, a command answered.
    System,
    /// A command the player typed.
    Command,
    /// Something went wrong with a command. Says what and how to fix it.
    Error,
    /// A plain line the player typed.
    Player,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub kind: Kind,
    pub text: String,
    /// When the line was written, in seconds on the app's clock.
    pub at: f32,
    /// A place the line points to (a file path). The chat draws such a line coloured and underlined, and a click on it
    /// while the box is open asks the app to show that place.
    pub link: Option<String>,
}

/// The lines, oldest first.
#[derive(Default)]
pub struct Log {
    lines: VecDeque<Line>,
}

impl Log {
    pub fn push(&mut self, kind: Kind, text: impl Into<String>, at: f32) {
        self.push_line(kind, text.into(), at, None);
    }

    /// A line that points to `link` (see `Line::link`).
    pub fn push_link(&mut self, kind: Kind, text: impl Into<String>, link: String, at: f32) {
        self.push_line(kind, text.into(), at, Some(link));
    }

    fn push_line(&mut self, kind: Kind, text: String, at: f32, link: Option<String>) {
        if self.lines.len() == LOG_CAP {
            self.lines.pop_front();
        }
        self.lines.push_back(Line {
            kind,
            text,
            at,
            link,
        });
    }

    /// Drops every line. `/clear` uses it.
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    /// The last `n` lines, oldest first.
    pub fn recent(&self, n: usize) -> impl Iterator<Item = &Line> {
        let skip = self.lines.len().saturating_sub(n);
        self.lines.iter().skip(skip)
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

/// How visible a line is `age` seconds after it was written: 0 to 1. It fades in, holds, then fades out.
pub fn alpha(age: f32) -> f32 {
    if age.is_nan() || age < 0.0 {
        // Not yet written, or a clock that went backwards: not shown.
        0.0
    } else if age < FADE_IN {
        age / FADE_IN
    } else if age < HOLD {
        1.0
    } else if age < HOLD + FADE_OUT {
        1.0 - (age - HOLD) / FADE_OUT
    } else {
        0.0
    }
}

/// The line the player is typing, the cursor's place in the suggestions, and the history.
/// The cursor is always at the end: the box has no mid-line editing yet.
#[derive(Default)]
pub struct Typing {
    pub text: String,
    /// Lines sent before, oldest first, for Up and Down.
    pub history: Vec<String>,
    /// Which history line Up has reached, if any.
    back: Option<usize>,
    /// The suggestion highlighted in the list.
    pub selected: usize,
}

impl Typing {
    /// Start a new line with `prefill` in it: `""` for T, `"/"` for the slash.
    pub fn open(&mut self, prefill: &str) {
        self.text = prefill.to_string();
        self.back = None;
        self.selected = 0;
    }

    /// Add typed text. Control characters are dropped.
    pub fn type_text(&mut self, s: &str) {
        for c in s.chars().filter(|c| !c.is_control()) {
            self.text.push(c);
        }
        self.back = None;
        self.selected = 0;
    }

    pub fn backspace(&mut self) {
        self.text.pop();
        self.back = None;
        self.selected = 0;
    }

    /// Move the highlight by `delta` rows, wrapping at both ends. Does nothing with no rows.
    pub fn move_selection(&mut self, delta: i32, rows: usize) {
        if rows == 0 {
            return;
        }
        let n = rows as i32;
        self.selected = ((self.selected as i32 + delta).rem_euclid(n)) as usize;
    }

    /// Move the highlight by `delta` rows, stopping at the first and last row (the wheel). Does nothing with no rows.
    pub fn scroll_selection(&mut self, delta: i32, rows: usize) {
        if rows == 0 {
            return;
        }
        let last = rows as i32 - 1;
        self.selected = (self.selected as i32 + delta).clamp(0, last) as usize;
    }

    /// Replace the line with a suggestion's full text (Tab).
    pub fn accept(&mut self, insert: &str) {
        self.text = insert.to_string();
        self.back = None;
        self.selected = 0;
    }

    /// Take the line to run and clear the box. None when it is blank. The line goes to the history.
    pub fn submit(&mut self) -> Option<String> {
        let line = self.text.trim().to_string();
        self.text.clear();
        self.back = None;
        self.selected = 0;
        if line.is_empty() {
            return None;
        }
        if self.history.last() != Some(&line) {
            self.history.push(line.clone());
            if self.history.len() > HISTORY_CAP {
                self.history.remove(0);
            }
        }
        Some(line)
    }

    /// Up with no suggestions showing: the line before the one shown.
    pub fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        let i = match self.back {
            None => self.history.len() - 1,
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.back = Some(i);
        self.text = self.history[i].clone();
    }

    /// Down: the line after the one shown, or a blank line past the newest.
    pub fn history_down(&mut self) {
        match self.back {
            None => {}
            Some(i) if i + 1 < self.history.len() => {
                self.back = Some(i + 1);
                self.text = self.history[i + 1].clone();
            }
            Some(_) => {
                self.back = None;
                self.text.clear();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_fades_in_holds_and_fades_out() {
        assert_eq!(alpha(-1.0), 0.0);
        assert_eq!(alpha(0.0), 0.0);
        assert!((alpha(FADE_IN / 2.0) - 0.5).abs() < 1e-6);
        assert_eq!(alpha(1.0), 1.0);
        assert_eq!(alpha(HOLD - 0.01), 1.0);
        assert!((alpha(HOLD + FADE_OUT / 2.0) - 0.5).abs() < 1e-6);
        assert_eq!(alpha(HOLD + FADE_OUT + 1.0), 0.0);
        assert_eq!(alpha(f32::NAN), 0.0);
    }

    #[test]
    fn log_keeps_the_newest_lines_in_order() {
        let mut log = Log::default();
        for i in 0..(LOG_CAP + 5) {
            log.push(Kind::System, format!("line {i}"), i as f32);
        }
        assert_eq!(log.len(), LOG_CAP);
        let last: Vec<&str> = log.recent(2).map(|l| l.text.as_str()).collect();
        assert_eq!(last, vec!["line 103", "line 104"]);
        assert_eq!(log.recent(1000).count(), LOG_CAP);
        assert!(!log.is_empty());
    }

    #[test]
    fn submit_clears_and_skips_blank_lines() {
        let mut t = Typing::default();
        t.open("/");
        t.type_text("seed 7");
        assert_eq!(t.submit().as_deref(), Some("/seed 7"));
        assert!(t.text.is_empty());
        t.type_text("   ");
        assert_eq!(t.submit(), None);
    }

    #[test]
    fn history_walks_up_and_back_down() {
        let mut t = Typing::default();
        for line in ["/seed 1", "/tp 0 0 0", "/help"] {
            t.type_text(line);
            t.submit();
        }
        t.history_up();
        assert_eq!(t.text, "/help");
        t.history_up();
        assert_eq!(t.text, "/tp 0 0 0");
        t.history_up();
        t.history_up();
        assert_eq!(t.text, "/seed 1");
        t.history_down();
        t.history_down();
        assert_eq!(t.text, "/help");
        t.history_down();
        assert_eq!(t.text, "");
    }

    #[test]
    fn repeating_the_last_line_is_not_kept_twice() {
        let mut t = Typing::default();
        for _ in 0..2 {
            t.type_text("/help");
            t.submit();
        }
        assert_eq!(t.history, vec!["/help".to_string()]);
    }

    #[test]
    fn selection_wraps_both_ways() {
        let mut t = Typing::default();
        t.move_selection(-1, 3);
        assert_eq!(t.selected, 2);
        t.move_selection(1, 3);
        assert_eq!(t.selected, 0);
        t.move_selection(1, 0);
        assert_eq!(t.selected, 0);
    }

    #[test]
    fn control_characters_are_not_typed() {
        let mut t = Typing::default();
        t.type_text("a\u{8}b\t");
        assert_eq!(t.text, "ab");
        t.backspace();
        assert_eq!(t.text, "a");
    }
}
