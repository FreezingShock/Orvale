//! Rich chat lines: a System line may carry inline glyphs and pixel-font numbers anywhere in its text.
//!
//! Markers (all inside the line's text, with the usual `&` colour tags):
//! - `\u{2}g:E010:RRGGBB\u{2}` draws the glyph with that code in that colour, in place.
//! - `\u{2}a:key\u{2}` and `\u{2}s:key\u{2}` draw a stat's or a skill's glyph in its own colour (the older form).
//! - `\u{3}` toggles the pixel number face (Jersey 10) for the text between a pair of them.
//!
//! The same line text feeds every notification (`Unlock::chat_lines`), so a toast, a card and the chat agree.
use crate::chat_palette::{parse, Chat, Rgb};
use crate::glyphs::Glyph;

/// One piece of a rich line, in reading order.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Icon(&'static Glyph, Rgb),
    /// Dots out to the message's right-hand column; what follows is right-aligned there.
    Fill,
    Text {
        text: String,
        colour: Option<Chat>,
        bold: bool,
        /// Drawn in the pixel number face.
        pixel: bool,
        /// An exact colour that overrides `colour` (`\u{2}c:RRGGBB\u{2}` until `\u{2}c:\u{2}`).
        rgb: Option<Rgb>,
        /// Inside a link span: what a click on it opens (`recipe:KEY`).
        link: Option<String>,
    },
}

/// The marker for the glyph `code` in `rgb`.
pub fn icon(code: &str, rgb: Rgb) -> String {
    format!(
        "\u{2}g:{code}:{:02X}{:02X}{:02X}\u{2}",
        rgb[0], rgb[1], rgb[2]
    )
}

/// Everything after this, up to `untint()`, is drawn in `rgb`.
pub fn tint(rgb: Rgb) -> String {
    format!("\u{2}c:{:02X}{:02X}{:02X}\u{2}", rgb[0], rgb[1], rgb[2])
}

/// Ends a `tint`.
pub fn untint() -> &'static str {
    "\u{2}c:\u{2}"
}

/// Dots to the right-hand column, then right-aligned values.
pub const FILL: &str = "\u{2}f\u{2}";

/// Wraps `text` in a link that opens the Recipe Book on `key` when clicked.
pub fn recipe_link(key: &str, text: &str) -> String {
    format!("\u{2}l:recipe:{key}\u{2}{text}\u{2}/l\u{2}")
}

/// `text` in the pixel number face.
pub fn num(text: &str) -> String {
    format!("\u{3}{text}\u{3}")
}

/// Splits a line into pieces. A colour set before an icon carries on after it.
pub fn pieces(src: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut pixel = false;
    let mut link: Option<String> = None;
    let mut tinted: Option<Rgb> = None;
    let mut colour: Option<Chat> = None;
    let mut rest = src;
    while !rest.is_empty() {
        let next = rest.find(['\u{2}', '\u{3}']).unwrap_or(rest.len());
        let (chunk, tail) = rest.split_at(next);
        if !chunk.is_empty() {
            let tagged = match colour {
                Some(c) => format!("&{}{chunk}", c.code()),
                None => chunk.to_string(),
            };
            for r in parse(&tagged) {
                colour = r.colour;
                out.push(Piece::Text {
                    text: r.text,
                    colour: r.colour,
                    bold: r.bold,
                    pixel,
                    rgb: tinted,
                    link: link.clone(),
                });
            }
        }
        rest = tail;
        if let Some(t) = rest.strip_prefix('\u{3}') {
            pixel = !pixel;
            rest = t;
        } else if let Some(t) = rest.strip_prefix('\u{2}') {
            match t.split_once('\u{2}') {
                Some((tag, after)) => {
                    if let Some(k) = tag.strip_prefix("l:") {
                        link = Some(k.to_string());
                    } else if tag == "/l" {
                        link = None;
                    } else if tag == "f" {
                        out.push(Piece::Fill);
                    } else if let Some(hex) = tag.strip_prefix("c:") {
                        tinted = u32::from_str_radix(hex, 16)
                            .ok()
                            .map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8]);
                    } else if let Some(p) = marker(tag) {
                        out.push(p);
                    }
                    rest = after;
                }
                None => rest = "",
            }
        }
    }
    out
}

fn marker(tag: &str) -> Option<Piece> {
    let mut it = tag.split(':');
    match it.next()? {
        "g" => {
            let code = it.next()?;
            let hex = it.next()?;
            let v = u32::from_str_radix(hex, 16).ok()?;
            let g = crate::glyphs::glyph(code);
            Some(Piece::Icon(g, [(v >> 16) as u8, (v >> 8) as u8, v as u8]))
        }
        k @ ("a" | "s") => {
            let key = it.next()?;
            let (g, rgb) = if k == "a" {
                crate::cheats::row_accent(&format!("/attribute give {key}"))?
            } else {
                crate::cheats::row_accent(&format!("/skill set {key}"))?
            };
            Some(Piece::Icon(g, rgb))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_and_pixel_numbers_sit_in_the_text() {
        let line = format!(
            "&aGained {} {} &7Mining Speed",
            icon("E010", [1, 2, 3]),
            num("+5")
        );
        let p = pieces(&line);
        assert!(matches!(p[1], Piece::Icon(_, [1, 2, 3])));
        assert!(p
            .iter()
            .any(|x| matches!(x, Piece::Text { text, pixel: true, .. } if text == "+5")));
        // The green set before the icon carries to the number after it.
        assert!(p.iter().any(|x| matches!(x, Piece::Text { text, colour: Some(Chat::Green), pixel: true, .. } if text == "+5")));
    }
}
