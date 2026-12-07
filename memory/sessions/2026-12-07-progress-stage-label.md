# Launcher progress button shows the current stage (7 Dec 2026)

## Made
- `ui::progress_button` takes the stage label and draws it under the percentage (small Marcellus, faint cream), so a long
  build says what it is doing ("Building the game", "Pulling the latest main").

## Verified (and how)
- `cargo build --release -p orvale_launcher --locked` and `cargo test --release -p orvale_launcher --locked`: pass on Linux, 0 warnings.
- Launcher screenshot under Xvfb in its normal state (Play, latest update, worlds): renders, no regression visible.

## Not verified
- The progress state with a stage label on screen: needs a running update to capture. Not seen.
- Windows and Mac rendering of the label.

## Next
- Capture the progress state (a forced update or a fake build) to check the label's fit inside the round button.
- PC timings for update and launch, when the coordinator gives a slot.
