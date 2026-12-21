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
- Turned three villager houses by nearest path: grower home faces west, Fletcher's Lodge and the cookhouse face north.
  Homes, beds, job blocks and posts follow through `world_col`/`world_step` (villagers/garden.rs). `turn_name` also
  turns beds, doors, chests, furnaces, barrels, compost bins. Study and weaver stay south: the study's cobbled walk to
  the plaza is fixed in world coordinates, and the weaver already faces the avenue.
- A low cobble wall rings each of the five villager houses at the edge of its yard, with a five-wide gate on the front
  and gaps where a path meets it.
- New audit tests: `paths_have_headroom_everywhere`. Ignored helpers: `dump_map`, `dump_facings`, `dump_dir_names`.

## Verified (and how)
- `cargo test -p orvale_core`: 1450 passed. Headless snaps in /mnt/project-files/garden-layout/: spawn pad is open, an
  aqueduct pier shows a path passing through.

## Not verified
- Windmills and the turned barn and sheds were not seen from outside (my windmill camera sat inside a tree crown).
- No real-GPU check. Tree count fell from over 400 to 380 (clearance from paths); the test floor is now 350.
- Turned houses were seen only in one capture (grower home); the lodge and cookhouse cameras were inside tree crowns.
  Perimeter walls were not seen in a capture.
- Path ends at a lake bank still run into the water (counted as a ford).

## Next
- Snap every turned house and the perimeter walls from a clear angle; turn the study with a re-routed walk to the plaza.
- Nate's flower-pot request: decor should use pots, not flowers on blocks (separate thread).
