# Smooth lighting and night lights

## Made
- `terrane_core::mesh`: ambient occlusion per face corner (`ao`), occlusion key in quad bits 48-55, greedy merge keyed on block and occlusion, leaves and glass excluded from occlusion (see the decision file). `Mesh::lamps` lists lantern cells per chunk.
- `terrane_app::mesh`: occlusion level into vertex alpha bits 6-7; triangles split along the darker diagonal; `lamp_points` gives lantern world positions (finest level only).
- Plumbing: `Msg::Mesh` carries the lantern positions (`worker.rs`), `Pool::insert` and `Entry::lamps` (`pool.rs`), `pack_lamps` and the new `Globals` fields (`render/mod.rs`), `frame.rs` sends `lamps` and `env`.
- `shader.wgsl`: `lamp_light`, `AO_SHADE` and `NIGHT_TINT`, `ao` on `VOut`, masks on the face and leaf codes. `water.wgsl` is unchanged; its `Globals` declares the leading fields only, which it is allowed to.
- Capture: `night` on poses, presets `night_village` (spawn view, full night) and `noon_village` (spawn view, high noon sun). `preset:night_village` captured headless.

## Verified
- `cargo test --release -p terrane_core`: 197 passed, 0 failed. New tests in `mesh::ao_tests`: a lone block has no occlusion, a diagonal block darkens the two corners beside it (3,3,2,2), a crease goes to 0 at its inner corner (3,2,2,0), equal-occlusion faces still merge, lanterns are listed in chunk cells.
- `cargo fmt --all -- --check`: clean.
- `cargo build --release -p terrane_app`: builds on Linux (no warnings from changed files). `cargo test --release -p terrane_app`: 57 pass.
- Bench (seed 7, whole view, `bench`): quads 1,582,255 before, 1,746,674 after (+10%). Mesh pass 5.39 s before, 5.40 s after (no measurable change). Generation untouched. Leaves-with-occlusion variant measured at 2.11 million quads and rejected.
- Headless captures with Mesa lavapipe under Xvfb (`TERRANE_CAPTURE=preset:...`): `shadow_close` before and after; `night_village`; `noon_village`; `spawn`. Looked at each one: AO shows as darker creases under the cairn steps and at the pavilion roof; lantern glow is warm around the posts at night and faint by day. Nothing seen running on the PC.

## Not verified
- Windows and macOS: not built here. Linux only. CI checks both.
- Lantern look on the PC GPU; lavapipe is software Vulkan, so judge the look only roughly.
- Lantern light through walls has no occlusion; some lit walls may look wrong from behind.
- No cave preset: the world has no caves yet (see PITFALLS), so there is nothing to capture.
- Night is a constant from the capture, not the sky thread. The sky thread (PR #140) is not on main; this branch does not depend on it.
- `cargo clippy -p terrane_core --all-targets` shows two warnings in `anim.rs` (lines 461 and 651), from the animation work on main, not this PR. Not touched here: it belongs to the animation thread.

## Next
- Sky thread: drive `env.y` (night) from `WorldTime` once #140 merges. Keep `env.x` (lantern strength) as it is.
- Nate to look at `night_village` and `shadow_close` on the PC, then say if the lantern pools are too wide or too warm.
- If the vertex memory growth matters on weak GPUs, the cheapest step is to lower the leaf-cutout quality rather than the occlusion.
