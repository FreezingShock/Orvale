# 2026-12-08 Stale batches and coarse water walls

## Made
- `send_batch` skips chunks that left the view while the batch was meshed (worker.rs).
- `keep_water_tops` in world.rs: level 1 and up keep only the water surface. Unit test `coarse_water_keeps_only_its_top_faces`.
- Audit rows 8 to 10.

## Verified (and how)
- `cargo test --release -p terrane_core` (248 passed) and `cargo check -p terrane_app`. `stream_fly_up` ran headless with no holes.

## Not verified
- Neither fix was seen in a capture. Real GPU needed. A coarse waterfall or river step no longer shows at levels 1 and up (on purpose).

## Next
- PC run of stream_teleport, stream_fly_up. Underwater view across a ring edge. Lower priority work for far chunks during flight.
