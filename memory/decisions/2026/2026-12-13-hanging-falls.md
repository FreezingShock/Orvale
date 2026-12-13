# Hanging valleys and tall waterfalls (part 3 of the watershed overhaul)

Status: accepted (Nathan's scope answers, 12 Dec 2026: "a few 4-15 block waterfalls per mountain range").

- A stream joining a river that drains 3x or more nodes, in mountains (mask >= 0.25) or steep dry country (wall >= 1.2)
  with a valley cap >= 11, hangs at 80% of those junctions: its level is lifted 4 to 14 blocks over the river, capped at
  2.5 under its node's ground. The drop is one fall at 80% of the segment.
- Drawn falls are capped at 16 (`gen::FALL_MAX`, was 8): 14 plus the 2-block water step rounding.
- Old worlds change near those junctions (allowed: saves don't matter for now).
