# Audit: memory and hitches over long play (12 Dec 2026)

Script: `docs/workflow/input-scripts/long_play_audit.input` (about 4 rounds of: 40 s fast flight, menus, F6 seed switch,
far `/tp`, return `/tp`, summon zombie, skeleton and sheep plus sword and X ability, 30 s flight). Runner:
`tools/audit_long_play.sh [outdir]` sets `TERRANE_FRAME_LOG`, `TERRANE_MEM_LOG`, `TERRANE_CHUNK_LOG`, `TERRANE_GPU_TIME=1`.
New: `log` lines in the report now end with `particles <live>/<cap> dropped <n>` (the pool counts what it pushes out).

## Cloud run (4-core box, Xvfb + lavapipe software render, seed 7, main 469b772 plus this PR)
Ran to the end (11.5 min wall). Exit 1 only because 3 `wait_settled` waits timed out at 20 s (software render, about 2 fps,
the known lavapipe limit; 8 others passed). It reached 30 log points, no panic.

| Measure | Result |
| --- | --- |
| Heap live (`heap_live_mb`), quarter means | 350, 397, 391, 423, 422 MB; peak 494 MB. Tracks chunk count (about 0.04 to 0.07 MB per chunk), no step up per round |
| Chunks in memory | swings 1.7k to 15.6k with each flight, teleport or seed switch, returns down every time |
| Pool GPU buffers | flat 454.6 MB for the whole run; used part 80 to 193 MB |
| Generator caches | column cache 26 to 42 MB, tree cache 1.5 MB, flat |
| Process RSS | 1.76 GB to 2.14 GB (+370 MB). Cannot be split here: lavapipe holds the frame data and `os_private_mb` is 0 on Linux |
| Particle pool | 0 of 900 live and 0 dropped at every log point; combat bursts end before a log. Never saturated, not proven under a long fight |

## Verdict
- No heap leak found. The Rust heap follows the chunks and does not climb over four rounds. The old "+250 MB private bytes
  in 6 minutes" claim is neither proven nor disproven: it needs `os_private_mb`, which only the PC can read. RSS growth here
  is software-renderer and allocator behaviour; do not treat it as the game's.
- Frame hitches and chunk pop-in cannot be judged here: frames take 0.5 to 3 s (p99 3.2 s). Needs the PC run.
- Nothing look-neutral worth changing was found, so no fix PRs. Added only measurement (particle drop counter, script, runner).
- Script bug found and fixed: `/home` does nothing without a set home; the script now uses `/tp -19 62 4`.
- Fight rounds 2 and 3 ended with feet y 9 and 40 at the far tp point: the ground there was not loaded yet when the fight
  started under lavapipe (the player fell). On the PC the `wait_settled` before each fight should prevent it; check.

## PC job (one job, C:\dev\orvale-test, game closed)
`tools/audit_long_play.sh` is sh; on the PC use Git Bash or set the same variables in PowerShell: settings file with
`cheats = true` under an isolated `APPDATA`, `TERRANE_INPUT`, `TERRANE_INPUT_OUT`, `TERRANE_FRAME_LOG`, `TERRANE_MEM_LOG`,
`TERRANE_CHUNK_LOG`, `TERRANE_GPU_TIME=1`, run `target\release\terrane_app.exe 7`. Read: `os_private_mb` first vs last
quarter at similar chunk counts (a creep above 100 MB is a leak candidate), frame-log p99 and max per round, `holes` from
chunk log, report `particles` lines, FAIL lines from `wait_settled`.
