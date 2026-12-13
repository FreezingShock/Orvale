# Deep water: sea shelf, deeper lakes and rivers (12 Dec 2026)

Part 1 of the watershed overhaul (thread "Generate realistic rivers, watersheds and coasts"). Decision:
`memory/decisions/2026/2026-12-12-deep-water.md`.

## Made
- `terrain::sea_drop`: the sea floor drops 4.5 blocks within a few blocks of the shore, then sinks 1.6x as fast as the
  raw land. Heights at or above the sea are unchanged (coastline, beaches, biome tests stay put).
- Lakes: middle 6 to 18 blocks deep (was 5 to 14), shelf 2.5 (was 1.5), deep water reached sooner.
- Rivers: channel depth 1.4 to 6.0 (was 0.7 to 4.0); a big river's middle holds about 8 to 9 blocks.
- New tool `hydromap` (top-down water depth map, depth shares, `strips` mode for one-wide dry strips).
- `lod_match.rs` reports the sea-floor part of the mismatch on its own and gives it its own limit (200); the land part
  keeps the old limits. `ocean.rs` allows up to 3 blocks per block under the sea (the shelf edge).

## Verified (and how)
- `cargo test --release -p terrane_core`: all pass.
- `hydromap`, 4096-block square at the origin, share of sea water columns 1 block deep: seed 7 9.9% -> 2.5%,
  seed 2026 5.9% -> 1.4%, seed 1 8.7% -> 2.2%. Above-sea water 1 deep: 12.7% -> 7.9% (seed 7).
- LOD mismatch (lod_match), land part: seed 7 641 -> 661, seed 2026 2565 -> 2565, seed 1 680 -> 699 (limits 745,
  2600, 745). Sea floor part: 95 -> 139, 0 -> 0, 30 -> 90 (new limit 200).
- One-wide dry strips (801x801, `hydromap strips`), sea level / above: seed 7 5/0 -> 2/1, 2026 3/0 -> 4/0,
  1 6/0 -> 6/0, 5578 10/0 -> 9/0. No new strips at river or lake joins.
- Cost: callgrind on `bench 7` (whole run, 4-core cloud box): 360.46G -> 359.16G instructions (-0.4%).
- Headless captures (lavapipe) before/after, presets water_coast, shore_band, shelf_high, lake_bed_top:
  /mnt/project-files/watersheds/pr1-deep-water/. The bay off the beach turns from pale shallows to deep blue within a
  few blocks; the lake reads deeper.

## Not verified
- On a real GPU. The chunk cache rolls over by itself (terrain.rs and rivernet.rs are hashed).

## Next
- Part 2: graded river beds and carved valleys from the drainage network (rivers that reach the sea and the mountains).

## Player notes
- The sea, lakes and rivers get deep fast: past a narrow strip at the shore the water is several blocks deep instead
  of long shallow flats with foam on them.
