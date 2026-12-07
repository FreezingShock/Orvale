# Session 2026-12-07: armour equippable

## Made
- Shift-click on a bag or hotbar cell that holds gear puts it on (`hud::shift_equip`). Right-click on a hotbar cell now
  equips too, as it already did in the bag. Drag into a gear slot already worked; slot acceptance is the existing
  `Layer::Armour(piece)` check in `slots.rs` (`gear_fits`), so the ore-chain tiers (#464) need no change here.
- Empty armour slots show a faint code-drawn 8 by 8 silhouette of their piece (`blank_armour` in `pack.rs`).
- Two sounds in the existing sound table: `Event::Equip` (`Ui::Equip`, a metal clink) and `Event::Unequip`
  (`Ui::Unequip`). A drag that lands in a gear slot plays Equip; one that comes out of a gear slot plays Unequip.
  Shift-click and right-click play Equip.
- Input script `docs/workflow/input-scripts/pack_armour_equip.input`.

## Verified (and how)
- `cargo test --release -p orvale_core` (441 passed), `-p terrane_core` (all suites passed, boundary guard included),
  `-p terrane_app` (208 passed). `cargo fmt --check` clean. `cargo check -p terrane_app` clean.
- `TERRANE_INPUT` run under `xvfb-run` on Linux (software renderer): helmet shift-click, boots right-click, leggings
  dragged into their slot, chest drag refused, helmet dragged back to the hotbar. Shots in `/mnt/project-files/armor-equip/`.
- Save: armour already writes to the save file through `save/codec.rs` (`write_gear`, `armour_key`). Not re-tested here
  with a new armour round-trip.

## Not verified
- Not built or run on Windows or macOS. Not seen on the PC GPU.
- Sounds were not heard. CI cannot hear them.
- Silhouette art was read at 1280x720 only. It is small and rough at that size.
- Right-click on an equipped piece in a gear slot does not take it off (only drag or click does).
- The unique armour save path was not given a new test.

## Next
- Check the silhouettes and the equip sounds on the PC after merge.
- A right-click or shift-click on a worn piece to take it off, if Nate wants it.
