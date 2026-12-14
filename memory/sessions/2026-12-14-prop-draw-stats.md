# 2026-12-14 Prop draw stats (TERRANE_PROP_STATS)

## Made
- `TERRANE_PROP_STATS=1` prints about once a second: prop instances and triangles one frame submitted (terrane_props draw).

## Verified (how)
- Release build; lavapipe capture of `tall_meadow_vista` at 960x540, one run each (counts, not ms):
  default 7150 inst / 2,418,920 tris; TALL_PLANTS=off 7143 / 2,501,712; HEAVY_LOD=0 7150 / 2,408,572; HEAVY_LOD=9999 7150 / 2,505,684.
- So a double plant replaces a single one-for-one at about the same triangle count: the tall-plants switch cannot change prop cost much. The half-detail step saves about 4% of prop triangles in this view.

## Not verified
- PC timings. Cherry bushes in the leaf pass: no code path puts them there (prop blocks draw only in the props pass).

## Next
- Read the same line on the PC to confirm the counts match.
