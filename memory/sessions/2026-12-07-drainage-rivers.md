# 2026-12-07 drainage rivers

## Made
- `rivernet.rs` (new): drainage nodes, spill-over pits, capped upstream counts, levels that never rise downstream,
  Hermite segments, pit and spill lakes, per-node and per-square memos.
- `landform.rs`: `river` reads the network; `RiverCut.level` replaces `centre`; `carve_river` carves each cut at its
  own level and adds levees outside channels; `lake` reads pit lakes (the random lake sites are gone).
- `terrain.rs`: water only in channels and lakes; lake rim and basin; rivers meet a lake at its level;
  `Surface.water_near`; wet lowland pools broader and fewer.
- `gen.rs`: level 1 samples exactly where `water_near` says a channel is close.
- `water.wgsl`: foam only at sea level.
- Tests: `water_banks.rs` (new guard); `rivers.rs` lake test no longer skips river valleys; `water_levels.rs` skips
  surfaces above the one loaded chunk; `lod_match.rs` limits re-measured (centre 815/2500/810, mean 721/1854/674).

## Verified (and how)
- `cargo test --release -p terrane_core` and `-p orvale_core` pass; the water shader parses (terrane_app unit test).
- Icicle scan over 3000 x 3000 blocks on seeds 7, 2026, 1, 99, 5 and 42: no dry bank more than 2 under its water,
  water-to-water steps at most 4 (where two streams meet at a sharp angle). Before: steps up to 26 on seed 2026.
- Top-down maps before and after: /mnt/project-files/worldgen/water-rework/map_*.png.
- Headless captures before and after (lavapipe): /mnt/project-files/worldgen/water-rework/cap_*.png.
- Cost (callgrind, seed-7 view, gen plus coarse water depths): 33.43G before, 33.34G after.

## Not verified
- Not seen on a GPU. Nathan's own seed and the exact spots in his screenshots are unknown; checked on seeds 7, 2026,
  1, 99, 5, 42 instead.

## Next
- Rivers fade out in the high ranges (as before), so mountains have dry gullies, not streams.
- Sea-level pools in wet lowland still draw shore foam (the shader cannot tell them from the sea).
