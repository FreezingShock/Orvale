# 2026-12-13 Info sidebar: F1 slide and bed row

## Made
- The sidebar is a piece of the F1 hide move (`hud/hide.rs`): it slides out to the right edge with the minimap and the buttons.
- Bed row under Weather: distance in blocks to the respawn bed (rose pin glyph E067, green value), or "Not set". The window feeds it from `App::bed_spawn` and the player's feet.
- `SkyFeed` renamed `HudFeed` (it now carries more than the sky). Script `docs/workflow/input-scripts/info_side_hide.input`.

## Verified (and how)
- Release build, fmt, `info_side` tests. Headless captures: bed row (demo 212 blocks), and the script's four shots (shown, mid, hidden, back) as a strip: the sidebar leaves and returns with the minimap.

## Not verified
- Real GPU look. The "Not set" row came from the live script run; a set bed was seen only through the capture preset's made-up 212.
- The move is fast: the "mid" shot at 8 frames already shows it fully gone on this software renderer.

## Next
- A HUD spacing pass may change the sidebar's top gap (coordinator is relaying that).
