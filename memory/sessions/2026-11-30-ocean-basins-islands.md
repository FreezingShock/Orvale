# Ocean basins, shelves and islands

## Made
- `terrain.rs::shape`: in deep water (`deep` 0 at the shore, 1 well out), basins sink up to 12 blocks where a
  low-frequency noise is high, leaving shelves between them. A small island field raises a few islands to sea +2.
  The coast does not move (the terms fade out within 10 blocks of sea level).
- Salts `OCEAN_BASIN` 0x5B and `ISLAND` 0x5C in `salt.rs`.
- `docs/engine/WORLDGEN.md`: ocean item marked done; valleys noted as dropped.

## Tried and dropped
- Valleys carved into the ridges from value-noise contours: closed rings across the mountains on the map. Not kept.

## Verified
- `cargo test --release -p terrane_core`: all pass.
- `worldmap 7`: biome shares unchanged within 1%. Top-down map before/after: basins read as deeper water, islands as
  small specks. Coast and mountains unchanged.
- `bench 7`: generate 2.55 s (main 2.45 to 2.52 s on this machine; within noise). Deep columns now run 6 extra fbm
  calls, so PR 6 has to pay that back.

## Not verified
- Not captured on a GPU. Islands are small: a larger island field would need a design decision.
