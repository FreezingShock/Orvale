# GPU check on the PC

Read this when you change how the game looks, or when you set up or debug the automatic check. The check runs the real
game on Nathan's RTX 3060 Ti after each change lands on `main`, so a GPU-only bug shows up without someone asking for a
PC run.

## What it does

`scripts/gpu_check.ps1` runs every 10 minutes from a Windows scheduled task on the PC. Each time it runs, it:

1. Fetches `origin/main`. If `main` has not moved since the last finished run, it stops.
2. Skips the run (and tries again on the next poll) if `terrane_app.exe` is open, so a capture never shares the GPU with a player.
3. Fast-forwards `C:\dev\Orvale` to `main`. It refuses to run if that checkout has local edits to tracked files.
4. Builds release: `cargo build --release -p orvale_game -p orvale_launcher --locked` (the same command as CI).
5. Runs all 13 presets in one `TERRANE_CAPTURE=preset:...` launch, hidden, with no input sent.
6. Compares each picture with the last accepted set (`baseline\`). It downscales both to 1/8 size with a bicubic filter, so
   a few pixels of grass or shadow jitter pass, while a moved shadow, a missing plant or a colour shift fails. A shot fails
   when more than 2% of coarse pixels move by more than 16 out of 255 in any channel.
7. Runs every script in `docs/workflow/input-scripts/` (scripted input, `TERRANE_INPUT`), one hidden launch each, and records PASS or FAIL per script from its exit status. A script with PASS or FAIL lines passes only at exit 0. A screenshot-only script (no `expect` or `wait_settled` line) that exits 0 with at least one `shot` line is reported as `capture` and does not count as a failure; a script with no PASS, FAIL or shot lines still fails (12 Dec). The scripts run with `APPDATA` pointed at a private folder (`<run>\script-appdata\Orvale\settings.txt`, containing `cheats = true`), so they never read or write Nathan's real settings and always have `/gamemode` available for the creative scripts.
8. Writes the report and pictures to `C:\dev\gpu-check`.

It never sends keystrokes or clicks, never changes focus, and never kills a running game.

## Where the results are

| Path | What |
| --- | --- |
| `C:\dev\gpu-check\latest.md` | The report of the newest run: each shot, how much it moved, pass or check |
| `C:\dev\gpu-check\runs\<sha7>\` | That run's PNGs and its `report.md` |
| `C:\dev\gpu-check\baseline\` | The accepted pictures that new runs are compared with |
| `C:\dev\gpu-check\gpu_check.log` | One line per poll that did something: built, skipped, failed |

Threads cannot read the PC's folders directly. Nathan or the coordinator copies `latest.md` and the run's pictures
(six at most per post) into the hand-back.

## Why a scheduled task and not a GitHub runner

The repo is public. A self-hosted GitHub Actions runner on the PC would run code from any pull request that reaches it,
including from forks, unless it is locked to push events on `main`, and even then it holds a registration token on the PC.
A polling task runs only the code that has already been merged to `main`, needs no GitHub token on the PC (the existing git
login fetches), opens no port, and needs no change in repo settings. The cost is up to 10 minutes of delay after a merge, and
the PC must be on and logged in.

## One-time setup (Nathan)

Do these in order, in PowerShell on the PC.

1. Let the PR that adds this check merge. Then `C:\dev\Orvale` has `scripts\gpu_check.ps1` on `main`.
2. Make the first run and look at its pictures. This creates the report; the first run has no baseline, so every shot reads "NEW".
   ```powershell
   cd C:\dev\Orvale
   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\gpu_check.ps1 -Force
   ```
   Then open `C:\dev\gpu-check\latest.md` and the PNGs in `C:\dev\gpu-check\runs\`. Look at them.
3. If the pictures look right, accept them as the baseline:
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File C:\dev\Orvale\scripts\gpu_check.ps1 -Accept
   ```
4. Schedule the check. `/it` runs it only while you are logged on, which the GPU needs:
   ```powershell
   schtasks /create /tn "Orvale GPU check" /sc minute /mo 10 /it /tr "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File C:\dev\Orvale\scripts\gpu_check.ps1"
   ```
5. To stop it: `schtasks /delete /tn "Orvale GPU check" /f`.

## Updating the baseline

A changed shot is not a failure when the change was meant. Look at the new picture, then run step 3 above. `-Accept` copies the
newest run into `baseline\`. Do not accept a run you have not looked at.

## Not covered yet

- **Timing.** The check compares pictures only. Frame times need `TERRANE_CAPTURE_HOLD` with `TERRANE_FRAME_LOG_SETTLED=1`,
  which `scripts/perf_baseline.ps1` does (its baseline lives in `docs/workflow/baselines/`).
- **Threads reading results.** The report sits on the PC. A thread sees it when the coordinator or Nathan relays it.
