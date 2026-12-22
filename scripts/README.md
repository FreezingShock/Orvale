# Scripts

Start, update and check scripts for players and for Nathan's machines. The dev tools are in `tools/`.

| Script | Platform | What it does |
| --- | --- | --- |
| `update_and_run.bat` | Windows | Pulls `main`, builds the launcher and the game, then opens the launcher. `Orvale.vbs` runs it with no window. |
| `update_and_run.sh` | Mac, Linux | The same job as the `.bat`. `Orvale.command` runs it. |
| `update_and_run.command` | Mac | Runs `update_and_run.sh` with its messages on screen, and stays open at the end. |
| `run.bat` | Windows | Starts the game with a console, without pulling or building first. Set `TERRANE_NOPAUSE=1` for automated runs. |
| `write_updates.sh` | any | Rewrites the bundled Updates snapshot, `crates/orvale_shell/data/updates.tsv`. Needs full history and tags. |
| `perf_baseline.ps1` | Windows | Frame times of fixed scenes on the PC, compared with `docs/workflow/baselines/pc-frametimes.csv`. |
| `gpu_check.ps1` | Windows | The PC GPU check: pulls `main`, builds release, captures one batch of presets, and diffs them against the last good set. |

The top-level `Orvale.vbs`, `Orvale.command` and `tools/make_shortcut.ps1` call these files by path. If you move one,
update those callers and `docs/REFERENCE.md` in the same change.
