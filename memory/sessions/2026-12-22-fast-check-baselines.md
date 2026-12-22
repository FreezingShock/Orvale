# Fast local check and shared baselines (22 Dec 2026)

## Made

- `tools/check.sh` with `tools/check_compare.py`: a smoke script and 31 fixed-scene pictures, compared with
  `docs/workflow/baselines/cloud/`. Fails with `WORLD CHANGED` when the seed 7 digest differs from the baseline's.
- `scripts/perf_baseline.ps1`: PC frame times for three scenes with no screenshots, compared with
  `docs/workflow/baselines/pc-frametimes.csv`.

## Verified (4-core cloud box, lavapipe)

- Full check 217 s and PASS on an unchanged binary. `ui` alone about 80 s. Build not included (incremental 49 to 92 s).
- The old way, `tools/verify_cloud.sh --captures` (14 views, no comparison of its own), took 719 s.
- A deliberate stone colour change failed five gallery rows. Merged main commits tripped `WORLD CHANGED` and menu shots.
- Menu pictures use a tolerance of 32 of 255: frosted panels moved up to 26 between identical runs.

## Not verified

- `scripts/perf_baseline.ps1` has not run anywhere (no PowerShell here). No PC frame-time baseline exists yet.
- Whether another cloud box draws the same pixels.
- A menu colour change fainter than 32 of 255 is not caught.

## Next

- Run `perf_baseline.ps1` on the PC, look at the report, commit its csv as the baseline.

## Lessons

- Both are in `docs/pitfalls/captures.md`: interface-only shots do not repeat; rebuild after you merge main.
