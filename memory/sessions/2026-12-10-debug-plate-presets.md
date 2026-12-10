# 10 Dec 2026: FPS plate and F3 panel merged into one plate with presets

## Made
- `hud/frame_graph.rs` (new): fixed ring of 240 frame times, graph bars, scale steps, 1% low and worst frame. 9 tests.
- `hud/fps.rs`: `Preset` (Fps, Compact, Full), `FpsMeter` keeps the history, smoothed CPU and display-wait ms, and the stats. `paint_header` draws the plate's top row and the preset's name.
- `hud/readout.rs`: `Layout` (sections, one or two columns, built at 4 Hz), eased size, one plate that grows from the FPS row, the graph as one mesh. New rows: 1% low, worst, CPU, GPU, display wait, daylight, chunks drawn and loaded, threads, GPU adapter, backend. Ping removed.
- Wiring: F3 cycles (`app/input.rs`), CPU time recorded after the draw (`app/frame.rs`), sample and layout (`app/chat_keys.rs`), `GpuTimer::last_ms`, `startup::adapter`/`backend`, capture presets `fps_compact`, `fps_full`, script check `expect debug`, input script `debug_plate_presets.input`.

## Verified (and how)
- `cargo test --release -p terrane_app`: 292 passed. `cargo test --release -p terrane_core --test boundaries`: passed. Release build of `orvale_game` on Linux.
- Headless captures (lavapipe, 1280x720): all four presets; shots in /mnt/project-files/f3-overhaul/. Layout, grouping, columns, header rule and preset tag look right.
- `debug_plate_presets.input` run headless: 7 of 7 checks pass (F3 steps fps, compact, full, fps; F3 does nothing with a menu open).
- The graph colours and scale were looked at with synthetic frame times in a temporary patch (not committed). Real headless frames are 500 to 900 ms, so the graph in the committed captures is saturated red.

## Follow-up (same day)
- PC GPU check (3060 Ti, 997d6e92, from the coordinator): first run no cost, verified rerun p99 24 to 34 ms with `TERRANE_GPU_TIME=1`. The timer is back off by default; `TERRANE_GPU_TIME=f3` arms it with Compact or Full; stderr output moved to its own thread (`gpu_time::log_line`). The cause is not confirmed: it needs a PC rerun with `=1` and with `=f3`.

## Not verified
- On a real GPU: fps in the hundreds, the graph's feel, the opening motion speed, GPU ms with `TERRANE_GPU_TIME=1`. GPU check pending.
- Windows and Mac builds (CI checks them). The cost of the plate per frame was not benched: the rows are cached, but the text layouts and the graph mesh are rebuilt each frame by egui (roughly 40 text layouts, counted from the rows, and one mesh of up to 480 vertices in Full).
- Mac: `adapter.get_info().name` on Metal.

## Next
- PC check: F3 through all three presets at a real frame rate, graph readable at 144 fps and 60 fps.
- Options > Interface could hold a "debug plate start preset" setting (the options thread owns that file).
