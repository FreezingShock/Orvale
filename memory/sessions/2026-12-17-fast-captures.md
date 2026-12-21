# 2026-12-17 Faster headless captures

## Made
- `TERRANE_CAPTURE_UI=1`: poses skip the world sync and the world streams one chunk. `TERRANE_CAPTURE_VIEW=<chunks>`: in-game shots stream only that far. `TERRANE_CAPTURE_CROP=x,y,w,h`: save a rectangle. All in `capture.rs`, hooks in `app/frame.rs` and `app/mod.rs` (`capture::view_for`). New wrapper `tools/shot.sh ui|game`.
- Docs: `docs/REFERENCE.md` rows, `docs/kb/PATTERNS.md` capture row.

## Verified (and how)
- Measured on the 4-core cloud box, lavapipe, release build: the whole cost is the first pose waiting for the world (about 40 s); later poses 1-3 s. Three tooltips 50 s -> 5 s with UI mode. `spawn` 45 s -> 19 s with VIEW=2. Panel pixels of `hud_tip` match the full capture; only the blurred backdrop differs (viewed both).

## Not verified
- Not run on a real GPU or Windows/Mac. In-game presets at VIEW=2 show less distant terrain (not for LOD or fog checks). Scripted-click captures (TERRANE_INPUT) are not changed.

## Next
- A `TERRANE_CAPTURE_UI` backdrop pass could be skipped entirely; presets that need a named item/state could get a generic `ui_item_<id>` preset.
