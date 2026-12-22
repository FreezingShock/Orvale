# Shared baselines

The numbers and pictures every thread compares against, so no thread has to rebuild them.

| File | What | Made by | Update it |
| --- | --- | --- | --- |
| `cloud/<group>/*.jpg` | Quarter-size pictures of fixed scenes (`ui`, `gallery`, `world`) | `tools/check.sh` on a cloud box | `tools/check.sh --accept [groups]` |
| `cloud/world.digest` | The seed 7 world digest the `world` pictures were taken on | the same | `tools/check.sh --accept world` |
| `pc-frametimes.csv` | p50 and p99 frame times on the PC, with a limit per scene | `scripts/perf_baseline.ps1` | copy the run's csv over it |

The PC baseline: main `5cf6f7a8`, 1920x1080, median of 3 runs, i7-13700 and RTX 3060 Ti. Each limit is the gap
between the highest and lowest of those runs (5% at least). Only `far_view` is steady (5% and 7%). In `gallery` and
`plaza` one run of three was about 20% faster than the other two, cause unknown, so a slowdown under 16 to 26% passes
there. Read their numbers, not just the verdict.

Rules:

- Update a baseline only after you looked at what moved, in the same PR as the change that moved it.
- `--accept` rewrites only the pictures that moved past the limit, so the PR diff shows what changed.
- Two PRs that both moved a picture will conflict on it. Take either side, merge, run `--accept` again.
- Cloud pictures say nothing about frame times or the GPU look.
