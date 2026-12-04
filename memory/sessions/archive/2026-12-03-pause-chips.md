# Pause menu: chips and divider (2026-12-03)

## What changed
- The blank band between the header and the divider is gone. The seed is no longer a line of faint text.
- The seed, the time and the season are three glass chips in one row (stone: chamfered tiles).
- The divider is a 1 px glass edge over a 2 px ember bar, so it reads clearly.
- The time and season are stubs: `STUB_TIME = "Dusk"` and `STUB_SEASON = "Autumn"` in `menu/pause.rs`. Nothing in the
  repo exposes a sky clock or a season yet. Replace the two constants when the sky thread exposes them.

## Verified
- `cargo build -p terrane_app`; headless captures of `preset:pause_menu` (glass) and `preset:pause_menu+stone`.
  Copies are in `/mnt/project-files/ui/pause-chips/`.

## Not verified
- Not run in a real window. The chip width depends on the caption font, measured by egui at layout time.
