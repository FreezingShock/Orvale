# Load timing totals and test dials (21 Dec 2026)

## Made
- `TERRANE_LOAD_LOG=1` now prints a `totals:` line at `near_done` and `all_done` (messages, frames, time per stage).
- `TERRANE_UPLOAD_MS` and `TERRANE_MESH_BACKLOG` dials for timing loads. Defaults unchanged.

## Verified (and how)
- Built the game; a headless run printed the lines. Software GPU, so its times say nothing about the PC.

## Not verified
- No PC run yet. The hypothesis (the world thread waits on the frame's upload budget) is not proven.

## Next
- PC: one `all_done` totals line for defaults, `TERRANE_UPLOAD_MS=12`, `TERRANE_MESH_BACKLOG=2048`, both, and
  `TERRANE_MESH_THREADS=8` / `20`. PR 1851 made generation faster but `near_done`/`all_done` did not move.
