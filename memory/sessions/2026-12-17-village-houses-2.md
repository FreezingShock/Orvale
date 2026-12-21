# Village houses round 2 (2026-12-17)
## Made
Houses sized by `fit()` to layout slots; windows kept off doors (`window_cols`); parametric interiors (beds, kitchens, job blocks, pews, bar); chain-hung pendant lanterns, wall lamps, inner and outer shutters; chapel banners; HEIGHT 26; door lamps raised to dy3 so none sit over yard barrels.
## Verified
cargo test -p orvale_core -p terrane_core passes (1241). Read-only audit run locally (not committed).
## Not verified
No screenshots, no real GPU. Chimney stone over a furnace in Snow seeds remains.
## Next
Rebase on #1542, capture house_* presets, check fit in the new lots.
