# 2026-12-13 trail mountain grade

## Made
- `PROFILE_GRADE` 0.25 -> 0.4 in `plan.rs`, with the reason in its doc comment. Decision note appended.

## Verified (and how)
- Scratch test (not committed) bucketed route points by height and walkable state on 4 seeds: high-ground walk share rose from 32-45% to 70-78% on seed 7 (see decision note).
- `trail_profile` adjacency (0 steps over one block on 4 seeds), `trails`, `trail_causeway`, `lod_match`, full `terrane_core` and `orvale_core` suites pass.

## Not verified
- No picture of a mountain trail at the new grade; software GPU only, PC check owed. Steeper slab and stair runs have not been walked with player physics.

## Next
- PC check at the s7_high and s26_high spots. Seed 42 mountains stay about 40% walkable; route planning on the carved ground would fix the rest.
