# Landforms and rivers: the terrain overhaul, part 1

Status: Decided (Nate, 7 Dec 2026: "completely overhaul and amplify the terrain generation ... much more natural and
organic"; "really focus on the water, lakes, rivers going to the ocean ... not too intrusive ... use minecraft as a
reference").

## Decision

The land keeps the old pipeline (plan, height, column, chunk) and the same block palette. What changes is the height:

- **Climate is broader and ragged.** `landform::climate` warps the temperature and moisture coordinates (220 blocks) and
  adds a fine jitter, so biomes are about 1.5 times wider and their borders interlock instead of following round blobs.
- **Each country has its own shape** (`landform::styles`, weights from smooth climate ramps, so shapes blend):
  plains (meadow, steppe) are pressed into long low swells; woods roll more; cold country is rougher; dry country is
  terraced into benches with stone risers; wet lowland flattens into marsh flats with shallow pools.
- **Mountains are ridged** (`landform::ridged`, 3 octaves): crests and spurs instead of domes.
- **Rare landforms**, one per grid cell, each only in its country: rock tors in open grass (150-block cells), flat-topped
  buttes in dry country (230), stone spires in cold high ground (190), and lakes in the lowland (340).
- **Rivers, two classes.** Water stands at the sea level (47) everywhere, so a river is a channel cut below the sea
  that the sea fills, as in Minecraft. It joins the ocean, lakes and other rivers where its line meets them, and its
  valley slopes down from both sides, so the land reads as draining to the water.
  - Streams: many, 2 to 6 blocks wide, 1 to 2 deep (fordable), small valleys.
  - Great rivers: few, 10 to 20 wide (lake pockets up to about 100), 2.5 to 5 deep, broad valleys.
  - The carve fades into the mountain ranges (by the smooth mountain mask, never by local height, which made cliffs).
  - Trails ford rivers on a low causeway; landforms sink where a trail passes.
- Plan trails route over `coarse_height`, which leaves out rivers and the landforms (`BaseParts::extra`), so routes
  stay continuous and the grade test holds.

## Rules kept

- Pure function of (seed, x, z): cell features hash only their own cells; rivers are noise middle lines. No neighbour
  reads. `tests/load_order.rs` and `tests/ocean.rs` pass.
- Sea level 47. Spawn plaza and village ground unchanged: the landmark blend runs after rivers and landforms.
- No caves. No new blocks. No new biome (the four-file rule did not apply).

## Cost

Cold chunk generation is slower: about 1.5x the instructions on a fixed chunk set (callgrind) and about 1.6x the
`bench 7` wall time on the 4-core cloud box (2.2 to 2.3 s before, 3.5 to 3.9 s after, one thread). More shoreline
(rivers) makes the sand search costlier, and the climate, ridges and rivers add noise calls. Warm loads (gen cache)
are unaffected. Not behind a toggle: a toggle would change the world itself. Follow-up speed work is listed in the
session log.

## Alternatives not taken

- Rivers that flow downhill above the sea (a real water level per river): needs water above the sea in `gen.rs`, the
  mesher and the LOD water rule. A much bigger change; the sea-level channel is the Minecraft model.
- Erosion or flow accumulation: needs neighbours or a world-scale pass, which breaks load-order independence.
