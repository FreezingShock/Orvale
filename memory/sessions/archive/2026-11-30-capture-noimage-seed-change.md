# 2026-11-30: capture timing switches and non-blocking seed changes

## Made
- `TERRANE_CAPTURE_NOIMAGE=1`: capture poses are timed with the frame log but no picture is taken or written.
  Earlier flight numbers with pictures showed about 200 ms spikes that were PNG and readback cost, not the game.
- Capture runs turn vsync off, so frame times show the work done. `TERRANE_CAPTURE_VSYNC=1` keeps vsync on.
- Capture scripts accept `seed <n>`, which starts a new world before the next pose. Lets a seed change be measured headlessly.
- A seed change no longer waits for the old world's thread on the UI thread. The old thread saves in the background, and
  is joined when the app closes. Before, `set_seed` spent 20 to 40 ms in that join.

## Verified
- Same script, two seed changes, frame log on (headless, no input):
  before: seed-change frame max 24.5 ms and 43.7 ms. After: 5.8 ms and 8.3 ms.
- Build passes on the PC.

## Not verified
- The live game's 90 ms spike on F6 (only measured headlessly, through capture).
- macOS build of this change (CI `app-macos` covers the compile).
