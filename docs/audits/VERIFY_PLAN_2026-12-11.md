# Verification plan for the 11 Dec 2026 audit fixes

Every benchmark and test that shows whether each audit fix helped, broke nothing and made nothing worse. Nathan
asked for it on 11 Dec 2026, with the PC and the Mac both unavailable: the cloud half runs now, the PC half is one
batch for later (section 7). It folds in the PC job the audit had queued (stream scripts, leaf A/B, creative menu,
shore ring load A/B).

Pages it checks: `BASELINE_2026-12-11.md`, `AUDIT_CHUNKS_2026-12-11.md`, `AUDIT_RENDER_2026-12-11.md`,
`AUDIT_WORLDGEN_2026-12-11.md`, `AUDIT_UI_2026-12-11.md`. Results go in section 8 of this page.

## 1. How to run it

| Half | Command | Time |
| --- | --- | --- |
| Cloud, quick | `tools/verify_cloud.sh` (digest, tests, lint, bench) | about 15 min on 4 cores |
| Cloud, full | `tools/verify_cloud.sh --all` (adds callgrind, headless scripts, captures) | about 60 min |
| Cloud, toggle A/B | `tools/verify_cloud.sh --bench --callgrind --out target/verify/on TERRANE_RING_FROM_CACHE=1`, then the same with `=0` | about 45 min |
| Compare two runs | `tools/verify_cloud.sh --compare A/summary.txt B/summary.txt` (prints only keys that differ, with % change) | seconds |
| PC | Section 7, one session with the game closed | about 45 min |

Every run writes `summary.txt` (key=value) and the raw logs to `target/verify/<commit>/` (git ignores `target/`).
Run the baseline and the candidate on the same machine, same toolchain, back to back.

## 2. Machines and what each can prove

| Machine | Proves | Cannot prove |
| --- | --- | --- |
| Cloud Linux box (4 cores, valgrind, Xvfb + lavapipe) | World equality (digests), unit tests, warnings, CPU instruction counts (callgrind Ir), quad counts, scripted PASS/FAIL (holes, replays, menus), software-rendered pictures | GPU cost, frame times, real load times on 24 cores, GPU-only bugs (pitfall: headless captures miss them) |
| Nathan's PC (i7-13700, 24 threads, RTX 3060 Ti) | Frame time p50 and p99, GPU pass times, load times, GPU-only look bugs, the automatic GPU check | Nothing the cloud proves better (Ir is steadier) |
| CI (core-tests, app-windows, app-macos) | Builds on Windows and Mac, core tests, lint job | Looks, speed |

The Mac is not in this plan (Nathan, 11 Dec). Both builds stay covered by CI.

## 3. Noise and pass rules

| Measure | Noise seen | Repeat | Pass rule for "better" | Fail rule for "worse" |
| --- | --- | --- | --- | --- |
| Digest (3 seeds) | none | 1 | - | Any change, unless the PR says it changes the world and Nathan approved the look |
| callgrind Ir, `bench 7` | about 0.1% | 1 | At least 2% fewer Ir, or the claimed function's share down by half | More than 0.5% more Ir |
| `bench`/`parbench` seconds, cloud | 3 to 8% | 5, take the median | Not used to claim a win | Median more than 5% slower |
| PC load (`TERRANE_LOAD_LOG`), `near_done`, `all_done` | 4 to 7% (9 Dec) | 3 cold, 3 warm, median | Median at least 5% faster | Median more than 3% slower |
| PC frame log, settled (`TERRANE_FRAME_LOG_SETTLED=1`) | p50 about 2%, p99 large | 3 runs of 60 s, median | p50 at least 5% or 0.3 ms faster; p99 not worse | p50 more than 3% slower, or p99 more than 10% slower |
| Captures | lavapipe: max 1 channel step between runs | 1 | Looks as intended (a person looks at the pictures) | More than 2% of coarse pixels moved by more than 16 levels (the `gpu_check.ps1` rule) in a preset the PR did not mean to change |
| Scripted runs | lavapipe: `wait_settled` can time out from slowness | 1 | - | Any FAIL that is not a `wait_settled`/`wait_near` timeout, or `holes` or `replays` above 0 |

Lesson from 9 Dec, kept here because it decides thresholds: a change that cut Ir on the 4-core bench made the PC
4 to 7% slower (`AUDIT_LOAD_2026-12-09.md`, the memo). Ir earns a toggle; only the PC can turn it on by default.

## 4. Reference numbers (main at f3ed6e4, 11 Dec, cloud box)

| Measure | Value | Source |
| --- | --- | --- |
| Digests | 7 `713d3068711b6b1a`, 2026 `95f1ce610c770752`, 1 `f85db4b29f84eb34` | digest bin |
| `cargo test --release -p terrane_core` | 419 passed, 0 failed, 9 ignored (before #1011 added a test) | BASELINE |
| Compiler warnings | 17 before #1011, 2 after | BASELINE, #1011 |
| Clippy, terrane_core | 6 before #1011, 1 after (`terrain.rs:269`) | BASELINE, #1011 |
| Start files (CLAUDE, INDEX, PITFALLS, WORKFLOW) | 24,491 bytes after #1010 (PITFALLS 35,837 to 5,697) | `wc -c` |
| Top-level session logs | 348 before #1012, 140 now | `ls memory/sessions/*.md` |
| `TERRANE_*` names in code not in REFERENCE | 52 before #1012, 0 now | `comm` of code and REFERENCE names |
| callgrind Ir, `bench 7` | 372.4G (10 Dec: 334.9G) | AUDIT_CHUNKS |
| Inclusive shares | columns 53%, shape 40.1%, mesh_from 27%, river 9.6%, near_ocean 6.5%, clump 3.0%, memset 1.8% | AUDIT_CHUNKS |
| Quads, `bench 7` | fast 1,785,307, balanced 1,982,933, fancy 2,291,320 (leaves 53%) | AUDIT_RENDER |
| Headless `stream_checks` | 7 of 7 `expect holes 0` pass with the new counter; one far-teleport settle timeout (lavapipe) | #1013 |

## 5. Fix by fix

Status: Done = merged and checked; Open = PR open; Planned = fix not written yet, its test is defined here so the PR
can run it.

| Fix | Claim | Test that proves it helped | Test that proves nothing broke | Machine | Pass | Status |
| --- | --- | --- | --- | --- | --- | --- |
| #1010 PITFALLS core split | Threads start on fewer bytes; no lesson lost | Start files bytes before and after | `tools/check_drift.sh --strict` passes; every moved lesson's heading greps in `docs/pitfalls/`; `tools/lesson.sh` writes the area file, never PITFALLS | Cloud | Bytes down; drift strict 0 | Done: 54.6 KB of start reading to 24.5 KB, drift strict passes |
| #1011 warnings | Warnings 17 to 2, clippy 6 to 1, a dead test runs, a test asserts | `verify_cloud.sh --lint` counts | Test totals not lower (one more, the book test); digests unchanged; app builds on CI | Cloud, CI | warnings 2, clippy 1 | Done |
| #1012 docs and archive | Every toggle documented; old logs out of the start path | Unlisted `TERRANE_*` names = 0 | Drift strict passes; `tools/memory_index.sh sessions` still finds archived logs | Cloud | 0 unlisted | Done |
| #1013 hole counter, 9 points | Partial holes are counted, so `expect holes 0` means no hole | Unit test `a_drop_that_bares_one_corner_is_a_hole` | All stream scripts still report holes 0 on main (no false holes); on the PC the same | Cloud now, PC later | Unit test passes; holes 0 in every stream script on both machines | Cloud done (holes 0 in 16 runs); PC in section 7 |
| #1015 shore ring from cache (`TERRANE_RING_FROM_CACHE`, off) | Fewer height samples per column set, same world | callgrind Ir off vs on; `shape` calls from `columns` | Digests equal off and on (3 seeds); test `ring_samples_from_neighbours_match_fresh_samples`; `parbench` asserts equal faces on 1 and 4 threads; stream scripts with the toggle on | Cloud, then PC | Ir at least 2% lower and digests equal (cloud); PC cold `all_done` median not slower than 3%, ideally 5% faster, to turn it on by default | Merged off. Cloud: Ir -3.3%, digests equal, no script regressions (section 8). PC: section 7 step 5 |
| Pinned digest test (worldgen 3) | A silent world change fails CI | Change one constant in a scratch branch: the test must fail | Test runs in core-tests within 30 s | Cloud, CI | Fails on a change, passes on main | Planned, after #975 and #993 |
| `near_ocean` from the `wet` grid (worldgen 2) | Beach test stops costing 6.5% | callgrind: `near_ocean` share under 1%, total Ir at least 4% lower | Digests change (world change): captures `shore_band`, `waterline`, `sea_low`, `plants_meadow` before and after, shown to Nathan; beach still only within 6 blocks of ocean (`#938` test) | Cloud | Ir down 4%; Nathan approves the beach pictures | Planned, needs Nathan's yes, after #975 and #993 |
| Clippy `terrain.rs:269` | Clippy 1 to 0 | `verify_cloud.sh --lint` | Digests unchanged | Cloud | clippy 0 | Planned, after #975 and #993 |
| Mesh buffer reuse (chunks 4) | `memset` 1.8% to under 0.5% | callgrind memset share | Digests unchanged; `parbench` faces equal on every thread count | Cloud, then PC load | Ir down at least 1.5%; PC not slower | Deferred |
| Frozen menu backdrop (render 2, UI 1), behind `TERRANE_MENU_BACKDROP` | Creative menu fps cliff (9 to 17 fps) goes away | PC frame log with the creative menu open, toggle off vs on | Menu scripts pass (`creative_menu`, `menu_faces`, `move_after_menus`, `hearthbook_rapid_toggle`); captures `hud_creative`, `pause`, `options` unchanged except the frozen world | PC | p50 frame time with the menu open at least 2x better or at 60 fps; no menu script fails | Planned; first needs the PC frame log (section 7 step 4) to show the world pass is the cost |
| Icon texture key `u64` (UI 3) | No per-frame string allocations for icons | Count allocations per frame with the creative grid open (dhat or a counting allocator in a test) | `cargo test -p terrane_app`; captures of the creative grid and Hearthbook unchanged | Cloud | Allocations per frame down by the icon count; pictures pixel-identical | Planned, low value |
| Leaf inner layer depth (render 1) | Decide whether the third inner layer is worth its GPU cost | PC frame log `leaves_forest_edge`, `TERRANE_INNER_DEPTH=2` vs default, plus quads | Captures `leaves`, `leaves_close`, `forest_edge` for both depths, shown to Nathan | PC, cloud for quads | Keep 3 unless depth 2 saves at least 0.5 ms p50 or 5% GPU time; the look is Nathan's call | Cloud: 45k fewer quads, look nearly the same (section 8). GPU: section 7 step 3 |

## 6. The no-regression set

Run at the end of every fix PR and once at the close-out, on the same machine as the reference numbers.

1. Digests: three seeds equal to section 4 (or the PR says why not, with pictures).
2. Tests: `terrane_core`, `orvale_core`, `terrane_app` all pass; passed counts not lower than before.
3. Lint: warnings not above 2, clippy on `terrane_core` not above 1, drift `--strict` exit 0, `cargo fmt` clean,
   boundary guard passes with no new `KNOWN_BREAKS` entry.
4. Cost: callgrind `bench 7` Ir not above 372.4G + 0.5%; quads per leaf quality not above section 4 + 0.5%.
5. Scripted runs, headless: `stream_checks`, `stream_teleport`, `stream_fast_flight`, `stream_fly_up`,
   `stream_walk_far`, `creative_menu`, `seed_switch_spam`, `launch_smoke`. Pass: no FAIL other than a lavapipe
   settle timeout, `holes` and `replays` 0.
6. Pictures, headless: `spawn`, `plaza`, `far_view`, `shadow_close`, `ring_water`, `forest_edge`,
   `forest_edge_wide`, `leaves`, `leaves_close`, `shore_band`, `terraces`, `desert_far`, `pause`, `hud_creative`.
   Diff against the main run with the `gpu_check.ps1` rule (1/8 scale, channel diff over 16, 2% of pixels).
   A person looks at any preset that moved.
7. PC (when available): the automatic GPU check passes on the merge, and the settled frame log on the title and
   `spawn` is not slower than section 3 allows.

Steps 1 to 6: `tools/verify_cloud.sh --all`. Step 7: section 7.

## 7. PC batch (one session, later)

Meshing (#1035 and the run-reuse class pass, 11 Dec): callgrind says `mesh_from` is 22.6% cheaper (20.11G to 15.56G Ir) with identical
output. On the PC, time `parbench`/`bench` before and after on the same commit pair to see the wall-time share; no look check is needed.

Rules: Nathan's game closed; one job at a time through the PC thread; worktree `C:\dev\orvale-verify` on the
commit under test, never `C:\dev\Orvale`; no keystrokes (scripts run inside the app; main has #563, so scripts do
not write settings); every run sets `ORVALE_CONFIG_DIR` to a scratch folder so Nathan's settings are never touched;
check the build label first. Outputs: `target\pc-out\verify-2026-12-11\<step>\`.

```powershell
cd C:\dev\orvale-verify
git fetch origin; git checkout --detach origin/main
cargo build --release -p orvale_game -p orvale_launcher --locked
$out = 'target\pc-out\verify-2026-12-11'; New-Item -ItemType Directory -Force $out | Out-Null
$env:ORVALE_CONFIG_DIR = (Resolve-Path $out).Path + '\cfg'; New-Item -ItemType Directory -Force $env:ORVALE_CONFIG_DIR | Out-Null
Set-Content "$env:ORVALE_CONFIG_DIR\settings.txt" 'cheats = true'
$app = (Resolve-Path '.\target\release\terrane_app.exe').Path
function Clear-Run { Get-ChildItem env:TERRANE_* | ForEach-Object { Remove-Item "env:$($_.Name)" } }
function Set-Extra($extra) { foreach ($k in $extra.Keys) { Set-Item "env:$k" $extra[$k] } }
# A scripted run (TERRANE_INPUT); cannot be combined with TERRANE_CAPTURE.
function Run-Script($name, $tag, $extra) {
  Clear-Run; $d = "$out\$tag"; New-Item -ItemType Directory -Force $d | Out-Null
  $env:TERRANE_INPUT = "docs\workflow\input-scripts\$name.input"; $env:TERRANE_INPUT_OUT = $d
  $env:TERRANE_STREAM_LOG = '1'; $env:TERRANE_LOAD_LOG = '1'; $env:TERRANE_MAP_LOG = '1'; $env:TERRANE_CHUNK_LOG = "$d\chunks.log"
  $env:TERRANE_FRAME_LOG = "$d\frames.txt"; $env:TERRANE_FRAME_LOG_SETTLED = '1'; $env:TERRANE_GPU_TIME = '1'
  Set-Extra $extra; & $app 7 2> "$d\stderr.txt" > "$d\stdout.txt"; Clear-Run
}
# A timing run on one capture pose: loads straight into the world, holds the pose, writes no picture.
# Runs from the worktree root so every run shares one cache\gen folder (warm runs read it; cold runs set TERRANE_NO_GEN_CACHE).
function Run-Pose($preset, $tag, $hold, $extra) {
  Clear-Run; $d = "$out\$tag"; New-Item -ItemType Directory -Force $d | Out-Null
  $env:TERRANE_CAPTURE = "preset:$preset"; $env:TERRANE_CAPTURE_HOLD = "$hold"; $env:TERRANE_CAPTURE_NOIMAGE = '1'
  $env:TERRANE_LOAD_LOG = '1'; $env:TERRANE_FRAME_LOG = "$d\frames.txt"; $env:TERRANE_FRAME_LOG_SETTLED = '1'
  Set-Extra $extra; & $app 7 2> "$d\stderr.txt" > "$d\stdout.txt"; Clear-Run
}
```

`Run-Pose` leaves the GPU timer off, because the timer itself raised p99 on 10 Dec (`docs/kb/rendering/capture-and-profiling.md`).
For the GPU phase split, add one extra run with `@{TERRANE_GPU_TIME='1'}` and read only its phases, not its p99.

| Step | What | Runs | Records | Pass |
| --- | --- | --- | --- | --- |
| 1 | Build label matches the commit (`#859`) | 1 | label line | Same short hash as `git rev-parse --short HEAD` |
| 2 | Stream scripts: `Run-Script stream_checks s_checks @{}`, then `stream_teleport`, `stream_fast_flight`, `stream_fly_up`, `stream_walk_far` | 1 each | report.txt, stream log lines, map feed lag, frame log | Every `expect` PASS (holes and replays 0 with the 9-point counter); settle times recorded for the gate |
| 3 | Leaf inner layer A/B: `Run-Pose forest_edge leaf_d3_1 60 @{}` and `Run-Pose forest_edge leaf_d2_1 60 @{TERRANE_INNER_DEPTH='2'}` | 3 each, alternating | settled p50, p99, GPU leaf pass time | Section 5, leaf row |
| 4 | Creative menu: `Run-Script creative_menu menu @{}` | 3 | frame log with the menu open, GPU phases | Records the cliff: is it the world pass, the blur or the menu? Decides the backdrop fix |
| 5 | Shore ring load A/B: `Run-Pose spawn ring_off_cold_1 5 @{TERRANE_RING_FROM_CACHE='0'; TERRANE_NO_GEN_CACHE='1'}`, the same with `='1'`, then both without `TERRANE_NO_GEN_CACHE` (warm) | 3 cold and 3 warm per side, alternating | `near_done`, `all_done` ms | Section 5, #1015 row. Warm runs should match (the cache skips generation) |
| 6 | Load wait split: `Run-Pose spawn near_vs_all_1 5 @{TERRANE_LOAD_LOG='1'}`, 3 cold and 3 warm | Per run | `near_done` and `all_done` ms, and their gap | The player waits for `near_done` only (splash releases at 90% of `NEAR_TARGET`); `all_done` is background. Records the number `LIMITS_LOAD_2026-12-11.md` lacks. Report both medians |
| 6 | Automatic GPU check on the same commit: `scripts\gpu_check.ps1 -Force` | 1 | its report | Result PASS |
| 7 | Baseline frame log: `Run-Pose spawn base_1 60 @{}` | 3 | p50, p99 | Kept as the reference for later PRs |
| 8 | Indexed leaf quads (PR stage 1): `Run-Pose leaves_close lq_off_1 30 @{TERRANE_AB_NO_INDIRECT='1'}` then `lq_on_1` with `TERRANE_LEAF_INDEXED='1'` (both on the CPU path), and `TERRANE_MEM_LOG` on each | 3 | p50, p99, `pool_gpu_mb`, picture diff | Pool about 25% smaller (cloud: 606 to 454 MB); frame time within noise; pictures equal except far card thinning |
| 9 | Lazy leaf cards (`AUDIT_LEAVES_2026-12-11.md`): `Run-Pose forest_edge lz_off_1 30 @{}` then `lz_on_1` with `TERRANE_LAZY_CARDS='1'`, `TERRANE_MEM_LOG` on each, and `Run-Script stream_fast_flight lz_flight @{TERRANE_LAZY_CARDS='1'}` | 3 | p50, p99, `pool_gpu_mb`, load times, picture diff, remesh lag in the stream log | Pool about 40% smaller (cloud: 464 to 230 MB of quads); p50 and p99 not worse; no card pop-in on screen in the flight (look at the captures); `all_done` not slower than 3% |

After the run: append the numbers to section 8 and to the audit pages they answer (CHUNKS for steps 2 and 5,
RENDER for 3 and 4, UI for 4), then decide: ring toggle default (D4), leaf depth (Nathan picks the look), whether
the backdrop fix is worth writing.

## 8. Results

### Cloud, 11 Dec 2026

Commit 5500bc8 (main after #1015), 4 cores, rustc 1.97.0, lavapipe under Xvfb.

**No-regression set on main (section 6, steps 1 to 4):**

| Check | Result | Pass? |
| --- | --- | --- |
| Digests | 7 `713d3068711b6b1a`, 2026 `95f1ce610c770752`, 1 `f85db4b29f84eb34`, equal to section 4 | Yes |
| Tests | terrane_core 420 passed (9 ignored), orvale_core 804 (1), terrane_app 317 (12); 0 failed | Yes (core up from 419: the #1015 test) |
| Warnings, clippy | 2 (`armour_model.rs` dwarf import, `collections.rs` ladder), clippy 1 (`terrain.rs:269`) | Yes |
| Drift strict, fmt | exit 0 (the one known painter, `book.rs` tooltip), fmt clean | Yes |
| Quads | fast 1,785,307, balanced 1,982,933, fancy 2,291,320, equal to section 4 | Yes |

**#1015, `TERRANE_RING_FROM_CACHE` off vs on:**

| Measure | Off | On | Reading |
| --- | --- | --- | --- |
| Digests, 3 seeds | as above | identical | Same world |
| callgrind Ir, `bench 7` | 372.4G | 360.1G (-3.3%) | Win; cache cap 2048 gave 359.3G, so 512 stays |
| `parbench 7` on 4 threads, total s, 6 runs, median | 1.68 | 1.66 | Noise (spread 1.52 to 1.83 on both sides) |
| `parbench 7` on 4 threads, cold s, 6 runs, median | 1.65 | 1.49 | Maybe 10% faster; spread 1.44 to 2.02, so not a claim |
| `parbench` faces equal on 1 and 4 threads | yes | yes | Same meshes |
| `stream_checks`, 4 runs a side: first load settle, median | 33.3 s | 32.9 s | Noise |
| `stream_checks`: holes, replays | 0, 0 in every check | 0, 0 | Pass |
| `stream_checks`: failures | far teleport settle timeout 4 of 4, home teleport 1 of 4 | far 4 of 4, home 2 of 4 | Lavapipe slowness on both sides: the home teleport takes 32 to 40 s against a 40 s limit |
| Other 7 scripts, 1 run a side | no failures except `seed_switch_spam` | same | `seed_switch_spam` checks 500 chunks after a fixed 8 s; lavapipe reaches 180 to 326. Soft on this box |

Verdict: the toggle changes nothing it should not and saves 3.3% of instructions. Wall time on 4 cores cannot see it.
It stays off until the PC load A/B (section 7, step 5) passes.

**Leaf inner layer, `TERRANE_INNER_DEPTH=2` vs default 3:**

| Measure | Depth 3 | Depth 2 | Reading |
| --- | --- | --- | --- |
| Fancy quads, `bench 7` | 2,291,320 | 2,245,922 | 45,398 fewer (2.0% of all quads, about 22% of the inner layer) |
| Pictures (14 presets) | - | under 1% of pixels move in the 4 leaf presets; at most 0.12% of coarse pixels | Far under the 2% line; the inner layer is barely visible in these views |

Comparison sheets: `/mnt/project-files/full-audit/leaf_depth_leaves.png` and `leaf_depth_forest_edge.png` (not in the
repo). The GPU saving is the PC's question (section 7, step 3); the look is Nathan's call.

**#1013 hole counter:** holes 0 in every headless stream run (16 runs over 5 scripts, toggle on and off), so the
stricter counter finds no false holes on this box. The PC run (section 7, step 2) is still needed for GPU timing.

### PC

(not run yet: the PC is unavailable, Nathan, 11 Dec)
