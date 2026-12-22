# Shared baselines

The numbers and pictures every thread compares against, so no thread has to rebuild them.

| File | What | Made by | Update it |
| --- | --- | --- | --- |
| `cloud/<group>/*.jpg` | Quarter-size pictures of fixed scenes (`ui`, `gallery`, `world`) | `tools/check.sh` on a cloud box | `tools/check.sh --accept [groups]` |
| `cloud/world.digest` | The seed 7 world digest the `world` pictures were taken on | the same | `tools/check.sh --accept world` |
| `pc-frametimes.csv` | p50 and p99 frame times on the PC (not recorded yet) | `scripts/perf_baseline.ps1` | copy the run's csv over it |

Rules:

- Update a baseline only after you looked at what moved, in the same PR as the change that moved it.
- `--accept` rewrites only the pictures that moved past the limit, so the PR diff shows what changed.
- Two PRs that both moved a picture will conflict on it. Take either side, merge, run `--accept` again.
- Cloud pictures say nothing about frame times or the GPU look.
