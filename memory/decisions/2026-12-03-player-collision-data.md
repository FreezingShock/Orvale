# Player collision: the world thread sends the bits, the UI steps the body (Decided)

Status: Decided.

- The body's physics (`terrane_core::player`) runs on the UI thread, against `Collision` in
  `crates/terrane_app/src/player.rs`. That holds, for each finest-level chunk the world thread meshes, one bit
  per cell for solid and one for water. The world thread sends them as `Msg::Solid`, just before the chunk's
  `Mesh`. A dig re-meshes the chunk and so re-sends its bits.
- Why not step on the world thread: it meshes in batches, so a per-frame move would wait for a batch and the
  camera would stutter. Why not read the `World` from the UI thread: it is owned by the world thread, and a
  second copy would generate every chunk twice.
- A chunk that has not arrived reads as solid. The body does not step while the chunk under its feet is missing,
  so it holds still at the start instead of floating or falling through.
- Controls: W, S, A, D move; Space jumps (or rises when flying); C sneaks (or sinks when flying); Shift sprints.
  F toggles fly mode, which has no gravity and no collision, as before.
- The body is frozen while the pause menu is open and during a capture run, which puts the camera on its poses.
- Spawn: the spawn view is 14 blocks above the plaza. The body is held still until the ground under its footprint has
  arrived, then set down on that ground with no fall (`Collision::ground_under`, `App::spawn_settle`). Capture poses skip it.
