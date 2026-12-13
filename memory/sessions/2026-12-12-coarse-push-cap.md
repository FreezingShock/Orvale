# 12 Dec 2026: striped layers when flying high

## Made
- Cause (by reasoning, not seen on a GPU): #1067's coarse push (0.2% per level) reaches a whole-block coarse/fine height gap at ~125 blocks at level 4, so the copies z-fight along iso-distance rows. Matches "only when high, whole y layers".
- Cap at 0.5 blocks: `lod::coarse_push`, `COARSE_PUSH_MAX`, `shader.wgsl vs_main`, `seamscan` uses the same function. Unit test added.

## Verified
- `cargo test -p terrane_core --lib coarse_push` passes. Release build of orvale_game compiles. Headless lavapipe far_view and ring_band render normally (/mnt/project-files/lod-push-cap/).

## Not verified
- Not reproduced: the glitch is a transient on a real GPU. Not seen fixed. seamscan hole count after the change was not read (run was cut off).
- No bench (a vertex length() and min per vertex).

## Next
- PC check: fly straight up from the Highland/Steppe spot near -566,-314 (seed of Nate's world) and look at flat layers; run seamscan seed 7 and compare with 92 holes.
