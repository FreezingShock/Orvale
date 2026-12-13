# Fly-up streaks: face point for the ring crossfade (13 Dec 2026)

## Made
- Root cause of "streaks at certain Y layers when flying up": `lod::keep` / `ring_keep` tested the bare face position.
  A ring box's floor lies on a chunk line, so a top face on that line (block below it is outside the finer ring)
  read as inside the finer ring: the coarse copy yielded and the finer ring had no chunk there. Float error along the
  plane made it flicker pixel by pixel: streaks of sky in the ground. Happens whenever terrain tops sit on the finer
  box's floor (e.g. y=64 with the camera at y 128-191).
- `terrane_core::lod::face_point` nudges the point 0.01 against the face normal; `shader.wgsl` fs_main mirrors it.
- seamscan: uses face_point (`SEAMSCAN_BARE_FACE=1` for the old rule), `SEAMSCAN_HEIGHTS=80,120,...` for fly-ups.

## Verified
- Unit test `a_top_face_on_the_finer_floor_is_drawn_once` (fails the old rule, passes the new). lod tests pass;
  shader.wgsl parses and validates (naga test).
- seamscan seed 7, radius 6, 80 above ground, holes per view old -> new: yaw0 34 -> 3, yaw1 630 -> 32 and
  538 -> 23, yaw3 2 -> 2 (other poses not finished in time on the 4-core box).

## Not verified
- Not seen on a GPU. water.wgsl keeps its own ring_keep (water thread mirrors face_point).

## Next
- PC fly-up capture across heights (stream_fly_up). Plaza not filled after seed switch (long-play run 4) and chunk_pool 1.5-2.1 GB: open.
