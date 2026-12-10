# Seed-switch frame stalls (10 Dec 2026)

## Made
- `set_seed` (crates/terrane_app/src/app/mod.rs) built `WorldPlan` twice per switch (once for the terrain, once for the spawn ground height). Now one plan is built and reused. The plan is identical: `with_spawn` only changes the approaches on top of `new(seed)`, and landmarks are the same.
- Timed phases of the switch into the chunk log (`TERRANE_CHUNK_LOG`): `switch: save`, `plan`, `load_player`, `gpu reset`. Lines show where the main thread spends time.

## Verified (and how)
- `cargo check -p orvale_game`: builds (pre-existing warnings only).
- `cargo test -p terrane_app`: 302 passed, 0 failed.

## Not verified
- The stall cause is not confirmed. Candidates, from reading the code:
  1. `save_world_now` blocks the main thread up to 10 s waiting for the world thread to finish its save (crates/terrane_app/src/app/mod.rs). Likely the largest of the 379 ms and 422 ms switch stalls, because the save runs behind any queued mesh batch.
  2. `load_player` reads waypoints, home and start files on the main thread.
  3. `gpu.reset_world` (pool clear, water/props clear).
- The 178 ms stall at t=15s in a quiet window is not a switch. Nothing here touches it.
- No PC bench. The fix is not measured. Needs a PC run of `seed_switch_twice` with `TERRANE_CHUNK_LOG` set.

## Next
- PC run: `seed_switch_twice` with `TERRANE_CHUNK_LOG` on main plus this branch. Read the `switch:` marks to split the stall.
- If the save wait dominates: make the save asynchronous. The seed must still not change when a save fails, so this needs a state change (hold the switch until the save reply arrives), not a plain delete of the wait.
