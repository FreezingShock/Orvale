# Window, event loop, threads and the Game seam (`terrane_app`)

## Purpose

Own the window, the GPU, the world thread and the player; run the event loop; and call the game at fixed points of each
frame. The app is the engine's window. The game (menus, hub, HUD content, rules) plugs in through the `Game` trait, so
`terrane_app` does not need the menus to run. Today the game is still wired in (see the known breaks).

## Key files and entry points

- `crates/terrane_app/src/lib.rs`: the library's doc (a worker thread owns the world and turns chunks into vertices; the
  window thread uploads and draws). Re-exports `app::start_from_args`.
- `crates/terrane_app/src/game.rs`: the seam. `trait Game` (associated `Settings` and `Profile`): `menu_open`,
  `title_showing`, `hub_showing`, `open_hub`, `hub_close`, `open_pause`, `open_seed`, `escape`, `close`, `listening`,
  `set_listening`, `panels`, `tick`, `set_hub_time`, `frame`. `enum Act` is what the player asked for in the menus
  (Resume, UseSeed, RandomSeed, SetTime, SetSeason, Save, Quit). `MenuIo` is what the window lends each frame.
- `crates/orvale_game/src/main.rs`: the game binary. It builds the game and calls `start_from_args`.
- `crates/terrane_app/src/app/mod.rs`: `App` (all app state), `start_from_args`, `run(seed, game)` (starts the world, builds
  the app, runs the winit event loop), seed changes, settings, `menu_frame`.
- `crates/terrane_app/src/app/frame.rs`: `App::frame` (one frame, in order; see below), `frame_view`, `capture_pose`,
  `update_player`, the message drain, the title bar.
- `crates/terrane_app/src/app/input.rs`: `Input` (held keys, mouse capture), `Input::body`, `on_key`, `on_click`,
  `on_look`, `grab`.
- `crates/terrane_app/src/worker.rs`: the world thread. `start_world`, the loop, `Cmd` and `Msg` (see the list below).
- `crates/terrane_app/src/pacing.rs`: present mode (vsync, Fifo) and a steady time step for movement.
- `crates/terrane_app/src/memory.rs`: the chunk budget from `TERRANE_MEMORY_MB`, or from the machine's RAM when run
  from a terminal (a Mac with 8 GB or less gets a smaller budget).
- `crates/terrane_app/src/seed.rs`: seed parsing. A whole number up to 2^64 - 1 is that seed; other text is handled there (read the file).
- `crates/terrane_app/src/startup.rs`: the launch timeline, written to the frame log.
- `crates/terrane_app/src/keys.rs`: rebindable keys (`key_forward = KeyW` in settings). Only keys in `KEYS` can be bound.

## Threads

- **UI thread** (winit): the window, input, the player, the GPU, the frame.
- **World thread** (`worker.rs`): the only owner of `World`. Follows the camera, picks chunks, prepares each batch, and
  flushes saves every 30 seconds and on quit.
- **Mesh threads** (`mesher.rs`): batches are prepared on the world thread, then meshed on several threads from one
  shared view. Threads: logical cores minus 2, clamped to 1 to 16; `TERRANE_MESH_THREADS` overrides.
- Talk through `Cmd` (UI to world): `Camera`, `Leaf`, `Break`, `Place`, `Aim`, `Sync`, `View`, `Quit`.
  And `Msg` (world to UI): `Mesh`, `Drop`, `Props`, `Solid`, `Synced`, `Target`, `Stats`, and the ring footprints for the
  crossfade. The UI drains up to 48 messages per frame.

## Per-frame order (`App::frame`, from `docs/engine/APP_STRUCTURE.md`, checked against `frame.rs`)

1. `capture_pose` (capture mode only): sets the next pose.
2. `menu_frame`: runs the menus and applies what was chosen (`Act`).
3. Frame timing: `pacer.step` gives a smoothed `dt`.
4. `update_player(dt)`: held keys become body input; the body steps against collision unless the menu is open, a capture
   is on, or the chunk under the feet has not arrived. `Cmd::Camera` goes to the world when the eye enters a new 16-block
   cell.
5. `player.basis()`: forward, right and up for this frame.
6. Drain up to 48 `Msg`s from the world. Upload meshes, drop chunks, queue props (`PropLayer::pump`, at most about 1.5 ms
   a frame), update collision, answer captures, set the aim target.
7. Camera and sun: view-projection, shadow matrix, frustum, the `Globals` uniform.
8. Capture: decide whether this frame is read back.
9. `Gpu::draw` (see `rendering/pipeline.md`), then capture save, then the title bar about twice a second.

## Invariants and gotchas

- Only the world thread touches `World`. Everything else gets `Shared` views or messages.
- The body does not step while the chunk under the feet is missing. Otherwise the player falls through unloaded ground.
- The world ignores play keys and the mouse while the menus are open (`Game::menu_open`).
- Settings changes are written into the settings the game was lent. The window notices the difference
  (`Act` is for actions, not settings).
- Closing the game saves the world (`Act::Quit`, `Cmd::Quit`). A crash loses what changed since the last 30-second flush.
- `terrane_app` depends on `orvale` (the game) for many types. A new engine file that names the game fails `core-tests`
  (`crates/terrane_core/tests/boundaries.rs`).
- Captures never take focus, move or hide the cursor, go fullscreen, or send keys. The window is created with
  `with_visible(false)` and `with_active(false)`, and `grab()` returns early in capture mode. Keep it that way.

## Performance mechanisms and toggles

- Message drain cap (48 per frame) and the prop upload budget keep a frame's work bounded.
- Pacing: `pacing.rs` keeps a steady movement step while the frame rate varies.
- `TERRANE_MEMORY_MB`: the chunk budget. `TERRANE_MESH_THREADS`: mesh threads. `TERRANE_FRAME_LOG`, `TERRANE_GPU_TIME`:
  profiling (see `rendering/capture-and-profiling.md`).

## How to test

- `cargo build --release -p orvale_game -p orvale_launcher --locked` (the game exe), then run with a capture preset
  (`rendering/capture-and-profiling.md`).
- `cargo test --release -p terrane_app` runs the app's unit tests. Find the ones for your file with
  `grep -n "#\[test\]"`. The aim rules by game mode (`aim_live`) have tests next to them.
- Feel and timing need a run: Nathan on the PC, or capture with `TERRANE_CAPTURE_HOLD`.

## Related decisions

- `memory/decisions/2026/2026-12-03-app-module-split.md`: `main.rs` split into modules.
- `memory/decisions/2026/2026-12-04-game-seam.md`: the `Game` trait is step S2b of the engine-game split.
- `memory/decisions/2026/2026-12-04-engine-game-split.md`: the staged plan (S0 to S5). Planned.
- `memory/decisions/2026/2026-12-04-reopen-after-game.md`: closing the game reopens the launcher.
- `memory/decisions/2026/2026-12-03-memory-setting-bounds-chunks.md`
- `docs/engine/APP_STRUCTURE.md` (the module map and the per-frame order in more detail)
