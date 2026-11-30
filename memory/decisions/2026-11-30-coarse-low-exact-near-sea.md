# Coarse cells: exact lowest fine ground near the sea (Decided, with a cost to revisit)

Levels 2 and up find a cell's water from the lowest fine ground under it. The old centre-window estimate hid
fine water at level 4 (solid ground at sea level). Decided: near the sea line (window within 12 blocks of
SEA) take the in-cell minimum: a sparse pass first, then a full scan only when the sparse minimum is within
3 blocks above SEA. Far from the sea keep the window.

The full scan runs when the sparse minimum is SEA to SEA+3 (`MARGIN = 4` in `gen.rs`).

Cost: an older measurement had the hybrid at +41% (9.0 s to 12.7 s). After the seam pad in `world.rs`, the
current branch measures 10.5 s against 5.4 s for current `origin/main` on the same bench (+94%, single runs).
The 5% target is not met. The full exact scan was +99% in the older measurement, and sparse only +18% but
misses a real hidden cell. The PR stays a draft until the cost comes down (see the session log).

Narrowing the band to 6 blocks left one mismatch on seed 8 at level 4, so 12 stays.
