# Plan: world, immersion and rendering (planning only)

## Made
- Wrote `docs/plans/world-immersion.md`: worldgen, water, sky and weather, ambient sound and music, village life, grass
  density, rendering performance. Each item gives what, how (files), look, perf budget, acceptance and owned files, plus
  a priority order and five decisions for Nathan.
- Added `memory/decisions/2026/2026-12-05-village-autumn-biome.md` (Planned).

## Verified
- Spawn biome for seeds 7, 2026 and 1 with a throwaway probe outside the repo (path dependency on `terrane_core`,
  `Terrain::column` at (0, 0) and over 1,257 points within 40 blocks): Marsh (height 54), Snow (191), Desert (53). Every
  sample in each disk had the same biome.
- Grep: no weather, precipitation or music code on `main`; sound is procedural and covers block and footstep sounds.
- `placement.rs` on `main` already has the clump grid (#155) and denser meadows (#228), so the grass spec's "current"
  numbers are stale.

## Not verified
- No capture, no GPU run and no listening test. The budgets in the plan are proposals.
- `docs/plans/leaves-bushiness.md` is not on `main`. It is in commit `a6c56e8` on `claude/project-thread-8amtt9`, and was not read.

## Next
- Nathan decides the five points in the plan's section 11, starting with the autumn village biome (W1).
- Re-measure grass cover on `main` before G1 changes `rules()`.
- Start R1 (plant stall) with a frame log on the PC; it blocks the grass work.
