# Soft leaf cards are the default

Status: Decided (9 Dec 2026, Nate picked option 1 on `leaves_close_cards_default_vs_soft.png`).

## Decision
- Near-range leaf cards: 6 per cell, tilt 0.2 to 0.6 rad, no extra holes close to the eye (card kind 6 in `fs_leaf`). `TERRANE_CARD_STYLE=classic` brings back the 5 Dec cards (4 per cell, tilt 0.5 to 1.1 rad, kind 7).
- Cost: PC p99 on 87630680, soft against classic: leaves_close 5.01 against 4.64 ms median, leaves_forest_edge 4.43 against 4.11 ms (about 0.3 to 0.4 ms).

Why: the classic cards read as sheared shards with sky between them (Nate: the big tree looks weird). Seen only on lavapipe and the PC numbers; no PC picture reviewed yet.
