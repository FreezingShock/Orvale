# Stats, skills and the button line (game rules)

## Purpose

How the player grows. Two systems exist in `crates/orvale`, and you must know which is live before you touch either:

1. **The button line** (`orvale::buttons`): six skill buttons on a pad beside the spawn landmark. Each press gains the
   button's stat and spends the stat of the button before it in a chain. It is wired into the running game.
2. **The press model** (`orvale::gameplay`): stat XP levels, six core actions (`Action`), eight stat families (`Family`),
   press counts, streaks, and the stat pipeline. It is wired into the Pack, the HUD and the player save.

The live stat design is "stats grouped by skill", decided on 5 Dec 2026 (`memory/decisions/2026-12-05-skill-stat-model.md`).
Read that decision before you change either system. The `gameplay` module doc still points at
`docs/game/STAT_GEAR_LOOP.md`, a file that is not in the repository. Treat that reference as stale.

## Key files and entry points

Button line (`crates/orvale/src/buttons/`):
- `mod.rs` (about 610 lines): `Skill` (six: General, Farming, Foraging, Mining, Combat, Fishing), `feeder(self)` (the chain:
  General feeds Farming, which feeds Foraging, then Mining, Combat and Fishing), `Stat` (six, one per skill), `Attribute`
  (Health, Speed, Strength, Defense, Luck, Reach; separate, from gear and level, never changed by buttons), `ButtonDef`,
  `BASE` (the six definitions), `Ledger` (`stat`, `apply`, `skill_level`), `Presser` (`ready`, `try_press`), `Inputs`
  (`target`, `press`), `Outcome` (`Pressed`, `TooPoor`, `Cooling`). `COOLDOWN` = 0.25 seconds, shared by every button
  and every input.
- `layout.rs`: where the pad stands (east of the spawn plaza, six buttons in a row along +x): `ground`, `block`,
  `standing`, `aimed`, `model_centre`, `plate_centre`, `hit_box`. Used by the village builder too.
- `look.rs`: the fine-voxel models and the idle, press and hover animation (`pose`).
- `save.rs`: the ledger on disk, `buttons/<seed>.txt` in the config folder, `key=value` lines.

Wiring: `crates/terrane_app/src/app/character.rs` (`draw_buttons`, the window's button state, the click latch, the press
clock) calls `orvale::buttons`. `crates/orvale/src/village.rs` places the pad's blocks (`layout::block`, `layout::ground`).

Press model (`crates/orvale/src/gameplay/`):
- `stat.rs`: `Family` (eight), `TrainedBy`, `StatDef`, `xp_for_level`, `level_from_xp`.
- `action.rs`: `Action` (six core actions, each trains a family), `judge_offset` (the timing judge: Perfect and other
  grades), `Judge`, `Streak` (`from_count`, `record`, `count`).
- `pipeline.rs`: `stat_levels(profile)` and `derive(profile)` (the numbers the game uses: press power, action speed,
  Perfect chances, XP bonus). Nothing cached; recomputed when asked.
- `effect.rs`: effects as data. `Modifiers::apply` gathers the numeric ones.
- `profile.rs`: `Profile` (stat XP, press counts, streak, inventory, equipment, hotbar). `press(...)`, `equip`, `derived`,
  `restore_progress`, `set_level`.
- `reforge.rs`: prefixes and reforges (pay a cost, reroll one prefix by weight).
- `data.rs`: the starter content as `const` tables (materials, stats, items, prefixes, yields). Numbers are placeholders
  for the balance pass.

## Data flow

Button line: a press (right-click, held click, step on a plate, or stand on it) -> `Presser::try_press` (cooldown check)
-> `Ledger::apply` (feeder stat paid, this stat gained, skill XP and press count up) -> `Outcome` -> the window draws the
float text and the animation, and the ledger is saved.
Press model: a block break or an action press -> `Profile::press` -> XP to the family (`stat_xp`) and presses to the
action -> `pipeline::derive` gives the numbers used in play.

## Invariants and gotchas

- A press you cannot pay for changes nothing (`TooPoor`). Keep it that way.
- The cooldown is shared by every input. One press per 0.25 seconds in total.
- Button stats and attributes are separate lists. Buttons never change attributes.
- Stat keys (`chop`, `grain`) are stable strings in saves. Adding a stat never shifts an old save.
- Recipes need ingredients that drop in play (PITFALLS, "Code"). A recipe with no source is not real.
- The press model's eight families and the button line's six skills do not agree yet. Settle this with the coordinator
  before you tune tiers or add a stat. Note the mismatch in your PR if you touch either.
- The button line is the live game for this decision; the press model's data numbers are placeholders.
- Buttons count in the digest baseline (decision 2026-12-05): the pad changed the spawn village.

## Performance mechanisms and toggles

- Both systems are small, pure, and do not run per voxel. `derive` is recomputed on demand, which is cheap at this size.
- `buttons::layout` tests the pad by box (`hit_box`) rather than by mesh.

## How to test

- `cargo test --release -p orvale`: the button ledger, the chain, the cooldown, the levels and the pipeline have tests in
  their modules (`grep -rn "#\[test\]" crates/orvale/src/buttons crates/orvale/src/gameplay`).
- Digests: `cargo run --release -p orvale --bin digest` (the pad is in the world).
- Look: `button_line`, `button_plaza` and `button_close` in the presets; the hub's skill pages
  (`docs/game/HEARTHBOOK.md`).

## Related decisions

- `memory/decisions/2026-12-05-skill-stat-model.md`: the live stat model, grouped by skill.
- `memory/decisions/2026-12-04-button-line.md`: the button line at the hub (status not set in the file).
- `memory/decisions/2026-12-03-gameplay-core-model.md`: the press model's data and interpretations.
- `memory/decisions/2026-12-05-digest-baseline-buttons.md`
- `memory/decisions/2026-12-05-content-catalog.md`
- `docs/plans/skill-stats.md` (the 6-skill plan) and `docs/plans/systems-mechanics.md` (open conflict D1 on the stat catalogue).
