# 2026-12-13 Ground blend audit

## Made
- Blend audit lab (`blocks::blend_audit_cells`, preset `blend_audit`, runs with `TERRANE_BLEND_LAB=1`): every ground pair, slabs/stairs, cover blocks.
- Ranks: snow 41, moss_block 35. Updated the rank test. Farmland left at 0 on purpose.
- Notes in `docs/engine/GROUND_BLEND.md`.

- Slab tops blend (round 2): slab ids take base rank, engine checks level spans, rows D/E in the lab, test `a_level_grass_slab_spills_onto_stone_and_a_lower_one_does_not`, toggle `TERRANE_SLAB_BLEND=0`.
- Nate's wrong-side spill bug fixed: per-edge sources (see GROUND_BLEND.md last section), lab row F (1-block strips), test `opposite_sides_with_different_neighbours_each_draw_their_own`.

## Verified (and how)
- `cargo test --release -p orvale_core blend_rank` passes. Before/after captures on lavapipe: `/mnt/project-files/blend-audit/`. Snow now frays into grass, moss into tilled dirt.

## Not verified
- Real GPU, Mac. No bench run: the change is two table entries, and only snow and moss edges gain fringe quads.
- Which blocks Nate saw as "messed up" is a guess; side faces of snow and moss were not captured.

## Next
- Stairs have no fringe (shaped blocks). Re-audit when the Cherry/Maple biome ground lands.
