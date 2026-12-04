# Title camera on the cairn, turning in place (2026-12-04)

## What changed
- The title camera is no longer the player's eye. It stands at the middle of the plaza, 15 blocks above the ground,
  which puts it about 5 blocks above the cairn's lantern. It turns in place at a steady rate (`TITLE_TURN_RATE`,
  about a minute a turn) and looks slightly down (`TITLE_PITCH` -0.14 rad), so the horizon and the treeline sit in
  the upper part of the frame.
- `frame.rs` uses `camera_eye()` for the view, the shadow origin, the frustum and the fog check. In the game and the
  pause menu it is still the player's eye.
- Captures pin the yaw with `TERRANE_TITLE_YAW` (degrees).
- The game's spawn (`village::spawn_view`) is unchanged.

## Verified
- `cargo build -p terrane_app`, `cargo test -p terrane_app`.
- Headless captures at 0°, 90°, 180° and 270°: `/mnt/project-files/ui/title-cairn/`.

## Not verified
- Not watched turning in a real window. Not run on Windows or macOS.
