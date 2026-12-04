# 2026-12-03 Fast flight jitter fix

- Cause: the orbit camera eased the pivot height (meant for stepping up blocks) and snapped once the gap passed
  3 blocks. In fast flight the gap crossed 3 back and forth with frame time, so the camera jumped up/down ~2.5 blocks.
  Fix: `Follow.smooth_y`, off while flying; the eye now tracks the body exactly.
- Acceleration lean is off in flight (it saturated and flickered at high speed).
- FLY_SPRINT_SPEED 220 -> 90 so Ctrl + Tab + momentum (~860 b/s) stays near what streaming can feed.
- Stress tests: `fast_flight_climb_keeps_the_eye_locked_to_the_body` (fails on the old code: 2.45-block jump),
  `top_speed_flight_is_level_and_steady_over_hills` (1200 ragged steps, >10k blocks, no drift or stall).
- Capture preset `dwarf_fly_chase`; showcase figures far above ground now stay in the air.
- Not verified: not played live; chunk streaming at top speed not measured in the real app.
