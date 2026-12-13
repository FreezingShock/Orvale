# Mountain knolls break up the terraced valley sides

Status: accepted (13 Dec 2026, thread "Generate realistic rivers, watersheds and coasts"; coordinator: "you own base
terrain, put it behind a toggle, keep the seam count under the limit").

The PC look after #1259 still showed the curved terraced bowl at seed 7 near 1420,-1224. It is a wide valley side carved
smooth by `rivernet::sample` (base 179, carved to 163 at 1380,-1224), so noise added to the base height was carved away.
`Terrain::shape` now adds `mountain_knoll` (+-10 blocks, fbm 0.07, 2 octaves, times the mountain mask and an altitude
ramp from sea + 12 to sea + 50) after the carve, clear of channels (4-16 blocks), trails and the spawn plaza.
Toggle `TERRANE_MOUNTAIN_KNOLLS=off` restores the old ground exactly. In the base height it broke the trail grade test;
in `extra` it was carved away; after the carve it does neither.

Also: the gen cache key now includes the world `=off` toggles (`gencache::WORLD_TOGGLES`), because A/B launches showed
the cached world on both sides.

Also: delta distributaries only run to open sea (`rivernet::open_sea`, 48 blocks of sea past the first sea point), so
a delta no longer fans into a sea-level pond (`TERRANE_DELTA_OPEN=off` reverts).
