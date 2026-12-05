# Frame-phase spans for the plant stall

## Made

- **`frame_stats.rs`:** `SPAN_NAMES` (13 main-thread spans), a `Lap` timer (`end(span)` adds the time since the last mark,
  `reset()` moves the mark without adding), and `Parts.spans`. Each frame-stats line ends with `span_<name>_max=` for
  every span: the largest time in the window.
- **`app/frame.rs`:** marks after the menu, world sync, toast, chat, sky step, aim and mining, character, and the uniforms
  (before and after the capture check). `recv` and `pump` are reset out, since they keep their own fields. Draw spans are
  added in, and the readback has its own span.
- **`render/draw.rs`:** the draw's own spans: shadow pass recording, world draw (cull, opaque, leaves, plants, sky), water
  and first-person hand, and UI (under layer, glass, pause menu). The lap resets after the display wait. Stored in
  `Gpu.spans` (`render/mod.rs`, `render/setup.rs`).
- Not in this PR: the mesh worker count line. The perf thread's PR #280 adds it.

## Verified (and how)

- `cargo build --release -p orvale_game --locked`: compiles, no warnings. `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_app`: 126 passed. The new `Lap` test checks that a span gets its own time and that a reset
  does not count.
- Headless plant capture (`preset:plants_forest`, `TERRANE_FRAME_LOG_SETTLED=1`, Xvfb with lavapipe). The settled line
  shows `cpu_max=232.45ms` with `submit_max=229.41ms`, and the spans sum to about 5 ms. So on lavapipe the stall is in
  submit, and the spans are small everywhere else, which agrees with the last headless run.

## Not verified

- The Mac stall (cpu_max 778 to 1572 ms with submit near 0). The spans are not yet run on the Mac, so the place is unknown.
- The spans do not cover the time between the end of the UI span and the end of submit (timer, present). Those are
  already in `submit_max` and `present_max`.

## Next

- Mac thread: run the plant presets with `TERRANE_FRAME_LOG_SETTLED=1` and `TERRANE_GPU_TIME=1`, then read the `span_*_max`
  fields on the stall lines. The largest span is the main-thread cost to fix.
