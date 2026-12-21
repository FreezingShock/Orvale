# Guided first hour: proving the ten steps (21 Dec 2026)

## Made
- Fixed lock-outs: the practice zombie burned in daylight within 5 s (now `summon_practice`, one at a time, never
  burns); paid steps never come undone (villager bonds load after the profile); the Hearth Marks arrive before the
  trade step; a sword in the bag counts; Rowan ignores zombies and night and is stood back if moved.
- Script verbs `craft`, `trade buy`, `strike`, `farm_xp`, `die`, `expect guide <n>`.
- `first_hour_full.input`: steps 1 to 10 with cheats. The title screen is one Play click now.

## Verified
- Headless (lavapipe, seed 7, after the village moved in #1843): steps 1 to 9 pass, including dying before the
  zombie kill and the Garden refused below Farming 5.
- Unit tests: all ten steps with a save and load after each.

## Not verified
- Step 10 in the running app (rerun pending). A real quit and relaunch (scripted runs never save). Real GPU.

## Next
- PC run of `first_hour_full.input`; Nate's hour of play.
