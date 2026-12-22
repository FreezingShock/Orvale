# Menu scripts press controls by name

## Made
- `tap <control>` and `hover <control>` find a control by the name it was drawn with (`targets.rs`), so a menu script works
  at any window size and after a layout change. `mouse middle <x> <y>` does the same for the map.
- `wait_for <ms> <check>`, `talk <role>`, `film <name> <frames> <gap ms>`, `expect trade|wheel open|closed`.
- Ten menu scripts use them. New: `menu_transitions` and `pack_transitions`, which film twelve frames of every main move.
- Fixed: of the seven HUD buttons bottom right, only the last (Sack of Sacks) took the pointer. Each button's egui area
  began at the screen's corner, so the last one lay over all the others. A unit test clicks all seven.
- Fixed: the portal wheel's hint "Drag to a fold" had the gold diamond over a letter.
- `face_crowd` no longer stands the player inside a tree trunk.
- Names cost one flag read per control unless a script runs.

## Verified (and how)
- terrane_app (448), orvale_game (53) and boundary tests, clippy on terrane_core, game and launcher builds.
- Headless at 1280x720 and 1920x1080, every check passing and the shots looked at: `title_menus`, `pause_sky`,
  `mode_switcher`, `conjure_button`, `sign_text`, `trade_menu`, `furnace_menu`, `menu_fit_chest`, `menu_fit_furnace`,
  `world_map_menu`. At 1280x720 only: `menu_transitions`, and `pack_transitions` in two halves (Pack, then switcher and wheel).

## Not verified
- Motion on a real GPU: the software renderer draws about one frame a second, so the strips skip the moves.
- `menu_transitions` and `pack_transitions` at 1920x1080.

## Next
- PC: every script above at 1280x720 and 1920x1080.
- At 1280 wide the experience bar overlaps the map button.

## Lessons
- Four copies of the game at once run a 16 GB box out of memory: about 2 to 3 GB each, so two or three.
- An egui `Area` placed at the screen's corner covers everything up to its content, and takes the pointer from there.
  In `docs/pitfalls/menus.md`.
- Wait on a state, not a time, and press by name, not by pixel. In `docs/pitfalls/input-scripts.md`.
