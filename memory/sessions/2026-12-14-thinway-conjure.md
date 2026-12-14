# 2026-12-14 Hemwheel and Thinway conjuring animation

## Made
- Hold-H radial wheel with 8 slots (skill glyphs, skill colours, locked slots dimmed), drag to pick, release to choose.
- Conjuring: both first-person arms rise and circle, fingertip spark trails, the ring spins up and tears open into a
  swirl from the skill colour into the far sky's colour, bloom flash, sparks spilling off the rim; stands 10 s.
- Six synthesized sounds (wheel open, hum, rise, snap, close, enter). Walk-in wash and toast. Third-person arm pose.
- See `memory/decisions/2026-12-14-thinway-conjure.md` for rules and the code split.

## Verified
- `cargo test -p terrane_core` (gateway and radial tests: beat order, arms, opening, walk-in test, determinism, wheel
  pick and hold), sound key and slot tests, boundary guard.
- Headless run (Xvfb + lavapipe, seed 7, `TERRANE_GATEWAY_STEP=0.0333`), third and first person, frames and video in
  `/mnt/project-files/portal-conjure/`. Script: `docs/workflow/input-scripts/thinway_conjure.input`.
- Particle pass (Nate): solid cells (opacity 1, nothing shows through), fixed cell layout so nothing pops as it grows, depth steps against face shimmer, five spark kinds, orbiting embers and twinkles.
- Cost of one open Thinway on the CPU: about 17 us a frame for the step and shape (806 cells, about 100 sparks), from
  `cargo test --release -p terrane_core gateway_cost -- --ignored --nocapture` on the cloud box. Idle cost is a key check.

## Not verified
- Not seen on a real GPU (PC or Mac). The swirl's look under real bloom and fog is unchecked. Sounds not heard.
- Mouse drag feel on a real mouse (the scale is 0.6 points per count times the sensitivity).

## Next
- PC GPU check of the script; tune swirl density and the halo.
- Hearth Level 3 gate, the second-world swap, sleeve colour from chest armour (plan items).
