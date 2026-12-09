# Paths look natural (8 Dec 2026)

## Made
- New engine file `crates/terrane_core/src/trail.rs`: trail width now swings 60% to 140% of the old average along the
  route (slow noise), and the edge fades over 4 blocks: path core (inside 45% of half width), then a mix of path,
  coarse dirt (`Block::Dirt`) and grass, dithered by per-block noise blended with a 2-block noise field.
- `terrain.rs`: old `trail_half_width` replaced by `trail::cover`; `Surface` gains `trail_coarse`; coarse columns skip
  trees like the path does. Minimal hooks only (terrain-refine thread owns the file, PR #671 open).
- `plan.rs`: route build rounds corners with two Chaikin passes (`chaikin`). Steep fallback (switchback) routes are not
  rounded, so their grade cap holds. Endpoints stay on the landmarks.
- `salt.rs`: TRAIL_WIDTH 0x79, TRAIL_EDGE 0x7A, TRAIL_EDGE_CLUMP 0x7B. `gencache.rs`: trail.rs added to SOURCES, so
  old cached chunks are regenerated.

## Verified
- `cargo test --release -p terrane_core`: 250 passed, 0 failed (includes boundary guard and gencache version hash).
- New unit tests in trail.rs: core is path, far is grass, the fade mixes all three covers, deterministic, width varies.
- Top-down views at 1 block per pixel, seed 7, mid-route on the spawn to ElderTree trail: before and after pictures in
  /mnt/project-files/paths-natural/ (before_mid_seed7.png, after_mid_seed7.png). Judged by eye: corners round, width
  varies, edge is a dirt fringe, not a line.
- Gen cost, `bench` level 3 (seed 7, 4-core cloud box, same session): before 1.20 to 1.23 ms/chunk, after 1.19 to
  1.25 ms/chunk. Within noise. Seed 2026 bench after: not compared against base.

## Not verified
- Ground-level (first-person) captures: not taken yet. Headless only, and GPU look unchecked.
- Seeds other than 7 for the visuals; river crossings and cliff cases not looked at.
- World changes: trails differ from before, so digests for seeds 7, 2026, 1 change. Not re-baselined in this PR.
- Stairs and slabs for steep trail parts: not done (waits on stairs).

## Next
- Ground-level captures on several seeds, aerial plus eye height.
- Check trail behaviour at river fords and cliffs on a seed that has them.
- Corner smoothing only on the route's shared joints; village gate hook from the village thread still to rebase.
