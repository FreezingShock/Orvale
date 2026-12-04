# Highland only on dry high ground

## Made
- `terrain.rs`: Highland needs `moist < 0.45` as well as `above > 70`. Its grass colour fades with the same moisture,
  so wet hills keep their forest colour.
- `PITFALLS.md`: biome checklist and the rule about high ground overriding moisture.

## Why
Coordinator's real-GPU capture on the Mac (seed 7 far view) showed purple-grey ground patches inside forest.
Measured: Highland was about 10% of seed 7, and forested columns at heights near 118 had become Highland, so the
forest's trees were gone and bare stone showed through.

## Verified
- `cargo test --release -p terrane_core` on current main (includes the PR 85 biome-table fix): all pass.
- `worldmap 7`: Highland 6% (was 10%), Forest 9%, PineForest 7%.
- Not seen running: the capture was not repeated here. Needs a Mac or PC capture of seed 7 far view.

## Not verified
- Marsh (dark pine-green, below 12 blocks, wet) can still sit inside forests. Not yet checked on a capture.
