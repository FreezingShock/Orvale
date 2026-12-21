# 2026-12-19 Milestone card overhaul

## Made
- `orvale_core::tier_card`: `Leave`/`hold_for`, reversed exit timeline, replace-on-push queue, `Unlock::custom` + `with_*` builders, `label`/`accent`/`glyph`/`next_at` fields, tests.
- `orvale_game::tier_card`: tier track, next-milestone line, drain bar, shared `pal`, key-only footer, `show()` for other mechanics; presets `tier_card_fold`, `tier_card_custom`.
- Removed the click-dismiss in `app/input.rs`; rewrote `collection_unlock_card.input`; docs in `TOASTS.md`.

## Verified
- `cargo test -p orvale_core tier_card` passes; release build of orvale_game ok.
- Headless lavapipe captures of settled, fold, custom cards in `/mnt/project-files/collection-milestone/`.

## Not verified
- Real GPU look and the Mac; the scripted input `collection_unlock_card.input` was rewritten but not run; mid-fold and swap frames not looked at; no other mechanic calls `show` yet; `terrane_core` tests and drift check not re-run.

## Next
- Hook skill level-ups and Hearth level to `TierCard::show`. Ask Nate about a per-row tick sound.
