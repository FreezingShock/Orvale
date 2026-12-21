# Garden site plan

Owner: the Garden site planner (thread "Improve the Garden's layout and walkability"). New Garden features take their
site from this file. Code: `crates/orvale_core/src/garden_layout/sites.rs` (`SITES`), tested by
`sites_are_clear_of_buildings_water_rock_and_each_other`. Change a box in both places in the same PR.

## Shape of the island
- Spawn and return portal on the south edge, plaza at (0, 192). The avenue winds north from the plaza to the great barn
  on the central green at (0, -12). +x is east, +z is south.
- **Town centre:** the plaza, then the market stall west of the avenue and the festival square east of it, with the trade houses round them
  (grower home, study, cookhouse, weaver, Fletcher's Lodge, south windmill).
- **Farms** fill the sides and the north. Mills, barns, silos and sheds stand among them.

## Reserved sites (centre x, z; half sizes; front)
| Feature | Centre | Half x, z | Box x | Box z | Front |
|---|---|---|---|---|---|
| Market stall (Tobin, PR 1785) | -14, 170 | 6, 6 | -20..-8 | 164..176 | east, onto the avenue |
| Festival square (PR 1784) | 6, 139 | 14, 14 | -8..20 | 125..153 | south |
| Greenhouse + yard (PR 1783) | 54, 110 | 11, 11 | 43..65 | 99..121 | west |
| Orchard | 64, 84 | 12, 10 | 52..76 | 74..94 | west |
| Animal pens (PR 1792, paddock at -60, 92) | -58, 88 | 11, 10 | -69..-47 | 78..98 | south, behind the west barn (-60, 72) |

Inside a box the layout clears crops, verge walls and hedges to turf, and trees keep 4 blocks out. Paths, irrigation
channels and water stay: route round them or keep them. Your feature levels and fills its own box.

## Buildings (in `garden_layout/buildings.rs`, `BUILDINGS`)
- A building's site is a circle of radius `r`, levelled. Its facing is `face` (`rotate.rs`). A door path runs from its
  gate along the facing to the nearest main path (`connectors.rs`).
- Moved 21 Dec: the Fletcher's Lodge, from (-23, 125) to (-45, 115), clear of the festival square and on the
  upper terrace, so no ground rises over its yard.

## Placement rules
- Keep sites `r + 4` from water, other sites and boxes, and off rock.
- Put a site's centre on the higher terrace where a step crosses its circle: the yard then stands proud of the land. A
  centre on the lower tread cuts a levelled bowl into the slope.
- Never put a tree, wall, eave or prop on a path cell's first two blocks (`paths_have_headroom_everywhere`).
- Every tree stands on ground with its roots in it (`tree_roots_reach_the_ground`, `trees_stand_free_of_the_terrain`).
