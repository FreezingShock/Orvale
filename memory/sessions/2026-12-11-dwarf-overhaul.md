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
