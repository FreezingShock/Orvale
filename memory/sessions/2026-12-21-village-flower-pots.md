# Village flower pots (21 Dec 2026)
## Made
- `village/pots.rs`: one palette (14 sunset-leaning potted plants), picked per seed and cell.
- Houses (`village/detail.rs`): pots on the ground under front windows (75%), and by a cottage door on the side its barrel/hay bale does not use. Not at smithies, towers or barns.
- Plaza (`village/plaza.rs`): a pot on each garden wall top midway between lanterns (`wall_pot`).
## Verified
- `cargo test -p orvale_core --release village` passes (compiles; windows, lanterns, plaza tests).
## Not verified
- No GPU look, no screenshot, no load bench. Pots add two props per cell; count is small (about 1 per 2 blocks of wall). Seed 7 plaza is at (-95,16); capture presets miss it.
- Wall pots on curved walls rely on the lamp arc rule; spacing there is unchecked by eye.
## Next
- PC capture of seed 7 plaza and houses; bench load before/after.
