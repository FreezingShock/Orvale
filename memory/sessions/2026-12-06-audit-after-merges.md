# Session: audit after the 6 Dec merges

## Made
- docs/audits/AUDIT_2026-12-06.md: boundary, perf, duplication, clippy and workflow audit, prioritized.

## Verified (and how)
- Boundary guard passes (`cargo test --release -p terrane_core --test boundaries`). 26 scanned engine files name the game, all 26 are on KNOWN_BREAKS.
- `bench 7` on main (120531c) vs baseline fd96307, two runs each, 4-core Linux box: levels 2 to 4 within noise, one unrepeated spike at level 4.
- Clippy on terrane_core and orvale_core: 6 warnings in 4 places.

## Not verified
- GPU, Windows and macOS builds, app crates' clippy and dead code, parbench, propbench, placebench.

## Next
- Extend the guard to .wgsl or make shader.wgsl comments generic (leaves lane).
- Fix PITFALLS.md engine-file count (says 36, real 26).
- Shared png/crc32 and smoothstep helpers in terrane_core (dev tools only).
- Clippy lint PR, keep at zero.
- PC parbench after the focus fix; GPU look at 6 Dec visuals.
