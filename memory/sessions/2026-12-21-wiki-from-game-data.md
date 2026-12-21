# Wiki pages from game data (21 Dec 2026)

## Made
- `crates/orvale_core/src/bin/wikidump.rs`: biomes (land share, distance, height, trees, plants, blocks, herds, fish, weather) and
  creatures (health, damage, XP, drops, fleeces, farm) as JSON, about 14 s on four cores.
- 13 biome pages, 8 creature pages (hare, pig and chicken are new), a bestiary table, and "Where to find it" on item pages.
- Eight creature captures, `tests/wiki_pages.rs`, and the same check in `tools/site/build.py`.

## Verified (and how)
- 74 pages at 390 and 1280 px in Chromium: no page errors, sideways scroll, missing pictures, dead links or leaked values.
- `wiki_pages` passes; `build.py` was fed a renamed biome and stopped with the page to fix.

## Not verified
- Safari, Firefox and a real phone.

## Next
- Birds, butterflies and fireflies never appear in Maple Spruce, Cherry Blossom and Old Growth: `ambient_life::biome_fit` predates them.
- The `mob_*` capture presets stand inside a maple on seed 7. Shoot them with `snap.sh` at `656 62.4 584 90 -7` until they move.

## Lessons
- `mob_*` capture presets on seed 7 show only leaves; added to `docs/pitfalls/captures.md`.
- Hand-typed game numbers in the wiki had drifted within a day; they now come from `wikidump` (see the decision).
