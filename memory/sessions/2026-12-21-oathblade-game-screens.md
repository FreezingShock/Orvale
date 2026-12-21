# Oathblade title on the game screens

## Made
- Title screen, loading splash and pause header draw the brand title (name and sword) from
  `orvale_shell/assets/brand/`, written by `brand/logo/build_logo.py`. The typed wordmark, ember rules and block
  cairn are gone, and the logo code left the engine (`terrane_app/menu/look.rs`).
- `BRAND_*` colours in `theme.rs`; `brand/STYLE.md` now lists owners and lessons.

## Verified
- `cargo build --release -p orvale_game`; tests for `terrane_core`, `orvale_shell` and the title decode.
- Looked at lavapipe captures of title, pause and loading at 1280x720.

## Not verified
- On a real GPU (PC check pending) and on HiDPI. The launcher build was not run.

## Next
- Launcher brand row and colours, after the installer PR (#1848) merges.

## Lessons
- Paths in docs need the full `crates/...` prefix or the drift check fails; run `sh tools/check_drift.sh --strict` after any docs edit (CLAUDE.md already says so).
