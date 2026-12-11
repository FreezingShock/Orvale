# Session: placed blocks vs items (7 Dec 2026)

## Made
- Found the item-to-block mapping is right: every placeable block item places its own block id.
- Only mismatch: `orvale:oak_log` held as a log-material model while it places the `trunk` block. Fixed: `item_look::of_key`
  draws any item that places a block as that block (`inventory::placed_block_of_key`).
- New test `every_placeable_item_places_its_own_block_and_holds_its_model` (orvale_core, creative.rs).
- Capture presets generalised: `hand_hold_<item>` holds any catalogue item; `edit_place_item_<item>` puts down that item's block.

## Verified (and how)
- `cargo test --release -p orvale_core` 446 passed; `cargo test --release -p terrane_core` passed.
- Headless captures (Xvfb + Mesa lavapipe) of held items: birch, trunk, coal_ore, stone, cobble, plank, lantern, marble,
  iron_ore, dark_stone, sand, clay, oak_log. Held items draw at normal size; no giant held slab reproduced.

## Not verified
- The placed-block captures (`edit_place_item_*`) do not show the placed block clearly; the camera pose needs work.
- The "giant dark slab" in the user's screenshot is most likely a placed block next to the eye, not the held model. Not reproduced.
- Birch and coal in the world are flat-colour cubes while held models have bark and ore detail. The "Overhaul block art
  and palette" thread owns that; not changed here.
- No GPU check on the PC (none requested).

## Next
- Coordinator: DEFS order is untouched, so draft #469 ids are safe.
- Fix the placed-block capture camera; check coal ore placed near the eye.
