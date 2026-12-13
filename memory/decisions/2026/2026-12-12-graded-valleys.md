# Graded rivers and carved valleys (12 Dec 2026)

Status: Decided (Nathan, 12 Dec 2026, thread "Generate realistic rivers, watersheds and coasts")

- Why: rivers were short "tadpoles": only 27 to 47% of river nodes on a path to the sea, most ending in round pit lakes.
  River levels followed the land (0.6 x height over the sea), so nothing carved a valley, and rivers faded out before
  the mountains (`landform::reach`).
- Decision (Nathan's answers): mountain valleys 15 to 35 deep with walkable sides; gorges 40 to 60 only in dry high
  country; open lowland valleys; one big river per 1 to 2 km of coast, a stream in most hill valleys, dry gullies
  between; a few falls per range; old worlds may break.
- How: pits spill by a priority flood to the nearest outlet whose path reaches the sea, then fill to a lake or breach.
  Levels are graded up from the sea by a stream-power slope (0.32/sqrt(acc)), capped per site (`Site::cap`). Every
  segment, gullies included, carries a valley floor (bank plus `Site::wall` per block past a plain); the land is cut
  down to the lowest floor with a rounded rim. Steep wet stretches step down in pools and falls up to 6. Lakes only
  where a hollow fills, sized by the flood. No mountain fade.
- Kept: seamless joins. One-wide dry strips between waters of one level now sink under the water in `seal_bank`; valley
  rounding and the spawn ring relief never take dry land under the sea.
- Cost: callgrind `bench 7` +13% instructions (whole run), +15% on `TERRANE_BENCH_QUICK` (generate and mesh), down from
  +131% before the river lookup was pruned. Coarse-level land seams kept at main's level: valleys fade round a
  mountain spawn plaza and the old shoulder narrows in the mountains (lod_match land 650, 2559, 708 vs 661, 2565, 699).
