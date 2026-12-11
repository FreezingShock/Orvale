# 7 Dec 2026: Terrain overhaul part 2, vegetation that reads the ground

## Made
- `terrain.rs` tree density: forest, autumn and pine woods get glades (`salt::GLADE`, about 60-block clearings);
  open plains keep only a light scatter (meadow base 0.16 falls to 0.05 where the plains style is full), so meadows
  read as open country between groves; every stand thins on slopes (half at slope 2.5) and stops at a tree line
  (95 to 135 blocks over the sea); low banks (1 to 5 over the sea, not sand) within 5 blocks of water get a fringe
  of trees (gallery woods along rivers and lakes).
- `tree.rs` `choose`: broadleaf country turns to spruce uphill (from about 48 blocks over the sea, mostly spruce by 85);
  willows lean over low banks in meadow, autumn and steppe.
- Builds on #514 (landforms and rivers).

## Verified (and how)
- `cargo test --release -p terrane_core` and `-p orvale_core`: all pass. `cargo fmt --check` clean.
- `bench 7` on the 4-core box with a capture running alongside (noisy): 5.2 to 5.4 s here vs 4.9 to 5.3 s on main;
  leaf quads (fancy) 1.83 M vs 1.95 M, fewer trees on slopes and in glades. Read as no measurable change.
- Top-down density maps before and after: `/mnt/project-files/worldgen/vegetation_before_after.png`.

## Not verified
- Not seen on a GPU or in a camera capture yet.
- The bank fringe uses the shore search (`water_within`), only for columns 1 to 5 blocks over the sea.

## Next
- Tree size by fertility (needs a field on `tree::Tree`).
- Ground plants (orvale_core `placement.rs`) could follow the same rules: reeds on banks, fewer plants on slopes.
