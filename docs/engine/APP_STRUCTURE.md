# App structure (`crates/terrane_app`)

The app is the window, the renderer and the glue between them. It was one 1,760-line `main.rs` until
the split on 3 Dec 2026; this file is the map of what is now where, and of the seams gameplay plugs into.
Engine code only: no Orvale names, UI text or story here (see `CLAUDE.md`).

## Threads

- **UI thread** (winit event loop): the window, input, the player, the GPU, the per-frame draw.
- **World thread** (`worker.rs`): owns the `World`. It follows the camera, meshes chunks in view, digs,
  and saves. Nothing else touches the `World`.
- They talk through two channels: `Cmd` (UI to world) and `Msg` (world to UI).

## Module map

| File | Owns |
| --- | --- |
| `main.rs` | Module list and `main()`: reads the seed, calls `app::run`. |
| `app/mod.rs` | `App` (all app state), `run()` (start the world, build the app, run the event loop), seed changes, settings, the pause menu, the winit event handler. |
| `app/frame.rs` | `App::frame` (one frame, in order), `capture_pose` (capture-mode camera), `update_player` (the player's step). |
| `app/input.rs` | `Input` (held keys, mouse capture), `Input::body` (the body's movement input), and the control handlers `on_key`, `on_click`, `on_look`, `grab`. |
| `player.rs` | `Player`: the eye (the camera), yaw, pitch, the forward/right/up basis, mouse look, and the body (`terrane_core::player`). `Collision`: the solid and water bits of the finest chunks, which the body steps against. |
| `worker.rs` | The world thread: `Cmd`, `Msg` (including `Msg::Solid`, the finest chunks' collision bits), `start_world`, the worker loop, `dig`, `covered` (stale-chunk test). |
| `mesh.rs` | `Vertex`, the leaf and shell constants, `expand` (mesher quads to triangles). |
| `render/mod.rs` | `Gpu` (device, surface, pipelines, buffers, per-window state), `Globals`, `make_pipeline`. |
| `render/setup.rs` | `Gpu::new`: adapter, device, surface, shadow map, every pipeline. |
| `render/draw.rs` | `Gpu::draw`: shadow pass, culling, sky, opaque, leaves, water, glass and pause menu, capture copy, present. |
| `render/shadow.rs` | The sun direction, the snapped shadow box (`shadow_matrix`), `chunk_in_light`, and their tests. |
| `pool.rs`, `gpu_cull.rs`, `cull.rs` | Chunk geometry pages, GPU and CPU frustum culling. |
| `water.rs`, `water.wgsl` | Water surface and seabed props. |
| `menu/`, `capture.rs`, `pacing.rs`, `seed.rs`, `memory.rs`, `frame_stats.rs`, `gpu_time.rs`, `ground_color.rs` | As named. |
| `shader.wgsl`, `gpu_cull.wgsl` | Shaders. `render/setup.rs` includes `shader.wgsl` by `../shader.wgsl`. |

## Per-frame order (`App::frame`)

1. `capture_pose`: capture mode only. Starts a new seed if the script says so, then puts the camera on the next pose.
2. `menu_frame`: runs the pause menu and applies what was chosen (seed, settings, quit).
3. Frame timing: `pacer.step` gives a smoothed `dt`.
4. `update_player(dt)`: the held keys give the body's input (`Input::body`), and the body steps against `Collision`
   unless the menu is open, a capture run is on, or the chunk under the feet has not arrived. `Cmd::Camera` goes to
   the world when the eye enters a new 16-block cell.
5. `player.basis()`: forward, right and up for this frame.
6. Drain up to 48 `Msg`s from the world: `Mesh` uploads chunks, `Drop` removes them, `Synced` answers capture.
7. Camera and sun: `view_proj`, `shadow_matrix`, the frustum, and the `Globals` uniform.
8. Capture: decide whether this frame is read back for a shot.
9. `Gpu::draw`: the sun's depth pass (only when the snapped box or a shadow caster changed), the GPU or CPU
   cull, the main pass (sky, opaque, leaves), the water pass, the glass blur (if a menu is open), the egui pause
   menu, the capture copy, then submit and present.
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
  files.
- **Block editing:** `on_click` sends `Cmd::Dig { eye, dir }`. The world thread does the edit in `worker::dig`.
  The `World` is owned by the world thread, so an edit must be a `Cmd` handled there, never a direct change from the UI thread.
  An edit must also clear the chunks it touched from `sent`, as `dig` does, or they will not re-mesh.
- **Other per-frame game state** (inventory timers, stats, critters): a field on `App`, stepped in
  `App::frame` after `update_player` and before the world drain, so it sees this frame's player position and
  its changes reach the screen in this frame's draw.

## Rules that the split kept

- `Gpu` fields and `Globals` are `pub(crate)` because `app/` builds the per-frame uniforms and calls `draw`.
  New pipelines go through `make_pipeline` in `render/mod.rs`; water uses it too.
- `Vertex` is in `mesh.rs`. Its layout must match `pool::VERTEX_BYTES` (checked by a `const` assert).
- The sky, fog and shadow code is still in two shader files (see `PITFALLS.md`). Change both.
- A pure refactor has to keep the capture PNGs identical. See `docs/WORKFLOW.md`.
