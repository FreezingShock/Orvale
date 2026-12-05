# Gameplay core: stats, actions, gear, reforges, bag and hotbar

## Made
- `crates/orvale/src/gameplay/`, a pure-logic module (no graphics, no clock, seeded rng only):
  - `action.rs`: the six actions, the timing judge (±3 px Perfect, ±9 px Good), the Perfect streak (+5% XP each, cap +50%).
  - `stat.rs`: the eight families, stat definitions, XP curve (level L = 40 × L² XP; 0 is untrained).
  - `effect.rs`: `Effect` (scaling, flat, gear levels, every-Nth-press hook) and `Modifiers`.
  - `item.rs`: materials, gear layers (tool, armour, accessory), `Gear`, crafting.
  - `reforge.rs`: prefixes, tiers, weighted roll, reforge (cost paid after the pick).
  - `inventory.rs`: bag (materials stack to 99, all-or-nothing adds and takes), hotbar.
  - `pipeline.rs`: `derive` — stat levels (XP plus gear), stat effects, gear effects, tool power, multipliers.
  - `profile.rs`: `Profile` with `press`, `equip`, and `set_level`.
  - `data.rs`: the starter tables.
- `crates/orvale/src/lib.rs`: `pub mod gameplay;`.
- Decision: `memory/decisions/2026/2026-12-03-gameplay-core-model.md`.

## Verified
- `cargo test -p orvale --offline`: 84 passed, 0 failed after the review pass (run on Linux, rustc 1.97).
- Oak chain, as a test (`oak_chain_from_bare_hands_to_swift_axe`): bare hands fell a 24 HP oak in 22 presses (1.0 × 1.10 Grain);
  an Oak Axe (power 4 × 1.10 = 4.4) in 6; reforge roll 0 gives Swift, action speed 1.15, power unchanged.
- Other tests cover the timing bands, streak build and reset, the 50% Knot upgrade over 10,000 presses,
  auto-press never Perfect, Miss halving yield, the Seedling Charm firing on every 10th chop, a failed craft or
  reforge taking nothing, the hotbar, and data integrity (unique keys, every recipe and yield naming a real material).
- `cargo fmt` clean for the new files. Clippy: no warnings in `gameplay/` after the `is_multiple_of` fix.

## Review pass (same PR, second commit)
- Bug, fixed: `take_all` checked each cost line alone, so a recipe that named one key twice could take part of
  it and then fail. It now checks the total per key. Test: `take_all_checks_a_repeated_key_as_one_total`.
- Bug, fixed: `craft` refused a full bag even when the recipe empties a slot for the gear. It now works on a
  copy and commits only on success. Tests: `craft_may_reuse_a_slot_its_recipe_empties`,
  `craft_needs_a_slot_the_recipe_does_not_free`.
- Hardening: bag room is summed in `u64`; the stat-level sum from gear uses `saturating_add`.
- Added tests: stack top-up order (`adds_top_up_partial_stacks_before_opening_a_new_slot`), hotbar pointing at an
  emptied slot, and reforge rolls matching weights (Swift about 54% of tool rolls).
- Corrected a test comment that claimed Swift makes presses faster. No press-time model exists.

## Not verified
- Windows and Mac builds: not run here. The code uses only `std`, so both should build, but CI decides.
- Nothing is wired into `terrane_app`. There is no HUD, so no screenshot. This thread does not touch `main.rs`.
- Balance: the XP curve, yields, chances and Swift's value are placeholders.

## Not built (named so the next thread starts here)
- Lock on reforge; Chill; Rest and the hearth; tier unlocks; the Annual streak; 41 of the 50 stats; 7 of the 9 prefixes;
  unequip; the armour set bonus.
- Swift: the design example says it saves a press, and the prefix table says it adds speed. Code follows the table.
- `Derived::action_speed` is computed but nothing reads it yet. No press-time model exists, so Swift saves no seconds in
  the game today. The "time per tree" idea in the design doc needs that model first.

## Next
- Wire `Profile` into the HUD and the press loop (a thread that owns `terrane_app`), once the design PR (#95) has merged.
- Add the remaining stats as rows in `data.rs`, family by family, with the effects they need.
