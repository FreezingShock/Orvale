# Map: discovery fade for new land (2026-12-07)

## Made
- The map thread marks tiles whose ground changed since they were last sent (`Image.fresh`).
- The view fades a fresh tile in over its cloud: cloud thins as the ground comes through (`REVEAL_SECS` 0.45 s, ease out, up to `REVEALS` 48 tiles at once; beyond that a tile appears at once).
- Only tiles that were cloud fade. A repaint of known ground does not.
- Painter asks for repaints only while a reveal runs.
- Pure function `reveal_amount` with a unit test.

## Verified (and how)
- `cargo test --release -p terrane_app reveal`: 3 passed.
- Headless `world_map.input` run with the new game binary: script PASS, no crash.

## Not verified
- The fade itself is not seen. Headless runs at a few frames a second, so the 0.45 s fade cannot be judged. Needs a look on the PC or Mac.
- Latency of new land is upstream (streaming thread); this change only animates what arrives.
