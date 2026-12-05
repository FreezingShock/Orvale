# Player body, camera and picking (`terrane_core`)

## Purpose

Pure math for the player's body (gravity, jumping, swimming, stepping up, sliding, mantling, falling), the third-person
camera, the feel of camera motion, and the ray that finds the block under the aim. None of it has a window. It runs on
any block lookup, so it is tested without a GPU.

## Key files and entry points

- `crates/terrane_core/src/player.rs` (about 1,570 lines, the largest engine file after `region.rs`):
  - Constants at the top: body size (`HALF_WIDTH` 0.3, `HEIGHT` 1.8, `EYE_HEIGHT` 1.62), `GRAVITY` 32, `JUMP_HEIGHT` 1.25,
    `STEP_UP` 1.0, `WALK_SPEED` 4.6, `SPRINT_SPEED` 7.0, the swim, fly, slide and mantle constants, and the `EV_*` event
    bits (jump, air jump, land, slide start and end, mantle, exhausted).
  - `Blocks` trait: the block lookup the body needs. `Bits`: the solid and water bits of a finest-level chunk, which the
    world thread sends to the UI side for collision (`Msg::Solid`).
  - `Player` (the body) with its step, sweep and event queue. A test module at the bottom covers standing, falling and
    landing.
- `crates/terrane_core/src/camera.rs`: `Orbit` (the third-person rig), `View`, `Follow` (what the camera follows),
  `update`. Constants `DISTANCE` 4.2, `DISTANCE_FAST` 5.0, `SHOULDER` 0.55. Pulls in when a block comes between camera
  and body. Adds a wider view at speed and a shake on hard landings.
- `crates/terrane_core/src/ray.rs`: `cast(world, origin, dir, max_dist)` walks the voxel grid cell by cell
  (Amanatides and Woo, 1987). `MAX_RAY` = 256. `Hit::cell_in_front`. Air and water are not targets.
- `crates/terrane_core/src/anim.rs`: procedural animation for a two-legged figure built from fine-voxel parts. Seven joints
  (`HIPS`, `TORSO`, `HEAD`, `ARM_L`, `ARM_R`, `LEG_L`, `LEG_R`). `Rig`, `Part`, `Motion`, `Animator::update`. Nothing is
  keyframed; each pose is worked out each frame.
- The app side: `crates/terrane_app/src/player.rs` (the eye, yaw, pitch, `Collision`), `app/frame.rs` `update_player`.

## Data flow

Input (held keys, mouse) -> `Input::body` (app) -> `Player` step against `Bits` (collision, from the world thread)
-> new feet position -> `Camera` (`Orbit::update`) -> view matrix. Aim: the eye and view direction -> `ray::cast` on the
world thread (`Cmd::Break`, `Cmd::Place`, and `Msg::Target`).

## Invariants and gotchas

- Units: one block is one metre, time is in seconds (`player.rs` module doc).
- The body steps against collision data that may be a frame behind the world. The app holds the body still while the
  chunk under the feet has not arrived (see `app/window-loop-and-threads.md`).
- A tiny move at a large coordinate can vanish from the sweep (fixed 4 Dec; test
  `standing_still_stays_grounded_over_any_frame_length`). Keep the sweep's cell range non-empty.
- Easing the camera's height lags a fall. The height ease is for ground steps only (`Player::eases_height`).
- Picking ignores air and water by design, so a player can place a block into water.
- Constants are tuned feel, not physics. Change them with a clip or a capture, not by reasoning alone.

## Performance mechanisms and toggles

- Pure arithmetic, no allocation in the step (inferred from the design; check before claiming).
- Collision uses the packed `Bits` of finest-level chunks only, not full chunks.

## How to test

- `cargo test --release -p terrane_core`: `tests/ray.rs` (picking), `tests/core.rs` (player and world cases).
- Feel changes need a run: `TERRANE_CAPTURE` figure presets (`dwarf_*`, which are game views), or a run on the PC. CI cannot judge feel.

## Related decisions

- `memory/decisions/2026/2026-12-03-player-physics.md`: body units and feel.
- `memory/decisions/2026/2026-12-03-player-collision-data.md`: the world thread sends the bits, the UI steps the body.
- `memory/decisions/2026/2026-12-04-fall-physics.md`: falls level off, wait for their chunks, and the camera eases height only on
  the ground.
- `memory/decisions/2026/2026-12-03-third-person-dwarf.md`: the third-person view and the figure (game content, see `game/character-and-sound.md`).
