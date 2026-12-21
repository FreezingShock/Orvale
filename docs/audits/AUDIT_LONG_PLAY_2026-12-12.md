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

## PC result (12 Dec, orvale-test, raw logs in project files long-play-pc-2026-12-12.zip) and follow-up
- Memory never came back: pool pages 1.0 to 2.5 GB holding 0.3 to 0.6 GB live. Cause: `trim` was off by default and only
  frees a page with no chunk at all; chunks that stay scattered keep every page partly alive.
  Fix in this PR: trim on by default, plus compaction (`Pool::maintain`): pages under 50% used are emptied into fuller
  pages, 24 chunks per 0.5 s via GPU copies, chunks still revealing stay put. `TERRANE_POOL_COMPACT=0` / `TERRANE_POOL_TRIM=0` turn off.
  Cloud check only (small pool, software renderer): 55 steps, no error, pool size within noise of the off run (530 vs 531 MB
  final; run to run flight differs). The effect at PC scale and the picture are NOT verified: PC rerun must compare
  `pool_gpu_mb` vs `pool_used_mb` and the frame holes counter, and shots before and after.
- 172 ms hitch: not a streaming stall (recv_max under 51 ms, pump small). The three worst windows (172, 166, 135 ms) each
  contain `span_menu_max` 59 to 98 ms and `span_chat_max` 93 to 150 ms, i.e. the Pack, map and Hearthbook opens of the
  script's menu step. Chat span here is the whole HUD egui frame. Not fixed yet: needs a menu-only PC run with the frame
  log (key E, M, E, repeated) to say which page costs it. Other spikes: span_water 17 to 31 ms, span_shadow 10 to 17 ms in
  seed switch and teleport windows.
- y 8 "fall-through": not a bug in the cloud reading. Third round runs on the third seed, whose column at x -19, z 4 only has a
  meshed chunk at y 0 to 15 (chunk log) and spawn is elsewhere; the player was dropped from y 62 into sea
  (sea level 47) and sank to the seabed. Not reproduced on seed 7. If a PC check wants certainty: log the block at the feet.

## Memory log now shows the whole GPU (13 Dec)
`TERRANE_MEM_LOG` lines end with `gpu_alloc_mb` (live allocations), `gpu_reserved_mb` (memory blocks the allocator holds, including
free space inside them) and `gpu_top=` (the five largest allocation names in MiB, such as `chunk_pool`, `shadow`, `chunk_fringe`).
It comes from wgpu's allocator report, so it exists on Vulkan and DX12 and is absent on Metal. Cloud sample (lavapipe, spawn loaded):
alloc 527, reserved 832 MB. Reserved above allocated is memory freed buffers leave behind inside blocks: compare the two to the
process private bytes on the PC to see where the missing ~2 GB sits.

## PC rerun after #1164 and round 2 (13 Dec, logs in project files long-play-pc-2.zip)
- Pool compaction works on the PC: compact_on pool_gpu fell 2.2 GB to 0.55 GB (t=401 to 421) while compact_off stayed at
  2.08 GB from t=241 to the end. Picture and frame times matched (coordinator's check).
- Total process memory does not follow the pool: compact_on private bytes stay 5.2 to 5.4 GB even when the pool is 0.55 GB, and
  the pool freed on the GPU side was not given back to the OS commit. Private bytes at t=0 are 0.9 GB, at t=20 (spawn
  loaded, 10k chunks) 3.4 GB with heap 1.4 GB and pool 1.0 GB. The "1.4 GB jump" is t=201 to 241 (round 2 flight): private
  4.0 to 5.2 GB while pool_gpu went 1.25 to 2.23 GB and heap +0.25 GB. So about 1 GB of it is pool pages being created; the rest
  of the 5.3 GB (about 2 GB beyond heap + pool + 0.7 GB base) is unaccounted: GPU resources outside the pool (water and
  glass buffers, shadow maps, props, textures) or driver commit. Not located. Next step: add those buffers to the mem log, and
  A/B a run with a smaller TERRANE_MEMORY_MB (heap 1.4 GB for 10k chunks is itself large).
- Fall-through: NOT reproduced. The long-play script presses F6 each round, which picks a random seed, so the ground at x -19, z 4 is
  different every round (the 55 in the brief is seed 7). The odd y values (12, 26, 40, 59, 97 to 144) are the player's position at the log
  line, which runs after `/gamemode creative` plus an F tap turns flight on mid-air (flight clears velocity, so the body
  hangs where it was). A fixed-seed cloud run of 8 fight rounds with the same combat (sword, X ability, zombie, skeleton, sheep)
  ended at y 60.0 each time (standing on the plaza). Script `log` lines now print `seed` and `ground` (ground height under the feet),
  so the next PC run can show a real fall (y far below ground) at once.
- 545 ms freeze: one window only (t=63, first flight end); `span_player_max=542 ms`, everything else normal. Cause not
  found by reading. `update_player` now prints `slow update_player step: <name> took N ms` to stderr for any step over 30 ms.
  Rerun the long script and read err.txt.

## Run 3 (13 Dec, main with #1165 and #1166; logs in long-play-pc-3.zip) and fixes
- Fall-through: none. Feet y equalled the logged ground in all four fights (68, 54, 24, 124). The 545 ms stall did not recur.
- "Menu" hitch is not a menu. The worst frames (169, 285, 318 ms) sit at t=75, 192, 312, 438: once per round, at the F6 seed
  switch. The frame-stats `menu` span runs `poll_switch`, and the run-1 chunk log shows the switch costs 55 to 95 ms between the
  `plan` and `load_player` marks (script and menu steps both 0 ms in those slow-frame lines). Opening Pack and map near spawn
  costs about 5 ms (coordinator's menu-only run). Likely part of it: dropping the old collision table (tens of thousands
  of chunk boxes) on the main thread. Now dropped on another thread when it holds over 256 chunks, and the switch logs
  `collision swapped` and `ring started` marks. Cloud cannot show the saving (small tables). PC check: the marks name where
  the remaining milliseconds are; if `collision swapped` is about 1 ms and `load_player` still jumps, the cost is in `gpu.ring.start`,
  the light or rain marks, or the plan's spawn view.
- The `chat` span (50 to 160 ms) is the HUD egui frame; it is high on the frames right after a script `say` command or a seed
  switch. Not located; the frame after `/tp` or a switch rebuilds the readout and layouts.
- Log spam: `connected ground: N chunks meshed` (about 2,500 lines in 8 minutes) now prints only with `TERRANE_FRINGE_LOG=1`.
- GPU memory at the end: allocator reserved 2.30 GB with 1.51 GB allocated (chunk_pool 1120, chunk_fringe 187, shadow 64,
  chunk_records 30). The 0.8 GB in between is reserved but unused. `TERRANE_AB_MEMORY=usage` (wgpu `MemoryUsage` hint, smaller blocks)
  already exists and is the first thing to A/B on the PC with `gpu_reserved_mb`; not made the default without a measurement.
- chunk_fringe is 1/6 of the pool by construction (16 bytes per 6-vertex quad, every page). Cutting it means indexing fringe words only
  for opaque ground quads, a shader change (not look-neutral without a picture check), so it is left alone.

## Run 4 (13 Dec, main f0dca847, logs long-play-pc-4.zip): why memory only rose
- Runs 3 and 4 are not comparable chunk for chunk: each F6 picks a random seed, so forest-heavy seeds (leaves 0.8 GB) give a higher peak. The
  seed-switch marks showed the old 55 to 95 ms is not in load_player or ring start (coordinator): collision swap is 1.7 to 36 ms,
  `plan` is the main cost, then "gpu reset" 4 to 38 ms.
- Pool pages 25, 35, 48, 65 over 500 s and GPU reserved 1.5, 1.8, 2.3, 2.8, 3.3 GB, never falling. Two causes found in `pool.rs`:
  1. `trim` ran only inside `insert`. After a flight ends or a seed switch no chunk arrives, so empty pages were never
     given back. Fixed: `maintain` (every frame) calls `trim`. Cloud: pool 417 MB fell to 230 MB at idle; before, it stayed.
  2. Compaction only touched pages under 50% used and moved 24 chunks per 0.5 s, far too slow and too narrow when every page sat at
     45 to 60% (PC: 65 pages, 45% used overall, found by the streaming thread). Now pages under 75% used, 96 chunks per 0.25 s, only
     while 20% or more of the pages is free space.
- GPU `reserved` (the allocator's memory blocks) is a high-water mark: it did not fall even when allocated memory fell to 0.66 GB, with
  or without `TERRANE_AB_MEMORY=usage` (reserved peak 3292 vs 3328 MB). So the memory the process keeps is set by the most pages alive at
  once during a flight. Compaction that keeps pace with a flight lowers that peak; trimming at idle only helps the pool figure and the
  next seed. If the PC shows reserved still climbing, the next lever is smaller pages (PAGE_VERTICES 2^21 to 2^19), which empties and
  compacts better but makes more draw calls: needs a perf bench first.
