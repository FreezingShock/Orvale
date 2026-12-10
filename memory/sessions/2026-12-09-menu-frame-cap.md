# Session 2026-12-09: menu frame cap (CPU per frame)

## Made
- `about_to_wait` (crates/terrane_app/src/app/mod.rs) caps redraws at 60 fps while a menu is open and the player set no frame cap. Before, menus repainted uncapped.

## Verified
- PC baseline on main 3dc96a08, seed 7, frame log settled: 60 s menu idle, 27 windows, cpu_p99 4.36 ms, cpu_max 4.70 ms, recv 0.06, pump 0.08 (logs C:\dev\gpu-check\cpu-baseline-225412\).
- 60 s walk baseline: cpu_p99 max 4.34 ms, cpu_max 11.07 ms, recv_max 2.45 ms, pump_max 0.55 ms. The 11 ms spike lines up with recv and pump, so it is streaming, not menu cost.
- Linux: `cargo build --release -p orvale_game` passes; `cargo fmt --check` passes.

## Not verified
- After-run on the PC: not yet measured. Needs the same walk/idle runs on this branch.
- Input latency in menus at 60 fps cap: not tested by hand.

## Next
- Measure the after-run, then look at the walk spike (recv_max 2.45 ms) in the upload loop, frame.rs.
