# 2026-12-13 Ground blend audit

## Made
- Blend audit lab (`blocks::blend_audit_cells`, preset `blend_audit`, runs with `TERRANE_BLEND_LAB=1`): every ground pair, slabs/stairs, cover blocks.
- Ranks: snow 41, moss_block 35. Updated the rank test. Farmland left at 0 on purpose.
- Notes in `docs/engine/GROUND_BLEND.md`.

## Verified (and how)
- `cargo test --release -p orvale_core blend_rank` passes. Before/after captures on lavapipe: `/mnt/project-files/blend-audit/`. Snow now frays into grass, moss into tilled dirt.

## Not verified
- Real GPU, Mac. No bench run: the change is two table entries, and only snow and moss edges gain fringe quads.
- Which blocks Nate saw as "messed up" is a guess; side faces of snow and moss were not captured.

## Next
- Slabs and stairs have no fringe (see GROUND_BLEND.md). Needs a parent-id lookup for the shader pattern.
