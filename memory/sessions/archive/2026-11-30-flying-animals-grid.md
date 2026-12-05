# 2026-11-30: flying animals on a 1/20 grid, greedy sprite meshes (thread `claude/project-thread-ysa5ds`)

## Made
- `crates/terrane_core/src/fine.rs`: `mesh_greedy`, which merges coplanar faces of one colour and direction into
  rectangles. `Library::add` now bakes with it (full and half detail). `mesh` is unchanged.
- `crates/terrane_core/tests/fine.rs`: three tests. Greedy covers exactly the unit faces of `mesh` (four shapes,
  checked cell by cell); a solid 10-cube is 36 vertices, not 3600; colours never merge across a boundary.
- `crates/orvale/src/sprites.rs`: `Canvas` takes a grid. `Sprite` carries its `grid`. Six new flying-animal
  templates on the 1/20 grid: `bird_flap_up/down` (songbird, wings spread along z), `bat_flap_up/down` (violet
  membrane, scalloped trailing edge, large ears, gold eyes, no feathers), `butterfly_up/down` (replaces the old
  10-grid `butterfly`). Ids are appended, so the 35 earlier ids are unchanged. Total 41 templates.
- `crates/orvale/src/bin/spritesheet.rs`: uses each sprite's own grid.
- `crates/orvale/src/bin/spritebench.rs` (new): naive vs greedy vertices and build time per template, and the library
  build.
- `memory/decisions/2026/2026-11-30-flying-grid-twentieth.md`.

## Verified
- `cargo test --release -p terrane_core`: all pass (including the 3 new greedy tests and the budget test).
- `cargo test --release -p orvale`: 12 pass (tests now use each sprite's own grid; the count is 41; flying
  sprites are exempt from the ground check).
- `cargo fmt --all`: clean. Clippy: no new warnings from the changed code (the 5 in `sprites.rs` and 2 elsewhere are
  older lines).
- `cargo run --release -p orvale --bin spritebench` (Linux container): total 57,684 naive vertices vs 53,670 greedy
  (1.07x). Flying sprites: 1,956 to 3,810 greedy vertices each, well under the 6,000 budget. Library build 4.3 ms.
  Greedy costs about 4x more CPU per sprite to build (about 25 us vs 8 us), once, at start-up.
- Before and after sprite sheets rendered offline (software renderer, the same one as the earlier sprite thread).
  I looked at the flying row myself. Bird reads as a songbird in flight, bat is clearly different (violet wings,
  ears), butterflies read as butterflies. Images are in `/mnt/project-files/sprites/flying/`.

## Not verified
- Nothing is drawn in the game. `terrane_app` does not create a `PropLayer` yet (waits for the `main.rs` split), so
  no flying animal, and no ground sprite, appears in the game or in `capture` yet. No GPU here, so no frame time.
- No before and after capture from the game, so no screenshot of the look in the world.
- Flap animation is not played: the two poses exist as separate prop ids, but nothing alternates them yet.
- Greedy merging gains only 7%: the per-voxel brightness jitter in `Canvas::done` breaks most merges. Whether to
  drop the jitter for merging is a look decision for Nate.
- Not built on Windows or Mac; CI covers that.

## Not done (from the brief)
- Frustum culling, billboard impostors for far critters, rayon background baking, compact bitmask storage. These are
  in `terrane_props` or `terrane_app`, and need the wiring first.
- Leaves: out of this PR by agreement (S4 is another thread).

## Next
1. Wire `PropLayer` in `main.rs` after the split, then capture a flying-animal preset.
2. Decide whether to drop per-voxel jitter for flying animals so greedy merging pays off.
3. Frustum culling and billboard far LOD in `terrane_props`.
