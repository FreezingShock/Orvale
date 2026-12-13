# 2026-12-11 Dwarf overhaul, part 1

## Made
- Engine animator (`terrane_core::anim`): a right-arm swing (wind-up, strike past the mark, recover; runs back to back
  while mining), a hit flinch (spring), idle glances and weight shift, arm flail on a fast fall. New `Motion` fields
  `strike`, `working`, `hurt`. The app feeds them from `Player::act_strike/act_working/act_hurt`
  (set in `app/input.rs`, `app/character.rs`, `app/frame.rs`). Third person had no swing, place or hurt motion before.
- Look (`orvale_core::character`): cairn mark on both shoulders (all kinds), blue-purple boot soles, lighter boot cuffs,
  Delver backpack with bedroll, iron shoulder caps, bracers, belt pouch, helm ridge and rivets.
- Capture presets `dwarf_work` (swing, mid-swing, flinch, crouch) and `dwarf_back`. Three new unit tests.

## Verified (and how)
- `cargo test --release -p terrane_core anim` (9 pass) and `-p orvale_core character` pass; release game build ok.
- Headless lavapipe captures: dwarf_lineup, dwarf_back, dwarf_work, dwarf_armour_slate_front, saved under
  /mnt/project-files/character/.

## Not verified
- Not seen on a real GPU or running live (swing timing, flinch feel). No frame-time bench: the cost is a few float
  ops per frame plus about 150 extra voxels meshed once per rig.
- Armour over the new Delver pieces: only one front capture checked.

## Next
- Knees and elbows need new joints (rig and armour change). Blink, turn-in-place step, landing anticipation.
- Held tool in the swinging hand (third person) should follow the arm curve; check on the PC.

## Part 2 (same day)
- Rig now has 12 joints: forearms (FORE_L/R), shins (SHIN_L/R) and eyelids (LIDS). `character::dwarf_base` is the
  one-piece rig (first-person hand, armour build); `dwarf` = `articulate(base)` splits cells at y<=5 (arms) and y<=1
  (legs) and adds lids. `armour_model::dwarf_armoured` articulates after merging, so armour bends with the body.
- Eyes sit one voxel deep; two skin lids drop into the sockets to blink (every ~4 s and on a hit).
- Landing brace (`Motion::ground_gap`, set from `Collision::ground_under` while falling); strike bends the elbow;
  held tool is drawn on the forearm joint and the elbow bends when holding.
- Bench: `Animator::update` about 0.41 microseconds per call (1M calls, release, this box). Not compared with before
  and not a GPU frame time; extra cost is a few joints (matrices) per figure.
- Verified: terrane_core anim tests (11), orvale_core (750), terrane_app (312) pass; captures dwarf_lineup,
  dwarf_work, dwarf_hold, dwarf_run, dwarf_action, dwarf_armour_forgeplate_side in /mnt/project-files/character/v2/.
- Not verified: real GPU; the blink, brace and held-tool motion are judged from still frames only.
