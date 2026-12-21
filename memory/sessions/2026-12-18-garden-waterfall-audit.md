# Garden waterfall audit (18 Dec 2026)

## Made
- Found the causes of Nate's broken falls: (1) `underside` cut a static water shaft in the rim rock that hung with no source and ended in air; (2) river steps in the mountains were source blocks over air (floating cubes), with 1-block steps that no fluid rule can settle; (3) the aqueduct's 1-block steps and its spill were sources over air; (4) the Garden world builder threw away everything over open void and below a column's `bottom`, so fills and falls off the edge never reached the world.
- `garden_water.rs`: `settle()` turns every step into a settled fall (flowing_water_7 on top, 8 below, pool at the foot); rivers step by 2 or more only; the aqueduct is a water column in the network (steps of 2, spill is a real fall, opens seamlessly out of its lake); each rim stream now runs to the island's edge and water falls off as a column to y 0 with a spread pad (`tails`); `seal()` walls every bank and plugs gaps beside structures; lakes on a levee and ground dug under thin coast are filled solid.
- `underside.rs`: removed the rock water shaft. `thinway::dimension_blocks`: asks the overlay for void columns and fill under `bottom`.
- Tools: `gardenwaterscan` (runs the real fluid rules over the water; `ISLAND=1` for the whole island), `gardenslice`, `gardennear`. Rule 30 in docs/world/PLACEMENT.md.

## Verified
- `unsettled()` (terrane_core::fluid run over every generated water cell) returns 0; the slow whole-island version (`--ignored`) also 0, layout ponds and ditches included. All orvale_core tests pass.
- snap.sh before and after in /mnt/project-files/garden-waterfalls/{before,after}: cascade, aqueduct spill, rim fall. Cascade is continuous with a pool at each foot; the rim fall runs off the island and down to the floor pad.

## Not verified
- Not seen on a real GPU or live (water never ticks at load, so the first edit near a fall is the test). Camera views from outside the island render upside down in snap.sh (not looked into). The 32-block aqueduct spill into the orchard lake is one block wide.

## Next
- A GPU look; mist/spray fx at the floor pad are not generated (the pad sits at y 0, far below the island).

## Also
- The new rim streams take a few old-oak sites at the coast (`the_coast_is_wild_and_has_old_oaks` fell to 24 of 25). Fixed by a second sweep of candidate sites in `trees.rs` (other hash), not by loosening the test.
