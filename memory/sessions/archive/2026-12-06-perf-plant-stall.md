# Session: plant stall (perf thread), 6 Dec 2026

Thread: `claude/perf-plant-stall`, worktree `C:\dev\orvale-perf`, base `origin/main` at 140760c.

## Made

- No code change. The stall was not reproduced on the PC, so there was no span to fix.
- Added this log. The timing recipes below are the result.

## Verified (and how)

Machine: Nathan's PC, i7-13700, RTX 3060 Ti, Windows, Vulkan backend (`startup backend=Vulkan`). Build:
`cargo build --release -p orvale_game -p orvale_launcher --locked` (green). Seed 7 throughout. All runs headless
(`TERRANE_CAPTURE`, no keys sent). Logs written outside the repo.

| Run | Env | Result |
| --- | --- | --- |
| `preset:plants_forest` | `TERRANE_GPU_TIME=1 TERRANE_CAPTURE_HOLD=20 TERRANE_FRAME_LOG=...` | 22 s run. Frame p50 5 to 12 ms, max 21 ms. Largest span: `span_ui_max` 8.95 ms (one window), `span_chat_max` 2.9 ms, `span_water_max` 1.8 ms. `chunks=1953 tris=1.54M`. No spike. |
| `preset:village_fields` | same | Frame max 14 ms, `recv_max` 4.5 ms, `pump_max` 2.5 ms, `cpu_max` 6.9 ms. `chunks=1973 tris=2.77M`. No spike. |
| Scripted fly-through (`path walk 60`, streams chunks) | `TERRANE_CAPTURE_NOIMAGE=1 TERRANE_GPU_TIME=1` | 22 s. Frame max 20.2 ms, `cpu_max` 9.9 ms, `recv_max` 4.7 ms, `pump_max` 2.4 ms, `msgs` up to 1619 per window. No stall of 0.8 s or more. |
| `cargo test --release -p terrane_core` | | 179 passed, boundary guard passed. |

Startup (`preset:plants_forest`, `startup` line, ms from process start):
- `window` 63, `adapter` 577 (+514, driver adapter request: the largest step), `device` 613 (+36),
  `shader` 791 (+178, shader compile; `shader.wgsl` is off-limits to this thread), `actors` 815, `ui` 824, `first_frame` 856.
- The adapter step is driver work and cannot be cut from this thread's files. The shader step is in a file this thread may not touch.

## Not verified

- **The Mac stall (0.8 to 1.6 s near crops) is not reproduced here.** Both presets and the streaming fly-through stay
  under 21 ms on Vulkan/RTX. The stall is probably Metal-specific, or needs a walk through a crop field that the
  static poses and this path did not hit. Not confirmed either way.
- Overdraw A/B: not done. No candidate was identified, and `render/mod.rs` must not change without asking the coordinator.
- Bench before/after: no code changed, so no before/after pair exists. The baseline numbers are the frame logs above.
- Mac GPU run: not done (no Mac access from this thread).
- Nothing was seen on screen: all runs were headless captures.

## How to reproduce on the Mac (the next step)

Walk script, saved as `walk.txt` outside the repo (`path` line: steps, start pose, end pose):

```
out captures/walk
path walk 60 36 62 34 -2.37 -0.7 150 62 130 -2.37 -0.7
```

Run with the frame log and timing on, then read the `span_*_max` columns and `recv_max`/`submit_max`/`acquire_max`
for the window that spikes:

```sh
TERRANE_CAPTURE=walk.txt TERRANE_CAPTURE_NOIMAGE=1 TERRANE_GPU_TIME=1 TERRANE_FRAME_LOG=frames.log ./target/release/terrane_app 7
```

A spike in `recv_max` means the mesh or prop messages (`pool.insert`, `queue_chunk`); in `pump_max` it means prop
buffer creation (`props.pump`, capped at 1.5 ms per frame, so a larger value is a bug); in `submit_max` or
`acquire_max` it is the driver or GPU queue.

## Next

- Run the walk script above on the Mac, and the crop-field presets, and read which column spikes.
- If the spike is in `submit_max` or `acquire_max` on Metal, look at the number of uploads per frame and at `queue.write_buffer`
  sizes in `pool.rs`. If it is in `pump_max`, check `props.pump` and `origin_buffer`. Changing `render/mod.rs` needs the coordinator's OK first.
- The adapter request (514 ms of startup) is the biggest startup step. It is driver-side; test whether it is the same on the Mac.
