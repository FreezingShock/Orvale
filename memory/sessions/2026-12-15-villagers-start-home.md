# Villagers start at home (15 Dec 2026)

## Made
- sim::populate puts each villager beside a house job block with that trade and a bed; waits up to 6 s for blocks to load; 40-120 s homebody time with roam 3.

## Verified (and how)
- Test a_new_village_starts_at_home_employed_and_bedded; villager tests pass; headless capture shows a Smelter and a Carpenter at their house at start.

## Not verified
- GPU look; whether every house job block from the house rebuild is indoors-reachable.

## Next
- PC look at a fresh world at dawn.
