# 7 Dec 2026: LOD level-1 height match

## Made
- Level-1 column tops = floor(mean of the four fine heights) (`terrane_core/src/gen.rs`, `columns`).
- `tests/lod_match.rs`: total mismatch per seed, with limits 4614 / 15324 / 4919.
- Decision note: memory/decisions/2026/2026-12-07-lod-level-one-mean-top.md.

## Verified
- Core tests (all green), fmt clean, clippy: one pre-existing warning in plan.rs.
- Headless lavapipe, seed 2026, before/after: plaza, spawn_top, far_view. Shots in /mnt/project-files/ground-stripes/heightmatch_*.
- Mismatch measured: about 20% less total difference, not zero.

## Not verified
- Load cost on the PC. Level 1 went 1.67 to 2.16 ms per chunk on the 4-core box, noisy. Needs `bench` on the PC and Mac.
- GPU look. Lavapipe only.

## Next
- PC bench of level 1 and the plaza view.
