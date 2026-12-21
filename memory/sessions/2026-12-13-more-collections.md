# 13 Dec 2026: more Collections entries

## Made
- Mining: 11 new collectables: Stone, Dark Stone, Granite, Diorite, Andesite, Slate, Calcite, Glow Stone, Gravel, Sandstone, Clay (21 in all). Each gives +1 at milestone 2 and +1 at milestone 5 of one Mining stat (small on purpose: they apply for real through `mining_mods`).
- Foraging: 7 logs (Birch, Spruce, Maple, Cherry, Acacia, Willow, Palm), Mushroom, Moss Block, and all 16 flowers (Buttercup, Cornflower, Poppy, Rose and the 12 new ones).
- Farming: Wheat, Dirt, Cactus.
- Same 10/40/150/400/1000 counts, +5 Health / +1 Int / +5 Hearth XP as every item. Test that every key is unique and resolves.

## Verified
- `cargo test -p orvale_core --lib`: 1006 passed (Linux, headless). Not seen on a GPU: page now has more slots, check the 7-across layout.

## Not verified
- Whether every new wood (acacia, willow, palm) generates in a world yet; they show greyed until found.
- Skipped on purpose: Bone, Tattered Cloth, Rotting Flesh (bestiary thread), sugarcane and leather (not on main), dyes and carpets (crafted, not gathered), cherry petals and maple litter (stage variants), leaves (drop saplings only).

## Next
- Foraging and Farming stat rewards are display-only until those skills read them (pipeline only reads Mining).
