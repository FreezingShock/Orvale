//! The 16-colour chat palette, the single source of colour for tooltips, stat names, rarities, pills and the
//! rarity halo. Codes are `0` to `f`, written after `&` in tooltip text ("&a+5 &7Defense"). Nate, 10 Dec 2026.
//!
//! Tags: `&0`..`&f` set the colour, `&l` is bold, `&r` resets colour and bold. A colour tag does not clear bold
//! (as in the chat), `&r` does. `&&` is a literal `&`. An unknown code is printed as written.

pub type Rgb = [u8; 3];

/// One of the 16 colours, in code order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chat {
    Black,
    DarkBlue,
    DarkGreen,
    DarkAqua,
    DarkRed,
    DarkPurple,
    Gold,
    Gray,
    DarkGray,
    Blue,
    Green,
    Aqua,
    Red,
    LightPurple,
    Yellow,
    White,
}

pub const ALL: [Chat; 16] = [
    Chat::Black,
    Chat::DarkBlue,
    Chat::DarkGreen,
    Chat::DarkAqua,
    Chat::DarkRed,
    Chat::DarkPurple,
    Chat::Gold,
    Chat::Gray,
    Chat::DarkGray,
    Chat::Blue,
    Chat::Green,
    Chat::Aqua,
    Chat::Red,
    Chat::LightPurple,
    Chat::Yellow,
    Chat::White,
];

impl Chat {
    pub const fn code(self) -> char {
        b"0123456789abcdef"[self as usize] as char
    }

    pub fn from_code(c: char) -> Option<Chat> {
        let c = c.to_ascii_lowercase();
        ALL.iter().copied().find(|k| k.code() == c)
    }

    pub const fn rgb(self) -> Rgb {
        match self {
            Chat::Black => [0x00, 0x00, 0x00],
            Chat::DarkBlue => [0x00, 0x00, 0xAA],
            Chat::DarkGreen => [0x00, 0xAA, 0x00],
            Chat::DarkAqua => [0x00, 0xAA, 0xAA],
            Chat::DarkRed => [0xAA, 0x00, 0x00],
            Chat::DarkPurple => [0xAA, 0x00, 0xAA],
            Chat::Gold => [0xFF, 0xAA, 0x00],
            Chat::Gray => [0xAA, 0xAA, 0xAA],
            Chat::DarkGray => [0x55, 0x55, 0x55],
            Chat::Blue => [0x55, 0x55, 0xFF],
            Chat::Green => [0x55, 0xFF, 0x55],
            Chat::Aqua => [0x55, 0xFF, 0xFF],
            Chat::Red => [0xFF, 0x55, 0x55],
            Chat::LightPurple => [0xFF, 0x55, 0xFF],
            Chat::Yellow => [0xFF, 0xFF, 0x55],
            Chat::White => [0xFF, 0xFF, 0xFF],
        }
    }

    pub fn name(self) -> &'static str {
        [
            "Black",
            "Dark Blue",
            "Dark Green",
            "Dark Aqua",
            "Dark Red",
            "Dark Purple",
            "Gold",
            "Gray",
            "Dark Gray",
            "Blue",
            "Green",
            "Aqua",
            "Red",
            "Light Purple",
            "Yellow",
            "White",
        ][self as usize]
    }
}

/// A run of text with one style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    /// None means "the caller's default colour".
    pub colour: Option<Chat>,
    pub bold: bool,
}

/// Splits tagged text into runs. Empty runs are dropped.
pub fn parse(src: &str) -> Vec<Run> {
    let mut runs = Vec::new();
    let (mut colour, mut bold) = (None, false);
    let mut cur = String::new();
    let flush = |cur: &mut String, runs: &mut Vec<Run>, colour: Option<Chat>, bold: bool| {
        if !cur.is_empty() {
            runs.push(Run {
                text: std::mem::take(cur),
                colour,
                bold,
            });
        }
    };
    let mut it = src.chars().peekable();
    while let Some(c) = it.next() {
        if c != '&' {
            cur.push(c);
            continue;
        }
        match it.peek().copied() {
            Some('&') => {
                it.next();
                cur.push('&');
            }
            Some(k) if k.eq_ignore_ascii_case(&'l') => {
                it.next();
                flush(&mut cur, &mut runs, colour, bold);
                bold = true;
            }
            Some(k) if k.eq_ignore_ascii_case(&'r') => {
                it.next();
                flush(&mut cur, &mut runs, colour, bold);
                colour = None;
                bold = false;
            }
            Some(k) if Chat::from_code(k).is_some() => {
                it.next();
                flush(&mut cur, &mut runs, colour, bold);
                colour = Chat::from_code(k);
            }
            _ => cur.push('&'),
        }
    }
    flush(&mut cur, &mut runs, colour, bold);
    runs
}

/// The text with every tag removed (for widths and tests).
pub fn strip(src: &str) -> String {
    parse(src).into_iter().map(|r| r.text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_match_the_chat_palette() {
        for (i, k) in ALL.iter().enumerate() {
            assert_eq!(k.code(), "0123456789abcdef".chars().nth(i).unwrap());
            assert_eq!(Chat::from_code(k.code()), Some(*k));
        }
        assert_eq!(Chat::Gold.rgb(), [0xFF, 0xAA, 0x00]);
        assert_eq!(Chat::DarkGray.rgb(), [0x55, 0x55, 0x55]);
    }

    #[test]
    fn parses_colour_bold_and_reset() {
        let r = parse("&a+5 &7Defense&r tail");
        assert_eq!(r.len(), 3);
        assert_eq!(
            (r[0].text.as_str(), r[0].colour),
            ("+5 ", Some(Chat::Green))
        );
        assert_eq!(
            (r[1].text.as_str(), r[1].colour),
            ("Defense", Some(Chat::Gray))
        );
        assert_eq!(
            (r[2].text.as_str(), r[2].colour, r[2].bold),
            (" tail", None, false)
        );
        let b = parse("&6&lRARE&r");
        assert!(b[0].bold && b[0].colour == Some(Chat::Gold));
    }

    #[test]
    fn literal_and_unknown_ampersands() {
        assert_eq!(strip("R&&D &zoom"), "R&D &zoom");
    }
}
