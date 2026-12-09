# Market stall rebuilt with stairs (9 Dec 2026)

## Made
- The market's flat Tile/Birch awning on log posts became a pitched awning of striped plank and birch stairs (eave row, step-up row, ridge beam and plank slab cap) on four fence posts, with a plank counter, hay bales behind it, and the lantern hung from the ridge beam. Stairs, slab and fences are state blocks (`market_state`); the counter, ridge beam and bales are plain blocks (`market`).
- Nate: "overhaul this marketing stand" (9 Dec).

## Verified
- `cargo test -p orvale_core` passes (lantern lean test moved the lantern to the ridge beam, which holds it).
- Headless capture (lavapipe, seed 7): /mnt/project-files/village-overhaul/v10/market_air.png.

## Not verified
- Not seen on GPU. Not benched. Stairs, slab and fences are state blocks, so the stall's roof and posts show at full detail only (like the lampposts); at coarse levels only the counter, beam and bales remain.

## Next
- Path-to-marble transition, then the houses (stair roofs, slab eaves, doors).
