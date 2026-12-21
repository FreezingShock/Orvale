# Icons, numbers and text colour

Status: as of `main` at c7b50cf (10 Dec 2026). Facts checked by reading the code. Not seen on a GPU or a Mac.

This covers three things that every menu and tooltip now shares: Nate's pixel icon set, the Jersey 10 number font, and the
16-colour chat palette that colours text. Use these; do not draw your own icon, number font or hex colour.

## 1. The icon set (14 by 14 glyphs)

- **Source:** Nate's Custom Icons set: 112 pixel glyphs, 14 by 14 cells. In `crates/orvale_core/src/glyphs.rs`, `X` is a
  set cell and `.` is clear. `glyph("E010")` returns one; an unknown code returns the first glyph.
- **Codes** (from the module comment in `glyphs.rs`, the table is the source):
  - `E000` to `E02E`: attributes (for example `E000` is the heart, `E001` attack speed).
  - `E050` to `E05B`: skills.
  - `E060` to `E068`: arrows and marks.
  - `E070` to `E088`: mob types.
  - `E090` on: weather.
  - `2714` check, `2716` cross.
  - `E00D` is Strength (it is in the table at `glyphs.rs` line 282).
  - The names in `GLYPHS` (`heart_up`, `attack_speed`, and so on) are a reading of the shapes, not the font's own names.
- **Drawing:** one colour with a hard drop shadow, through `terrane_app::menu::sprite::draw_mono(painter, glyph, colour, at, px)`
  (`crates/terrane_app/src/menu/sprite.rs`). Each glyph takes the colour of what it marks.
- **Stats use them:** `Stat::icon()` in `crates/orvale_core/src/stats.rs` returns the glyph for each stat. Every stat line
  in a tooltip and on the profile uses that, so a new stat needs an icon row there, not a new painter.
- **Scale is whole numbers only.** `px` is the size of one glyph cell in points, with no smoothing. A glyph is 14 cells,
  so its drawn square is `14 * px` points.

| Place | `px` | Drawn square | Where in code |
| --- | --- | --- | --- |
| Item tooltip stat rows | 1 | 14 pt | `crates/orvale_game/src/hud_tip.rs` (stat rows, around line 171 and 184) |
| Tooltip header preview | 1 | 14 pt | `crates/terrane_app/src/menu/tooltip.rs` `HEAD_PX` (line 20) |
| Profile stat slots | 2 | 28 pt | `crates/orvale_game/src/menu/book/profile.rs` (around line 607) |

- **Skill glyphs** (#918): `glyphs::skill_glyph(key)` maps the five Profile skills to `E050` (combat), `E051` (farming),
  `E052` (fishing), `E053` (mining) and `E054` (foraging). General has no glyph and keeps its cairn.

**Mismatches to know about (the code wins):**

- The commit that set these sizes (f719ed0, #912) said "3 pt in profile slots", and its PR body said "1.5 pt" for the
  tooltip header. The code has 2 for profile slots and 1 for the header, so the PR text is stale.
- `crates/terrane_app/src/menu/tooltip.rs` line 19 says the header icon is "two points a cell", but `HEAD_PX` is `1.0`.
  The comment is wrong. Fixing it is a one-line code PR; this doc does not change code.

**Not the same set:** the Hearthbook's 12 by 12 sprites (`crates/orvale_core/src/hub/sprites.rs`, used for skill and
gear slots on the profile) and the item icons baked from world art (`crates/terrane_app/src/icon_bake.rs`). A glyph is
never a sprite and an icon is never a glyph.

## 2. Jersey 10 for numbers

- **Font:** `crates/orvale_shell/assets/fonts/Jersey10-Regular.ttf` (SIL Open Font License, `OFL-Jersey10.txt` beside it).
  Nate's pick, 21 Dec 2026, in place of Micro 5. Loaded as `FONT_NUMBERS` in `crates/orvale_shell/src/theme.rs`,
  registered as the family `jersey10` in `crates/terrane_app/src/menu/look.rs`, with Spectral as the fallback.
- **Use it for:** hotbar counts, health and mana values, tooltip stat amounts and the info sidebar's values. Names stay
  in Spectral (the sidebar's biome name is Spectral SemiBold). Titles stay in Marcellus.
- **Size rule:** the font sits on a grid of 75 units in a 1400 unit em, so it is crisp at multiples of
  `look::NUMBER_PIXEL_EM` (18.67 points; capitals are 10 font pixels). `look::number_font` gives one step below 28 points
  and two from 28 up. Do not pick a random size for a number.
- **No tabular figures:** a number's width changes with its value. Right-align a column by measuring each one.
- **Not checked:** the whole-pixel rule on a Retina Mac screen and at Windows 125 % or 150 % scaling.

## 3. The 16-colour chat palette

- **Source:** `crates/orvale_shell/src/chat_palette.rs`. Sixteen colours in code order `0` to `f`: Black, DarkBlue,
  DarkGreen, DarkAqua, DarkRed, DarkPurple, Gold, Gray, DarkGray, Blue, Green, Aqua, Red, LightPurple, Yellow, White.
  Nate's 10 Dec pick.
- **Single colour source:** tooltips, stat names, rarities, the bevelled pills and the rarity halo read these. Do not
  type an RGB value into a panel. `Chat::rgb()` is the value.
- **Tags in tooltip text:** `&0` to `&f` set a colour; `&l` is bold; `&r` resets colour and bold. A colour tag does not
  clear bold; `&r` does. `&&` is a literal `&`. An unknown code is printed as written.
  Example: `"&a+5 &7Defense"`.
- **Parsing and drawing:** `paint_tagged` in `crates/orvale_game/src/hud_tip.rs` (around line 86).
- **Tests:** the palette module has its own tests for code order and parsing. Run `cargo test --release -p orvale_core`.

## Next improvements

- Confirm the profile slot size (2 pt in code, 3 pt in the PR text) on the PC. Then fix the stale comment at
  `menu/tooltip.rs` line 19 in a small code PR.
- Nate has not yet confirmed the glyph names. If he wants other names, change the `NAME` column, not the codes.
- Check the number font pixel rule on the Mac's Retina screen.
- Any new glyph set (weather, mobs) needs its codes checked against the `E0xx` ranges above before it is added.
