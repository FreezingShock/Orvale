# Garden layout and walkability (21 Dec 2026)

## Made
- Removed the oak notice board (two fence posts and a plank sign) east of the spawn.
- Walls and fences: a field only walls its edge when its id is lower than every neighbour's (`owns_boundary`), so two
  fields facing each other across a path no longer both build a wall. One perimeter line per boundary.
- Paths keep two blocks of headroom (new `is_walkway`): the aqueduct leaves a three-block opening through piers where a
  path passes, `garden_water::overlay` carves bank fill over a path (never next to water, so it stays settled), trees
  keep one block off paths and are arched over them, building eaves are cut over a path.
- Windmills (4), the west barn and both sheds now face the nearest path. New `garden_layout/rotate.rs` turns a
  south-facing building (offsets, stairs incl. `_top`, ladders, logs). `Building.face` holds the facing; the door test is
  facing-aware.
- New audit tests: `paths_have_headroom_everywhere`. Ignored helpers: `dump_map`, `dump_facings`, `dump_dir_names`.

## Verified (and how)
- `cargo test -p orvale_core`: 1450 passed. Headless snaps in /mnt/project-files/garden-layout/: spawn pad is open, an
  aqueduct pier shows a path passing through.

## Not verified
- Windmills and the turned barn and sheds were not seen from outside (my windmill camera sat inside a tree crown).
- No real-GPU check. Tree count fell from over 400 to 380 (clearance from paths); the test floor is now 350.
- Villager houses (study, cookhouse, weaver, fletcher, grower home) were NOT turned: their beds, stations and posts are
  absolute coordinates. Their facings by nearest path: cookhouse N, weaver S, fletcher N, grower W, study N.
- Walls are one line per field boundary, not a ring round each house; a house-perimeter wall is not built.
- Path ends at a lake bank still run into the water (counted as a ford).

## Next
- Turn the villager houses (needs their coordinates turned with them), add house perimeter walls, snap each turned mill.
- Nate's flower-pot request: decor should use pots, not flowers on blocks (separate thread).
