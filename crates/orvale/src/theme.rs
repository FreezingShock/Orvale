//! Orvale's look: the Farcairn direction, with the colours the UI mockups in `brand/ui-mockups/` use.
//! Colours are plain RGB so any renderer can use them. The shade is blue-purple, never black.

pub type Rgb = [u8; 3];

/// Window and screen background.
pub const NIGHT: Rgb = [0x1E, 0x22, 0x33];
/// Cards and panels.
pub const PANEL: Rgb = [0x2A, 0x27, 0x40];
/// Borders and dividers.
pub const RULE: Rgb = [0x4A, 0x4F, 0x68];
/// Hover and quiet fills.
pub const DUSK: Rgb = [0x3B, 0x35, 0x50];
/// Hovered controls.
pub const HAZE: Rgb = [0x3A, 0x3F, 0x6B];
/// The accent: Play, sliders, headings.
pub const EMBER: Rgb = [0xF7, 0xB4, 0x5A];
/// Ember when pressed or glowing.
pub const EMBER_SOFT: Rgb = [0xE9, 0xA4, 0x5C];
/// Main text.
pub const CREAM: Rgb = [0xF4, 0xEB, 0xD0];
/// Secondary text.
pub const MUTED: Rgb = [0xC9, 0xC3, 0xD2];
/// Hints and captions.
pub const FAINT: Rgb = [0xB9, 0xB3, 0xC4];
/// The first light of morning, for highlights.
pub const FIRST_LIGHT: Rgb = [0xFD, 0xFC, 0xC1];
/// Stone shades for the cairn mark.
pub const SLATE: Rgb = [0x6B, 0x5A, 0x6E];
pub const ROSE: Rgb = [0x9A, 0x6F, 0x7A];

/// The tagline under the title.
pub const TAGLINE: &str = "Every stack of stones means someone came this way.";

/// The cairn mark on an 8 by 8 grid: four stacked blocks and a square sun.
/// Each entry is (x, y, width, height, colour), with y counted down from the top.
pub const CAIRN: [(u8, u8, u8, u8, Rgb); 5] = [
    (0, 6, 6, 2, SLATE),
    (1, 4, 4, 2, ROSE),
    (1, 2, 3, 2, SLATE),
    (2, 0, 2, 2, ROSE),
    (5, 0, 3, 3, EMBER),
];

/// Marcellus, for titles and buttons (SIL Open Font License, see `assets/fonts/OFL-Marcellus.txt`).
pub const FONT_DISPLAY: &[u8] = include_bytes!("../assets/fonts/Marcellus-Regular.ttf");
/// Spectral, for body text (SIL Open Font License, see `assets/fonts/OFL-Spectral.txt`).
pub const FONT_TEXT: &[u8] = include_bytes!("../assets/fonts/Spectral-Regular.ttf");
/// Spectral SemiBold, for emphasis.
pub const FONT_TEXT_BOLD: &[u8] = include_bytes!("../assets/fonts/Spectral-SemiBold.ttf");
