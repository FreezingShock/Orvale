# Ocean basins, shelves and islands

## Made
- `terrain.rs::shape`: in deep water (`deep` 0 at the shore, 1 well out), basins sink up to 12 blocks where a
  low-frequency noise is high, leaving shelves between them. A small island field raises a few islands to sea +2.
  The coast does not move (the terms fade out within 10 blocks of sea level).
- Salts `OCEAN_BASIN` 0x5B and `ISLAND` 0x5C in `salt.rs`.
- Cost fix after the PC verdict (load bench 13 to 25% slower): basin and island fields are one value-noise octave
  each (was 3-octave fbm), and the island level is `ISLAND_LEVEL` 0.70. Generation min of 3 runs: 1.86 s with the
  terms, 1.84 s with them switched off (about 1% cost, noise level). Before: about 12%.
- Island close-up capture preset `island_close` (seed 7, island at -168, 776). Pose not seen yet: yaw and pitch are guesses.
- `docs/engine/WORLDGEN.md`: ocean item marked done; valleys noted as dropped.

## Tried and dropped
- Valleys carved into the ridges from value-noise contours: closed rings across the mountains on the map. Not kept.

## Verified
- `cargo test --release -p terrane_core`: all pass.
- `worldmap 7`: biome shares unchanged within 1%. Top-down map before/after: basins read as deeper water, islands as
  small specks. Coast and mountains unchanged.
- `bench 7`: generate 2.55 s (main 2.45 to 2.52 s on this machine; within noise). Deep columns now run 6 extra fbm
  calls, so PR 6 has to pay that back.

## PC verdict and cost
- PC load bench (parbench 7, medians at 16 / 22 threads, same main): main 0.324 / 0.312 s, this PR 0.335 / 0.320 s,
  this PR with deep forced to 0 0.326 / 0.311 s. The ocean terms cost about 3%, the rest of the branch costs nothing.
- Accepted by the coordinator as the price of oceans and islands. Auto-merge turned on after this.
- Follow-up idea (not done): island noise only on shelf depths, to save the calls in the deepest water. Would change
  the islands and needs a new PC verdict. Recorded in `memory/decisions/2026/2026-11-30-ocean-cost-accepted.md`.

## Not verified
- Not captured on a GPU. The PC verdict was on the earlier islands (3-octave fbm); the island shapes changed
  with the one-octave noise, so the PC needs to look again.
- The `island_close` pose is not checked on a GPU.
- Load bench re-run on the PC: not yet.
