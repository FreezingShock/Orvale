# 2026-12-18 Wind sway on all plants

## Made
- `sprites::sway_of(name, kind)`: the tuned table stays, but every `Grass`/`Flower` sprite now gets a default sway (0.6), and saplings (0.45), cane tops (0.5), cherry bushes (0.3), garden weeds/sunflower stalk/thornbush/bramble (0.4) sway too. Before, anything not named in the table was stiff: 7 flowers (cornflower, lavender, buttercup, foxglove, rose, clover, yarrow), saplings, cane top, cherry bushes and garden plants did not move.
- Test `every_plant_sprite_sways`: a new grass, flower, sapling, crop or cherry-bush model that ends up stiff fails CI. `STIFF_PLANTS` is the opt-out list (empty).
- No shader change: one wind field (Globals.wind), same fine.wgsl path.

## Verified
- `cargo test -p orvale_core --lib sprites`: 13 pass.

## Not verified
- terrane_app does not build on this cloud box (no ALSA headers), so no capture and no GPU/bench A/B. Extra swaying props cost two sines plus wind_lean in the vertex shader each; expect tiny, but bench `plants_autumn` before/after on the PC.
- Look of the newly swaying flowers/saplings is unseen. Stacked stems (cane stem, cactus) stay stiff on purpose: a swaying stem tears from the block above.

## Next
- PC GPU check of flowers, saplings, cherry bush with wind on/off; tune values in `tuned_sway`/`sway_of`.
