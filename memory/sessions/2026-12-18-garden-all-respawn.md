# Whole Garden map breakable and self-replacing
## Made
- RespawnTable has a fallback rule (`with_fallback`); the Garden table falls back to Instant for every block, with Never rows only for crops (replant at stage 0) and tree logs (sapling regrow). INSTANT_BLOCKS and instant_ids removed.
- Player-placed or changed cells are edits and still never come back.
## Verified
- thinway tests: every block kind the layout makes (sampled over the island, 52 kinds) is breakable and has the expected rule; a real Garden world restores sampled cells with no edit, and a placed block breaks for good. orvale_core lib 1375 pass, terrane_core dimension and boundary tests pass.
## Not verified
- Not seen running. Leaves, doors, beds and candles restore whole on a break (drop, stay).
## Next
- Water is not breakable by hand, so water features are untouched.
