# Gameplay core: data model and interpretations

Status: Decided (working assumptions for the first build; the balance pass tunes numbers).

## Decisions
- **Where it lives.** `crates/orvale/src/gameplay/`, a module inside the existing game crate. `crates/orvale` already
  exists (version, settings, sprites, theme), so no new crate. It depends only on `terrane_core`, which keeps
  the engine free of game names.
- **Content is data.** `gameplay/data.rs` holds const tables: materials, stats, items, prefixes, yields. A new
  stat, item or prefix is a row, as long as its effects already exist. A new effect kind is a variant in
  `effect::Effect` plus a line in `Modifiers::apply` or the pipeline.
- **Starter set only.** Six stats (Grain, Knot, Hardness, Padding, Ruby, Sapphire), three items (Oak Axe, Hearth Cloak,
  Seedling Charm), two prefixes (Swift, Keen), four materials. The design doc's 50 stats and 9 prefixes drop in later.
- **Stat levels: 0 is untrained.** Level L needs 40 × L² XP, so level 1 starts at 40 XP. An untrained stat gives no bonus.
  (First draft started stats at level 1, which gave Ruby and Sapphire bonuses on a fresh profile.)
- **Knot is an upgrade, not a roll on every press.** A Good press becomes Perfect with the stat's chance. Miss stays
  Miss, so timing still matters. Auto-press always lands Good and never upgrades.
- **Swift is action speed, not power.** The prefix table says "+15% action speed". The design's worked example says
  "4 × 1.25 = 5.0", which does not match +15% and is not used. Swift leaves press power alone; each press takes less time.
- **Streak counts the current press.** A Perfect adds its own 5% to its own XP.
- **Perfect yield.** Base ×2, plus Ruby's 2% per level, multiplied: 2 × (1 + 0.02 × level).
- **Probabilistic rounding for yields.** Fractional yields (a Miss gives half) round up or down at random from the seeded
  rng, so the average is right and a run replays from its seed.
- **Pending triggers give no XP.** `TrainedBy::Pending("being hurt")` for Padding until Chill exists.
- **Reforges pick first, then pay.** A bad roll costs nothing. Craft and reforge refuse outright when the cost is short.

## Why
- The design doc is the source for the starter numbers, but its own numbers conflict in one place (Swift). The table's
  definition wins, since it is the more specific statement, and the mismatch is flagged here.
- Data tables let a balance pass edit numbers without touching logic, and keep each stat's effect next to its text.

## Open
- Whether Swift should also reduce presses (the design example implies it). Settle with a playtest or a
  design edit, then change `Target` for the prefix.
- Lock on reforge, the Chill meter, Rest and the hearth, tier unlocks, the Annual streak hook, and the other 41 stats
  are not built.
- The prefix table's "Boosts" column names a stat (Grain for Swift, Knot for Keen) while the effect column names an
  action speed or chance. Implemented from the effect column.

## Revisit when
- The design doc's stat list is final (PR 95 merged): add the remaining rows.
- A balance pass changes the XP curve, the yields or the Knot rule.
