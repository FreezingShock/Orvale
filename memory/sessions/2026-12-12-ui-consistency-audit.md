# 2026-12-12 UI and HUD consistency audit

## Made
- `docs/audits/AUDIT_UI_CONSISTENCY_2026-12-12.md` (findings), one `DARK_PLUS` constant for the reward "+" gray.

## Verified (and how)
- 45 presets and 3 station scripts captured on lavapipe, read as pictures. `cargo check -p orvale_game` passes. Drift check passes.

## Not verified
- Real GPU, Mac, other sizes and UI scales. The 14 px finding was counted by grep, not measured on screen at 1080p.

## Next
- Nate picks the small-text policy (finding 1); then a PR per Hearthbook page group, with before and after shots.
