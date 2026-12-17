# 2026-12-17 Chosen race shows in game

## Made
- Bug: the player figure always drew the Delver. `Character.kind` was set once to Delver and never read from the chosen
  character. It is gone; `App::player_kind()` (`app/character.rs`) returns `Profile.race`, Delver when none (old save,
  captures). Third person, first-person hand colour, the Pack preview and worn armour/gear models all use it.
- Capture preset `dwarf_race_<set|bare>_<front|side|back>`: all five races side by side in one armour set and tier 3 gear
  (the older `dwarf_armour_*`/`dwarf_gear_*` rows show only four races, never the Tidewalker).
- All five races share one rig (same joints), so walk, run, attack, swing and the rest already apply to each.

## Verified (and how)
- Builds (`cargo build --release -p orvale_game`), armour_model tests. Headless captures (lavapipe) of bare, forgeplate
  front/side/back: every race wears the set; beards hang over the chestplate by design; the Tidewalker's creel is hidden by
  a chestplate.

## Not verified
- Not played with a character picked through the select flow on a real GPU. Carousel with gear was not re-captured.

## Next
- Check on the PC: pick each race, walk, swing, open the Pack. Decide whether the Tidewalker's creel should show over armour.
