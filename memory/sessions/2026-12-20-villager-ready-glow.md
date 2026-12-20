# Ready-quest villagers glow (20 Dec 2026)

## Made
- Nate: use the shared outline / glint / glint fill to highlight NPCs when a quest is done. Read as: the villager whose
  hand-in is ready (the green-check state of #1732).
- `actor::Model` keeps one box per part (`bounds`); `Frame::figure_shine` wraps each part in the same `hull_faces_far`
  and `glint_faces` painters the held enchant look uses, parts following Options (`hud::model::shine_parts`).
- `crowd::Figure::shine: Option<rgb>`; `crowd::draw` calls it after the figure. `draw_villagers` sets it, in the marker
  green, for every villager `villager_marks` flags ready (pulse mark). The staged capture row lights Isabel.

## Verified (and how)
- Release build of `-p orvale_game`; `cargo check --tests` for terrane_app and orvale_game. Headless lavapipe shot:
  /mnt/project-files/villager-gestures/ready_glow_isabel.png (outline clear, glint faint).

## Not verified
- Real quest hand-in state in the Garden, GPU and Mac looks, cost (a few shells for the few ready villagers only).
- The shell is one box per body part, so the rim is boxy round a wide hat; tighter shells are a follow-up.
