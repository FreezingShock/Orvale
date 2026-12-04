# First-person hand: one size

## Made
- Nate's note: the chunky hand is not wanted; keep the whole hand one size. Removed the view-only fist (`view_arm`) and
  `VIEW_SCALE`. The hand is the third-person arm (`orvale::character::dwarf`) at the figure's own unit.
- Kept the raise on switching into first person and the softer sprint bob (not part of the note).
- The test that checked the chunky fist is replaced by one that checks the hand's arm matches the figure's arm in
  triangles and unit.

## Verified
- `cargo test --release -p terrane_app hand`: 8 pass.
- Captures under `xvfb-run` with lavapipe: `hand_idle` and `hand_swing` re-rendered; the hand is the single-size arm.

## Not verified
- Not played. The raise on a real switch, the sprint bob and a real break's swing are not checked in motion.
- Not run on the PC's GPU. CI checks Windows and macOS only.
- At one size the fist is a small skin tip, so it reads mostly as a sleeve. If readability matters more than size, a
  fist change would have to come back as a decision.

## Next
- Nate's play test on the PC.
