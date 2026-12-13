# 2026-12-13 Door and bed names

## Made
- `variants::family_key` now reads `<wood>_door_1..7` and `<colour>_bed_1..7` as the door or bed, so no shape number shows in a name.
- Test `every_variant_names_an_item`: every block that is not an item resolves by name to one that is (stairs, slabs, doors, beds, chests, logs, lantern, anvil, furnace, tilled dirt). It found the door and bed gaps.
- Nate's screenshots ("Thatch Stair North/West" on the hotbar toast) were taken before #1173 merged; the stair names were already fixed there.

## Verified (how)
- `cargo test -p orvale_core variants` (6 pass).

## Not verified
- Not seen in a running game.

## Next
- Fences and panes are already one id each. New: walls, trapdoors, signs (separate PRs).
