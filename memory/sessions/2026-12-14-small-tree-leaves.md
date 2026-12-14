# 2026-12-14 Bushes and saplings wear their wood's leaves

## Made
- `Tree.leaf_of`: when worldgen swaps a full tree for a bush or sapling (thin ground), the small tree keeps the leaves of the species it replaced (`Tree::leaf_species`), so a small birch has birch leaves. Coarse LODs follow the same rule.

## Verified
- cargo test -p orvale_core pass; terrane_core tests pass except two in `tests/shared.rs` that overflow in debug in `mesh::pack`; they fail the same on main before this change (release result noted in the PR).

## Not verified
- No capture, no GPU, no load bench. Bush/Sapling in the Cherry biome now wear both cherry leaf blocks (was cherry + meadow).

## Next
- Look at a thin birch wood on a GPU run.
