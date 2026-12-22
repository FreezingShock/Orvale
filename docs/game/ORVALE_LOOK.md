# The Orvale look

The logo, icon, cairn and brand screens follow `brand/STYLE.md` (Oathblade, 21 December 2026), which wins over
this page for those.

Status: Decided, 30 Nov 2026. The look was called "Farcairn" until then (`memory/decisions/2026/2026-11-30-orvale-look.md`).
The values live in `crates/orvale_shell/src/theme.rs`. This page says why they are what they are. If the two disagree,
fix the code and this page together.

Before and after swatches, the control states and the type scale: `brand/boards/orvale-look-before-after.png`.
The brand board is `brand/boards/Orvale-look.dc.html`; the four UI mockups are in `brand/ui-mockups/`.

## Rules

- **Blue-purple shade, never black.** Every shade has more blue than red or green (a unit test checks this).
  Fog fades into the sky colour, not grey.
- **Text: at least 4.5:1** against its background (WCAG 2.x AA). **Controls and the focus ring: at least 3:1**
  against what they sit on (WCAG 1.4.11). `cargo test -p orvale_core` checks both.
- **Flat colour on UI.** No textures, no gradients on UI. The only gradient is the sky behind the title. Block faces in
  the world are code-made pixel art in the block palette (`docs/game/BLOCK_ART.md`); there are still no image files.
- **One warm thing per screen.** Ember marks the thing to press or read next. Do not spread it over decoration.
- **No text under 14 px**, except inside the Hearthbook pages, which keep their denser sizes (9 to 13.5 px; Nate, 12 Dec). Labels are Marcellus capitals at 14 px with 0.16 em letter spacing.

## Palette

Contrast is against `NIGHT` (#1E2233), the background.

| Token | Hex | Role | Contrast on NIGHT |
| --- | --- | --- | --- |
| `NIGHT` | #1E2233 | Background | (base) |
| `PANEL` | #2A2F43 | Cards and panels (brand board's "Dusk") | 1.2:1 (a surface, not text) |
| `PANEL_HI` | #323852 | Lit band along the top of a panel | 1.4:1 (a surface) |
| `DUSK` | #3B3550 | Quiet fill behind a control | 1.4:1 (a surface) |
| `HAZE` | #3A3F6B | Hovered control | 1.6:1 (a surface) |
| `HAZE_HI` | #4A5086 | Lit top of a hovered control | 2.1:1 (a surface) |
| `SHADE` | #161A2C | Shadow step, carved fields, slider rails. Darker than NIGHT | 1.1:1 (a surface, never text) |
| `RULE` | #4A4F68 | Dividers and decorative rules only | 2.0:1 (not enough to outline a control) |
| `STROKE` | #7D82A8 | Control outlines, slider track, toggle outline | 4.2:1 |
| `EMBER` | #F7B45A | Accent: Play, slider fill, headings | 8.7:1 |
| `EMBER_SOFT` | #E9A45C | Glow and soft highlight | 7.5:1 |
| `EMBER_PRESSED` | #D8913F | Pressed control | 6.0:1 (text NIGHT on it) |
| `GLOW` | #FBD58A | Horizon sun, bottom of the sky gradient, primary hover | 11.3:1 |
| `FIRST_LIGHT` | #FDFCC1 | Keyboard focus ring, highlight | 14.9:1 |
| `CREAM` | #F4EBD0 | Main text | 13.2:1 |
| `MUTED` | #C9C3D2 | Secondary text | 9.2:1 |
| `FAINT` | #B9B3C4 | Hints, captions, disabled labels | 7.7:1 |
| `STONE` | #8E889C | Mid stone of the cairn | 4.6:1 |
| `STONE_LIGHT` | #B9B3C4 | Light stone of the cairn | 7.7:1 |
| `SLATE` | #6B5A6E | Dark stone, shapes only | 2.5:1 (never text) |
| `ROSE` | #9A6F7A | Caption accent, large sizes only | 3.7:1 |

What changed from the tokens before the 30 Nov rename (the before and after are in the PNG):

- `PANEL` moved from #2A2740 to #2A2F43, the brand board's Dusk. One dusk, not two.
- `STROKE` is new. Controls were outlined with `RULE`, which is 2.0:1 and fails the 3:1 rule.
- `EMBER_PRESSED` is new. A pressed button used `EMBER_SOFT`, which looks almost the same as the resting colour.
- `GLOW` is new, taken from the mockup's sky gradient.
- The cairn now uses the stone tokens and cream for its top stone (see below).
- `SHADE`, `HAZE_HI` and `PANEL_HI` were added with the depth pass (see "Depth and menus"). A test checks each one is
  blue-purple, and that `SHADE` sits under `NIGHT`.

## Type

Marcellus for titles, buttons and labels. Spectral (Regular, SemiBold) for everything else. Both are bundled in
`crates/orvale_shell/assets/fonts/` under the SIL Open Font License.

| Token | Size | Face | Use |
| --- | --- | --- | --- |
| `SIZE_TITLE` | 64 | Marcellus | The wordmark on the title screen |
| `SIZE_HEADING` | 24 | Marcellus | Section headings |
| `SIZE_BUTTON` | 20 | Marcellus | Button labels |
| `SIZE_BODY` | 18 | Spectral | Body text |
| `SIZE_CAPTION` | 15 | Spectral | Captions and hints |
| `SIZE_LABEL` | 14 | Marcellus caps, 0.16 em | Small labels such as LAST JOURNEY |
| `MIN_TEXT` | 14 | | Nothing on screen is smaller, Hearthbook pages excepted |

## Controls

- **Buttons.** 52 px tall (`BUTTON_HEIGHT`), 2 px corners (`CONTROL_RADIUS`), 1 px `STROKE` outline when outlined,
  label in Marcellus at `SIZE_BUTTON`. Minimum target 44 px (`TARGET_MIN`).
  - Default: `EMBER` fill with `NIGHT` text (Play), or `NIGHT` fill with `CREAM` text and `STROKE` outline.
  - Hover: `HAZE` fill.
  - Pressed: `EMBER_PRESSED` fill.
  - Disabled: `DUSK` fill with `FAINT` text. Disabled text is exempt from the 4.5:1 rule, but keep it readable.
  - Focus (keyboard): a 2 px `FIRST_LIGHT` ring, drawn 3 px outside the control (`FOCUS_WIDTH`). Never remove it.
  - Two thin rules sit either side of the label in place of the old ember tick. They grow on hover (#158).
- **Slider.** 6 px track in `STROKE`, filled up to the value in `EMBER`, 20 px `CREAM` knob. (The rustic pass
  below changed the track and knob sizes.)
- **Toggle.** 48 by 26 px. Off: `DUSK` fill, `STROKE` outline, `FAINT` knob on the left. On: `EMBER` fill, `NIGHT`
  knob on the right.
- **Menu panels and buttons (22 Dec 2026).** The Oathblade trim of `brand/STYLE.md`: `look::trim_shapes` for a glass
  panel, `look::divider` for the rule with the gem, and `widgets::button`. HUD plates and tooltips keep their own frames.
- **HUD panels.** `PANEL` fill, 1 px `RULE` border (a panel is a surface; its edge is a divider, not a control).
- **Choice rows** (for example Leaf quality) sit on one line (#158).

## The cairn mark

Two tiers, both in `theme.rs`. Use the detailed one at 48 px and up. Use the small one below 48 px, where the
detail blurs into noise.

- **Detailed (`CAIRN_DETAILED`, 16 by 16 grid).** Four stones narrowing upward, each with a lit top edge and a
  dark underside. The top edges are shorter than the stones, so the corners look chipped by hand. A carved square
  sun with a glowing centre sits to the right. A ground line runs under the stack. Used on the title screen. The
  geometry is the MARK16 set from PR #106 (`brand/logo/`).
- **Small (`CAIRN`, 8 by 8 grid).** The same stack in four flat blocks and a sun. Used by the launcher's round
  button and anywhere the mark is under 48 px.

Colours, bottom to top: `STONE_LIGHT`, `STONE`, `STONE_LIGHT`, `CREAM` for the top stone, then `EMBER` for the sun.
Put the mark on `NIGHT` or `PANEL`. Do not outline it or add a shadow.

## Rustic pass (30 Nov 2026, Nate's notes)

Nate asked for a more rustic medieval feel: a detailed mark, a slider that is easier to grab, animation, panel
borders and ornament, and clearer blank space. The tokens are in `theme.rs`. The pieces are drawn on
`brand/boards/orvale-look-rustic.png`.

**Buttons.** Corners are cut at 45 degrees (`BUTTON_CHAMFER`, 4 px), not rounded. Play has a 3 px darker step under
it (`BUTTON_STEP`, in `EMBER_PRESSED`). A pressed button sinks 2 px (`BUTTON_PRESS_DROP`). A focused button has a
2 px `FIRST_LIGHT` ring 3 px outside it. Still 52 px tall, with a minimum target of 44 px.

**Slider.** The track is 8 px (`SLIDER_TRACK_H`), up from 6. Ticks mark every tenth of the range (`SLIDER_TICK_STEP`,
in `RULE`, 6 px high). The knob is 26 px (`SLIDER_KNOB`), growing to 30 px (`SLIDER_KNOB_ACTIVE`) when hovered or
dragged. A pointer within 22 px of the track grabs the slider (`SLIDER_GRAB_PAD`), so the knob does not have to be
hit exactly. Arrow keys step the value.

**Panels.** A flat `PANEL` fill inside a double frame: an outer 1 px `STROKE` line and an inner 1 px `RULE` line,
set `PANEL_FRAME_INSET` (4 px) in. The corners are cut like the buttons (`PANEL_CHAMFER`, 6 px). A header band
(`PANEL_HEADER_H`, 32 px) holds the Marcellus heading over a 40 px `EMBER` underline (`ORNAMENT_RULE_W`).

**Blank space.** Space comes in steps: `SPACE_XS` 4, `SPACE_S` 8, `SPACE_M` 16, `SPACE_L` 24, `SPACE_XL` 40,
`SPACE_XXL` 64. Controls inside one group are `SPACE_GROUP` (16) apart. A section break is a 1 px `RULE` line with
`SPACE_SECTION` (40) on each side. The screen edge is `SPACE_SCREEN` (40) in from the edge. Empty field is `NIGHT`.
A panel is `PANEL` with its frame. Nothing else fills space.

**Motion.** The motion values are fixed in `theme.rs`, all ease-out. Hover 120 ms (`MOTION_HOVER_MS`), press 60 ms
(`MOTION_PRESS_MS`), release 140 ms (`MOTION_RELEASE_MS`). A panel opens in 220 ms (`MOTION_PANEL_IN_MS`), slides
24 px (`MOTION_PANEL_TRAVEL`) and fades up, and closes in 160 ms (`MOTION_PANEL_OUT_MS`). No flashing and no looping
animation on the focus ring.

**Reduced motion is not wired.** The rule was to drop all motion to 0 ms when the OS asks for it. No code reads that
setting yet; `theme.rs` only has a comment that says so. Do this before calling the motion done.

**Where it is built.** The controls, slider and animations are in the menus (`crates/terrane_app/src/menu/widgets.rs`,
`options.rs`). Checked in headless captures only (Linux, lavapipe).

## Where things stand

- Tokens, type sizes, control sizes, the rustic pass and the tests are in `crates/orvale_shell/src/theme.rs`. Names from the
  first pass are unchanged, so no code broke.
- Launcher, adopted: controls are outlined in `STROKE`; no text under 14 px was found in the launcher on this pass; the
  The comments that named the old look are gone from `crates/orvale_launcher` and the menus.
- Pressed buttons use `EMBER_PRESSED` (seven references across the app and launcher; not checked button by button).
- Done (8 Dec): the engine shader comments no longer name the old look (`crates/terrane_app/src/shader.wgsl`, `crates/terrane_props/src/fine.wgsl`). The old `backups/app_v1/` copy was removed in the repo cleanup; git history has it.
- Not seen on the PC GPU: the menus, the Hearthbook and the title screen were checked in headless captures only
  (Linux, lavapipe), so their colours are not judged on the PC. The lighting (#150) was tuned after PC captures.
  Check the title screen and the pause menu on the PC before calling the look final.

## Depth and menus (3 Dec 2026)

The menus and the launcher follow the rules below. They come from the stat-loop design doc, which is still a draft
(PR #95), so treat them as a working rule set, not a shipped design. Seen in capture mode on Linux (lavapipe), not on
the PC GPU.

- **Shadows are hard and stepped, never blurred.** A raised face sits on a `SHADE` shape moved down `SHADOW_STEP` (5 px);
  panels drop `PANEL_SHADOW` (8 px). The launcher uses egui's shadow with blur 0 for the same look.
- **Hover lifts, press sinks.** A hovered button rises `LIFT` (2 px) off its shadow; a pressed one sinks
  `BUTTON_PRESS_DROP` (2 px) onto it. The two are separate animations, so they never cancel out.
- **Light and shade on faces.** A raised face has a 1 px lit line along its top and a 2 px `SHADE` band at its foot
  (`TOP_LIGHT_H`, `UNDER_SHADE_H`). Panels have a `PANEL_HI` band along the top.
- **Carved for input.** Text fields, slider rails and the rail of a toggle sit in `SHADE`, so they read as holes.
- **Panels are double-framed:** an outer `STROKE` line and an inner `RULE` line, both on the chamfer.
- **Primary hover is `GLOW`,** not `FIRST_LIGHT`, so the one warm button stays warm without going white.
- **Tokens added:** `SHADE` (the shadow colour, darker than `NIGHT`, a test checks it), `HAZE_HI`, `PANEL_HI`. A test
  checks every new shade is blue-purple.
- **Launcher text is 14 px at least** (`MIN_TEXT`). The launcher's controls are outlined in `STROKE`.
- **Logo slot.** Every menu draws its logo mark through `look::logo_mark` (menus) or `ui::logo_mark` (launcher). The mark
  is the MARK16 geometry from PR #106, and the wordmark is drawn beside it on each screen.

The second menu style, the plate, is documented in `PLATE_STYLE.md`.
