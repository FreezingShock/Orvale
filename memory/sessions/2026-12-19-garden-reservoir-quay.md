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
