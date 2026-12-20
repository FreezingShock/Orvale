# Ready-quest villagers glow (20 Dec 2026)

## Made
- Nate: use the shared outline / glint / glint fill to highlight NPCs when a quest is done. Read as: the villager whose
  hand-in is ready (the green-check state of #1732).
- `actor::Model` keeps each part's voxels as boxes with their open faces (`shells`, as a dropped item's voxel rim); `Frame::figure_shine` wraps them in the same `hull_faces_far`
  and `glint_faces` painters the held enchant look uses, parts following Options (`hud::model::shine_parts`).
- `crowd::Figure::shine: Option<rgb>`; `crowd::draw` calls it after the figure. `draw_villagers` sets it, in the marker
  green, for every villager `villager_marks` flags ready (pulse mark). The staged capture row lights Isabel.

## Verified (and how)
- Release build of `-p orvale_game`; `cargo check --tests` for terrane_app and orvale_game. Headless lavapipe shot:
  /mnt/project-files/villager-gestures/ready_glow_isabel.png (outline clear, glint faint).

## Not verified
- Real quest hand-in state in the Garden, GPU and Mac looks, cost (a few shells for the few ready villagers only).
- Rework after Nate's note (boxy per-part hulls looked nothing like items): voxel shell, rim 0.22 model units, glint grow 0.04. Side by side with a wheat highlight: /mnt/project-files/villager-gestures/ready_glow_vs_wheat.png (farm lab, `TERRANE_FARM_LAB=1`).
