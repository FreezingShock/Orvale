# Session: path half steps (12 Dec 2026)

## Made
- `plan.rs`: profile grade 0.25, wider soft band between legs, no per-call allocation in `trail_ground`.
- `trail.rs`, `terrain.rs`: path only within `PULL_FULL` (3 blocks); pull fades 3 to 9; a half-step path column is one
  block taller and shows the path slab (`Palette::path_slab`, `ids.rs`, `content.rs`).
- `gen.rs`: level-1 edge cells take the middle of the four tops, with half steps counted.
- `tests/trail_profile.rs`: every touching pair of path tiles near a trail differs by at most one block.
- `docs/workflow/input-scripts/paths_hills.capture`: four hill shots, one per seed.

## Verified (and how)
- `cargo test --release -p terrane_core` and `-p orvale_core`: all pass (Linux, 4 cores).
- Seam totals (tests/lod_match.rs): 742, 2567, 730 against limits 745, 2600, 745. Main is 742, 2568, 738.
- Adjacency test: 0 touching pairs over one block on seeds 7, 2026, 1, 42. Main (#980) fails it (a 2-block step on seed 7).
- Generation (`bench 7`, 4-core box): main 5.10 and 5.41 s, this build 5.38 and 5.35 s. Noise on this box is about 6%.

## Not verified
- GPU look. Headless captures only (lavapipe), see the PR. The PC check is owed.
- Walking over the slabs in play. The slab collision is the existing carpentry one; not walked.

## Next
- Stairs matching the path palette, facing the downhill side, in their own PR.
- Cairns at cut ends.
