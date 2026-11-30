//! The Orvale look: sunset palette, type sizes, control sizes and the cairn mark.
//! The rules behind these values are in `docs/game/ORVALE_LOOK.md`. The look was called "Farcairn"
//! until 30 Nov 2026 (`memory/decisions/2026-11-30-orvale-look.md`).
//! Colours are plain RGB so any renderer can use them. The shade is blue-purple, never black.

pub type Rgb = [u8; 3];

// ---- Shade: blue-purple, from the darkest colour up ----

/// Window and screen background. The darkest colour in the look.
pub const NIGHT: Rgb = [0x1E, 0x22, 0x33];
/// Cards and panels. The brand board's "Dusk".
pub const PANEL: Rgb = [0x2A, 0x2F, 0x43];
/// Quiet fill behind a control.
pub const DUSK: Rgb = [0x3B, 0x35, 0x50];
/// Hovered controls.
pub const HAZE: Rgb = [0x3A, 0x3F, 0x6B];
/// Dividers and decorative rules. Too faint to outline a control: use `STROKE` for that.
pub const RULE: Rgb = [0x4A, 0x4F, 0x68];
/// Outlines of controls, slider tracks and toggles. At least 3:1 on `NIGHT` and `PANEL`.
pub const STROKE: Rgb = [0x7D, 0x82, 0xA8];

// ---- Sunset: the accent and the light ----

/// The accent: Play, sliders, headings.
pub const EMBER: Rgb = [0xF7, 0xB4, 0x5A];
/// Ember for glows and soft highlights. Not for pressed controls: use `EMBER_PRESSED`.
pub const EMBER_SOFT: Rgb = [0xE9, 0xA4, 0x5C];
/// Ember while a control is pressed. Darker than `EMBER`, so the press shows.
pub const EMBER_PRESSED: Rgb = [0xD8, 0x91, 0x3F];
/// The low sun on the horizon: the bottom stop of a sky gradient.
pub const GLOW: Rgb = [0xFB, 0xD5, 0x8A];
/// The first light of morning: highlights and the keyboard focus ring.
pub const FIRST_LIGHT: Rgb = [0xFD, 0xFC, 0xC1];

// ---- Text ----

/// Main text. 11:1 or better on the shades.
pub const CREAM: Rgb = [0xF4, 0xEB, 0xD0];
/// Secondary text.
pub const MUTED: Rgb = [0xC9, 0xC3, 0xD2];
/// Hints, captions and disabled labels.
pub const FAINT: Rgb = [0xB9, 0xB3, 0xC4];

// ---- Stones: the cairn mark and the landmark stone ----

/// Middle stone.
pub const STONE: Rgb = [0x8E, 0x88, 0x9C];
/// Light stone.
pub const STONE_LIGHT: Rgb = [0xB9, 0xB3, 0xC4];
/// Dark stone. Too low-contrast for text on `NIGHT` (2.5:1); use for shapes only.
pub const SLATE: Rgb = [0x6B, 0x5A, 0x6E];
/// Rose stone, for a caption accent. Text on `NIGHT` only at large sizes (3.7:1).
pub const ROSE: Rgb = [0x9A, 0x6F, 0x7A];

// ---- Type: sizes in pixels ----
// Marcellus for titles, buttons and labels. Spectral for everything else. Nothing on screen is smaller
// than `MIN_TEXT`.

/// The wordmark on the title screen.
pub const SIZE_TITLE: f32 = 64.0;
/// Section headings.
pub const SIZE_HEADING: f32 = 24.0;
/// Button labels.
pub const SIZE_BUTTON: f32 = 20.0;
/// Body text.
pub const SIZE_BODY: f32 = 18.0;
/// Captions and hints.
pub const SIZE_CAPTION: f32 = 15.0;
/// Small capitals with letter spacing (0.16 em), such as "LAST JOURNEY".
pub const SIZE_LABEL: f32 = 14.0;
/// The smallest text the game or launcher may draw.
pub const MIN_TEXT: f32 = 14.0;

// ---- Controls: sizes in pixels ----

/// Button height. Width follows the label, at least 3 times the height.
pub const BUTTON_HEIGHT: f32 = 52.0;
/// The smallest click or tap target.
pub const TARGET_MIN: f32 = 44.0;
/// Corner radius of buttons and fields.
pub const CONTROL_RADIUS: f32 = 2.0;
/// Width of the keyboard focus ring, drawn in `FIRST_LIGHT` outside the control.
pub const FOCUS_WIDTH: f32 = 2.0;

/// The tagline under the title.
pub const TAGLINE: &str = "Every stack of stones means someone came this way.";

/// The cairn mark on an 8 by 8 grid: four stacked blocks and a square sun.
/// Each entry is (x, y, width, height, colour), with y counted down from the top.
/// The sun is 3 by 3 units and is the only warm shape in the mark.
pub const CAIRN: [(u8, u8, u8, u8, Rgb); 5] = [
    (0, 6, 6, 2, STONE_LIGHT),
    (1, 4, 4, 2, STONE),
    (1, 2, 3, 2, STONE_LIGHT),
    (2, 0, 2, 2, CREAM),
    (5, 0, 3, 3, EMBER),
];

/// Marcellus, for titles and buttons (SIL Open Font License, see `assets/fonts/OFL-Marcellus.txt`).
pub const FONT_DISPLAY: &[u8] = include_bytes!("../assets/fonts/Marcellus-Regular.ttf");
/// Spectral, for body text (SIL Open Font License, see `assets/fonts/OFL-Spectral.txt`).
pub const FONT_TEXT: &[u8] = include_bytes!("../assets/fonts/Spectral-Regular.ttf");
/// Spectral SemiBold, for emphasis.
pub const FONT_TEXT_BOLD: &[u8] = include_bytes!("../assets/fonts/Spectral-SemiBold.ttf");

#[cfg(test)]
mod tests {
    use super::*;

    /// Relative luminance of a colour, as WCAG 2.x defines it.
    fn luminance(c: Rgb) -> f64 {
        let lin = |v: u8| {
            let s = v as f64 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
    }

    /// WCAG contrast ratio between two colours, from 1 to 21.
    fn contrast(a: Rgb, b: Rgb) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        let (hi, lo) = if x > y { (x, y) } else { (y, x) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn text_meets_wcag_aa() {
        let pairs = [
            (CREAM, NIGHT),
            (CREAM, PANEL),
            (CREAM, HAZE),
            (MUTED, NIGHT),
            (MUTED, PANEL),
            (FAINT, NIGHT),
            (FAINT, PANEL),
            (EMBER, NIGHT),
            (EMBER, PANEL),
            (FIRST_LIGHT, NIGHT),
            (NIGHT, EMBER),
            (NIGHT, EMBER_PRESSED),
        ];
        for (text, bg) in pairs {
            let r = contrast(text, bg);
            assert!(r >= 4.5, "{text:?} on {bg:?} is {r:.2}:1, needs 4.5:1");
        }
    }

    #[test]
    fn controls_meet_non_text_contrast() {
        for bg in [NIGHT, PANEL] {
            let r = contrast(STROKE, bg);
            assert!(r >= 3.0, "STROKE on {bg:?} is {r:.2}:1, needs 3:1");
        }
        let focus = contrast(FIRST_LIGHT, NIGHT);
        assert!(focus >= 3.0, "focus ring is {focus:.2}:1, needs 3:1");
    }

    #[test]
    fn shades_are_blue_purple_never_black() {
        for c in [NIGHT, PANEL, DUSK, HAZE, RULE, STROKE] {
            assert!(c[2] > c[0] && c[2] > c[1], "{c:?} is not blue-purple");
        }
    }
}
