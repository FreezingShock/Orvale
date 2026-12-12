# 2026-12-12 night sky perf

## Made
- `TERRANE_STARS_FAST` (default on, uniform `grid.w`): star-cell, constellation, galaxy, dust and aurora-fold culls
  bounded to a quarter 8-bit step. `scripts/bench_night_sky.ps1` (PC A/B). Audit `docs/audits/AUDIT_NIGHT_SKY_PERF_2026-12-12.md`.

## Verified (and how)
- Lavapipe 1280x720 `night_sky_up+h=22`: frame 347 -> 249 ms; night sky part 258 -> 160 ms (1.6x), alternating runs.
- 9 presets toggle A/B: max 1/255 on every sky pixel. `cargo test -p terrane_app` and the boundary test pass.

## Not verified
- Any GPU millisecond figure (PC batch not run). Mac not run.

## Next
- Queue `scripts/bench_night_sky.ps1` on the PC. If more is wanted look-neutral: precomputed star catalogue buffer.
