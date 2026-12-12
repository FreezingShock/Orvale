# Camera feel: shake, FOV kick, head-bob (12 Dec 2026)

## Made
- `terrane_core::camfeel::CamFeel`: trauma (0..1, drains 0.85/s, shake = trauma squared, sum-of-sines yaw/pitch/roll, no RNG), eased view-width factor (sprint +5.5%, full bow draw -9%, 7/s follow) and an eased head-bob weight. 6 unit tests.
- `Player.feel` is stepped in `place_camera`; `fov` now includes the factor, so the first person view, the hand and third person all use it. `Player::bump(amount)` adds trauma.
- Trauma sources: hard landing (speed/30 * 0.6), air slam landing 0.6, crit 0.3, kill 0.14, sword ability that hits 0.25. The old damage shake stays and now also scales with the strength slider. Roll turns the view about its own axis (`App::shaken`).
- Head bob: eases in and out with the walk, and has a height scale.
- Settings (Options > Controls > Mouse and camera): Camera shake (the old `screen_shake`, renamed in the menu), `shake_strength` 0.25..1.5, `fov_effects` on/off, `bob_amount` 0.25..1.5. All default on / 1.0.
- Capture runs: feel is off unless `TERRANE_CAM_FEEL` is set; `TERRANE_CAM_TRAUMA` and `TERRANE_CAM_PULL` hold a level for a screenshot.

## Verified (and how)
- `cargo test -p terrane_core -p orvale_core`, release build, headless lavapipe capture: a held trauma of 1 visibly rolls and shifts the `spawn` view (/mnt/project-files/camera-feel/).

## Not verified
- Sprint kick and bow zoom: capture poses do not run the camera step, so only the unit tests cover the width numbers. Nothing played live; no real GPU; the feel of the strengths (all numbers are first guesses) needs Nate's hands.
- No bench: the cost is a few multiplies a frame.

## Next
- Play it, then tune `camfeel` constants (MAX_YAW, SPRINT_KICK, ZOOM_IN) to taste. Heavy melee hits on non-crits add no shake yet.
