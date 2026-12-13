# Leather armour and spears

## Made
- Leather set (tier 1) from Hide: items, set row, bonus rows, icons (`item_forge::leather_armour`), worn model.
- Spear line (`gameplay/weapons.rs`): 4 spears, 24-voxel model, held a third up the shaft, forward first-person pose, `SPEAR_JAB` move, Reach line on the tooltip, held spear adds to the Reach attribute and melee range.

## Verified (and how)
- `cargo test --release -p orvale_core` (984 pass); `cargo build --release -p orvale_game`.
- Headless (lavapipe) captures: dwarf_armour_leather_front/side, hand_hold_iron_spear (rest and jab) in /mnt/project-files/leather-armour/.

## Not verified
- Real GPU. Third-person spear hold and jab not seen. Reach/jab hitting a live creature not played. Tooltip Reach row not captured. Leather piece stats and spear numbers are placeholders.

## Next
- PC check of the jab at a creature; Nate's look at the third-person hold; a source of Hide beyond hares and deer if 14 per set is too many.
