# 2026-12-22 portal scripts wait on state

## Made
- Script lines `conjure <slot> keep`, `wait_far_side <ms>`, `wait_dimension <id|none> <ms>`; `portal_stages.input` and
  `portal_home.input` use them. `Gateway::keep` in the engine core.
- `TERRANE_UPLOAD_HARD_MS` (0 = off): switch for the 15 ms intake cap of #1888, to measure it.

## Verified (how)
- Both scripts on lavapipe, and `portal_home` with 15 s of waiting at each open portal and gateway time six times faster: in
  and home both passed. A unit test for the waits.

## Not verified
- The PC, where the two earlier versions missed.

## Next
- PC: both scripts with `TERRANE_GATEWAY_STEP=0.0333`.

## Lessons
- Wait on state, not on time: `docs/pitfalls/input-scripts.md`.
