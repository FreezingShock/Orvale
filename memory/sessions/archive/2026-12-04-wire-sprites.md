# 2026-12-04: wire the sprite templates into the world (thread `claude/project-thread-dhnibq`)

## Made
- `crates/orvale/src/placement.rs`: which plant grows where (`place`, `chunk_props`, `SpriteIndex`), pure function of seed
  and column, so load order cannot change it. Rules per biome in `rules()`. Six tests: grass and tall grass in every
  biome, desert/snow/beach under 8% cover while meadow is over 30%, flowers only where allowed, nothing on water, paths or
  landmarks, same result in any order, every placed sprite is in the library.
- `orvale::sprites::world_entries` / `world_library`: the templates plus tinted copies of tall grass, short grass and fern
  in each biome's ground colour (brightness steps kept, so faces still merge).
- App: `Msg::Props` (`worker.rs`), `mesher.rs` `build_one` places and checks plants against the chunk's blocks, `app/frame.rs`
  uploads and removes them, `render/setup.rs` and `render/draw.rs` create and draw the `PropLayer` after the leaves.
  `PROP_LOD` is 28 / 64 blocks (the engine default 40 / 90 is too far for plants that fill a block face).
- `terrane_props`: one small addition, `PropLayer::clear`, for a seed change.
- Capture presets `plants_meadow` ... `plants_snow` (seed 7), `placebench` bin, docs in `FINE_VOXELS.md`.

## Verified
- Tests: see the PR. Built `terrane_app` release on Linux. Ran capture mode under Xvfb with software Vulkan: plants draw,
  with tufts, ferns, flowers and mushrooms visible. Placement costs about 6.5 microseconds per chunk (`placebench`).

## Not verified
- Not seen on the PC GPU, and not on Windows or macOS (CI builds both). Frame cost and the load-time bench were not
  measured here (no GPU; software Vulkan times mean nothing).
- Plants are lit by the props shader, which has no shadows, so they can look flatter than the ground under trees.
- The #140 season recolour is not on main, so tint follows the ground block colour only.
- A plant on a chunk's lowest layer is not checked against the chunk below, so digging only that block can leave it floating.

## Next
- PC: run `plants_*` presets and the bench; judge density (`rules()` density and `PROP_LOD`).
- Shadows on props, and sway.
