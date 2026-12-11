# 7 Dec 2026: Minecraft-style click moves in the Pack

## Made
- `orvale_core` slots: `pick`, `place_held` and `stow` (core rules for a click-held stack), with unit tests.
- Pack, hotbar, crafting cells and gear slots take left and right clicks through `hud::hand_click`.
  `click_slot` is gone; a click-held stack now leaves its slot. Dragged stacks work as before.
- Creative grid: a right click takes one item into the bag.
- Input script `docs/workflow/input-scripts/pack_click_stack.input`.
- Decision: `memory/decisions/2026/2026-12-07-click-stack-rules.md`.

## Verified
- `cargo test -p orvale_core`: slot tests pass (32, including 13 new).
- `cargo test -p orvale_game --test drag_state`: pass. Rewritten as a 300-seed property test over clicks, drags and
  closes: items conserved between bag and hand.
- `cargo test -p terrane_app --lib`: 226 of 227 pass. The one failure is `the_pack_clears_the_hotbar_at_common_sizes`
  (a layout test). This diff does not touch layout. I did not run it on `main` to confirm it fails there.
- `TERRANE_INPUT=pack_click_stack.input` under xvfb-run at 1280x720, seed 7: all 12 checks pass, and the mid-hold
  shot shows the four-item ghost on the pointer.
- Script coordinates were wrong at first (the hotbar row is at y 625, not 584). Fixed and checked against a shot.

## Not verified
- Not seen on a GPU or on Windows/Mac. The script run is headless Linux.
- Hand-click feel (ghost lift, pop on place) is not judged by eye.
- Gear and crafting-cell edge cases are covered by core unit tests only, not by the input script.

## Next
- Nate to try right-click and left-click on the PC run after merge.
- The `the_pack_clears_the_hotbar_at_common_sizes` failure: check on `main`.
