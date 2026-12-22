# PC frame-time baseline (22 Dec 2026)

## Made

- `docs/workflow/baselines/pc-frametimes.csv` (main 5cf6f7a8, 1920x1080, 3 runs a scene).
- `scripts/perf_baseline.ps1` records a limit per scene from the spread of its runs and compares against it.

## Verified

- The first version of the script ran on the PC with exit 0. The limits are computed from those nine runs.

## Not verified

- The changed script has not run: no PowerShell on the cloud box.

## Next

- Run it on the PC again to exercise the compare. Find why one `gallery` and one `plaza` run were about 20% faster.

## Lessons

- Added to `docs/pitfalls/timing.md`: three runs can split into two speeds (folded into the one-run lesson).
