# Seed switch fast path (10 Dec)
## Made
- `TERRANE_SWITCH_FAST` (default on, `=0` restores the old path): set_seed builds the new WorldPlan on a `switch-plan` thread, the old world keeps drawing, `poll_switch` (top of `frame`) swaps when the plan arrives. Captures and same-seed switches stay synchronous.
- The fast path does not wait for the old world's save: `Cmd::Quit` saves on the retired world thread (before: blocked main 30-56 ms). Trade-off: a failed save no longer cancels the switch.
- The plan is handed to the new world thread (it built a third copy). Aim span: `line_world` and the Spawn chat action read `terrain.plan` instead of building a plan (23-83 ms on the first frame after a switch).
- `Pool::clear` frees the old chunk map on a `pool-free` thread when it holds over 256 entries.
## Verified
- `cargo check -p orvale_game` on Linux only.
## Not verified
- No run, no timings. Needs PC: `seed_switch_twice` with TERRANE_FRAME_LOG=1 TERRANE_CHUNK_LOG=<file>, A/B with TERRANE_SWITCH_FAST=0. Look for "switch:" marks and "-- slow frame" lines.
## Next
- Prefetch the new spawn chunks before the swap (the new world thread starts only at swap now).
- Audit unload, stuck chunks.
