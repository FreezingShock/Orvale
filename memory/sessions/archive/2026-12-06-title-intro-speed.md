# Speed up title screen intro (6 Dec 2026)

## Made
- `crates/orvale_game/src/menu/title.rs`: the title intro timings now start together at t=0. Wordmark letters
  step 0.05 s (was 0.12 s, started at 0.35 s). The rule starts at 0.15 s and grows over 0.35 s. The subtitle rises
  from 0.0 s over 0.4 s. The three buttons start at 0.0 s over 0.45 s, with the existing stagger inside the group.
  The whole intro lands in about 0.5 s (was about 3.2 s).
- The logo mark is a static cairn drawn at t=0, so it was not changed.
- Glass style, the shared motion module (`terrane_ui::motion`) and the reveal helpers are unchanged.

## Verified (and how)
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p orvale_game`: 9 passed.
- Headless capture on Linux (Xvfb, Mesa lavapipe), `TERRANE_CAPTURE=preset:title` with `TERRANE_INTRO_AT`:
  before (main f1f25a0) at 0.5 s shows the empty button panel and no wordmark. After at 0.25 s shows "ORVAL" typing
  with the buttons labelled. After at 0.5 s shows the wordmark, the rule, the subtitle and all three buttons.
  Pictures: /mnt/project-files/title-intro/.

## Not verified
- Not run on the PC or Mac, so the GPU look and the real frame timing are unchecked. Headless captures miss GPU-only bugs.
- Feel at real time (speed of the typewriter at 20 letters a second) is judged from the stills only.

## Next
- Nate checks the intro on the PC after the update: does the typing still read as typing at 0.05 s a letter?
  If it feels rushed, change TYPE_STEP only.
