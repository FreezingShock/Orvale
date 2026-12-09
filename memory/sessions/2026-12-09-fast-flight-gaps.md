# 9 Dec 2026: fast-flight holes and the floating water sheet

## Made
- `worker.rs`: housekeeping every pass, in-flight batch counted as queued, staged ring bounds, stale kept by `drawn_under`, jump = teleport step only, `urgency_order` after the first view.
- `lod.rs`: `staged`, `drawn_under`, `urgency_order` with tests.
- `gen.rs`: coarse water takes the lowest wet window water.
- `tests/stream_flight.rs` (flight model; one fast test, one ignored table), `tests/scan_coarse_water.rs` (ignored scan).
- Audit page rows 11 and 12; decision 2026-12-09-staged-ring-bounds.

## Verified (and how)
- `cargo test --release -p terrane_core -p terrane_app`: all pass.
- Model table (ignored test): staged bounds plus urgent order give 0% holes at 150 to 600 blocks/s with 400 chunks/s or more; the old rules give 57 to 87%.
- Headless capture (`far_view`, `forest_edge_wide`) loads and draws a full view with the new bounds flow.
- Scan of coarse water against level-0 water on seed 7: worst excess down by 4 to 5 blocks.

## Not verified
- Nothing here ran on a real GPU or in a real fast flight (software renderer is 3 fps). The model has a fixed mesh rate and no GPU cost.
- Whether Nate's water sheet is the window effect: his seed is unknown here.
- Frame time in flight (26 to 39 fps in his captures): the cause is not located. More chunks stay on screen during a flight now (stale kept longer), so memory and draw count need a PC look.

## Next
- PC run of `stream_fast_flight.input` and `ocean_teleport_flight.input` with `TERRANE_CHUNK_LOG` and `TERRANE_STREAM_LOG=1`; compare frame p99 and stale count.
- If flight fps is still low: profile draw count and upload budget while flying.
