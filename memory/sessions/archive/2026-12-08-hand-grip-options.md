# Session: first-person hand grip options (8 Dec 2026)

## Made
- Three first-person hand positions (`HAND_POSES` in `app/hand.rs`, A current, B lower and further off, C nearer and higher).
- Three grips per class in `hud/model.rs` `grip_first`: block and material (palm/knuckles), sword (blade up and forward), tool (head forward or across). A is the pose as it was before this change.
- One pick: `hud::model::PICK` (`hand`, `sword`, `tool`, `block`), all 0 for now. Changing it is a one-line edit.
- Capture presets `grip_<hand|sword|tool|block|material>_<A|B|C>` (15 presets). They hold an item on hotbar key 1 and show that pick in first person. Same hook as `hand_hold_`.
- Contact sheets in `/mnt/project-files/hand-grip/` (`sheet_<class>.png`, options A, B, C).

## Verified (and how)
- `cargo build --release -p orvale_game` passes on Linux.
- `cargo test --release -p terrane_app hud::model` and `hand` pass (13 tests).
- Headless capture on Linux (Xvfb + lavapipe) of all 15 presets; read each sheet by eye.

## Not verified
- Not seen on the PC GPU. Lavapipe is software Vulkan, so judge the look roughly.
- Nate has not picked. Options are not final.
- Arm size is unchanged: the hand still reads large in every option. Shrinking it changes the held item too, so it was left out of this pass.

## Next
- Nate picks A, B or C per class. Set `PICK` to match and merge.
