# Creative menu: drop a held stack to delete it

## Made
- A stack held by click (from the bag or hotbar, or taken from the creative grid) is now thrown away by a click on the
  creative grid. Left click throws the whole stack; right click throws one item and keeps the rest in hand.
- A click on the tabs or the scrollbar does not throw it (both sit outside the grid rectangle).
- The grid's trash hint (red) now also shows while a stack is held by click.
- Input scripts: new `creative_drop_delete.input` (12 checks). Fixed stale coordinates and the item key in
  `creative_trash.input`, `creative_grab_place.input` and `creative_menu.input` (the hotbar moved to y 596 and the first
  grid item is `acacia_log`, not `autumn_leaf`).

## Verified (and how)
- Linux, headless: `cargo build --release -p orvale_game --locked`, then `TERRANE_INPUT` runs under xvfb.
  - `creative_drop_delete`: 12 PASS with the fix; FAIL on the pre-fix code (`expect count acacia_log 0 (got 99)`).
  - `creative_trash`, `creative_grab_place`, `creative_menu`, `creative_tabs`, `creative_first_open`: all PASS.
  - `cargo test --release` for terrane_core, terrane_app, orvale_core, orvale_game: all pass.
- The fixed build ran the scripts only on Linux, not on Windows or Mac, and not on the GPU.

## Not verified
- Live GPU look of the red hint and the held-stack ghost on the PC (the GPU check runs the scripts after merge).
- Mac and Windows builds (CI).

## Next
- After merge, read the PC GPU check result for `creative_drop_delete`.
