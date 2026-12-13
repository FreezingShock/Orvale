# Remove rock walls and huge waterfalls (13 Dec 2026)

## Made
- `landform::river_under`: a channel's level and lip never stand over the valley floor under the column (minus BANK).
- Reverted the hanging-valley lift, CHANNEL_KEEP, LAKE_DAM and FALL_MAX 16 from the first version of this PR.

## Verified (and how)
- Scratch scan of every water drop over 2 blocks in a 3.2 km square (water > 48), main -> this:
  seed 7: drops 10+ 68 -> 9, 16+ 31 -> 0; seed 2026: 10+ 46 -> 16, 16+ 23 -> 0 (all remaining are exactly 10).
  4-6 block steps: seed 7 1621 -> 1000, seed 2026 719 -> 382.
- Probe seed 2026 (-152, 1454): water 85 over ground 54 on main; 53-55 now.
- `cargo test --release -p terrane_core -p orvale_core`: pass.
- Strips r 400 (sea/above): 7 1/2, 2026 1/1, 1 0/0, 5578 2/0 (main 0/2, 0/2, 1/0, 2/0).
- lod_match land 664/2559/709 (main 650/2559/708). Quick callgrind seed 7 125.78G vs main 125.66G.
- Captures before/after (lavapipe): /mnt/project-files/watersheds/walls-fix/.

## Not verified
- Real GPU look; Nathan's own world (seed unknown).

## Next
- Wide rivers going down a slope show broad 2-block terraces (WATER_STEP rounding). A sloped water surface or
  1-block steps on wide channels would read better.
- Part 4 (meanders, deltas, marsh braids) WIP patch: /mnt/project-files/watersheds/part4-wip.patch (from before this
  fix; uses Features.extra side channels, TERRANE_RIVER_SHAPES).
