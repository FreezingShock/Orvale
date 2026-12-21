# 2026-12-19 carpets on any solid block, grid-aligned

## Made
- Wool carpets may be placed on any solid block (worker.rs `may_place`); other plants still need earth.
- Placed carpets use `Place::IDENTITY` (no jitter or turn) in ground.rs, so a laid floor lines up. New `dyes::is_carpet`.

## Verified
- orvale_core compiles and its tests pass (cargo test -p orvale_core dyes).

## Not verified
- terrane_app not built here (no alsa dev package); CI builds it. Not seen running on a GPU.
- Petal and leaf-litter drifts were left as they are (still need earth, still jittered).

## Next
- Check on the PC that carpets on stone/planks look square; decide whether petals/litter should follow.
