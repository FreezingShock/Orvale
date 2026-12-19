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
