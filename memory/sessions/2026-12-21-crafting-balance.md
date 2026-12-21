# Crafting and progression balance check (21 Dec 2026)

## Made
- Dye recipes for all 16 stained glass colours (8 glass + 1 dye makes 8). No recipe made them, so the cubes and
  their panes could not be had in survival.

## Verified
- A throwaway reachability and timing walk over the block, drop, trade, smelt and recipe tables (not committed).
- `cargo test --release -p orvale_core`: 1552 passed (includes the new `every_stained_glass_is_dyed_from_glass`).

## Not verified
- The new rows were not seen in the Recipe Book, and no timing was checked in the running game.

## Next
Waiting on Nate (numbers and pacing, not changed here):
- Sunbrass and every tier above need gold ingots, and the only source is the Smelter's "Familiar" trade.
- Emerald and gold bars have no source (mining world): Verdant set, Seer's Eye, Starlit Eye, Moss Tortoise,
  both spyglasses.
- Ember collection tiers need about 50,000 kills at the top (2% drop); raw mutton's top tier is about 370 hours.
- Skill pages for Mining, Foraging, Enchanting, Carpentry, Farming and Fishing list unlocks that do not exist.
- Carpentry has no XP source.

## Lessons
- items: a block can ship with no way to make it.
