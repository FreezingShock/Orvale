# App structure (`crates/terrane_app`)

> **Partly stale (checked 4 Dec 2026).** The module map below is from before the engine-game split. The menus
> (`menu/`, the Hearthbook, the title and pause screens) and the game binary moved to `crates/orvale_game` (menu
> files in `crates/orvale_game/src/menu/`). `terrane_app` is becoming a library with a `Game` trait (S2, see
> `memory/decisions/2026/2026-12-04-engine-game-split.md`). The threads and the frame order are still current. Fix the
> module map in the PR that moves a file.

The app is the window, the renderer and the glue between them. It was one 1,760-line `main.rs` until
the split on 3 Dec 2026; this file is the map of what is now where, and of the seams gameplay plugs into.
Checked against `main` at `7a5296f` (4 Dec 2026).
Engine code only: no Orvale names, UI text or story here (see `CLAUDE.md`).

## Threads

- **UI thread** (winit event loop): the window, input, the player, the GPU, the per-frame draw.
- **World thread** (`worker.rs`): owns the `World`. It follows the camera, picks the chunks to build, prepares
  each batch, and saves (a flush every 30 s and on quit). Nothing else owns the `World`.
- **Mesh threads** (`mesher.rs`): each batch is prepared on the world thread, then its chunks are meshed on
  several threads from one shared, read-only view (`World::shared`). A batch holds at least 32 chunks and 8 per
  thread. Threads = logical cores minus 2, clamped to 1..16; `TERRANE_MESH_THREADS=<n>` overrides it.
  Results go back in batch order.
- They talk through two channels: `Cmd` (UI to world) and `Msg` (world to UI).

## Module map

| File | Owns |
| --- | --- |
| `main.rs` | Module list and `main()`: reads the seed (a typed number, else the last world played, else a random seed; capture mode uses 7), calls `app::run`. |
| `app/mod.rs` | `App` (all app state), `run()` (start the world, build the app, run the event loop), seed changes, settings, `menu_frame`, the winit event handler. |
| `app/frame.rs` | `App::frame` (one frame, in order), `frame_view`, `capture_pose` (capture-mode camera), `update_player` (the player's step), the `Msg` drain, the title bar. |
| `app/input.rs` | `Input` (held keys, mouse capture), `Input::body` (the body's movement input), and the control handlers `on_key`, `on_click`, `on_look`, `grab`. |
| `app/character.rs`, `app/switcher.rs`, `app/notify.rs`, `app/chat_keys.rs` | As named. |
| `player.rs` | `Player`: the eye (the camera), yaw, pitch, the forward/right/up basis, mouse look, and the body (`terrane_core::player`). `Collision`: the solid and water bits of the finest chunks, which the body steps against. |
| `worker.rs` | The world thread: `Cmd` (`Camera`, `Leaf`, `Break`, `Place`, `Aim`, `Sync`, `View`, `Quit`), `Msg` (`Mesh`, `Drop`, `Props`, `Solid`, `Synced`, `Target`), `start_world`, the worker loop, the block edits (`break_block`, `place_block`, `edit_hit`, `remesh`), `covered` (stale-chunk test). |
| `mesher.rs` | Batch meshing: `threads()`, `batch_size()`, `build`, and `build_one` (one chunk: mesh, expand, water, glass, lamps, collision bits, plants). `Built` is one finished chunk. |
| `mesh.rs` | `Vertex` (16 bytes; the alpha byte holds face bits 0 to 2, leaf mode bits 3 to 5, occlusion bits 6 and 7), the leaf and shell constants, `expand` (packed quads to triangles, split along the darker diagonal). |
| `glass.rs` | `vertices` (glass quads to triangles, alpha = face) and `Pass` (the glass draw, chunks farthest first). `water.rs` calls `Pass`. |
| `godrays.rs`, `godrays.wgsl` | Screen-space god rays: one additive pass after the water, reading the depth buffer. |
| `app/sky_export.rs`, `sky_export.wgsl` | The offline sky export (`--export-sky`): panoramas, cube faces and `sky.json` from the game's own sky functions. No window. |
| `water.rs`, `water.wgsl` | Water surface, glass draw, and the seabed props (their own `PropVertex` pipeline; roadmap S11 is not done). |
| `render/mod.rs` | `Gpu` (device, surface, pipelines, buffers, per-window state), `Globals`, `make_pipeline`, `PROP_LOD`, `pack_lamps`. |
| `render/setup.rs` | `Gpu::new`: adapter, device, surface, shadow map, every pipeline, the `PropLayer`. Includes `../shader.wgsl`. |
| `render/draw.rs` | `Gpu::draw`: shadow pass, culling, sky, opaque, leaves, ground plants, water (with glass and shafts), figures and the target outline, the liquid-glass blur for menus, the pause menu, capture copy, present. |
| `render/shadow.rs` | The sun direction, the snapped shadow box (`shadow_matrix`, `SHADOW_SIZE`, `SHADOW_REACH`, `SHADOW_TEXEL`, `SHADOW_STEP`), `chunk_in_light`, and their tests. |
| `pool.rs`, `gpu_cull.rs`, `gpu_cull.wgsl`, `cull.rs` | Chunk geometry in shared pages, drawn with multi-draw indirect (`pool.rs`); the GPU frustum culler; the CPU frustum. |
| `menu/` | `pause.rs`, `book.rs` and `book/` (the Hearthbook), `title.rs`, `options.rs`, `gallery.rs`, `plate.rs`, `liquid.rs` and `look.rs` (the glass look), `widgets.rs`. |
| `chat.rs`, `keys.rs`, `toast.rs` | As named. |
| `actor.rs`, `actor.wgsl` | Figures. `actor.rs` includes `shader.wgsl` and `actor.wgsl`. |
| `capture.rs`, `pacing.rs`, `seed.rs`, `memory.rs`, `frame_stats.rs`, `gpu_time.rs`, `ground_color.rs` | As named. `frame_stats.rs` is the `TERRANE_FRAME_LOG` writer; `gpu_time.rs` reads `TERRANE_GPU_TIME`. |
| `shader.wgsl`, `water.wgsl`, `gpu_cull.wgsl`, `actor.wgsl` | Shaders. |

## Per-frame order (`App::frame`)

1. `capture_pose`: capture mode only. Starts a new seed if the script says so, then puts the camera on the next pose.
2. `menu_frame`: runs the pause menu and applies what was chosen (seed, settings, quit).
3. Frame timing: `pacer.step` gives a smoothed `dt`.
4. `update_player(dt)`: the held keys give the body's input (`Input::body`), and the body steps against `Collision`
   unless the menu is open, a capture run is on, or the chunk under the feet has not arrived. `Cmd::Camera` goes to
   the world when the eye enters a new 16-block cell.
5. `player.basis()`: forward, right and up for this frame.
6. Drain up to 48 `Msg`s from the world: `Mesh` uploads a chunk, `Drop` removes one, `Props` queues its plants
   (`PropLayer::pump` uploads them, at most 1.5 ms a frame), `Solid` updates collision, `Synced` answers capture,
   `Target` sets the aim.
7. Camera and sun: `view_proj`, `shadow_matrix`, the frustum, and the `Globals` uniform.
8. Capture: decide whether this frame is read back for a shot.
9. `Gpu::draw`: the sun's depth pass (only when the snapped box or a shadow caster changed), the GPU or CPU
   cull, the main pass (sky, opaque, leaves, ground plants), the water pass (surface, glass, and shafts when the eye
   is under water), figures and the outline, the liquid-glass blur (if a menu is open), the pause menu, the capture
   copy, then submit and present.
10. Capture save, then the title bar every half second.

## Hook points for gameplay

Gameplay should go in these places, and nowhere else, so the engine stays generic.

- **Player movement and physics:** the physics lives in `terrane_core::player` (AABB collision, gravity, jumping,
  swimming, one-block step-up, fly mode). The app feeds it: `App::update_player` (`app/frame.rs`) steps the body
  against `Collision` (`player.rs`), which holds the solid and water bits the world thread sends with each finest
  chunk (`Msg::Solid`, then `Msg::Mesh`). Knockback and other forces go through the body's velocity. Keep the
  `Cmd::Camera` send after the step, because the world needs the eye's cell. Unloaded chunks read as solid, and
  the body waits until the chunk under its feet has arrived.
- **Controls:** `app/input.rs`. `on_key` handles buttons (the one place the pause, seed, vsync and fly keys live),
  `on_click` the left mouse button, `on_look` mouse motion, and `Input::body` the movement keys (W, S, A, D, Space
  jump or fly up, C sneak or fly down, Shift sprint). Add a control to one of these; do not read `KeyCode` in other
  files. The number keys 1 and 2 pick the build palette slot (`Input`, outside chat and menus).
- **Block editing:** `on_click` sends `Cmd::Break { eye, dir }`, and a placement sends `Cmd::Place { eye, dir, block }`
  with the block from the build palette (`orvale_core::palette`). The world thread does the edit in `worker::break_block`
  or `place_block`. The `World` is owned by the world thread, so an edit must be a `Cmd` handled there, never a direct
  change from the UI thread. An edit must also clear the chunks it touched from `sent`, as `remesh` does, or they will
  not re-mesh.
- **Other per-frame game state** (inventory timers, stats, critters): a field on `App`, stepped in
  `App::frame` after `update_player` and before the world drain, so it sees this frame's player position and
  its changes reach the screen in this frame's draw.

## Rules that the split kept

- `Gpu` fields and `Globals` are `pub(crate)` because `app/` builds the per-frame uniforms and calls `draw`.
  New pipelines go through `make_pipeline` in `render/mod.rs`; water and glass use it too.
- `Vertex` is in `mesh.rs`. Its layout must match `pool::VERTEX_BYTES` (checked by a `const` assert).
- The sky, fog, shadow and under-water code is copied into each WGSL file that needs it (`shader.wgsl`,
  `water.wgsl`, `actor.wgsl`, and `terrane_props/fine.wgsl` for props). Change every copy. See `PITFALLS.md`.
- A pure refactor has to keep the capture PNGs identical. See `docs/WORKFLOW.md`.
