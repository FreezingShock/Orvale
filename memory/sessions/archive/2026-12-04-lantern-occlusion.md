# Lantern occlusion (occupancy grid) and shadow spike diagnosis

## Made
- `terrane_core::mesh::occludes` is now public. Nothing else in core changed.
- `terrane_app/src/player.rs`: `Bits` gained `occ` (one bit per cell, same rule as the mesher). `Collision::occludes_at`.
- New `terrane_app/src/light_grid.rs`: 32-block cube, 256 `vec4<u32>` words, snapped to 4-block steps, repacked on
  move or on `Msg::Solid` / lod-0 `Msg::Drop` (dirty flag) and on world reset.
- `render/mod.rs` Globals gained `occ` and `grid`. `app/frame.rs` packs the grid before building the globals.
- `shader.wgsl`: `occupied()` reads a cell, `lamp_visible()` samples 8 points on the path to the lantern (stopping
  one block short of it), `lamp_light()` multiplies each lantern's share by visibility, and skips lanterns with zero falloff.
- The shader's first version used `from` as a parameter name. It is reserved in WGSL and the build caught it at
  shader creation. Renamed to `start`.
- The first version started the path at the exact fragment. That made curved bands across the cairn's top tiers.
  Now it starts at the centre of the air cell in front of the face, so edges follow the block grid.

## Verified
- `cargo test -p terrane_core`: 124 passed.
- `cargo test -p terrane_app`: 76 passed, 2 ignored.
- `cargo build --release -p terrane_app`: builds (one pre-existing warning, `PLACE_BLOCK` in worker.rs).
- Headless captures on lavapipe (xvfb-run): `night_village`, `noon_village`, `shadow_close`. Ran all three and looked at them.
  Night: the cairn's lower tiers are darker where the lantern is walled off, and the curved bands are gone.
- Noon: spikes unchanged (they are cairn geometry, see below).

## Not verified
- No capture of a lantern placed behind a wall in its own view, so "light passes through walls" is fixed by
  reasoning and the sampling logic, not by a picture. The PC should check a lantern near a wall at night.
- Pack cost (about 32k collision lookups per repack) not benched. Expect repacks only on movement steps and chunk changes.
- Grid coverage is at least 14 blocks each way from the camera. Beyond that, lanterns light as before.
- Not checked on the GPU itself or on Windows. CI checks both builds.

## Shadow spikes (noon cairn)
- Spikes are the cairn's stepped edge (`village.rs` `cairn()`): single-block slivers on each tier. Not shadows,
  not AO. Earlier diagnosis holds (shadows and AO off still show them).
- Changing the shape needs Nate's decision on the cairn design, so it is not changed here.
- The bright plaza rim is the Marble ring in `village.rs`, by design.

## Not done
- The `night_amount()` and `App.sky` hooks wait for #140.
