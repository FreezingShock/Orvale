# Session: frame-time log (TERRANE_FRAME_LOG)

**What changed**
- New `crates/terrane_app/src/frame_stats.rs`: off unless `TERRANE_FRAME_LOG=<path>` is set. Every 3 s it appends one line with frames, fps, p50/p95/p99/max frame time (ms), chunk count and triangle count.
- `main.rs`: three small hooks (module line, struct field and init, one `tick` call in `frame()`). Works in capture mode too, since capture runs through the same `frame()`.

**Verified**
- `cargo test -p terrane_app frame_stats` passes (nearest-rank percentile test). `cargo test -p terrane_core` passes (25 tests).
- `cargo build --release -p terrane_app` passes on the Mac (Apple Silicon, macOS 27.2).
- Ran the game on seed 7 for about 25 s with the log on. Output looked like this (first lines):
  `t=15.2s frames=136 fps=45.3 p50=17.14ms p95=35.87ms p99=41.33ms max=41.88ms chunks=291`
  `t=21.2s frames=164 fps=54.4 p50=16.70ms p95=22.50ms p99=65.33ms max=181.28ms chunks=626`
  During that run chunk count rose from 291 to 704. Spikes up to 181 ms showed while chunks were still loading.

**Not verified**
- Windows build (CI checks it). Not run on the PC.
- Frame times on the PC's GPU. These are Mac numbers only.

**Notes for the next profile**
- The timing is the gap between `RedrawRequested` calls, so it includes the vsync wait. At 60 Hz, p50 near 16.7 ms is the cap, not a cost.
- Max spikes line up with chunk-load bursts, so the next profile should split CPU time in the world thread from render-thread time during loads.
