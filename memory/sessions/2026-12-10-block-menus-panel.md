# Block menus: panel, right-click, saving (10 Dec 2026)

## Made
- Right-click a chest or furnace opens its panel above the Pack, with the bag below (Pack opens on gear). Closing the Pack puts the contents back.
- Panel slots come from each block's `Layout`. Furnace shows burn bar (fuel) and progress arrow.
- Shift-click a container slot: stack goes to the bag. Shift-click a bag or hotbar slot while a menu is open: moves into the container as far as the accepting slots take it.
- Furnaces smelt in game time (20 steps a second, capped per frame). Contents save with the world in `containers.dat`, written only on change.
- Engine stays generic: `Game` trait hooks (`use_block`, `block_menu`, `tick_blocks`, `load_blocks`, `save_blocks`), and a `Hud` flag plus queue for shift-clicks. Chest/furnace code is in `orvale_game/src/blocks.rs`, so the boundary guard passes without a KNOWN_BREAKS entry.
- Unit tests (orvale_game `blocks`): open/close round trip, non-menu blocks refused, furnace smelts while open, closing the Pack ends the menu, save and load keeps furnace state.

## Verified
- `cargo build --release -p orvale_game -p orvale_launcher --locked` passes on Linux (after tools/setup_linux.sh).
- `cargo test --release -p orvale_core -p terrane_core -p terrane_app` and the orvale_game `blocks` tests pass.
- Boundary guard (`terrane_core/tests/boundaries.rs`) passes.

## Not verified
- Not seen running. No screenshot, no TERRANE_INPUT script, no PC GPU run. Layout, bar positions and glass/bevel match are unchecked.
- Breaking a chest or furnace does not drop its contents; the stored contents stay in the map under that position.
- Chest and furnace are not in the creative or give lists, so a player cannot get them yet.
- No motion on open or close; the panel appears at once.
- Dragging a stack from the bag cursor into the panel is not done; only shift-click moves items.

## Next
- Captures and a TERRANE_INPUT script (open chest, shift-move, furnace smelt) under /mnt/project-files/block-menus/.
- Drop contents when a menu block is broken.
- Expose chest and furnace in creative once the captures look right.
