# 2026-12-13 Compass, Bell and bag room

## Made
- Two new talisman families with models: Compass (copper, silver, gold; Speed, Magic Find, Reach) and Warding Bell (Ward, Defense, Health). Recipes on rank I only (iron ingot, gem dust).
- The Talismans bag grows with Enchanting: `talisman::room_for(level)` = 12 + 3 per ten levels (27 at 50). `Profile::sync_talisman_room` runs on insert and when the Talismans page draws; the bag never shrinks.

## Verified
- `cargo test -p orvale_core --lib` (991 pass). Models seen only in a CPU voxel preview.

## Not verified
- The app crate does not compile in the cloud container (no ALSA headers): the one-line sync call in `orvale_game/src/menu/book/talismans.rs` is unbuilt until CI. In-game look and the bag page.

## Next
- Rank II and III sources (they have no recipes, like the other upper ranks); more families per skill.
