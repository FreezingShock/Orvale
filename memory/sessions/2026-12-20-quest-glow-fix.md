# Quest glow fix after the PC check (20 Dec 2026)

## Made
- Villager ready glow: thickness now the prop highlight's own numbers (`fine.wgsl` HL_RIM 0.012 + 0.0009 per block of
  distance, glint 0.006 + 0.0005, rim pushed 0.35 back along the view ray), computed per figure from its distance to the
  eye in `Frame::figure_shine`. Before: a fixed world-space 0.022 plus a 0.12 push, which flooded the screen up close.
- Quest crop highlight robustness: `terrane_app::highlight::epoch()` counts `set` calls; `sync_quest_highlights` pushes
  the combined list again whenever someone else replaced it (a capture preset, a command), logs "quest highlight: N
  props lit" when it pushes, and `sky_preset` now keeps the quest layer in the list it sets.
- Test: `a_taken_garden_quest_lights_its_ripe_crop` (taken quest gives one family and wheat prop ids only).

## Verified (and how)
- Headless: /mnt/project-files/villager-gestures/ready_glow_thin_vs_wheat.png (Isabel's rim as thin as the lit wheat's).
- Unit test above; release build of orvale_game.

## Not verified
- Why the PC run showed no crop highlight is NOT proven. The list side is right (test); I could not run the Garden
  quest headless (the script run reaches 1 fps on software GL and stays in the home world). The change above covers one
  likely cause (the list replaced by another `set`). If it still fails on the PC, read stderr for "quest highlight:"
  lines: none means the quest was never seen as taken; "0 props" means the ripe wheat names did not match.
- Fill strength on a real GPU.
