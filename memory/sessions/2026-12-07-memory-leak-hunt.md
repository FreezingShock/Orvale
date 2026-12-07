# Session: memory leak hunt (7 Dec 2026)

## Made
- `worker.rs`: `Msg::Pending` is sent only when its value changes. It used to go out on every 100 ms wake-up,
  so a still camera never looked quiet to the render side.
- `app/frame.rs`: stats, aim-target and pending messages no longer count toward the frame-log settle gate.
  Streaming work still counts.
- `frame_stats.rs`: the settle test moved into `window_is_quiet`, with a headless test that it fires on a still
  window and holds on each of the three triggers.
- `terrane_core/src/bin/memwalk.rs`: walks a camera along +x, loads and meshes the view each step, samples RSS
  and the world's byte count, and exits 1 if the world ends above its budget plus 10%.
- `terrane_core/src/bin/fluidfuzz.rs`: 300 random water grids; checks every one settles.

## Verified (and how)
- `cargo test --release -p terrane_core`: 211 passed, 2 ignored (boundary guard included).
- `cargo test --release -p terrane_app --no-default-features`: all pass, including the new settle-gate test.
- `cargo fmt --all -- --check` clean after formatting.
- `fluidfuzz 300 200000`: 0 of 300 grids failed to settle. An earlier 300/300 failure was a bug in the harness
  (it clamped reads outside x/z ±6, so the boundary cell never stopped changing), not in the game.
- `memwalk 7 240 40 128` (headless, cloud 4-core box, no GPU, no gen cache): world bytes peaked near the
  128 MiB budget and fell back to 115 MiB at step 240, so chunk memory is bounded. RSS rose from 104 to 284 MiB
  and was still creeping (about 0.4 MiB a step over the last 90 steps). Not resolved.

## Not verified
- The Mac endless-message report is not reproduced. Nothing here runs the window, and the cloud box has no
  graphics adapter, so the frame log and the settle gate were not seen running.
- The GPU-side memory (vertex pages, buffers, map tiles, menus, sound) has not been measured.
- The RSS creep after the world fills is not explained. It may be allocator retention or the generator's
  column cache, which clears in full when it fills (`gen.rs`, 2048 sets). Unproven.
- The +250 MB flight climb: the default budget is 768 MiB, so chunk memory fills to that by design. That is
  probably the climb reported, but it is not measured at full budget.
- The 250 ms `Msg::Stats` heartbeat still runs. It is excluded from the settle gate but still sends.

## Next
- Run the settle gate on the Mac or PC at a fixed camera and confirm `TERRANE_FRAME_LOG_SETTLED` fires.
- Run `memwalk` at the 768 MiB default with the gencache on, and leave it long enough to see the plateau.
- Check the GPU pages (`pool.rs`) and the map tile cache on a real GPU, with RSS and VRAM logged.
- Gate `Msg::Stats` on change, or slow it when the world is idle.
