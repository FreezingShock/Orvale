# Numbers use Micro 5; Nate's icon set and the 16-colour chat palette are the tooltip look

Status: accepted (Nate, 10 Dec 2026, 05:05-05:07 UTC). Supersedes 2026-12-08-number-font-pixelify.md.

- Value font: Micro 5 (SIL OFL 1.1, Soft Type Project), `crates/orvale_core/assets/fonts/Micro5-Regular.ttf`. It is drawn on an 11 pixel em, so `look::number_font` snaps sizes to multiples of 11 points (crisp at 1x). Pixelify Sans is removed.
- Icons: Nate's own 112-glyph set, ported to code (`orvale_core/src/glyphs.rs`, 14x14) with a 28x28 hi-res version (`glyphs_hi.rs`, made by `tools/glyphs_hires.py`: Scale2x smoothing plus lit/shade edges). Every `Stat` maps to a glyph in `stats::ICONS`. Inline rows use 14x14 at 2 pt a cell; the profile slots use 28x28 at 1.5 pt.
- Colour: `orvale_core/src/chat_palette.rs` is the one source (codes 0 to f). Rarity colours (`theme::RARITY_*`) and `stats::colour` read it. Rarity map: Common f, Uncommon a, Rare 9, Epic 5, Legendary 6, Mythic d, Divine b. The Halo outline reads the rarity colour, so it follows.
- Tagged text: `chat_palette::parse` and `hud_tip::paint_tagged` read `&a`, `&l` (bold), `&r`, `&&`.
- Known weak spots: Blue (9, Rare, Crit) and Dark Purple (5, Epic) have low contrast on the dark plate; Reach is now Dark Red (c would be clearer).
