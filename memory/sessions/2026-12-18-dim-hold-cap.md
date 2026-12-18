# 2026-12-18 dim hold cap

## Made
- Trip hold capped at 2560 messages (`TERRANE_DIM_HOLD_MAX`), nearest first; past it the staged world's back-pressure resumes and the rest streams after the walk-in.

## Verified (and how)
- PC bench before the cap (main 8e5ada49, dimension_stress, both 94 PASS): predrain OFF peak 2189 MB, p99 76.6 ms; predrain ON (uncapped) peak 2804 MB, p99 53.7 ms, held up to 7101 (home trips), `dim: full` 287 ms avg after walk-in. ~85 KB a held message.
- Builds.

## Not verified
- PC rerun with the cap: expect peak near 2.2-2.4 GB and the full upload under ~200 ms.
