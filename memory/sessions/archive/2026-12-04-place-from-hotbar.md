# Place held blocks from the hotbar

## Made
- Right-click places the block in the selected hotbar key's bag stack, on the aimed face, and takes one unit from
  that stack in Survival. Creative does not use up stacks. Rules and reasons: `memory/decisions/2026/2026-12-04-block-items.md`.
- `crates/orvale/src/gameplay/inventory.rs`: `item_block`, `placed_block`, `Hotbar::held_block`. The bag accepts a
  block's registry name as a material key.
- `crates/orvale/src/mode.rs`: `GameMode::stocks_blocks`.
- `crates/terrane_app/src/worker.rs`: `Cmd::Place` carries the bag slot. `place_block` returns the cell it used, and
  `may_place` enforces air or water for cubes, and air on earth for plants. The worker sends `Msg::Placed` on success.
- `crates/terrane_app/src/app/input.rs`: `on_place` sends the held block and the slot. It no longer plays the sound.
- `crates/terrane_app/src/app/frame.rs`: `Msg::Placed` takes one unit from the slot if it still holds that block, and
  plays the place sound. The title shows a block's name (`cobble` as "Cobble"). The capture's `edit_place` uses cobble
  with no slot, so the preset does not depend on the hotbar.
- Removed `build_block` (the cobble-only placement).

## Verified
- `cargo test --release -p orvale`: all pass (161). New: block names are items, air and water are not, ingredients are
  not blocks, placing a block stack reads as a block.
- `cargo test --release -p terrane_app`: all pass (121). New: a plant goes on grass and not on stone. Existing
  placement tests changed to the new return type and still pass (aimed face, own body refused).
- `cargo test --release -p terrane_core --test boundaries`: passes. First run failed because `input.rs` named
  `orvale`; the held-block lookup and the Creative rule moved into the game crate.
- `cargo test --release -p terrane_core`: all pass.
- `cargo fmt --all -- --check`: clean. Clippy warning count is the same as before (45).
- Headless capture on Xvfb with lavapipe: `TERRANE_CAPTURE=preset:edit_target,edit_break,edit_place` ran and wrote three
  PNGs with no panic. Seen on lavapipe only, not on the PC.

## Not verified
- Not seen running with a block in hand. The `edit_place` frame shows the aim outline and the hotbar, but I could not
  tell from it whether the cobble went down, so nothing is claimed about the look.
- Not verified on the PC's GPU, or on macOS (CI covers the build).
- Survival count-down, the sound, and the right-click in a real window were covered by unit tests and code reading only.
- Nothing in play gives a block stack yet (see the decision file). So a player cannot hold a block in a normal game yet.

## Next
- Decide where block stacks come from in play (breaking gives the block back, or a later crafting or loot pass).
- Plants placed over a generated plant prop: the world does not check props, so a cube can be placed where a generated
  grass prop stands. Check in the game.
