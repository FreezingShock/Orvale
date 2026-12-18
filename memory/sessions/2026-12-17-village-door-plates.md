# Village door plates (2026-12-17)
## Made
`village.rs::house_state`: a pressure plate of the village's wood in the cell in front of and behind every house door (not the smithy, which has no door), only where no block already stands. Test `a_house_door_has_a_plate_of_the_village_wood_on_each_side`. The villager walk test now registers the model table first, since model blocks (plates, beds) only read as walk-through once it is registered.
## Verified
`cargo test --release -p terrane_core -p orvale_core` passes (includes villagers reaching every bed and job block with the plates in place).
## Not seen
No screenshot of a village door: the headless capture presets (`house_cottage_out`, a new door view I tried) did not find the houses at their old coordinates after the plaza overhaul, so the plates are checked by test only. Not run on a real GPU.
## Next
Stone plates for the smithy if it ever gets a door or gate. A look at the plates in a real village on the PC.
