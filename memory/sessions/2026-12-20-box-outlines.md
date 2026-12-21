# 2026-12-20 Box outlines for solid model blocks
## Made
- `terrane_core::model::mark_box_outline`/`box_outline`; `set_outline` (render/mod.rs) skips the silhouette ring for marked ids so they get the bounds box.
- Game marks irrigation channels, chests and barrels (models.rs `register`). Crops, plants, doors, fences untouched.
## Verified
- `cargo check -p orvale_core`, boundary guard test pass.
## Not verified
- terrane_app not compiled here (no alsa); never seen running. Needs a look at an irrigation channel on GPU.
## Next
- Other solid cuboid models (job stations, compost) may want the mark if the notch shows.

## Follow-up (same day): hidden edges
- Nate: the outline's lower part showed through other blocks. Non-crop, non-plant model blocks now use `target_depth` (props `vs_hl_target_depth`, depth tested, back push 0.08) so they hide behind what stands in front, like a cube. Crops and plants keep the see-through ring + fill (PR #1702).
- Not compiled for terrane_app here (no alsa); shader and pipeline unseen on a GPU.
