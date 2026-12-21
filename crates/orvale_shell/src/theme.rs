//! The Orvale look: sunset palette, type sizes, control sizes and the cairn mark.
//! The rules behind these values are in `docs/game/ORVALE_LOOK.md`. The naming decision is in
//! `memory/decisions/2026/2026-11-30-orvale-look.md`.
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
/// Brighter haze for a pressed or selected control.
pub const HAZE_HI: Rgb = [0x4A, 0x50, 0x86];
/// A panel's lit top band, a step above `PANEL`.
pub const PANEL_HI: Rgb = [0x32, 0x38, 0x52];
/// Deep shade for stepped shadows and the underside of raised surfaces. Blue-purple, darker than `NIGHT`.
pub const SHADE: Rgb = [0x16, 0x1A, 0x2C];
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

// ---- Rarity: the name colour and glow of an item. the 16 chat-palette colours (`chat_palette.rs`, one source) ----

/// Common items: chat white (`f`).
pub const RARITY_COMMON: Rgb = crate::chat_palette::Chat::White.rgb();
/// Uncommon: chat green (`a`).
pub const RARITY_UNCOMMON: Rgb = crate::chat_palette::Chat::Green.rgb();
/// Rare: chat blue (`9`).
pub const RARITY_RARE: Rgb = crate::chat_palette::Chat::Blue.rgb();
/// Epic: chat dark purple (`5`).
pub const RARITY_EPIC: Rgb = crate::chat_palette::Chat::DarkPurple.rgb();
/// Legendary: chat gold (`6`).
pub const RARITY_LEGENDARY: Rgb = crate::chat_palette::Chat::Gold.rgb();
/// Mythic: chat light purple (`d`).
pub const RARITY_MYTHIC: Rgb = crate::chat_palette::Chat::LightPurple.rgb();
/// Divine: chat aqua (`b`), the top rung.
pub const RARITY_DIVINE: Rgb = crate::chat_palette::Chat::Aqua.rgb();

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

/// The detailed cairn for the title screen and large sizes (48 px and up). Geometry from `brand/logo/build_logo.py` (MARK16). Drawn on a 16 by 16 grid, the same
/// (x, y, width, height, colour) form as `CAIRN`. Each stone is a body with a lit top edge and a dark underside,
/// and the top edges are shorter than the stones, so the corners look chipped by hand. The sun is carved: a warm
/// square with a glowing centre. A ground line sits under it. Use `CAIRN` below 48 px, where this detail blurs.
pub const CAIRN_DETAILED_GRID: u8 = 16;
pub const CAIRN_DETAILED: &[(u8, u8, u8, u8, Rgb)] = &[
    // Bottom stone: body, lit edge, dark underside.
    (1, 12, 14, 3, STONE),
    (2, 12, 12, 1, STONE_LIGHT),
    (1, 14, 14, 1, SLATE),
    // Second stone.
    (3, 9, 10, 3, STONE_LIGHT),
    (4, 9, 8, 1, CREAM),
    (3, 11, 10, 1, SLATE),
    // Third stone.
    (4, 6, 8, 3, STONE),
    (5, 6, 6, 1, STONE_LIGHT),
    (4, 8, 8, 1, SLATE),
    // Top stone: centred on x = 8, six wide to match the step.
    (5, 3, 6, 3, STONE_LIGHT),
    (6, 3, 4, 1, CREAM),
    (5, 5, 6, 1, SLATE),
    // Carved sun, one unit clear of the stack, with a warm core.
    (12, 0, 4, 4, EMBER),
    (13, 1, 2, 2, GLOW),
    // Ground line.
    (0, 15, 16, 1, RULE),
];

/// Ornaments and panel frames. Panels are a flat `PANEL` fill inside a double frame: an outer 1 px `STROKE` line
/// and an inner 1 px `RULE` line set `PANEL_FRAME_INSET` in. Corners are cut at 45 degrees by `PANEL_CHAMFER`.
pub const PANEL_FRAME_INSET: f32 = 4.0;
/// Corner cut of panels, in pixels. Matches `BUTTON_CHAMFER` so buttons and panels read as one set.
pub const PANEL_CHAMFER: f32 = 6.0;
/// Height of a panel's header band, where the Marcellus heading sits over a short `EMBER` underline.
pub const PANEL_HEADER_H: f32 = 32.0;
/// Length of the `EMBER` underline under a panel heading, in pixels.
pub const ORNAMENT_RULE_W: f32 = 40.0;

// ---- Buttons and sliders: rustic shape and sizes in pixels ----

/// Corner cut of buttons. A chamfer, not a round corner: the cut is 45 degrees.
pub const BUTTON_CHAMFER: f32 = 4.0;
/// How far a pressed button sinks, in pixels.
pub const BUTTON_PRESS_DROP: f32 = 2.0;
/// The darker step under Play, in pixels, drawn in `EMBER_PRESSED`.
pub const BUTTON_STEP: f32 = 3.0;
/// Slider track height. Thicker than the old 6 px so it can be seen and pressed.
pub const SLIDER_TRACK_H: f32 = 8.0;
/// Slider knob size, resting.
pub const SLIDER_KNOB: f32 = 26.0;
/// Slider knob size while it is hovered or dragged.
pub const SLIDER_KNOB_ACTIVE: f32 = 30.0;
/// A pointer within this many pixels of the track grabs the slider, even off the knob. Makes it easier to catch.
pub const SLIDER_GRAB_PAD: f32 = 22.0;
/// Tick marks on the track, one per this fraction of the range (0.1 = every tenth).
pub const SLIDER_TICK_STEP: f32 = 0.1;
/// Height of a tick mark, in pixels, drawn in `RULE`.
pub const SLIDER_TICK_H: f32 = 6.0;

// ---- Depth: hard, stepped shadows, never blurred ----
// A raised surface sits on a `SHADE` shape moved down by a fixed step. A hovered control lifts by `LIFT`, so its
// gap to the shadow grows; a pressed one sinks by `BUTTON_PRESS_DROP`, so the gap closes. Nothing is blurred.

/// How far a control's shadow sits below its face, in pixels.
pub const SHADOW_STEP: f32 = 5.0;
/// How far a panel's shadow sits below it, in pixels.
pub const PANEL_SHADOW: f32 = 8.0;
/// How far a hovered control rises off its shadow, in pixels.
pub const LIFT: f32 = 2.0;
/// Height of the lit band at the top of a raised face, in pixels (drawn in a light tint).
pub const TOP_LIGHT_H: f32 = 1.0;
/// Height of the shaded band at the foot of a raised face, in pixels (drawn in `SHADE`).
pub const UNDER_SHADE_H: f32 = 2.0;

// ---- Blank space: spacing between things, in pixels ----
// Spaces separate groups of controls. The empty field is `NIGHT`, a panel is `PANEL` with its frame, and a
// section break is a `RULE` line with `SPACE_SECTION` on each side. Use the same step everywhere.

pub const SPACE_XS: f32 = 4.0;
pub const SPACE_S: f32 = 8.0;
pub const SPACE_M: f32 = 16.0;
pub const SPACE_L: f32 = 24.0;
pub const SPACE_XL: f32 = 40.0;
pub const SPACE_XXL: f32 = 64.0;
/// Space between controls in one group.
pub const SPACE_GROUP: f32 = SPACE_M;
/// Space above and below a section break.
pub const SPACE_SECTION: f32 = SPACE_XL;
/// Space between the screen edge and its content, on desktop.
pub const SPACE_SCREEN: f32 = SPACE_XL;

// ---- Motion: durations in milliseconds ----
// Everything moves ease-out, which starts fast and settles. Anything that moves must drop to 0 ms when the
// operating system asks for reduced motion.

/// Hover fill and knob growth.
pub const MOTION_HOVER_MS: u32 = 120;
/// Press down.
pub const MOTION_PRESS_MS: u32 = 60;
/// Release back up.
pub const MOTION_RELEASE_MS: u32 = 140;
/// A panel slides in and fades up.
pub const MOTION_PANEL_IN_MS: u32 = 220;
/// A panel slides out and fades down. Quicker than opening.
pub const MOTION_PANEL_OUT_MS: u32 = 160;
/// How far a panel travels on opening, in pixels.
pub const MOTION_PANEL_TRAVEL: f32 = 24.0;

/// Marcellus, for titles and buttons (SIL Open Font License, see `assets/fonts/OFL-Marcellus.txt`).
pub const FONT_DISPLAY: &[u8] = include_bytes!("../assets/fonts/Marcellus-Regular.ttf");
/// Spectral, for body text (SIL Open Font License, see `assets/fonts/OFL-Spectral.txt`).
pub const FONT_TEXT: &[u8] = include_bytes!("../assets/fonts/Spectral-Regular.ttf");
/// Spectral SemiBold, for emphasis.
pub const FONT_TEXT_BOLD: &[u8] = include_bytes!("../assets/fonts/Spectral-SemiBold.ttf");
/// Jersey 10, for numbers only: hotbar counts, bar values and tooltip amounts. Names stay in Spectral.
/// SIL Open Font License, see `assets/fonts/OFL-Jersey10.txt`.
pub const FONT_NUMBERS: &[u8] = include_bytes!("../assets/fonts/Jersey10-Regular.ttf");

/// Chakra Petch, the tooltip body font (Nate's pick, 12 Dec). SIL Open Font License, see `assets/fonts/OFL-ChakraPetch.txt`.
pub const FONT_TIP: &[u8] = include_bytes!("../assets/fonts/ChakraPetch-Regular.ttf");
/// Chakra Petch SemiBold, for emphasis in tooltips.
pub const FONT_TIP_BOLD: &[u8] = include_bytes!("../assets/fonts/ChakraPetch-SemiBold.ttf");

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
    fn shade_is_darker_than_night() {
        let sum = |c: Rgb| c.iter().map(|v| *v as u32).sum::<u32>();
        assert!(
            sum(SHADE) < sum(NIGHT),
            "SHADE must sit under NIGHT for stepped shadows"
        );
    }

    #[test]
    fn shades_are_blue_purple_never_black() {
        for c in [
            NIGHT, PANEL, PANEL_HI, DUSK, HAZE, HAZE_HI, RULE, STROKE, SHADE,
        ] {
            assert!(c[2] > c[0] && c[2] > c[1], "{c:?} is not blue-purple");
        }
    }

    #[test]
    fn marks_stay_on_their_grids() {
        for (x, y, w, h, _) in CAIRN_DETAILED.iter().copied() {
            let g = CAIRN_DETAILED_GRID;
            assert!(w > 0 && h > 0, "empty rect at ({x}, {y})");
            assert!(
                x + w <= g && y + h <= g,
                "rect ({x}, {y}, {w}, {h}) leaves the {g} by {g} grid"
            );
        }
        for (x, y, w, h, _) in CAIRN.iter().copied() {
            assert!(
                x + w <= 8 && y + h <= 8,
                "rect ({x}, {y}, {w}, {h}) leaves the 8 by 8 grid"
            );
        }
    }

    // These checks are on constants only, so they are `const` assertions: a bad value fails the build, with no
    // test left to run at runtime.
    #[test]
    fn controls_are_big_enough_to_use() {
        const _: () = assert!(BUTTON_HEIGHT >= TARGET_MIN);
        const _: () = assert!(SLIDER_KNOB >= 24.0, "knob too small to grab");
        const _: () = assert!(SLIDER_KNOB_ACTIVE > SLIDER_KNOB);
        const _: () = assert!(
            SLIDER_GRAB_PAD >= SLIDER_KNOB / 2.0 + 4.0,
            "grab zone must reach past the knob"
        );
        const _: () = assert!(TARGET_MIN >= 44.0);
        const _: () = assert!(SLIDER_TRACK_H >= 6.0);
    }

    #[test]
    fn motion_is_quick_and_panels_close_faster_than_they_open() {
        const _: () = assert!(MOTION_PRESS_MS <= MOTION_HOVER_MS);
        const _: () = assert!(
            MOTION_HOVER_MS <= 200 && MOTION_RELEASE_MS <= 200,
            "controls should answer within 200 ms"
        );
        const _: () = assert!(MOTION_PANEL_OUT_MS < MOTION_PANEL_IN_MS);
    }
}
