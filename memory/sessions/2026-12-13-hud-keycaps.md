# 2026-12-13 HUD button inset well and key caps

## Made
- Bottom-right HUD buttons (Nate picked option B, icons unchanged): a darker inset well behind each glyph and a new `plate::key_cap` (solid dark pill, ember edge, shadow step, gold letter) in place of the bare `key_badge` outline under each button. `key_badge` is untouched (chat TAB, tier card).
- Script `docs/workflow/input-scripts/hud_keycaps.input`.
- Button stack height is unchanged, so `BUTTONS_CLEAR` in `info_side.rs` stays 109 + 24.

## Verified
- `cargo check` and a release build; headless run under xvfb with lavapipe, screenshot read by eye (/mnt/project-files/hud-icons/).

## Not verified
- Real GPU look; the Pack-button hover frame (the script's pointer did not land on a button).

## Next
- PC/Mac look at the key caps on bright scenes.
