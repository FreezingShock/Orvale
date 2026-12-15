# 2026-12-15 FPS limit options

## Made
- Frame cap choices: Unlimited, 30, 60, 75, 90, 120, 144, 165, 240, Match monitor (old values 0/1/2 keep meaning).
- Unfocused cap (`bg_frame_cap`, default 1 FPS): Same/30/15/5/1. Minimized with a cap set draws nothing.
- V-sync row also in Options > Performance > Frame rate (setting already existed).
- Precise limiter: slots advance by whole intervals, sleep to 1.5 ms before the slot, spin the rest.
- Away catch-up (`App::catch_up`): furnaces (up to 2 min of ticks), clock and weather run for the time the camera step could not cover (max 6 h). Creatures are not simulated.

## Verified
- terrane_app compiles (`--no-default-features`); orvale_shell tests pass (93).

## Not verified
- orvale_game (options.rs) not compiled here (no ALSA in the container); CI will. Nothing run on a GPU: pacing precision, CPU/GPU while minimized, Mac and Windows behaviour all need a real run.
- Audio and chunk meshing are not paused explicitly; they stop only because frames stop.

## Next
- PC/Mac measure: CPU and GPU minimized before/after; frame-time spread at 60/144 with and without V-sync.
