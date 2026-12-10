# Slab eaves and door stoops (10 Dec 2026)

## Made
- Eave tips (roof cells with no roof above on their side) are bottom slabs of the roof material (tile, thatch, dark stone slabs from #809), so each roof ends in a thin edge. `roof_stair` returns the slab when `t == 0`.
- Doorstep: three cobble slabs in front of every door except the smithy's open front (`door_stoop`).
- Test update: state cells that are stairs or slabs may sit where a block is (`village_lanterns.rs`).

## Verified
- `cargo test -p orvale_core` passes. Headless captures (lavapipe, seed 7): /mnt/project-files/village-overhaul/v13/door_cottage.png (eave edge and stoop), eaves_cottage.png.

## Not verified
- Walking up the stoop (half block step) was not tried; no scripted input run. Not benched. Not on a GPU. Only seed 7, and the barn shot missed.

## Next
- New blocks, least new art first: timber beam, hay bale, window shutters, flower box, barrel, hanging sign, well winch.
