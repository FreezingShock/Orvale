# 2026-11-30: seabed props onto the prop layer (thread `claude/project-thread-be9u2g`)

## Made
- `terrane_props::seabed`: builds the seabed library (24 rocks, 16 seagrass clumps) from `terrane_core::seabed::shape` and
  turns placements into `Placed` instances.
- `terrane_props`: `Placed` (exact float origin), `set_chunk_placed`, `new_with_sway`, `set_time`. `fine.wgsl` now sways,
  tints props below the sea line, and uses the underwater fog when the camera is under water.
- `terrane_core::fine::Library::add_scaled`: tenth-block cells in a bigger box (test in `tests/fine.rs`).
- Seagrass 40% shorter (`SEAGRASS_MIN_VOXELS` and `SEAGRASS_MAX_VOXELS` in `seabed.rs`, test added).
- `terrane_app`: `water.rs` loses `PropVertex`, `prop_vertices`, `emit`, the prop pipeline and prop shader code. `main.rs`
  creates a `PropLayer`, writes its globals and clock each frame, sets and removes chunks (level 0 only), and draws it
  before the water, resetting bind groups 0 and 1 afterwards. New capture presets `seabed_props`, `seabed_props_under`.

## Verified
- `cargo fmt --check`, `cargo test --release --workspace`: pass. naga validates `fine.wgsl` and `water.wgsl`.
- Release build of `terrane_app`; ran capture mode under xvfb with software Vulkan (lavapipe): `seabed_props` (from above)
  and `seabed_props_under` (below the surface) show rocks and seagrass at the placed positions, with sway code running.
  Software Vulkan is not the PC's GPU, so colours and the look need the PC capture.
- Found and fixed a bug while doing it: coarser chunks at the same x, y, z removed level 0 props (see PITFALLS).

## Not verified
- Not seen on the PC GPU. Sway motion and the old versus new look are not compared side by side.
- No frame time or load measurement for the new path (the bench does not draw).
- Props lose the sun shadow map (decision file).

## Notes for the main.rs split
Wiring is in four places in `main.rs`: `Gpu::new` (build the layer), `Gpu::draw` (globals, clock, draw before water, rebind
groups 0 and 1), the `Msg::Mesh` handler (`set_chunk_placed`, level 0) and the `Msg::Drop` handler (`remove_chunk`, level 0).
Move them with the render module. S6 sprite wiring can reuse the same `PropLayer` (add its templates to a library; a second
layer would need its own globals write).
