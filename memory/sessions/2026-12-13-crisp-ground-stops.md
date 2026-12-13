# 2026-12-13 Crisp ground stops

## Made
- `Input::crisp_stop` (default on) and `GROUND_STOP_ACCEL = 100` in `terrane_core/src/player.rs`: with no direction held on the ground the body brakes at 100 b/s² instead of 40. Option "Crisp stops" (Controls > Movement, `crisp_stop` in settings) turns the old stop back on.
- Slide now starts only from a sprint (Nate, 13 Dec); crouching at a walk just crouches.
- Air (8 b/s²), slide (friction 6) and fly momentum untouched.
- Tests: `a_crisp_stop_is_nearly_instant_on_the_ground`, `a_crisp_stop_keeps_air_momentum`, `measure_stops` (prints CSV), settings round trip.
- Chart: /mnt/project-files/movement/stop_before_after.png (simulated stepper trace, not a render).

## Measured (60 Hz stepper, floor)
- Old: walk 0.26 blocks / 0.12 s; sprint 0.61 blocks / 0.18 s. New: walk 0.11 / 0.05 s; sprint 0.25 / 0.08 s.
- Slide from a sprint: 6.3 blocks over 1.05 s. Sprint-jump with keys released: 2.6 blocks of drift in the air.
- Fly: exponential coast, rate 2.5/s, deliberately floaty.

## Verified
- `cargo test` terrane_core player tests.

## Not verified
- Not played; the app and game crates were not built here. Feel on a real GPU/keyboard unchecked.

## Next
- Nate decides if slide (crouch while moving) is too easy to trigger by accident, air drift and fly coast.
