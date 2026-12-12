# Fix dropped item shadows, stacking and drops (12 Dec 2026)

## Made
- Floating shadow: the glow pool under a drop was drawn at the item's own height (`rest`, which for a thrown item is its
  position in the air). `draw_drops` now draws both the blob and the pool on the real ground (`shadow_y`) under the item,
  and both fade out with the item's height above it (`shadow_fade`). `draw_drop` takes a `fade` argument.
- Drops from a block mined in mid-air (a trunk's upper log, an overhang, a cliff face) used to hover at the mined cell.
  `Hud::broke_n` now takes a `solid` closure, finds the real ground under the cell (`floor_from`) and the drop falls to it
  under gravity (`Drop::fall`). It cannot be picked up or merged until it lands. A scatter that would end inside the
  wall beside the block stays in the block's own column.
- Stacking: `MERGE_RANGE` 1.0 -> 1.6, height tolerance 0.6 -> 1.0 (`MERGE_RISE`), check every 0.1 s instead of 0.2 s.
- Drop tables: new test `only_liquids_and_leaves_ever_give_nothing` (every non-liquid, non-leaf block drops an item). No
  block in the table was missing a drop; the "block does not drop" report matches the mid-air hover (the item stayed up in
  the air where it was mined) and leaves (a sapling one time in four, by design).

## Verified
- `cargo test -p terrane_app --lib hud`: 124 pass. `cargo test -p orvale_core --lib loot`: 11 pass.
- New tests: mid-air break lands on the ground with no shadow while high; thrown item high up has no shadow or pool and a
  landed one has both at the floor; two drops 1.5 blocks apart merge.

## Not verified
- Not seen on a real GPU. `cargo clippy --tests` fails on an old error in `water_fx.rs` (approx TAU), not from this change.

## Next
- GPU check of a break high on a tree trunk and a thrown stack, on the PC.
