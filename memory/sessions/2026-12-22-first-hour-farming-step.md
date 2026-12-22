# Guided first hour: the Farming 5 step (balance check follow-up)

## Made
- Step 9 counts Farming XP towards the gate (x / 1175), not levels, so every harvest moves the bar.
- Hint, elder line and quest text now say to replant and what to do while crops regrow. XP and gate unchanged.

## Verified
- `cargo test --release -p orvale_core --lib -- first_hour quests` (19 passed).

## Not verified
- The new text and numbers on screen.

## Next
- PC run of `first_hour_full.input` shows them in the step 9 shot.

## Lessons
- none: text and one counter; nothing was looked up that the code does not say.
