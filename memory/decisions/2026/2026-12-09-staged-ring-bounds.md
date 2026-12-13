# Ring bounds follow the chunks, level by level

Status: Superseded by memory/decisions/2026-12-13-coverage-masks.md (13 Dec 2026); kept behind `TERRANE_COVER=off`. Was: Decided (9 Dec 2026, render audit thread; changes the jump rule of 2026-12-07 and the build order of 2026-11-30 after the first view).

## Decision
- The world thread sends ring bounds per level, and a level moves to its new footprint only when its own chunks and those of the next coarser level are on screen (`lod::staged`). Until then the render side keeps the old footprint, so the crossfade never discards a coarse chunk before the fine one that replaces it is drawn.
- A stale chunk (left the selection, still drawn) is dropped only when nothing queued or in flight covers it and `lod::drawn_under` says the shown bounds no longer ask for it.
- A jump (drop all stale, send bounds now) needs a single camera message that moves 96 blocks or more, i.e. a teleport. Fast flight is not a jump.
- After the first view is on screen the build order is `lod::urgency_order`: ground no chunk draws yet first, then distance in a chunk's own sizes. The first view still builds nearest-first so a new world grows outwards.
- Housekeeping runs every pass of the world loop, not only when no batch is in flight.
- Coarse columns (level 2 up) take the lowest water of the wet columns in their 3 x 3 window, not the highest.

**Why:** the model in `tests/stream_flight.rs` (selection, queue, staged bounds, `lod::keep`) shows 77% of ground points in holes in a 300 blocks/s flight at 400 chunks/s with the old rules and 0% with these. Nate's report of holes, grey chunk walls and horizon voids had the same signature.
**How to apply:** a change to ring bounds, stale handling or build order must keep `staged_bounds_and_urgent_order_keep_the_ground_drawn` passing. Not seen on a real GPU yet.
