# Session: harden the inventory against item bugs (2026-12-07)

Thread: "Harden the inventory against item bugs" (project Orvale, asked by nate).

## Made
- `crates/orvale_core/src/gameplay/inventory_fuzz.rs` (new, test only): 400 seeds x 300 random steps over the bag,
  hotbar, gear slots, crafting grid and ground. Steps: add and take materials, drop and merge and swap between slots,
  take one, add gear, equip, craft, take_all, bind and step the hotbar, drop a stack to the ground and pick it up.
  Checks: counts change only by what the step did; a refused step leaves the whole state unchanged; the state is well
  formed; a save round trip (every 25 steps) gives back the bag, grid and hotbar. Plus three focused refusal tests.
- Bug fixed: block items (cobble, grass_tuft) were dropped on save load, both in the bag and in the crafting grid.
  `save/codec.rs` read only material keys. New `stack_key` accepts a block item's name too. Test:
  `block_stacks_in_the_bag_survive_a_save` (failed before the fix).
- `terrane_app/src/app/mod.rs`: `give` accepts block items (cobble), as a pickup would.
- Scripted case `docs/workflow/input-scripts/pack_move_block_stack.input`: give 12 cobble, move it with two clicks,
  check the count stays 12. Fails before the give change (no such material).

## Verified (and how)
- `cargo test --release -p orvale_core`: 371 passed, including the fuzz and the block-stack save test.
- `cargo test --release -p terrane_app`: passed.
- `cargo fmt --all -- --check`: clean.
- Scripted inputs run under Xvfb (Linux, software renderer): `pack_move_item_count` and `pack_move_block_stack`, both PASS.

## Not verified
- Not run on Windows or Mac. Not seen on a GPU; the scripted runs are headless.
- The fuzz does not model the Pack's cursor, held stack or drag ghost (terrane_app `hud/mod.rs`). Those were read, not
  tested. No stuck state was found by reading `Drag`, `release` and `grab`, but that is not a test.
- `TERRANE_INPUT` scripts do not check the save round trip; the fuzz covers it at the core level only.

## Next
- Add a headless script for the Pack's drag and tap-tap with a held stack, then closing the Pack mid-drag.
- Give the drag state machine its own property test (held, armed, land, return) in `hud/mod.rs`.
- Pickup into a full bag should leave the ground drop in place; the fuzz checks this at core level only.
