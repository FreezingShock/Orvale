# 2026-12-11 Combat and tool moves

## Made
- `terrane_core::moves`: eased key-posed moves, combo chain with input cap, kept presses, hit-stop, holds (guard, slam
  dive), early release, carry-over blending. `Motion::beat` applies a move to arms, elbow, torso, head, knees and body.
- `orvale_core::combat_moves`: sword combo (3), slam, slide sweep, crouch stab, guard, pick, axe, shovel, jab; stance
  and class pick; `named` for captures.
- App: `app/attack.rs`; M1 press plays a move, tools keep striking while mining, slam pull-down and landing dust,
  right-click guard, first-person item and bare arm follow the beat, third-person carry pose hands over to the move.
- Slash trail (first person: ghosts of the blade from earlier in the move; third person: last three blade places) and
  the `slash_trail` setting with its Options toggle.
- Captures: `combat_<set><step>` rows and `_kN` close-ups; first-person `hand_hold_<item>__<set><step>_sNN`.

## Verified (and how)
- `cargo test --release` for terrane_core, orvale_core and terrane_app: all pass (new tests for eases, chain,
  holds, early release, carry blend, set switching, weight hand-over, move tables, stances, setting round trip).
- Headless lavapipe captures of every first-person move at five shares and of the third-person rows; poses tuned from
  them (first-person slashes needed roll for the sweep, since the blade rests upright).

## Not verified
- Not played live: combo timing, slam feel, guard on right-click and the tool strokes while mining are unseen in
  motion. Not seen on a real GPU. No frame-time bench (cost: a few float ops per frame, plus up to three ghost copies
  of the blade during a hit).
- Third-person swords are small and hard to read in the rows; the move reads mostly through the arms and body.

## Next
- Run the PC GPU check on the `combat_*` and `hand_hold_iron_sword__*` presets and play the combo.
- When creatures exist: damage in each move's hit window, then `Attack::hit_stop` on a connect.
- Swing sounds per move (none yet).
