# Cherry bushes (14 Dec 2026)

## Made
- `terrane_core::shrubs` (generic, names no game): scattered patches of a four-stage shrub in one biome (default Pine
  Forest). A 26-block cell holds a patch 55% of the time; 3 to 7 shrubs within 4 blocks of its middle, on grass or pine
  grass, off trails and landmarks. Wild start stage 15/40/30/15%. Level 0 only, fills air only; in `gencache::SOURCES`.
- `orvale_core::cherry_bush`: four model blocks appended last (`cherry_bush_young`, `cherry_bush`, `cherry_bush_fruit`,
  `cherry_bush_ripe`), one name "Cherry Bush" (`variants`), fine-voxel art (lobed crown, woody foot, 2x2x2 dark red
  cherries hung on the surface: 5 pairs, 12 when doubled), cherry item `orvale:cherry` (voxel icon) that plants a young bush.
- Growth: one stage per 12 min (half a game day) give or take a quarter, own phase per bush, within 4 chunks of the
  player (`GROW_REACH`), checked every 5 s (`worker::grow_bushes`). Young to doubled about 36 min.
- Pick: right click a fruiting bush (the door/use path): it goes back to grown, gives 1-2 (fruit) or 3-4 (doubled).
  Breaking gives the same plus nothing else; a bare bush gives 1 cherry.
- Toggle `TERRANE_CHERRY_BUSHES=0` (no wild bushes). `woodfind` lists bush counts.

- Art v2 after Nate's references ("more 3D, less chunky"): two tiers of slim arching fronds with drooping leaflets,
  round 3-voxel cherries with corners cut and a stalk; 4 on the fruiting stage, 10 doubled.

- Taller (Nate): fronds rise to the top of the block, cherries hang higher; aim box full height.

## Verified (and how)
- `cargo test --release` terrane_core (365) and orvale_core: pass. Clippy terrane_core clean of new warnings.
- `cherry_harvest.input` on lavapipe, seed 7 patch at (-457, 78, 583): bush aimed, pick gives 2 cherries to the bag, the
  bush shows grown, a second click gives nothing, a cherry plants a young bush. Shots in /mnt/project-files/cherry-bushes/.
- Gen bench (4-core cloud box, seeds 7/2026/1, 2,880 chunks each incl. a Pine Forest block, toggle 0 vs 1, two runs):
  1.1-1.75 s either way, noise larger than any difference. Growth scan: about 60 us per chunk holding a growing bush.

## Not verified
- Real GPU look, colours next to the spruce-thread ferns, and how often patches feel right in play.
- Growth live over minutes (unit tested, not watched).

- Scripted runs DID write ./saves/seed_7 (scripted-input.md says no save is written): a rerun saw the bush already
  picked. Not fixed here.

## Next
- Nate's references when they come: art pass. Spruce-refresh thread may move `shrubs::set_biome` or add Maple Spruce.
