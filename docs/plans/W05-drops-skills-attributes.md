# W05: Drops carry skills and attributes

Wave 2. Goal: a dropped item says which skill and which attribute it belongs to, and the drop rolls the attribute from
its rarity. This is the "skills and attributes in drops" item in the roadmap.

## Owns
- `crates/orvale/src/gameplay/loot.rs`
- `crates/orvale/src/gameplay/rarity.rs`
- `crates/orvale/src/gameplay/stat.rs`
- `crates/orvale/src/gameplay/item.rs`

## Read first
`docs/game/BUTTONS.md` (the "Stats and attributes" section: buttons never change attributes), `docs/game/GAME.md`,
`memory/decisions/2026-12-03-stat-gear-loop.md`.

## Steps
1. Read `loot.rs` and `rarity.rs`. Write down how a drop is rolled now and which fields exist. Put it in the session log.
2. Add one field to each drop's table row: `skill` (one of the six button skills) and `attribute` (one of the attributes in
   `buttons::Attribute`, or none). Use the table form already in the file.
3. Rarity sets how many attribute points a drop has: common 0, uncommon 1, rare 2. Put the table in `rarity.rs`, not in code.
4. Tests in `loot.rs`: every drop names a real skill; a common drop has no attribute; the roll is deterministic for a seed
   (use the existing `rng.rs`).
5. Do not change any button rule. Do not write the tooltip here. The tooltip is W06's (`hud/tip.rs`). Expose a function
   `drop_summary(item) -> (skill, attribute, points)` for W06 to call.

## Tests
- `cargo test --release -p orvale gameplay`

## Capture
None in this PR. W06 checks the tooltip.

## Done when
Every drop has a skill. The rarity table is in one file. `drop_summary` has tests.

## Not in scope
Gear reforges and the Oak chain (W13). Stat levels (the stat and gear design, #95).
