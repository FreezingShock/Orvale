# Dwarf animation polish

## Made
- `anim.rs`: the stride is matched to the leg length, and the foot follows a softened triangle wave, so a planted
  foot moves at ground speed (a sine raced through mid-stance and slid). The leg lifts as it swings through
  (`Joint::raise`), the hips roll, the body sways over the standing leg, the shoulders twist against the hips, the
  arms trail the legs a little, the head stays level, and the body leans into acceleration and back on stopping.
  The gait shows fully from 1.5 blocks per second (before, it scaled with speed / run speed, so the walk was a shuffle).
- Tweens: a flip cut short by landing eases on to the nearest full turn, the mantle pose blends in and out, the view
  change uses smootherstep and starts from the current camera when R is pressed mid-change, and the sprint bar eases
  in and out, eases its fill, and leaves a drain trail.
- Capture presets `dwarf_walk` and `dwarf_run` (eight frames of one cycle, `_0`..`_7`).

## Verified
- Tests: the planted foot's speed matches the ground within 20% at walk and sprint; a cut-short flip does not snap;
  the earlier anim tests still pass. terrane_core 62, terrane_app 41.
- Before/after frame strips and GIFs from Xvfb captures (software Vulkan).

## Not verified
- Not played. Cadence is quick (about 7 steps a second) because the walk speed is 4.6 blocks a second on short legs.
  If it reads as scurrying, lower WALK_SPEED rather than lengthening the stride, or the feet will slide again.
