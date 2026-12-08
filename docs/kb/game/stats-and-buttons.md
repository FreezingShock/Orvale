# Stats, skills and the button line (game rules)

## Purpose

How the player grows. Two systems exist in `crates/orvale_core`. The first is canonical; the second is legacy:

1. **The button line** (`orvale_core::buttons`): **canonical.** Six skill buttons on a pad beside the spawn landmark. Each
   press gains the button's stat and spends the stat of the button before it in a chain. It is wired into the running
   game. The design is "stats grouped by skill" (`docs/plans/skill-stats.md`,
   `memory/decisions/2026/2026-12-05-skill-stat-model.md`).
2. **The press model** (`orvale_core::gameplay`): **legacy, slated for retirement.** Stat XP levels, six core actions
   (`Action`), eight stat families (`Family`), press counts, streaks, and the stat pipeline. It is still wired into the
   Pack, the HUD and the player save, so it stays until those are moved off it. Do not add new stats or tiers to it.

Coordinator decision (5 Dec 2026): the button line with six skills is the stat model. PR #95 (the 50-stat design) is
closed and must not be reopened. The `gameplay` module doc still points at the stat-gear loop doc (removed with PR #95), a file that is
not in the repository. Treat that reference as stale.

## Key files and entry points

Button line (`crates/orvale_core/src/buttons/`):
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
clock) calls `orvale_core::buttons`. `crates/orvale_core/src/village.rs` places the pad's blocks (`layout::block`, `layout::ground`).

Press model (`crates/orvale_core/src/gameplay/`):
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
- Chain boost (decision 2026-12-06): a press gains `Ledger::gain_now`, not the base gain. Each point of the stat one step
  up the line adds a percentage (Grain to Sapphire 100%, Knot to Grain 125%, up to Pearl to Ruby 200%). Fishing gets none.
  Costs never change.
- Button stats and attributes are separate lists. Buttons never change attributes.
- Stat keys (`chop`, `grain`) are stable strings in saves. Adding a stat never shifts an old save.
- Recipes need ingredients that drop in play (`docs/pitfalls/items-and-recipes.md`). A recipe with no source is not real.
- The button line's six skills are the stat model. The press model's eight families are legacy: do not tune them, and do
  not build new stats on them. Retiring them is a separate task; say in the PR which of the two you touch.
- The press model's data numbers are placeholders, and it will be removed when the Pack, HUD and save no longer need it.
- Buttons count in the digest baseline (decision 2026-12-05): the pad changed the spawn village.

## Performance mechanisms and toggles

- Both systems are small, pure, and do not run per voxel. `derive` is recomputed on demand, which is cheap at this size.
- `buttons::layout` tests the pad by box (`hit_box`) rather than by mesh.

## How to test

- `cargo test --release -p orvale_core`: the button ledger, the chain, the cooldown, the levels and the pipeline have tests in
  their modules (`grep -rn "#\[test\]" crates/orvale_core/src/buttons crates/orvale_core/src/gameplay`).
- Digests: `cargo run --release -p orvale_core --bin digest` (the pad is in the world).
- Look: `button_line`, `button_plaza` and `button_close` in the presets; the hub's skill pages
  (`docs/game/HEARTHBOOK.md`).

## Related decisions

- `memory/decisions/2026/2026-12-05-skill-stat-model.md`: the live stat model, grouped by skill.
- `memory/decisions/2026/2026-12-04-button-line.md`: the button line at the hub (status not set in the file).
- `memory/decisions/2026/2026-12-03-gameplay-core-model.md`: the press model's data and interpretations.
- `memory/decisions/2026/2026-12-05-digest-baseline-buttons.md`
- `memory/decisions/2026/2026-12-05-content-catalog.md`
- `docs/plans/skill-stats.md` (the 6-skill plan) and `docs/plans/systems-mechanics.md` (open conflict D1 on the stat catalogue).
