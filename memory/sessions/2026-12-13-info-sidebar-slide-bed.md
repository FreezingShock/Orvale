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

## Layout fixes (declutter audit, same PR)
- The sidebar takes the minimap block's right edge and width (min 200), via `Game::info_side_ui(column: Rect)` (the rect `map::draw::minimap` returns).
- Its bottom stays 24 points above the bottom-right buttons (button top is 109 points up, `book::hud_buttons`); a section that does not fit is dropped, session/companion first, then the quest. Under 800 points tall the XP lines are left out.
- Seen at 1280x720 and 1920x1080 (headless). Not seen at 1470x956 or on a real GPU. The 109-point figure is copied from `book::hud_buttons`; if that changes, update `BUTTONS_CLEAR` in `info_side.rs`.
