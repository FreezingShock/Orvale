# Flowers, dyes, dyed wool and carpets

## Made
- 11 flowers became blocks of their own (ids last), plus a new bluebell; breaking a wild flower gives that flower.
- 16 dye materials, recipes (flower -> 2 dye, 6 mixes, white wool + dye -> wool), 16 wool carpets (2 wool -> 3).
- Dye pile item model, woven carpet sprites, tooltips for carpets and "dye" wording, Farming recipe category.
- Doc: docs/game/DYES.md. Old pigment table `recipe_sets::DYES` removed.

## Verified (and how)
- `cargo test --release --workspace` passes (orvale_core 1035 tests, boundary guard included); `cargo check --workspace --tests`.

## Not verified
- Nothing seen running: no capture of carpets, dye icons, bluebell or the recipe viewer. Needs a GPU/headless look.
- Carpets are walk-through with no collision (a plant); a real 1/16 collision box was not built.

## Next
- Capture lab for carpets and dye icons; check carpet look in a bed room; stained glass thread uses `orvale:<colour>_dye`.
