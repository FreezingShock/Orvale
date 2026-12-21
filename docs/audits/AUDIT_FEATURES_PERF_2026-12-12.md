# Perf audit after the 11-12 Dec features (12 Dec 2026)

Status: cloud half done; PC half is a job list (section 5). Compared `060aacd` (11 Dec 22:00 UTC, before the 12 Dec
features) with `2d8fbee` (main, 12 Dec 05:26). Linux cloud box, 4 cores, rustc 1.97.0. Nothing here ran on a GPU.

## 1. Result

No frame-time, load or RAM loss found in what the cloud box can measure. One cost grew a lot and is fixed in this PR:
the sound clip warm-up (4.6x the CPU, on a thread that started while the world was loading). Everything else is flat
or faster.

| Measure | 060aacd | main 2d8fbee | Change | How |
| --- | --- | --- | --- | --- |
| Generate + mesh, seed 7, bench view (Ir) | 109.50G | 106.23G | -3.0% | callgrind, `bench 7`, `TERRANE_BENCH_QUICK=1` |
| `mesh_padded_core` (Ir) | 16.34G | 12.06G | -26% | same (#1035, #1036) |
| `fbm` (Ir) | 27.81G | 28.50G | +2.5% | same; `base_parts` calls 40.66M to 41.92M (+3.1%) |
| Quads, seed 7 view | 921,276 solid | 921,992 solid | +0.08% | `bench`; other classes equal |
| Headless launch, near_done / all_done (ms, lavapipe, 2 runs each) | 4106, 2571 / 19531, 16836 | 4005, 2916 / 18714, 17535 | noise | `launch_smoke`, `TERRANE_LOAD_LOG=1` |
| Creatures per frame (mobbench) | n/a | 12 sheep 1.9 us, 48 sheep 10.1 us, night fight 3.7 us | negligible | `mobbench` |
| Sound warm-up (one thread) | 291 clips, 0.20 s, 33.6 MiB (f32) | 808 clips, 0.91 s, 28 MiB (i16) | CPU x4.6, RAM -17% | `soundbench` (new) |

The generate cost (+3% fbm, base_parts) is the spawn move (#993): the world differs, so the bench view covers different
terrain (digest changed on all seeds: `f85db4b29f84eb34` to `6bb74e1f214b3a8c`). `terrain.rs` changed by 17 lines with no
added work per column. I did not bisect further: it is content, not a code path that got slower.

## 2. Sound warm-up

`Audio::open(prewarm)` started a thread rendering every clip at launch. Before the 12 Dec sound work that was 97 sounds
and 3 variants. Now it is 205 sounds and 4 variants (808 clips, 14.7M samples): 0.91 s of one core, competing with the
chunk workers during the first load. The dearest are creature voices (38 ms for a zombie groan).

Fix (look-neutral, no clip changes): `Audio::warm_up(ready)` starts the same warm-up once the world's nearby chunks
are in (`startup::reached(["near_done"])`), or 25 s after the audio opened. A sound asked for earlier is rendered on its
first play, exactly as before. Not measured end to end: the headless box has no audio device, so no warm-up runs there.
The change compiles with the `playback` feature (`cargo check --release -p orvale_game`).

Limit: callgrind of `soundbench` is 9.95G Ir for 14.7M samples, about 680 Ir per sample. 49% is the synth loop, 24% `expf`,
20% `sinf`. Replacing `exp` and `sin` with recurrences would remove about 44% but would not reproduce the old clips
bit for bit (the old f32 `sin` of a large phase is itself 0.5% off), so it changes the sound: not done, needs Nate. The
exact-output ceiling is about 1.8x, nowhere near 10x. Moving the work off the load window is the better lever.

## 3. Checked, no finding

- Ambience scan (#1051): about 750 block reads twice a second on the world thread, one `terrain.column` on the main thread.
- Creatures (#1065, #1070): `draw_creatures` returns at once when none exist; per-frame update measured in us.
- Pet (#1054/#1062): model built once per companion, drawn from the cache.
- Particles (#1048): the author's `particles_bench` covers a full pool of 600; unchanged here.
- Chunk RAM and quad counts: equal within 0.1%.

## 4. Not measured

Frame time on a GPU, godray/sky cost with the new HUD, menu frame time with the new Hearthbook pages (Map, Quests,
Calendar), tooltip building (`hud_tip.rs` +350 lines), the light grid after #1053, and real RAM after a long session.

## 5. PC jobs to queue (one at a time)

1. A/B `060aacd` vs main: `scripts/gpu_check.ps1` frame log, settled p50/p99 on `spawn`, `leaves_30`, `creative_menu`.
2. Same two commits, title load x3, seed 7, `TERRANE_LOAD_LOG=1`: near_done and all_done.
3. Hearthbook open on each new page (Map, Quests, Calendar, Rewards): frame p99 with the page up.
4. Night fight in a village with 12 sheep, 6 zombies, 4 skeletons: p99 and `crowd_drawn`.
5. Private bytes after 10 minutes with sound on: warm-up on (this PR) vs the old start.

## 6. Reproduce

```sh
cargo build --release -p terrane_core -p orvale_core --bins
TERRANE_BENCH_QUICK=1 valgrind --tool=callgrind target/release/bench 7     # about 25 minutes
target/release/soundbench
target/release/mobbench
```
