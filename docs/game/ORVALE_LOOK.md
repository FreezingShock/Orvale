# The Orvale look

Status: Decided, 30 Nov 2026. The look was called "Farcairn" until then (`memory/decisions/2026-11-30-orvale-look.md`).
The values live in `crates/orvale/src/theme.rs`. This page says why they are what they are. If the two disagree,
fix the code and this page together.

Before and after swatches, the control states and the type scale: `brand/orvale-look-before-after.png`.
The brand board is `brand/Orvale-look.dc.html`; the four UI mockups are in `brand/ui-mockups/`.

## Rules

- **Blue-purple shade, never black.** Every shade has more blue than red or green (a unit test checks this).
  Fog fades into the sky colour, not grey.
- **Text: at least 4.5:1** against its background (WCAG 2.x AA). **Controls and the focus ring: at least 3:1**
  against what they sit on (WCAG 1.4.11). `cargo test -p orvale` checks both.
- **Flat colour.** No textures, no gradients on UI. The only gradient is the sky behind the title.
- **One warm thing per screen.** Ember marks the thing to press or read next. Do not spread it over decoration.
- **No text under 14 px.** Labels are Marcellus capitals at 14 px with 0.16 em letter spacing.

## Palette

Contrast is against `NIGHT` (#1E2233), the background.

| Token | Hex | Role | Contrast on NIGHT |
| --- | --- | --- | --- |
| `NIGHT` | #1E2233 | Background | (base) |
| `PANEL` | #2A2F43 | Cards and panels (brand board's "Dusk") | 1.2:1 (a surface, not text) |
| `DUSK` | #3B3550 | Quiet fill behind a control | 1.4:1 (a surface) |
| `HAZE` | #3A3F6B | Hovered control | 1.6:1 (a surface) |
| `RULE` | #4A4F68 | Dividers and decorative rules only | 2.0:1 (not enough to outline a control) |
| `STROKE` | #7D82A8 | Control outlines, slider track, toggle outline | 4.2:1 |
| `EMBER` | #F7B45A | Accent: Play, slider fill, headings | 8.7:1 |
| `EMBER_SOFT` | #E9A45C | Glow and soft highlight | 7.5:1 |
| `EMBER_PRESSED` | #D8913F | Pressed control | 6.0:1 (text NIGHT on it) |
| `GLOW` | #FBD58A | Horizon sun, bottom of the sky gradient | 11.3:1 |
| `FIRST_LIGHT` | #FDFCC1 | Keyboard focus ring, highlight | 14.9:1 |
| `CREAM` | #F4EBD0 | Main text | 13.2:1 |
| `MUTED` | #C9C3D2 | Secondary text | 9.2:1 |
| `FAINT` | #B9B3C4 | Hints, captions, disabled labels | 7.7:1 |
| `STONE` | #8E889C | Mid stone of the cairn | 4.6:1 |
| `STONE_LIGHT` | #B9B3C4 | Light stone of the cairn | 7.7:1 |
| `SLATE` | #6B5A6E | Dark stone, shapes only | 2.5:1 (never text) |
| `ROSE` | #9A6F7A | Caption accent, large sizes only | 3.7:1 |

What changed from the Farcairn tokens (the before and after are in the PNG):

- `PANEL` moved from #2A2740 to #2A2F43, the brand board's Dusk. One dusk, not two.
- `STROKE` is new. Controls were outlined with `RULE`, which is 2.0:1 and fails the 3:1 rule.
- `EMBER_PRESSED` is new. A pressed button used `EMBER_SOFT`, which looks almost the same as the resting colour.
- `GLOW` is new, taken from the mockup's sky gradient.
- The cairn now uses the stone tokens and cream for its top stone (see below).

## Type

Marcellus for titles, buttons and labels. Spectral (Regular, SemiBold) for everything else. Both are bundled in
`crates/orvale/assets/fonts/` under the SIL Open Font License.

| Token | Size | Face | Use |
| --- | --- | --- | --- |
| `SIZE_TITLE` | 64 | Marcellus | The wordmark on the title screen |
| `SIZE_HEADING` | 24 | Marcellus | Section headings |
| `SIZE_BUTTON` | 20 | Marcellus | Button labels |
| `SIZE_BODY` | 18 | Spectral | Body text |
| `SIZE_CAPTION` | 15 | Spectral | Captions and hints |
| `SIZE_LABEL` | 14 | Marcellus caps, 0.16 em | Small labels such as LAST JOURNEY |
| `MIN_TEXT` | 14 | | Nothing on screen is smaller |

## Controls

- **Buttons.** 52 px tall (`BUTTON_HEIGHT`), 2 px corners (`CONTROL_RADIUS`), 1 px `STROKE` outline when outlined,
  label in Marcellus at `SIZE_BUTTON`. Minimum target 44 px (`TARGET_MIN`).
  - Default: `EMBER` fill with `NIGHT` text (Play), or `NIGHT` fill with `CREAM` text and `STROKE` outline.
  - Hover: `HAZE` fill.
  - Pressed: `EMBER_PRESSED` fill.
  - Disabled: `DUSK` fill with `FAINT` text. Disabled text is exempt from the 4.5:1 rule, but keep it readable.
  - Focus (keyboard): a 2 px `FIRST_LIGHT` ring, drawn 3 px outside the control (`FOCUS_WIDTH`). Never remove it.
- **Slider.** 6 px track in `STROKE`, filled up to the value in `EMBER`, 20 px `CREAM` knob.
- **Toggle.** 48 by 26 px. Off: `DUSK` fill, `STROKE` outline, `FAINT` knob on the left. On: `EMBER` fill, `NIGHT`
  knob on the right.
- **Panels.** `PANEL` fill, 1 px `RULE` border (a panel is a surface; its edge is a divider, not a control).

## The cairn mark

Four stacked stones and a square sun on an 8 by 8 grid. The geometry is `CAIRN` in `theme.rs`. Stones narrow going
up. The sun is the only warm shape. Colours from the bottom: `STONE_LIGHT`, `STONE`, `STONE_LIGHT`, `CREAM` on top,
then `EMBER` for the sun.

The mockups used a different arrangement of the same idea. Their title screen now uses the `CAIRN` geometry, so the
game, the launcher and the mockups draw one mark. Use the mark at 24 px or larger, on `NIGHT` or `PANEL`. Do not
outline it or put a shadow on it.

## Where things stand

- Tokens, type sizes, control sizes and the contrast tests are in `crates/orvale/src/theme.rs`. Names are the same
  as before, so no code broke.
- Not yet adopted by the launcher and the title screen. Those files belong to the "Build themed launcher, title
  screen and UI" thread, which should:
  - switch controls' outlines from `RULE` to `STROKE`;
  - use `EMBER_PRESSED` for pressed buttons;
  - raise launcher text below 14 px (it uses 11.5 px and 12 px) to `MIN_TEXT`;
  - rename the "Farcairn" comments in `crates/orvale_launcher/src/main.rs` and `crates/terrane_app/src/menu.rs`.
- Engine shaders still have "Farcairn golden hour" comments (`crates/terrane_app/src/shader.wgsl`,
  `crates/terrane_props/src/fine.wgsl`). Those are engine files; the engine thread should reword them to a neutral
  phrase, since engine code must not carry game names.
- Not seen running: the new colours have not been looked at in the game or on the PC. The swatch PNG is a
  browser render of the same values. Check the title screen and the pause menu in capture mode before calling the
  look final.
