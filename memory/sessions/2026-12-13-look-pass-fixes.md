# 2026-12-13 Look pass fixes

## Made
- Runner: every launch isolates settings with ORVALE_CONFIG_DIR as well as APPDATA (the game prefers the former; the 13 Dec PC run showed the Hearthbook on Z, so scripts pressing M opened nothing). Capture launches now fail loudly on a non-zero exit or "capture failed"; gallery uses `block_gallery` (not `_0`). Same isolation added to gpu_check.ps1.
- enchant_table_walk.input: `# env:` headers for the table lab (the runner only reads those; the shots were of open sky).
- station_blocks.input: a second, backed-up shot of the whole anvil (shot 1 is a close-up by design, not a jam).
- hud_icons_*, hud_rarity_*, hud_iconfx_* captures clear start-up toasts like hud_book does.

## Verified
- Read the PC pictures and report. Nothing compiled (no ALSA here); CI compiles the frame.rs edit.

## Not verified
- That ORVALE_CONFIG_DIR (or Nate's real settings) was the cause of the Z key; a rerun shows it (HUD cap should read M).
- hud_full's white minimap square: the map's cloud cover over a tile the map feed had not filled yet (known feed lag), left as is.

## Next
- Rerun the look pass; then banners and sugarcane shots.
