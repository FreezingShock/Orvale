# Rivers and lakes above the sea, stepping down to it (7 Dec 2026)

Status: Decided

- Nathan asked for rivers at different heights once flowing water landed (#516). Rivers and lakes now hold water above
  the sea; the sea stays at 47.
- Each column has a water level (`Column.water`): the highest block holding water. Generation fills water up to it,
  so one rule serves the sea, rivers and lakes. Default `SEA`.
- The level comes from a smooth lower envelope of the land (`terrain::envelope`: lowest `coarse_height` in a 3 x 3
  block of 48-block grid points, blended): `level_at` = sea + max(0, 0.6 x (envelope - sea) - 3). Under the envelope
  means the land beside the water is higher, so water stays in its banks without any neighbour search. Rejected: a
  level that follows the local ground (steps across the channel), and a level traced downstream (not a pure function
  of the column, breaks load-order independence).
- A river reads its level on its middle line (one Newton step on the river field), so it is flat across the channel
  and changes only along it. Water tops are rounded to steps of 2 blocks over the sea (`WATER_STEP`): flat runs and
  2-block falls instead of a 1-block step every few blocks. Measured on seeds 7, 2026, 1 over 2000 x 2000 blocks:
  every exposed water face is 1 or 2 blocks; under 1 in 10 wet columns above the sea touches a fall.
- Each fall gets flowing water on its lower side (full blocks with a half block on top). Generated water is not woken
  at load, so the falls stay as generated until a player edits beside them; then the fluid sim takes over.
- Lakes left `base_parts` (and so `coarse_height`): each sinks to 4 under its own flat level (the lowest level at its
  centre and 8 rim points). They now occur in the hills too, decided once per lake at its centre (none high in the
  ranges, few in dry country). Trails keep their ground through a lake. The plan's trail search now checks the middle
  of each step for water (a route could cut a narrow inlet once lakes left `coarse_height`); about 25 ms more per plan.
- Landmarks keep dry ground: river water within a landmark's blend settles 2 under its ground.
