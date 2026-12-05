# Ocean seam at ring edges: crossfade the LOD rings

## Made
- Ring crossfade (see `memory/decisions/2026/2026-12-03-lod-crossfade.md`). `lod::bounds` and `Hold::bounds` give each ring's box. `lod::keep` picks the copy for a fragment. `rings` skips a coarse chunk only deep inside the finer ring.
- `Globals` carries the ring boxes (`rings`). `shader.wgsl` and `water.wgsl` discard fragments that the crossfade drops (`ring_keep`, `dither_t`).
- Vertex instance = level of detail on CPU draws. `Record` is 48 bytes and holds the level. The GPU culler passes it as `first_instance`, and the device requests `INDIRECT_FIRST_INSTANCE` where the GPU path is used.
- `Msg::Rings` from the worker, sent once the selection is fully on screen. The main thread packs it with `pack_rings`.
- Capture preset `ring_band` (seed 7, the spit_d view).
- Carried over from #135 (already merged): the water depth fix.

## Verified
- `cargo test -p terrane_core`: all pass. New test `crossfade_draws_each_fragment_once_across_the_band`. The random-walk test and `lod_rings_nest_without_overlap_or_gaps` now check that exactly one copy is drawn for each sample and threshold, and that some chunk covers it. `seam_walls_appear_only_where_levels_meet` now looks for a same-level chunk across the face.
- `cargo test -p terrane_app`: 57 pass (includes shader validation).
- `cargo fmt --all -- --check`: clean. `cargo clippy -p terrane_core --all-targets`: no warnings from the changed files.
- Headless captures on Xvfb with Mesa (lavapipe): `sea_high`, `sea_low`, `shelf_high`, `spit_d` (before and after side by side: the straight bluish stripe at the top of the frame is gone), and `ring_band`. The GPU cull path and `TERRANE_CULL=cpu` give the same `spit_d` image within 9 levels on one pixel.
- Bench: see the decision file. +11% chunks, about +7 to 8% generate and mesh time.

## Not verified
- Windows and macOS were not built or run here. The Metal path uses the CPU draw path, and that path was exercised only through `TERRANE_CULL=cpu` on Linux.
- Nothing was seen running on Nate's PC. The captures are headless.
- The dither is visible as a fine stipple inside the band at high altitude (sea_high, upper right). I judged it acceptable for now. A smoother fade or a noise threshold would hide it more, but would cost something to test.
- Props, critters and actors were not checked against the crossfade. The glass in `glass.draw` is the menu's blur panel, not world chunks, so it has nothing to crossfade.

## Next
- Nate to look at `ring_band` and `sea_high` on the PC. If the stipple bothers him, try a wider band (two coarse chunks) or a hashed threshold.
- Check whether props or actors draw chunk geometry that needs `ring_keep`.
