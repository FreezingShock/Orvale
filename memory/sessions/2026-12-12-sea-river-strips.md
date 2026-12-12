# 2026-12-12 Sea-level river strips

## Made
- `landform::levee` raises no bank for a river whose water is at the sea's level. Its bank stood as a one-block dry
  strip between the river and the sea (Nate's screenshot, seed 5578 near x 636, z 136-152), with foam on both sides.
  A river held above the sea keeps its levee (it stops spills into hollows under it).

## Verified (and how)
- Unit test `a_river_at_the_sea_level_raises_no_levee_but_a_higher_one_does`; `cargo test --release -p terrane_core`.
- One-wide dry strips between two waters of one level, 801x801 around the origin (scratch example, not committed):
  seed 5578 23 -> 11, seed 7 45 -> 6, seed 1 100 -> 6, seed 2026 8 -> 8. What is left are single-column notches in
  the natural coastline, not river banks.
- Headless captures at seed 5578 (633, 70, 134): the strip is gone, the river and the sea are one body.
- The strip was already there before the water overhaul (#1086) and before #1073; the clear water and foam lines made
  it stand out.

## Not verified
- On Nate's PC in his world. The generated-chunk cache rolls over by itself (landform.rs is in its hash).

## Next
- Two rivers at one level running side by side can still keep a levee between them.

## Player notes
- Rivers meeting the sea no longer leave a thin raised strip of shore between the two waters.
