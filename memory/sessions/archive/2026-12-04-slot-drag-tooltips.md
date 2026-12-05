# Slot dragging and rarity tooltips (2026-12-04)

## Made
- Drag and drop between the Pack's bag, its hotbar row, the four gear slots, the crafting cells, and the on-screen hotbar
  as a drop target. A lifted ghost copy follows the pointer on a spring, leans with its speed and wobbles when it stops.
  A landing flies into its slot; a refused drop springs back. Slots stay empty while the ghost is in flight, then pop in
  with a small overshoot, so nothing jumps.
- Merge and swap rules (see `memory/decisions/2026/2026-12-04-item-rarity-and-tooltips.md`).
- Tooltips rebuilt in the Orvale look: sharp panel, Marcellus name in the rarity colour, Spectral lines, outlined tabs for
  tags, and a full-width footer "RARITY KIND" in caps. No stack count. Shown for bag, hotbar, gear and the crafting output.
- Rarity for every material (table in `gameplay/rarity.rs`), kind names in `gameplay/kind.rs`.
- Generic damped spring in `terrane_core::spring`.
- Capture presets `hud_drag` (a lifted axe leaning over a slot), `hud_tip` (gem dust, RARE BLOCK) and `hud_tip_gear`
  (a reforged axe, UNCOMMON AXE).
- Boundary test: the new drawing code is in `hud/mod.rs`, which is already a known break. No new files under `terrane_app`
  name the game. Rules and tooltip content are in `crates/orvale`.

## Verified
- `cargo fmt --all -- --check` clean.
- `cargo test --release -p terrane_core` (includes `boundaries` and the new spring tests), `-p orvale`, `-p terrane_app`
  all pass. New unit tests: merge limit, swap, gear fit, hotbar binding swap, crafting cells, footer text, no stack count,
  every material has a rarity row.
- `cargo build --release -p terrane_app` builds on Linux. Clippy shows no new warnings in the files this change touches.
- Headless capture on Linux (xvfb, lavapipe software Vulkan) at seed 7: `hud_drag`, `hud_tip`, `hud_tip_gear` checked by eye.
  The tooltip panel, tabs and footer read cleanly; the drag ghost sits over slot 13 and the source slot is empty.

## Not verified
- Not run in a live window. Mouse drags, the spring feel and the pop-in timing are untested by a person. A capture shows
  one frame, so the motion is checked only by the unit tests on the rules and the spring.
- Not seen on the PC's GPU. The ghost uses plain shapes, so no GPU-only path is expected, but the PC should check it.
- Storage page (Hearthbook) keeps the old click-only slots and the old tooltip path. It does not take drags yet.
- macOS build not run here (CI does it).

## Decisions
- The game rules and tooltip text live in `crates/orvale` so `terrane_core` and the engine-side `terrane_app` files do not
  name the game. The drawing stays in `hud/mod.rs` because it is already a listed break.
- Sapling is Uncommon (it was Common) so the one thing that drops it reads as worth noticing.

## Next
- Move rarity and kind onto the block registry when it lands (`blocks.rs`).
- Drags for the Hearthbook Storage page.
- Move the HUD drawing into the game crate when the menus move (the known-break list).
