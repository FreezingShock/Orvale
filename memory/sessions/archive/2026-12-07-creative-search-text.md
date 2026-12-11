# Session: creative search box text hidden (2026-12-07)

## Made
- Cause: `search()` in `orvale_game/src/menu/creative.rs` drew the box's fill and edge after the text field, so the
  fill covered the typed text and caret. The fill and edge now go down first, and the field is drawn over them.
- The field has an explicit id (`creative_search`) so the focus edge still lights up.
- Capture preset `hud_creative_search` (search set to "stone") for the proof shot.

## Verified (and how)
- Capture `hud_creative_search`: typed text shows in the box. Saved as /mnt/project-files/creative-menu/search_typed_text.png.
- `cargo test -p orvale_game -p terrane_app`: pass.

## Not verified
- I did not reproduce the hidden text on the old build. The cause comes from the draw order in the code.
- The caret blink and focus edge were not captured (the preset is not focused).
- Typing with a real keyboard on the PC.
