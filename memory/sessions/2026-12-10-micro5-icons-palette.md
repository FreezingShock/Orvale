# 2026-12-10 Micro 5, Nate's icons, chat palette

## Made
- Micro 5 number font (integer pixel scale), Pixelify removed.
- Nate's icons in code: 14x14 and generated 28x28; every stat mapped; tooltip rows (ROW_H 30), tooltip header, health bars, profile slots use them. `draw_mono` takes any size and draws one mesh (a 1 pt `rect_filled` per cell vanished).
- `chat_palette.rs`: 16 colours, `&` tag parser, tests. Rarity and stat colours read it. `hud_tip::paint_tagged` draws tagged text (used for the empty-slot line); `body_bold` font family added.

## Verified (and how)
- `cargo test --release` for terrane_core, orvale_core, terrane_app, orvale_game: all pass (boundary guard included).
- Headless captures at 2560x1440 (lavapipe): hud_tip_stats, sword, verdant, hud_book_attrs_combat and mining. Sheets in /mnt/project-files/tooltip-icons/.

## Not verified
- Nate's PC (real GPU), Mac. 8, 0 and % in Micro 5 read acceptably at 2560x1440 but not checked at 1280x720 (UI scale 0.8 breaks the pixel grid).
- Glyph names (e.g. E00D as Strength) are a reading of the font layout; Nate to confirm.

## Next
- Footer hint line and ability block (tooltip frame A/B/C still unpicked).
- Convert remaining theme-coloured tooltip text to chat codes; check the menu-rebuild thread's files before touching book pages beyond profile.rs.

## Follow-up (same day)
- Nate: tooltips too big. Icons now 14 cells at 1.5 pt (21 pt), ROW_H 24, header icon 1.5 pt a cell.
- Plain 4x upscale vs smoothed 28x28 compared on Hearthbook > Your Profile > Combat; smoothed recommended for big icons (sheet in /mnt/project-files/tooltip-icons/).
