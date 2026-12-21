# Rendering pipeline (`terrane_app`, `terrane_ui`)

## Purpose

Draw the world that `terrane_core` makes. The window thread owns the GPU: it uploads finished chunk meshes, builds the
per-frame uniforms (camera, sun, fog, light), records the passes, and presents. Graphics is wgpu 30 (pinned in the Cargo.toml files; the old wgpu 24 pin is gone)
(`crates/terrane_app/Cargo.toml`, `CLAUDE.md`, "Fixed points"). Menus and HUD are egui drawn after the world (`terrane_ui`).

## Key files and entry points

- `crates/terrane_app/src/render/mod.rs`: `Gpu` (device, surface, pipelines, buffers, per-window state), `Globals` (the
  per-frame uniform), `make_pipeline`, `pack_lamps`.
- `crates/terrane_app/src/render/setup.rs`: `Gpu::new`. Adapter and device, surface, shadow map, every pipeline, and the
  prop layer. Runs once per window. It includes `shader.wgsl`.
- `crates/terrane_app/src/render/draw.rs`: `Gpu::draw`. Records one frame. The pass list is below.
- `crates/terrane_app/src/render/shadow.rs`: the sun's snapped shadow box and matrix (`shadow_matrix`, `SHADOW_SIZE`,
  `SHADOW_REACH`, `SHADOW_TEXEL` = 0.1 block, `SHADOW_STEP`), `chunk_in_light`.
- Shaders (WGSL, in `crates/terrane_app/src/`): `shader.wgsl` (world: opaque, leaves, fog, lantern light; `fs_leaf`),
  `water.wgsl` (surface, glass, shafts), `actor.wgsl` (figures, particles), `gpu_cull.wgsl` (culling),
  `atmosphere.wgsl` (sky; role inferred from its name, read it before relying on it).
- `crates/terrane_app/src/app/frame.rs`: builds the camera, sun and `Globals` each frame and calls `Gpu::draw`
  (see `app/window-loop-and-threads.md`).
- `crates/terrane_ui/src/lib.rs`: egui `run` and `paint`, drawn into the frame's encoder after the world.

## Pass order in `Gpu::draw` (from the comments in draw.rs)

1. **Shadow** (label `shadow`): depth from the sun. Only the two finest levels cast shadows, and only chunks inside the
   sun's box. Skipped when the snapped box and casters have not changed (`shadow_key`).
2. **Culling**: the GPU culler writes one indirect draw per chunk slot (`gpu_cull.rs`), or the CPU path tests the
   frustum during the draw.
3. **Main** (label `main`): opaque chunks, nearest first when `TERRANE_SORT_OPAQUE` is on. Then leaves (after opaque, so
   holes reject against depth). Then ground plants (own pipeline). Then seabed props. Then the solid triangles of the
   figures (`actor::draw_solid`), so a figure standing in water is seen through it. Then the sky, last, so its depth test
   keeps it to empty pixels.
4. **Water** (label `water`, `water.rs`): on the high path the finished main pass is copied to `scene_tex` first
   (`copy_scene`, only when a water chunk is in view); the pass then binds the depth buffer read-only and samples it, so
   each pixel knows its water thickness and the bed under it: refraction, bed caustics in the sun's shadow, absorption,
   Fresnel sky reflection and contact foam. `TERRANE_WATER=low` (or a surface that cannot be copied) keeps the old
   translucent sheet. Water chunks are frustum-culled. Then glass. Then, above water only, the god rays (`godrays.rs`).
   Underwater (`cam[3]` > 0, the drawn surface height over the eye) the water pass draws light shafts instead
   (`fs_shafts`, a world-space march through the shadow map). See `docs/engine/WATER.md`.
5. **Figures and particles**, falling snow, then flat screen shapes (sprint bar, crosshair).
6. **Hand** (label `hand`): the first-person arm with depth cleared, so it never clips into a wall. Same globals and shadow.
6b. **Post** (`post.rs`, labels `post bright/down/up/final`): copies the frame, builds a 5-level bloom chain and draws the
   graded frame back (S curve, split tone, night rod shift, vignette, blue-purple floor). `TERRANE_POST=0` skips it.
   God rays v2 (`godrays.rs`, `fs_ray_mask` then `fs_ray_blur` then `fs_ray_comp`) run in step 4. The lighting look bits
   live in `look.rs` and reach every shader as `Globals.look` (x = bits, y = moon light).
7. **Screen** (label `screen`) and **preview** (label `preview`): HUD shapes and the Pack's figure.
8. **Glass menus**: the under layer is drawn first, then a liquid-glass blur of the finished frame (`terrane_ui::glass`),
   then the glass panels.
9. **Pause menu** and capture copy, then submit and present.

## Data flow

World thread -> `Msg::Mesh` (vertices, ranges, water, lanterns) -> `pool.rs` (uploads into pages) -> per frame:
`Globals` (view-projection, sun direction and colour, fog, light grid) -> the draw calls above.
Egui: the UI closure runs in `terrane_ui::run`; `paint` records into the encoder after the world.

## Invariants and gotchas

- The look is flat colour, grid-snapped shadows, and fog into the sky colour. No textures (fixed points in CLAUDE.md).
- Headless capture uses the software renderer (Mesa lavapipe). It misses GPU-only bugs. A render change needs a real GPU
  check after merge (WORKFLOW section 3; the LOD crossfade was reverted once for this reason, #142 and #145).
- Metal: the GPU cull path is off on Metal (`gpu_cull::use_gpu`) (checked on wgpu 24; re-check on 30 before turning it on).
- Light sources: baked flood-fill block light in the vertices (`docs/engine/LIGHT.md`). The shader reads no chunk data; the per-pixel lanterns for figures use an occupancy grid packed into the globals (`light_grid.rs`,
  decision 2026-12-04 lantern occlusion).
- `terrane_app` depends on `orvale` (the game). Render code that names game things is on `KNOWN_BREAKS`.
- Water is an ordinary block in the world but draws in its own pass (`water.rs`, `docs/pitfalls/look-and-rendering.md`).

## Performance mechanisms and toggles

- Shadow pass skipped when nothing moved (`shadow_key`).
- Chunk geometry in shared pages with multi-draw indirect (`pool.rs`, see `meshing-and-pool.md`).
- `TERRANE_CULL=off|cpu|frustum` (default frustum on the GPU). `TERRANE_SORT_OPAQUE=1|on` for nearest-first (off by default).
- `TERRANE_GPU_TIME=1` prints GPU time per chunk pass (needs `TIMESTAMP_QUERY`; `gpu_time.rs`).
- `TERRANE_CROSSFADE=off` sends zero boxes so no crossfade runs (diagnostic).
- `TERRANE_MENU_THEME=glass` switches menus to the liquid-glass look (default is stone).
- The renderer's roadmap and measured costs: `docs/engine/RENDERING_ROADMAP.md`, `docs/engine/PERFORMANCE.md`.

## How to test

- `cargo build --release -p orvale_game -p orvale_launcher --locked` (the game exe), `cargo test --release -p terrane_app`
  (menu and layout tests, no GPU needed for most).
- `cargo test -p terrane_props` runs the prop crate's tests (inferred: `plan.rs` is pure, so it is testable without a GPU);
  `cargo run --release -p terrane_props --bin propbench` for prop cost.
- Pictures: capture presets (`rendering/capture-and-profiling.md`). Look at them yourself before merge.
- Naga validates the WGSL in dev-dependency tests (`naga` with `wgsl-in`, in `terrane_app` and `terrane_props`).

## Related decisions

- `memory/decisions/2026/2026-11-30-gpu-driven-culling.md`, `2026-12-01-cull-default-frustum.md`
- `memory/decisions/2026/2026-12-03-capture-fixed-wave-clock.md`
- `memory/decisions/2026/2026-12-04-glass-pass.md`, `2026-12-04-light-shafts.md`, `2026-12-04-lantern-occlusion.md`
- `memory/decisions/2026/2026-12-04-smooth-lighting.md`, `2026-12-04-first-person-hand-remap.md`
- `memory/decisions/2026/2026-12-03-app-module-split.md`, `2026-12-04-game-seam.md`
- `memory/decisions/2026/2026-11-30-in-game-text-egui.md`
- `docs/game/ORVALE_LOOK.md` (the look; game content, not engine)
