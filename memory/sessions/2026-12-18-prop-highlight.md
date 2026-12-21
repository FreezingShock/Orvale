# Prop highlight: enchant outline and glint on placed props (18 Dec 2026)

Nate asked for the enchanted held-item look (outline, glint, fill) on hundreds of placed crops and models, cheap on CPU,
RAM and GPU, easy to classify by family, following the enchant Options, benchmarked on wheat highlighted green.

## Made
- `terrane_props`: `PropLayer::set_highlights(&[(prop id, rgba)])` and `draw_highlights(.., HighlightParts)`. Two extra
  pipelines (rim, glint) redraw the chunk runs of highlighted prop ids from the instance buffers already on the GPU.
  Colour per prop id is a 256-byte slot in one uniform buffer, picked with a dynamic offset (512 slots). No new
  instance data, no per-frame CPU work besides the draw calls; nothing is walked while nothing is highlighted.
- `fine.wgsl`: `place_prop` shared by `vs_prop` and the highlight vertex shaders, so highlights follow wind, touch
  push and distance thinning exactly. Rim: faces grown along normal and in-plane (corner order from `fine::pack`),
  pushed 0.35 blocks back along the view ray. Glint: the held glint's fragment math, front faces only, 0.05 steps.
- `terrane_app::highlight::set/clear` (generic request; renderer takes it once per frame). Parts follow
  `hud::model::shine_parts()` (Options enchant outline/glint). `TERRANE_HIGHLIGHT=off` turns the passes off.
- `orvale_core::highlight`: `Family` (Crop, Ripe, AllCrops, Prefix), `props(&[(Family, rgb)])`, `parse_spec`.
- Capture suffix `+hl=<family>[_rrggbb]`; farm lab gets a 20 x 20 ripe wheat field (400 plants) and views
  `farm_lab_big_field`, `_high`, `_close`; a single farm-lab view can now be run by its own name.

## Verified (and how)
- `cargo test -p terrane_props` (naga validates the new entry points; slot table test), `orvale_core highlight` tests.
- Headless lavapipe captures of the field before/after: /mnt/project-files/prop-highlight/.
- Timing on lavapipe (software raster, 4-core box), field filling the screen: p50 about 425 ms off vs 630 ms on. This is
  CPU rasterisation of two full-screen alpha passes and says little about a real GPU.

## Not verified
- Real GPU cost and look (PC 3060 Ti, Mac). Not seen running interactively; no quest wiring yet.
- Full cube blocks and model blocks drawn by the chunk mesher are not covered: this highlights prop-layer models
  (crops, plants, garden and model props), which is where crops live.

## Next
- PC A/B: `farm_lab_big_field+hl=wheat` with `TERRANE_HIGHLIGHT=on` vs `off`, GPU time split props.
- Quest hook: call `terrane_app::highlight::set(orvale_core::highlight::props(..))` from the quest system.
- If GPU cost matters on the Mac: draw highlights only inside the near band, or merge rim and glint into one pass.
