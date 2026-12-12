# Bows and arrows (12 Dec 2026)

## Made
- `orvale_core::bow`: data-driven bows and arrow kinds (one Oak Bow, one Arrow), `shot()`, stage and pull helpers, tests.
- Items: `Layer::Bow` (every exhaustive match updated), `bow_item`, arrow material, recipes (bow: 3 sticks + 2 wool; 4
  arrows: stick + cobble + wool), rarity, forge icons and held models (`item_forge::bow`, `arrow`).
- Arrows: `creatures::arrow` now has owners (skeleton or player), per-arrow damage, knock, crit, gravity; player arrows hit
  the first creature, 50% survive and can be picked up; caps 24 skeleton and 32 player arrows. Skeleton shots read the bow
  row, so their numbers are unchanged. Trail motes now fill the previous tick, never ahead of the head.
- App: right-click draws (`BOW_DRAW` held pose, 3 stages, glint per stage, walk slowed), release looses, reticle with
  closing ticks and three pips, "No arrows to draw" notice, pickup on walking over arrows. Code in `app/character.rs`
  (a new app file naming the game fails the boundary guard).
- Presets `mob_bow`, plus the existing `hand_hold_*` and `combat_bow` work for the new items; script `bow_draw_fire.input`.

## Verified (and how)
- `cargo test --release -p orvale_core` 947 pass (new: stages, shot, player arrow hit, skeleton ignores creatures, stage
  ordering, pickup, cap); `terrane_core` incl. boundaries pass; `terrane_app` 346 pass.
- Scripted run (lavapipe, seed 7): tap too short keeps the arrow (8), a full draw looses one (7), reticle visible.
- `mobbench` before/after, same box: night fight 5.7 -> 5.1 us, 48 sheep 11.5 -> 10.7 us (noise; no cost).
- Screenshots in /mnt/project-files/bows/.

## Follow-up (same branch, coordinator's ask)
- Arrow nocked on the drawn bow in the hand (`item_forge::bow_nock`, `hud::model::draw_nock`, pulled back with the draw),
  bow held upright in the third-person draw (`wrist` 0.2). Sounds not added: `sound/` is the sound owner's; hook points
  are the stage-up and pickup spots in `bow_frame` (app/character.rs).

## Not verified
- Nothing seen moving at a real frame rate; the smooth flight rests on the tick-interpolation the skeleton arrows already
  use. No GPU check. Draw pose and reticle are first guesses; third person draw looks plain.
- No sound for the draw or pickup (only the existing BowShoot on release). (Arrow in hand now added.)
- Mac not built here.

## Next
- Nate's answers on the open scope defaults (pickup rate, recipes, crit numbers); a feel pass on a GPU.
- Nocked arrow in the hand, draw and pickup sounds, enchants for bows, more bows (one table row each).

## Sounds (after #1105)
Wired BowDraw (stage 1 and 2), BowFull (stage 3) at each stage-up, ArrowPickup on pickup (all unpanned via `own_sound`), ArrowThud at the creature on an arrow hit. Not heard; headless runs are silent.

## Fixed first-person pose (Nate: orientation varied between rest and each stage)
`HeldMesh.bow`: in first person a bow ignores the move's view_rot/view_pos and swing arc; one constant pose (`BOW_VIEW_ROT`, `BOW_VIEW_POS` in hud/model.rs). Only the string and nocked arrow change. Strip rest/20/40/60 % in /mnt/project-files/bows/fp_strip_fixed.png shows an identical frame outline. Seen on lavapipe only; the third-person pose is unchanged.

## Full draw reads deeper (#1108 follow-up)
`bow_string` takes `full` (0..1, eased over 0.25 s after the last stage): the string and arrow sit 3 voxels further back, and at full they tremble 0.14 voxel at 63 rad/s. The frame mesh is cached and unchanged, so there is no bow flex (would need a second mesh); the pose is still fixed. Strip /mnt/project-files/bows/fp_strip_full.png (rest, 40, 55, 95 %).

## Held bow built around the arrow line (Nate: arrow sideways, nothing like the refs)
Cause: the fixed pose went through an extra turn back into arm axes (`to_arm * M * to_arm.inverse()`), which mirrored it. Items take `to_arm * view` (no inverse), and the view frame is x right, y up, z TOWARD the viewer (forward is -z). `hud::model::bow_pose()` now builds the pose: grip at `BOW_AT`, the model's -x (head side) along grip -> `BOW_AIM`, limbs across it with a lean (`BOW_ROLL`). Flying arrows were already aligned to velocity (`arrow_pose`); added `an_arrow_points_along_its_velocity` and preset `mob_bow_side` to show it side-on. Skeleton arrows use the same path. Strip vs refs: /mnt/project-files/bows/fp_vs_refs.png. Lavapipe only.

## Roll 30 degrees counter-clockwise (Nate, 12:47 PT)
`BOW_ROLL` 0.25 -> -0.27 (about the arrow axis; top limb leans left). Nate's "rotate 90 clockwise on X" was ambiguous: candidates A (45 deg yaw), B (straight ahead) and C (rolled 90) were shown; then he asked for 30 deg counter from A. Hand layer has weak perspective: an arrow aimed straight ahead shows as a pole, so the pose keeps a ~45 deg yaw.

## Pose picked by Nate (13:06 PT): "flip panel 2"
After "30 deg counter" (roll -0.27, #1115) he rejected it and asked for mockups; the 45 deg yaw "faced the player". He chose flip sheet panel 2: yaw 190 deg from forward-left (BOW_AIM [0.311, 0.43, 0.630], roll 0.25, grip [0.2, 0.35, 0.0]). Strip in /mnt/project-files/bows/fp_final_strip.png. The string and nock end loom large because the hand layer has real perspective; judge on GPU.

## Fit at wide FOV (PC GPU check: bow half off the right edge at FOV 90)
Same orientation (BOW_AIM keeps its direction), moved left and smaller: BOW_AT [-0.02, 0.33, 0.0], BOW_SCALE 1.0 (was [0.2, 0.35, 0.0], 1.4). The hand is drawn through its own 55 deg lens (`HAND_FOV_DEG`), so the game FOV does not move it; the real limit is the aspect ratio. Checked at FOV 90 on 16:9 and 4:3 (all three draw stages fit). Settings clamp FOV to 40-90.

## Seamless release (22:15 UTC ask)

Made: the loosed arrow now starts at the middle of the nocked arrow as last drawn (its world axis is taken from the hand matrix via `item_forge::bow_nock_axis`), aimed at the point 30 blocks down the view so it still flies to the crosshair, and drawn turning from the nocked pose to its flight line over 0.1 s (`Arrow::leaving`, `shown_dir`, `slerp`). The nocked arrow is hidden the same frame. String snap: it springs past rest and rings out over 0.4 s (`nock_state`); bow recoil: a 0.05 shove toward the player that settles (`hud::model::set_bow_kick`, not the move's view_pos). Capture: `hand_hold_oak_bow__bow_s95_rNN` (NN hundredths of a second since release); frames in /mnt/project-files/bows/release_after*.png.
Verified: orvale_core tests (968) incl. two new ones; filmstrip on lavapipe shows the arrow leaving the hand and flying toward the crosshair with no gap.
Not verified: real GPU or Mac; live feel at 60 fps; the arrow turns about 180 degrees in 0.1 s because Nate's chosen pose has the arrow point at the player.
Next: live check; maybe swap the arrow rig shaft colour to match the nocked arrow.

## Release size fix (PC check of #1140)
Made: a loosed arrow was drawn at full world size right at the camera, so its fletching looked huge beside the hand view. `Pose.size` (whole-figure size, default 1) and `Arrow::shown_size()`: it starts at half the nocked arrow's length and grows to full over 0.12 s. Frames: /mnt/project-files/bows/release_scaled.png.
Verified: lavapipe filmstrip, tests. Not verified: real GPU.
