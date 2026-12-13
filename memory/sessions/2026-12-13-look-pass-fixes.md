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

## Round 2 (rerun on cbcbbc36)
- Runner: read `$p.Handle` after Start-Process so ExitCode is not empty; an empty code no longer reads as failure. Added hand_hold_sugarcane/paper, shore_band, waterline presets and the banner_menu script.
- enchant_table_walk: `wait_settled` before the first shot (platform chunks meshed late, so far shots were sky) and stepped `stand` positions instead of a real walk (it crossed the 4.5 to 6 block book range in under a second, so all shots looked alike).
- station_blocks and banner_menu moved from (-6.6, 55, 0.5), which sits beside a tall wall since the village rebuild, to open paving at (0.5, 54, -14.5) facing +z (the hud_full spot). menu_fit_* scripts still use the old spot; they passed, so left.
- collections_milestones: 8 s wait so the Hearth Level-up banner is gone before the book opens.
- Not verified: any of this on a GPU; the new anvil spot is a guess from hud_full's ground height.

## Round 3 (rerun on bb517251)
- Root cause of the table "selected but not drawn", the dark anvil shot, the figure hiding the anvil and the banner close-ups: the camera was in the FRONT view. The game starts behind the player; R goes Behind -> Front -> First. station_blocks and enchant_table_walk pressed R once (front view: camera ahead of the player, looking back), so the table was behind the camera and the aim outline streaked. Not a draw bug. Both now press R twice (banner_menu already did).
- Shallower aim for station_blocks and banner_menu (pitch -0.5, about 2.8 blocks to the target) so the object is not a full-screen close-up.
- Lesson: a script that wants first person presses R twice from a fresh start; check the HUD for the hand and no figure.
