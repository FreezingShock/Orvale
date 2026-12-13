# Seed-switch frame stalls (10 Dec 2026)

## Made
- `set_seed` (crates/terrane_app/src/app/mod.rs) built `WorldPlan` twice per switch (once for the terrain, once for the spawn ground height). Now one plan is built and reused. The plan is identical: `with_spawn` only changes the approaches on top of `new(seed)`, and landmarks are the same.
- Timed phases of the switch into the chunk log (`TERRANE_CHUNK_LOG`): `switch: save`, `plan`, `load_player`, `gpu reset`. Lines show where the main thread spends time.

## PC run 1 (#959, b3119b77, seed_switch_twice, cumulative ms)
- Switch 1: save 34.5, plan 63.1, load_player 129.6, gpu reset 131.6.
- Switch 2: save 27.5, plan 117.7, load_player 287.1, gpu reset 292.7.
- Stalls: 289 ms at t=12 (main 379), 132 ms quiet at t=15 (main 178), 430 ms at t=21 (main 422).
- Save is not the main cost. load_player and plan are. About 140 ms of switch 2 is outside the timed phases.

## Second change (after run 1)
- `refresh_builtin_waypoints` built a new WorldPlan on every call, and load_player calls it twice. It now reads the spawn landmark from `self.terrain.plan`, which set_seed has just built. No new plan.
- Added a `switch: map reset` mark.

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

## PC runs on 3e0eebd and d0c8e04 (coordinator)
- Switch totals 100-168 ms, down from 340 ms (first main run). Save 30-56 ms, plan 60-150 ms, load_player 9-165 ms (noisy), map reset and gpu reset small.
- Slow frames on the switch: `script 168 menu 0 aim 0 [menu=168 aim=83]` and `script 135 [menu=135 aim=23]`. The script step that triggers the switch is the switch.
- The aim span cost (23-83 ms) is not in update_aim or update_mining. It is in `button_frame` (frame.rs between the aim split points, not split yet).
- Found by reading: `button_frame` calls `line_world` (character.rs:1260), which builds `WorldPlan::new(seed)` once after each switch. This is a full plan build, the same pattern as the waypoints fix. Two other sites do the same: chat_keys.rs:341 (spawn command). These are NOT in this PR. Reverted before the handoff to the "Make seed switching instant" thread. Fix: read `self.terrain.plan.landmarks[0].ground`.
- The plan build itself (`WorldPlan::with_spawn`, mainly `trail_bearings` and approaches) is still 60-150 ms on the main thread per switch. Biggest remaining cost.
- Save is a blocking wait (`save_world_now`, up to 10 s) on the main thread. Costs 30-56 ms here. Making it async needs the switch to wait for the save reply.
- Readback span is screenshot-only (`shooting` or splash picture, frame.rs). Not a play-session cost.
- Quiet t=15 stall did not reproduce on 95684ad or later (6.6 ms).

## Next (for the "Make seed switching instant" thread)
1. Fix `line_world` and `chat_keys.rs:341` to use the terrain plan.
2. Move `WorldPlan::with_spawn` off the main thread, or build it in the world thread and hand it back.
3. Make the save async, with the seed change held until the save reply.
