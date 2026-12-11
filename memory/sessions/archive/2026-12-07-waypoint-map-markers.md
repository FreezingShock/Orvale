# Session: waypoint map markers (7 Dec 2026)

## Made
- `terrane_app/src/map/draw.rs`: `Pin` (x, z, colour, shape, label) and `PinShape` (diamond, square, triangle, star, flag, ring), drawn by `paint_pins` on the fullscreen map and the minimap, with a name plate to the right. The map takes a plain list (`pins` in `FullInfo` and `MiniInfo`); it names no game.
- `terrane_app/src/app/waypoints.rs`: turns the world's waypoints on the map into pins; maps the 12 icons to 6 shapes; sets the Spawn built-in (landmark 0) and Home.
- `app/mod.rs`: loads `waypoints.txt` when a world opens (before the headless return, so scripts and captures see it, read only); `app/chat_keys.rs`: `/sethome` refreshes Home in the list; builds the pins per frame.
- `docs/workflow/input-scripts/waypoint_map.input`: minimap and fullscreen shots with labels.

## Verified
- `cargo build --release -p terrane_app` and `-p orvale_game --bin terrane_app`: build (4 warnings, none from this code except the pre-existing float literal ones).
- Scripted run on Linux under xvfb with llvmpipe, seed 7, with four saved waypoints (one hidden on the map). Shots: `waypoint_map` minimap and fullscreen. Labels read; the hidden waypoint is absent; Spawn label shows at the plaza.
- `cargo test -p terrane_app`: 224 pass, 1 fails: `hud::pack::tests::the_pack_clears_the_hotbar_at_common_sizes`. It fails the same way on the base branch, so it is not from this change.

## Not verified
- No look check on Nate's PC (GPU). Llvmpipe is software rendering.
- Label crowding near spawn is visible: Spawn, Old Mill and Dusk Star overlap at the default zoom. Not fixed.
- `WorldPlan::new` now runs at each world open for Spawn. Not benched.

## Next
- Chat command and menu for create, rename, icon, tint, visibility, delete, teleport (gated by cheats or creative).
- Right-click menu rows (`menu_body`) and a Waystones list page in the Hearthbook.
- In-world billboards with fade near the player (needs a GPU run).
