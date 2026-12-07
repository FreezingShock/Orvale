# Session: systems and mechanics plan (5 Dec 2026)

## Made
- `docs/plans/systems-mechanics.md`: plan only, no code. Covers the integrated systems (perks, button line, tools, crafting,
  drops, Pack, IDs part 2, saves, stat and gear loop) and the new mechanics (fishing, farming crops, ores, combat and enemies,
  quests, collections, calendar and seasons). Each item: what, how (files), looks, numbers, acceptance and tests, owned files.
- Found on main: two stat models (the old six-action pipeline in `gameplay/` and the six-button line in `buttons/`).
  The plan asks for decision D1 before any new stat work.

## Verified
- Read the plan's sources on `origin/main` (812bb7f): `buttons/`, `breaking.rs`, `gameplay/` file list, `catalog.rs`,
  `seasons.rs`, `hub/mod.rs` Tile list, `docs/game/BUTTONS.md`, `docs/game/SAVES.md`, the decisions for the button line,
  crafting recipes, break tools, player saves and content catalogue.
- Read PR #325 (open) for the skill perk numbers, and PR #95's `docs/game/STAT_GEAR_LOOP.md` for the stat and gear figures.
- No code was changed and nothing was built or run.

## Not verified
- The current ore yield table in `loot.rs` was not read in full. Item 4.3 says so.
- Drop despawn timing was not checked (item 3.5).
- Season length is not set here. It comes from `sky::Calendar` (decision D3).
- All numbers are placeholders. No playtest.

## Next
- Nate picks D1 (stat model) and D2 (old action names). Recommended: A and yes.
- Start 3.7 (IDs part 2) and 3.8 (save lines) first, then the crop and fishing threads.
- Split `sprites.rs` before two threads add sprites.
