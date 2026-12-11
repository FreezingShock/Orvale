# Session: creative menu window (2026-12-07)

## Made
- `orvale_core::gameplay::creative`: the item list built from the registry, Decor and Food tags, id order, category and
  search filter, `stack_for` (a listing to a bag stack). Air and water are left out (`item_block` refuses them).
- `orvale_game::menu::creative` (drawn by the game through `Game::creative`; the engine only holds the Hud state and the closure): the creative window. In Creative mode E opens it (all items ordered by id, tabs for All
  and the eight categories, a search box, a 9-wide scrolling grid, the bag's hotbar, and a Pack tab that opens the survival
  gear face). A click takes a stack into the bag.
- Input: E in Creative mode calls `Hud::press_creative`. M while the creative window is open switches to the Hearthbook.
- Capture preset `hud_creative` (Creative mode, creative window open, All tab).

## Verified (and how)
- `cargo test --release -p orvale_core`: 392 pass, 1 ignored. `terrane_core`: pass. `cargo fmt --check`: clean.
- `cargo build --release -p terrane_app` and clippy on terrane_app and orvale_core: clean for the new code.
- Headless capture on Xvfb (`TERRANE_CAPTURE=preset:hud_creative,hud_pack`): `creative_v1.png` in
  /mnt/project-files/creative-menu/ shows the layout. Software renderer, so GPU-only bugs are not covered.

## Not verified
- Clicking an item in the game, and the Pack tab switch, were not run with TERRANE_INPUT. No script yet.
- Drag-and-drop from the grid to the hotbar is not built. Click only.
- The search box hint ("Search items") does not show in the capture. The field works in code but is not seen typing.
- Armour and Special are empty. The Hearthbook shares no code with this window.
- Nothing seen on the PC GPU.

## Next
- Scripted input for click and Pack tab. Drag to hotbar. Search hint colour. PC capture after merge.
