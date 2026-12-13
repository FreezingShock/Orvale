# 2026-12-12 Lazy cards: fewer remeshes

## Made
- `lazy_cards::Carded` + `flips`: a finest chunk with no leaf cell never remeshes when it crosses the card range (its mesh is the same), and a drop (cards -> none) waits while the mesh queue is busy; adds are never held back. `Built.leafy`. Ignored test `lazy_flips` (leaf_budget.rs) counts flips on a 200-block flight.

## Verified (and how)
- Cloud box, seed 7: on a straight 200-block flight 174 adds and 146 drops, of which 118 and 91 were chunks with no leaves (68% and 62% of flips were wasted remeshes; only 279 of 1,176 finest chunks have leaves here). leaves_close identical, leaves_30 1 pixel in 921,600 with the toggle on vs off. 338 terrane_app tests pass.

## Not verified
- Frame time on the PC (the 3.49 vs 1.64 ms fast-flight pair). That the flips are the whole cost is a hypothesis from the counts: remesh plus a full-chunk upload per flip. The +5% p50 at rest is not explained by flips (nothing remeshes at rest) and is still open.

## Next
- PC A/B of lazy cards on the fast flight with this change; add a flip counter to the log if p50 stays +5%.
