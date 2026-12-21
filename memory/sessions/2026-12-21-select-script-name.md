# 2026-12-21 Scripted character creation

## Made
- `TERRANE_CHARACTER_NAME=<name>` fills the select's name field when New is pressed (typed text does not reach it in scripts).
- docs/workflow/input-scripts/character_select_play.input: world list -> New -> Create -> Play -> in game. Needs a saves folder with one saved world, TERRANE_PLAY_WORLDS=1.

## Verified (and how)
- Headless (Xvfb + lavapipe) run: creation view, carousel with the new character, Play, the village at 3 s and 11 s all show.

## Not verified
- On a real GPU. The Create click is lost while the camera still travels (buttons are hidden then): wait 9 s after New.
- Creating the first world by scripted clicks is flaky; reuse a folder where a world exists.

## Next
- Nothing open here.
