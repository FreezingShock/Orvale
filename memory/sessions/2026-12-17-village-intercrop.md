# Intercropped village plots (17 Dec 2026)

## Made
- `Sowing::Rows(a, b)` in village_farm; `plot_sowing` picks the pair per plot from the seed (kind crop + one of the others incl. carrot and potato), alternating by crop row.

## Verified
- lib, village, lantern, fit tests pass; new test checks alternating rows, determinism, all four crops across 40 seeds.

## Not verified
- In game / GPU; Growers resowing a gap at a row end (the worker takes the first neighbour crop, east then west then north/south, so a gap at a row end could take the other row's crop); carrot/potato models in the field.

## Next
- If a row end resows the wrong crop, make worker.rs `Cmd::Till` prefer east/west neighbours only (not mine to edit here).
