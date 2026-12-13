# Session 2026-12-07: Gem Dust tooltip said "Rare Block"

## Made
- Material stacks were all labelled BLOCK. The kind now follows `inventory::placed_block`: a material the bag puts down as a block is BLOCK, anything else (Gem Dust, Sap, Sapling, Stick, Grain, Knot, Hardness, Padding, Ruby, Sapphire) is MATERIAL.
- Gem Dust tooltip now reads "RARE MATERIAL". Updated the two tests that expected "RARE BLOCK".
- New test: every entry in `data::MATERIALS` is labelled BLOCK exactly when it has a block form.

## Verified (and how)
- `cargo test --release -p orvale_core`: all pass (kind tests included).
- `cargo check -p terrane_app -p orvale_game`: clean apart from the 2 existing warnings.

## Not verified
- The label on screen in the game (no capture run for this change).

## Next
- Gear kinds were already exhaustive over Layer, so no change there. Food and Trinket categories don't exist in the game yet.
