# Capture mode, frame logs and profiling

## Purpose

Check the look and the speed without a person at the keyboard. Capture mode draws chosen camera poses headlessly and saves
PNGs; the frame log and GPU timing show where frame time goes; the startup timeline shows where launch time goes; and a
set of bench binaries measure the engine and the game without a window. Capture never sends input to the desktop.

## Key files and entry points

App (`crates/terrane_app/src/`):
- `capture.rs`: the module doc is the reference. `Capture::from_env` reads `TERRANE_CAPTURE`. A pose is `Pose` (name,
  position, yaw, pitch). `presets(list, ground)` turns preset names into poses (a name may add `+` parts for menus, for
  example `far_view+pause+glass`). `Capture::save`, `hold_done`, `skip`, `current`, `night`, `sun`. `size_from_env`.
  `Shot` (`new`, `record`, `read`) copies the frame to the CPU for the PNG.
- `app/frame.rs` `capture_pose`: moves the camera to the next pose each frame and asks for a read-back on capture frames.
- `frame_stats.rs`: the frame log, written to the file in `TERRANE_FRAME_LOG`. One line every few seconds with frame
  count, fps and frame-time percentiles in milliseconds. `TERRANE_FRAME_LOG_SETTLED` writes nothing until a window with
  no streaming has passed. `Stats` for the world counts.
- `gpu_time.rs`: per-pass GPU timing when `TERRANE_GPU_TIME` is set, using timestamp queries (needs
  `TIMESTAMP_QUERY`). Also a check for slow frame phases.
- `startup.rs`: the launch timeline. Steps call `mark`; one `startup` line goes to the frame log when the first frame is
  up.
- `hud/readout.rs` and `hud/fps.rs`: the on-screen numbers (coordinates, FPS, the F3 panel). See `app/hud-pack-readout.md`.
- `menu/gallery.rs` is in the game crate (`crates/orvale_game/src/menu/gallery.rs`): every control state on one page.

Engine benches (`crates/terrane_core/src/bin/`): `bench`, `parbench`, `cachebench`, `regionbench`, `cullcount`,
`lodsheet`, `worldmap`, `treesheet`, `foliagesheet`. Prop bench: `crates/terrane_props/src/bin/propbench.rs`.
Game benches (`crates/orvale_core/src/bin/`): `digest`, `placebench`, `spritebench`, `spritesheet`, `villagesheet`.

## Environment variables (capture and profiling)

| Variable | What it does |
| --- | --- |
| `TERRANE_CAPTURE` | Turns capture on. A comma list of `preset:<names>`, or a script file path (`out`, `shot`, `path` lines) |
| `TERRANE_CAPTURE_SIZE` | Picture size, `WxH`, default 1280x720 |
| `TERRANE_CAPTURE_HOLD` | Seconds to keep drawing each pose after the world answers, without a resync (so the settled log can fire) |
| `TERRANE_CAPTURE_NOIMAGE` | Time the poses but write no picture |
| `TERRANE_CAPTURE_VSYNC` | Vsync during capture (inferred from the name; read `capture.rs` before relying on it) |
| `TERRANE_FRAME_LOG` | File path for the frame log |
| `TERRANE_FRAME_LOG_SETTLED` | Start logging only after a streaming-quiet window |
| `TERRANE_GPU_TIME` | GPU pass timing (any value) |
| `TERRANE_MESH_THREADS` | Mesh thread count, a number of at least 1 |
| `TERRANE_NO_GEN_CACHE` | Turn the generated-chunk cache off |
| `TERRANE_MEMORY_MB` | Chunk budget in MiB (set by the launcher from its Memory setting) |
| `TERRANE_CULL` | `off`, `cpu`, or the default GPU frustum |
| `TERRANE_CROSSFADE` | `off` disables the LOD crossfade (diagnostic) |
| `TERRANE_SORT_OPAQUE` | `1` or `on` for nearest-first opaque draws (off by default) |
| `TERRANE_MENU_THEME` | `glass` for the liquid-glass menus (default stone) |
| `TERRANE_NOPAUSE` | Skip the `pause` at the end of `scripts/run.bat` (for automated runs) |
| `TERRANE_TITLE_YAW`, `TERRANE_INTRO_AT`, `TERRANE_MORPH_AT`, `TERRANE_MORPH_FROM` | Title and menu timing (names only here; read the source for the units) |
| `TERRANE_GODRAYS` | `off` turns the god rays off, `low` or `high` (default) sets the samples a pixel, for comparing captures (`godrays.rs`) |
| `TERRANE_ICON_SHEET` | A file path; writes every item's icon into one sheet there (`hud/model.rs`) |

The full list is in `docs/REFERENCE.md`, with every preset and script line. Keep this table and that file in step.

## Preset names (from `presets` in `capture.rs`)

Some names below are game views (village, dwarf, button, HUD). The code that lists them is `terrane_app`, which is on `KNOWN_BREAKS`. Grouped by what they check: spawn and village views (`spawn`, `plaza`, `stand_plaza`, `village_aerial`, `village_fields`,
`village_orchard`, `village_windows`); far and ring views (`far_view`, `ring_band`, `ring_water`, `island_close`,
`terraces`, `shelf_high`); plants (`plants_meadow`, `plants_pine`, `plants_desert`, `plants_highland`, `plants_snow`,
`plants_steppe`, `plants_winter`, `plants_night`); sea and water (`waterline`, `underwater`, `underwater_godrays`,
`underwater_up`, `sea_low`, `sea_high_noon`, `sea_high_back`, `shore_band`); sky (`sky_rays`, `sky_night`, `sky_aurora`,
`night_sky_up`, `night_village`); character and hand (`dwarf_third_person`, `dwarf_flight`, `dwarf_fly_chase`,
`dwarf_hold`, `hand_hold_<item>` (for example `hand_hold_iron_axe`), `hand_swing`, `spectator_inside`); HUD and menus (`fps_debug`, `fps_aim`,
`hud_chat_box`, `hud_drops_close`, `hud_tip_tool`, `button_plaza`, `button_close`, `button_line`); and the timed sets
`dwarf_walk` and `dwarf_run` (eight frames each), `near_far` (four frames), and `spawn_relief`.

## Invariants and gotchas

- Captures hide the window and send no keys or clicks. Never send input to Nathan's PC (CLAUDE.md, WORKFLOW section 3).
- Headless captures use the software renderer (Mesa lavapipe under Xvfb on Linux). They miss GPU-only bugs. Always state
  this when you report a look, and get a real GPU check after merge.
- Use the same commit for the baseline and the candidate. An old binary once made a ribbon look new (WORKFLOW section 3).
- A timing run needs `TERRANE_CAPTURE_HOLD` plus `TERRANE_FRAME_LOG_SETTLED`, so numbers start after loading.
- `xvfb-run` can drop stderr when called directly. Wrap it: `xvfb-run -a sh -c "app 7 2>file"` (`docs/pitfalls/engine-world-lod-player.md`).
- Captures run the fixed wave clock (decision 2026-12-03), so water and wave frames are repeatable.
- Title-screen captures use `TERRANE_TITLE_YAW` to fix the panorama's turn (read the source to confirm).

## Performance mechanisms and toggles

- Read-back of a frame only on capture frames (`Shot`), not every frame.
- The frame log's settled mode keeps streaming bursts out of the numbers.
- `TERRANE_GPU_TIME=1` arms the pass timer all run; `=f3` only while F3 shows Compact or Full. A PC run (10 Dec, 3060 Ti) saw p50 unchanged but p99 of 24 to 34 ms against 5.5 ms with `=1`, before the stderr print moved to its own thread: re-measure p99 before trusting FPS numbers taken with the timer on.
- Benches run the same view as the app (radius and levels), so numbers match what the game does.

## How to test (the capture loop)

Per WORKFLOW section 3, with the built game:

```sh
cargo build --release -p orvale_game -p orvale_launcher --locked
TERRANE_CAPTURE=preset:spawn,far_view,shadow_close,ring_water ./target/release/terrane_app 7
```

Windows PowerShell: `$env:TERRANE_CAPTURE = 'preset:spawn,ring_water,far_view,shadow_close'` then run
`.\target\release\terrane_app.exe 7`. Pictures go to `captures/`. Look at them yourself and say what you saw. Post up to
six in the hand-back.

Benches: `cargo run --release -p terrane_core --bin bench -- 7`, `--bin parbench -- 7`, `cargo run --release -p orvale_core
--bin digest`.

## Related decisions

- `memory/decisions/2026/2026-12-03-capture-fixed-wave-clock.md`
- `memory/decisions/2026/2026-12-04-pc-checkout-on-main.md` (captures run on the PC checkout)
- `memory/decisions/2026/2026-12-03-memory-setting-bounds-chunks.md`
- `docs/REFERENCE.md` (every preset, variable and script line)
- `docs/engine/PERFORMANCE.md` (how to measure, and the "How to measure" section)
