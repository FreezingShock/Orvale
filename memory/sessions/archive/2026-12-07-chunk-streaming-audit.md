# Session: chunk streaming audit, PR 1 (7 Dec 2026)

## Made
- Audit of worker.rs streaming, pool.rs reveals, ring bounds and set_seed. Causes found:
  1. The reveal gate hid every chunk whose footprint origin was new, including chunks that only swapped level of
     detail over ground already on screen (flying up changes levels). The worker dropped the old chunk once the new
     one was sent, so the hidden new chunk left a hole. Also a replay of the reveal for ground already loaded.
  2. `Msg::Rings` went out only when queue and stale were both empty. In a long flight that never happens, so the
     crossfade used old bounds (ghost dither layer, cut chunks). After a teleport the old bounds are nowhere near.
  3. Seed switch: `begin_reveals` left `assembling` and `pending` from the old world. In Screen mode the pool kept the
     world-space front on top of the screen ring (two animations).
- Fixes: `Pool::on_screen` (a chunk over ground already shown by a revealed chunk of any level shows at once, never
  reveals); jump detection in the worker (`lod::overlap_fraction` of the finest ring against the last sent one below
  0.25 drops stale chunks at once and sends Rings now); Rings also sent after `RINGS_WAIT` (500 ms); `begin_reveals`
  clears `assembling` and `pending`; Screen mode uses `Pool::begin_plain`.
- Scripts in docs/workflow/input-scripts/: stream_fly_up, stream_fast_flight, stream_teleport, seed_switch_twice.

## Verified (and how)
- `cargo test --release -p terrane_core`: pass (new test for `overlap_fraction`). `cargo test -p terrane_app --lib`:
  new `on_screen` test passes; one failure, `hud::pack::tests::the_pack_clears_the_hotbar_at_common_sizes`, also
  fails on main (not touched).
- fly-up script ran headless (lavapipe) on base and fixed builds; chunk logs identical in the initial load.

## Not verified
- Software rendering runs at about 3 fps, so the fly-up script barely moved the player. The fly, teleport and
  seed-switch fixes have NOT been seen working. Only the logic tests pass. Needs the PC GPU run.
- Load bench not rerun: the change adds a few map lookups per chunk insert and no work in generation or meshing.
- Not touched yet: Cmd::Leaf clears `sent` (every chunk remeshed on a leaf quality change, including battery saver
  flips), `reveals` map never shrinks, each Camera command rebuilds the whole selection per block moved.

## Next
- GPU check: stream_fly_up, stream_fast_flight, stream_teleport, seed_switch_twice with TERRANE_CHUNK_LOG.
- PR 2: leaf-quality remesh, camera command throttling, bounded reveals map.

## Part 2 (same PR)
- Cmd::Leaf with the quality already set no longer clears `sent` (no full remesh). Camera commands reselect the view
  only after a move of 4 blocks (`CAMERA_STEP`); `Hold` keeps rings for half a chunk, so nothing is missed.
  The reveals map drops released footprints over 1500 blocks away once it passes 20,000 entries.
- Verified: app build, `cargo test -p terrane_app --lib` (same single pack failure, fixed in #555). Not seen running.

## Part 3 (map feed lag, 7 Dec evening)
- PC A/B showed map-ahead gave no gain (worst feed lag 2734 ms on, 2547 ms off). Removed it.
- Cause found by reading: `send_batch` for the previous batch blocks until that batch is meshed, and the map columns of
  the new batch were sent after it. Each map feed therefore waited a whole mesh round. Now sent right after `start`.
- Not verified: no PC run of the new order. Check with TERRANE_MAP_LOG lag on stream_walk_far.input.
