# Tools

Dev tools for the repo and its workflow. Player-facing start scripts are in `scripts/`.

| Tool | What it does |
| --- | --- |
| `check.sh` | Fast local check: a smoke script and fixed-scene pictures compared with the shared baseline (`docs/workflow/baselines/`). `check_compare.py` does the compare. |
| `quiet.sh` | Runs a build or test with its full output in a log file. A pass prints one line. A failure prints the error lines and the last 30 log lines. |
| `check_drift.sh` | Catches drift in docs and conventions: a doc naming a moved file, a second tooltip painter, the old name of the Orvale look, a decision file with no `Status:` line. CI runs it with `--strict`. |
| `fmt_new.sh` | Fails if a change leaves a Rust file newly unformatted against a base commit. CI runs it; it rewrites nothing. |
| `memory_index.sh` | Lists decision or session logs by keyword, one line each: `decisions <kw>` or `sessions <kw>`. |
| `lesson.sh` | Adds one lesson to the pitfall file for an area. Used by the post-merge retro (`docs/workflow/retro.md`). |
| `overlap.sh` | Lists open PRs that touch the same files as your branch. |
| `check_lessons.sh` | Fails a code change whose session log has no Lessons section. CI runs it on PRs. |
| `scoreboard.sh` | Prints one row of the workflow scoreboard. Paste it into `docs/workflow/scoreboard.md`. |
| `installer/` | Builds and tests the Windows, Mac and Linux installers (`docs/kb/tooling/installers.md`). GitHub runs it in `installers.yml`. |
| `setup_linux.sh` | Installs the Linux packages that builds and headless captures need on a fresh Ubuntu or Debian box. Safe to run twice. |
| `make_shortcut.ps1` | Creates or refreshes the Orvale shortcuts, using `brand/icon/orvale.ico`. `update_and_run.bat` runs it on each update. |
