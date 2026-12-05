# Session: plan the skill areas and zones (5 Dec 2026)

## Made
- `docs/plans/skill-areas.md`: planning only, no code. Covers the shared zone and cavity primitives (Z1, Z2), and
  five areas: Foraging tree tiers, Fishing water, Mining caves and the Deepdelve, Combat rings, Farming crop tiers and
  Great Field. Each area gives layout, tiers and gates, resources, look, perf budget, owned files and captures.
- Build order, owned-file collision table, and seven decisions for Nate.

## Verified (and how)
- Read `world-immersion.md`, `systems-mechanics.md`, `TREES.md` (tree limits) and `docs/INDEX.md`.
- `grep -rn -i 'cave|cavern|tunnel'` over `crates/terrane_core/src` and `crates/orvale/src`: no cave code exists.
- `docs/plans/skill-stats.md` checked: not on main at `d73f293`.

## Not verified
- Nothing built, run or rendered. No tests run. No captures.
- Not read: tree planting code, `loot.rs` ore table, world floor height in `terrain.rs`, chunk size, the full `UNIQUE`
  landmark list. The plan marks each one where it matters.
- All perf budgets and tier numbers are placeholders.

## Next
- Nate decides: caves in the world (digest changes for every seed), Deepdelve ring, soft gates, tall giant trees,
  Great Field, Gilded Maize.
- Resolve the stat model conflict: `systems-mechanics.md` D1 (keep 50-stat catalogue) versus Nate's 5 Dec note (stats
  grouped by skill). The areas plan follows Nate's note.
- Start the gate function and combat rings (no world change) after #325 is on main.
