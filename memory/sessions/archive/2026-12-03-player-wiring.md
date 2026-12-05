# Walking player wired into the app

## Made
- `terrane_app/src/player.rs`: the eye and the body. The body is `terrane_core::player::Player`. `Collision` holds the
  solid and water bits of each finest chunk, and implements `Blocks`. `Bits::from_chunk` builds them on the
  world thread.
- `worker.rs`: `Msg::Solid(ChunkPos, Box<Bits>)`, sent for each finest chunk before its `Mesh`. Nothing else in the
  world thread changed; `dig` is untouched.
- `app/frame.rs`: `update_player` steps the body; the drain stores and drops collision bits; capture poses set the eye
  through `set_eye`.
- `app/input.rs`: `Input::body` maps keys to the body's input. F toggles fly.
- `app/mod.rs`: the `collision` field; the seed change resets it and places the eye with `set_eye`.
- `capture.rs`: preset `stand_plaza`, standing on the plaza at eye height, facing the village.
- `docs/engine/APP_STRUCTURE.md`: the map and the hook points now match this.
- `memory/decisions/2026/2026-12-03-player-collision-data.md`.

## Verified
- `cargo build --release -p terrane_app`: builds. `cargo test --release -p terrane_app`: 33 pass, including
  `Collision` lookups, negative chunk coordinates, `set_eye`, and a real-terrain test: the body falls from the seed-7
  spawn view and lands, with its chunk loaded.
- `cargo test --release -p terrane_core`: 45 pass.
- `cargo clippy --release -p terrane_app --all-targets`: no warnings in the files this change touches.
- Capture under Xvfb (software Vulkan): `preset:stand_plaza` and `preset:spawn` both saved and look right. The
  stand_plaza view stands at the plaza's eye height. Captures freeze the body, so they do not test the fall.

## Not verified
- Not played. The walk, jump, swim and fly feel, the spawn fall, and the look while moving are untested.
- The frame cost of `Bits::from_chunk` (32768 cell reads per finest chunk, on the world thread) is not measured.
- `Collision` keeps only the finest chunks. Walking far enough to leave the finest ring leaves the body on
  unloaded ground, which reads as solid, so the body stops at the ring's edge. That is the intended limit for now.
- Only finest chunks are sent. Chunks at coarser levels are not solid for the body.

## Next
- Play test on the PC: walk, jump, dive, fly toggle, the spawn fall, and whether the step-up feels right.
- Measure `Bits::from_chunk` with the bench if the load is slow.
