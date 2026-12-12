# 2026-12-12: crafting table, anvil and enchanting table

Thread "Add crafting table, anvil and enchanting table" (coordinator relay from Nate's message of 12 Dec).

## Made
- Three blocks (`blocks::STATION_DEFS`, ids 412-414, appended last), code-drawn art, recipes (table: 4 planks; anvil:
  6 iron bars + 2 cobble; enchanting table: 3 gem dust + 2 lapis + 2 dark stone).
- `gameplay/station.rs`: `Station`, the anvil's quote/reforge rules, the enchanting hooks. 8 tests.
- The block menu framework: `Hud::use_block`, `Face::Station` in the creative well, header title and icon,
  `orvale_game/src/menu/station.rs` (gear grid, anvil column, enchanting column), `input.rs` on_place hook.
- Fixed a mesher bug: `terrane_app/src/mesh.rs` cut a full cube's block id to 8 bits, so every cube above id 255
  (diorite, calcite, these three) drew another block's art.
- Scripts `station_blocks.input` and `station_blocks_art.input`; captures in the project folder `station-blocks/`.

## Verified (and how)
- `cargo test --release` for orvale_core (786) and terrane_core (299), terrane_app (322); boundary guard; clippy for
  terrane_core. Headless scripts (lavapipe, 1280x720): place, right-click, pick gear, reforge (gem dust 4 to 3, logs 9 to 6,
  prefix set), Esc closes; enchanting table opens with the empty state; crafting table opens the Workbench page.

## Not verified
- Not seen on a real GPU or on a Mac. The morph into the station face is only seen at rest in captures.
- The anvil and the table are cubes, not shaped models. Enchanting table art not looked at close.
- Digests were not rerun (no generation code changed; the table only grew at the end).

## Next
- Wire `station::enchant_*` to `gameplay::enchant` once #1041 is on main, and add `AnvilJob::Combine`.
- Real shapes for the anvil and the table through the model-block system. Chest and furnace panels on this framework.
- Sound events for anvil use, enchant apply and table open (sound thread).

## Follow-up: 3D anvil and workbench sides
Made: anvil as model block (2 orientations), `Pattern::Workbench` for the crafting table sides. Verified: orvale_core/terrane_core/terrane_app tests, boundary guard, station_blocks*.input scripts on lavapipe. Not verified: real GPU/Mac look; the enchanting table is still a cube.
