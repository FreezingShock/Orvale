# 2026-12-13 Snappy feel (jump, landing, swim, sprint FOV, steps)

## Made
- `Input::snappy` (default on) and setting `snappy_feel` (Options > Controls > Movement, "Snappy feel"). Off restores every old value.
- Air steering 8 -> 20 b/s² with a direction held, air drift 8 -> 10 with none, water horizontal 8 -> 18, swim up/down accel 8 -> 18.
- Hard landing slow 0.18 s at 0.5x -> 0.12 s at 0.7x. Landing eye dip settles at rate 14 instead of 9.
- Sprint widens the view 8% (eased, rate 9/s). First-person eye eases up over a step onto a stair or slab (rate 16/s) instead of jolting.
- Left alone: jump height 1.25, gravity 32 (air time 0.57 s: already Minecraft-like), ground accel 40, step-up height 1.0.

## Measured (60 Hz stepper, `measure_feel` test)
- Jump peak 1.25 blocks, air 0.57 s: same old and new.
- Air turn 90 degrees to 90% walk speed: 0.53 s -> 0.22 s. Swim up to 90% speed: 0.40 s -> 0.18 s.

## Verified
- terrane_core and orvale_core tests pass; terrane_app and orvale_game `cargo check` clean.

## Not verified
- Not played or seen on a GPU: sprint FOV amount, step smoothing and air control are feel calls for Nate.

## Next
- Nate tries it; tune SNAPPY_AIR_ACCEL, SPRINT_FOV, STEP_EASE_RATE. Variable jump height (release early = short hop) not added.
