# Flowing water creeps in waves and runs toward drops (12 Dec 2026)

Status: Decided (amends 2026-12-07-flowing-water.md and 2026-12-07-fluid-pours-down.md)

- Nate (12 Dec): a poured bucket should keep its source and flow out smoothly toward the lowest ground, not appear
  finished.
- The app runs the fluid in waves, one every `fluid::STEP_SECS` = 0.25 s (Minecraft's pace). Tests and tools still
  `settle`; the settled state is the same.
- Water resting on something feeds only the sides with the shortest way to a drop within `fluid::REACH` = 4 cells, as in
  Minecraft; with none in reach it spreads every way. The rule reads only solids and sources, so the settled state is
  still one fixed point, independent of edit order. Generated rivers stay a fixed point (`tests/river_fluid.rs`).
