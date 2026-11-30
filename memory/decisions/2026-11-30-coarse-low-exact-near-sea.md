# Coarse cells: exact lowest fine ground near the sea (Decided, with a cost to revisit)

Levels 2 and up find a cell's water from the lowest fine ground under it. The old centre-window estimate hid
fine water at level 4 (solid ground at sea level). Decided: near the sea line (window within 12 blocks of
SEA) take the in-cell minimum: a sparse pass first, then a full scan only when the sparse minimum is within
3 blocks above SEA. Far from the sea keep the window.

Cost: the hybrid is +41% on the bench (9.0 s to 12.7 s); the full exact scan was +99%, and sparse only +18%
but misses a real hidden cell. The 5% target is not met. Lead keeps the PR a draft until the cost comes down.

Narrowing the band to 6 blocks left one mismatch on seed 8 at level 4, so 12 stays.
