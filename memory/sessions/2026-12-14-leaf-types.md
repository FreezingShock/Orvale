# 2026-12-14 One leaf item per tree

## Made
- `orvale_core::leaf_types`: nine leaf families (Oak, Birch, Spruce, Pine, Maple, Cherry, Acacia, Willow, Palm), each one creative item named "<Species> Leaves". Shades and spare blocks fold into the item (`variants::family_key`), break as the item (`mark_drop_base`), and a placed leaf picks its block or its shade 50/50 from a hash of its cell (`worker.rs place_block_in`).
- Birch, acacia and willow have leaf blocks of their own (`blocks::LEAF_DEFS`, last ids). Worldgen uses them through `tree::set_species_leaves` and `Species::leaf_id`, also in coarse LODs (`over_leaf` in gen.rs). Birch leaves follow the seasons (`block::mark_seasonal_block`); acacia and willow keep one colour.
- Creative menu: leaves sit after their wood's pieces; display names read "<Species> Leaves".

## Verified
- cargo test -p terrane_core -p orvale_core pass; orvale_game release builds; headless captures forest_edge and leaves_30 render (/mnt/project-files/leaf-types/).

## Not verified
- No capture with birch, acacia or willow trees up close; no GPU run; world load not benched (ids appended, so old ids hold, but the gencache key changes).
- Bush and Sapling species still use oak leaves, so a birch-wood sapling shows oak leaves.

## Next
- `orvale_core::saplings::item_for_leaf` (PR #1389) must map the new leaf blocks to species; block keys stay `*_leaf`, items resolve with `leaf_types::item_of`.
- PC look pass for birch/acacia/willow colours (my picks, easy to change in `LEAF_DEFS`).
