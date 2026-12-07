# Chunk mesh: stop copying the whole world per chunk (7 Dec 2026)

## Made
- `World::mesh_seams` and `World::padded` now take `shared_for(padding_positions)` instead of `shared()`. `shared()` copied a handle for every loaded chunk and edit on each call, so meshing a view of 3,056 chunks did about 9 million hash inserts.
- No toggle: the change is a read-set fix with identical output, not a new behaviour.

## Verified
- Instruction counts (callgrind, cloud box, 4 cores, seed 7, bench view radius 6 / 5 levels, 3,056 chunks):
  - generation only: 32.58G (same as #533's 32.5G), unchanged by this PR.
  - generate + mesh: 61.73G before, 54.41G after (-11.9%). The mesh stage alone went from about 29.1G to 21.8G (-25%).
- Mesh output identical: a checksum over every quad list, face count and water list for seeds 7 and 2026, before and after (`hash` mode of a scratch harness outside the repo): `dbf7962b52ea6600` and `62f6203312864447` both times.
- `cargo test --release -p terrane_core`: 211 passed, 0 failed (includes `tests/shared.rs`, which checks batched and per-chunk meshes match).
- `cargo fmt --all -- --check`: clean.
- Wall-clock on this box did not show the gain: `bench 7` mesh_seams read 5.2 s before and 5.8 s after on separate runs. The box swings about 30%, so instruction counts are the number to use.

## Not verified
- Windows and Mac timings. Not run on the PC or the Mac.
- The game itself: the app's mesher already uses `shared_for`, so the app path is unchanged; `mesh_seams` is used by bench, cachebench, cullcount and tests.

## Next
- `seabed::water_depths` (about 5.6G, 9% of the mesh-stage total) calls `gen.columns(0, ...)` again for every water chunk. Reuse the columns made in `prepare`, or keep the water depths with the chunk.
- `mesh_padded_opts` self cost about 6.7G; the lamp scan and the greedy pass are the next candidates.
- Generation (`terrain.rs`, `landform.rs`) is the terrain thread's; not touched here.
