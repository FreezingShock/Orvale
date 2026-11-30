# Coarse cells: exact lowest fine ground near the sea (Decided, with a cost to revisit)

Levels 2 and up find a cell's water from the lowest fine ground under it. The old centre-window estimate hid
fine water at level 4 (solid ground at sea level). Decided: near the sea line (window within 12 blocks of
SEA) use the exact in-cell minimum; far from it keep the window.

Cost: near-coast generation roughly doubles (bench 9.0 s to 17.9 s). Accepted for correctness, but it breaks
the "avoid generation slowdowns" rule, so the cost must come down (see the session log, Next 1).

Narrowing the band to 6 blocks left one mismatch on seed 8 at level 4, so 12 stays.
