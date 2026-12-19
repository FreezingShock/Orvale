# 2026-12-19 Title stage canopy, round 3
## Made
- Leaf clearance 8 -> 11 blocks; keys 4 and 5 (the ~78 s stretch) moved outward (-30,-166) and (-146,-86) and raised, off the dense oak patch.
## Verified (how)
- `cargo test -p orvale_core --lib title_stage`; `cargo check -p terrane_app`.
## Not verified
- PC lap rerun at ~78 s (t_9).

## Revised (PC found the 11-block lap a high aerial; earlier lap2/3/t_9 shots were a stale exe)
- Clearance 11 -> 6 blocks (about half of #1685's rise); the two keys' heights 31 and 43, outward shift kept.
- Not verified: PC lap rerun on a fresh build.
