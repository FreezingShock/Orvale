# Garden reservoir quay and weir stairs (19 Dec 2026)

## Made
- `garden_water.rs::quay`: dressed-stone coping (mossy mix) round the hill reservoir where the shore is within 2 of the water level, with posts and lanterns now and then. Run before `aqueduct` so the mouth's gate wins.
- Weir stairs in `aqueduct`: at each step in the water, a gap through the parapet one sample upstream, a flight of cantilevered treads on the outside (one block per block of drop), and a second gap back onto the lower walkway.

## Verified
- `cargo test --release -p orvale_core garden_` passes (74), settle check included. Capture q1.png in /mnt/project-files/garden-aqueduct/ shows the quay and the mouth.

## Not verified
- The stairs have NOT been seen: my capture angles missed the weirs, and rounding along a diagonal course could leave a diagonal gap between treads. Not walked in game, no GPU look. The waterfall (spill) itself was not reworked beyond the boulders; the reservoir's mountain bowl is unchanged.

## Next
- Look at a weir from outside; walk the flight; consider a cascade overflow from the reservoir.

## Round 2
- `Network::weirs` (x, z, upper level, drop) and `Network::spill` expose the stair and outfall sites: weirs (96,-53,166,2), (107,-18,164,3), (115,11,161,2); spill (114,40,159). Capture presets for the GPU check: s1-s6 views in /mnt/project-files/garden-aqueduct/.
- Stair flight seen in s5.png at the second weir (stepped treads down one side); first and third not looked at. Reservoir bowl got a second terrace course (mossy brick) where the slope is gentle.
- Not done: the spill's shape (still a 3-wide fall down the pier face), the bowl's underside/elevation.

## Round 3: the spill as a rocky pool stair
- `garden_water.rs::cascade`: the viaduct's end now drops over up to four rock-walled pools standing in the orchard lake (zigzagged five-wide pools, one-wide lips between, last pool falling into the lake), on a skirt of stepped talus (stone, andesite, mossy brick). Levels come from the aqueduct's end and the lake; pools use the settle rules, so `generated_water_is_settled` covers them. Test `the_spill_is_a_stair_of_rock_pools`.
- Verified: orvale_core garden_ tests (75). Captures c1-c4 in /mnt/project-files/garden-aqueduct/ (c3 from above, c4 from the lake).
- Not verified: GPU look; falls between pools were not seen close up (c1 shows the second pool's lip only from the side); talus clips trees and ground within 6 blocks of the pools.
- Not done: the reservoir bowl's underside and elevation.

## Round 4 (Nate, 19 Dec 05:15 UTC: spill falls straight in, no rocks; aqueduct itself steps down)
- Removed the spill's rock pool stair and its boulders; the viaduct's end falls straight into the orchard lake again. `AQ_DROPS` is now six steps (3,4,4,5,4,5 = 25 blocks), so the viaduct descends in stages and the final fall is 14 blocks, not 29. Weirs (x,z,level,drop): (89,-65,166,3) (102,-48,163,4) (111,-27,159,4) (103,-7,155,5) (115,11,150,4) (119,27,146,5). Spill (114,40) level 141.
- Kept: `pool_stair` (now used only by the reservoir islet): a rock islet with a two-pool spring stair in the top reservoir at (86,-86) start, falling into the lake (i2.png). The skirt now only raises over lake water or within two cells of a pool, so it no longer cuts land or trees.
- Verified: garden_ tests (75) incl. settle check. Captures d1-d3, i1-i2; views in /mnt/project-files/garden-aqueduct/views.txt.
- Not verified: GPU; the islet is a tall blocky tower (about 14 above the lake) and its fall is 5 wide; stairs at the six weirs not walked.

## Round 5 (Nate, 19 Dec 05:27 UTC: "you made it worse": no huge rock at the top; aqueduct has no below, just stone)
- Removed the reservoir islet, `pool_stair`, the reservoir terraces and the spill cascade code. The quay coping and boulders stay.
- Root cause of the solid underside: the overlay filled "water held above old ground" under every water column, so the channel's own columns were stone from the floor to the ground. `Col::span` (set on aqueduct channel columns) stops that fill, so the arches and open pier middles are real (e3.png shows daylight through the viaduct).
- Across each weir the floor/walls reach down to the lower water (`lo`), else the lower water leaked sideways under the higher deck (the settle test caught it).
- Verified: garden_ tests (74), settle check included. Captures e1-e4.
- Not verified: GPU; the mountain-side stretches still hug the slope and stay solid where the ground is within 5 of the deck.
