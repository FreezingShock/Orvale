# 2026-12-04: the title screen streams a small view (thread `claude/title-chunks`)

## Made
- `app/frame.rs`: `TITLE_VIEW_CHUNKS = 4`. `sync_world_view()` runs each frame after `menu_frame`. While the title page is open
  the world thread streams 4 chunks of view (or the settings value, if smaller). Otherwise the settings view. It sends `Cmd::View`
  only when the wanted view changes.
- `app/mod.rs`: `world_view` field. `apply_settings` no longer sends `Cmd::View`; the per-frame sync does, so a settings change
  made on the title screen uses the title view.
- Effect: Play restores the player's view and the rest streams after entry. Back to Title shrinks it again.

## Measured (headless, Xvfb :96, software Vulkan, release build)
- Frame log `TERRANE_FRAME_LOG`, first `quiet=1` line (title idle for 75 s):
  baseline view 6: 38.7 s; view 3: 25.1 s; view 4: 44.2 s; view 5: 45.4 s.
- These do not show a clear trend. Software rendering costs 300 to 600 ms per frame here, so the timing is dominated by
  the renderer. Treat these as noise. Load time has NOT been measured properly. Needs the PC (real GPU) or a worker-only timer.

## Looked at
- Captures `preset:title` at view 6 (baseline) and view 4, yaw default and yaw 3.4 (the back of the cairn).
  View 4 keeps the treeline and the far lake. The far hills at the left are a flatter band. View 3 shows a seam at the
  horizon, so it was rejected.

## Not verified
- Load time on the PC. Frame cost. Whether the title still looks right on the PC GPU.
- Windows and macOS: CI only.
