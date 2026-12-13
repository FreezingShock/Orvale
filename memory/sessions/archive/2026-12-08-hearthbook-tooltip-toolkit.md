# Hearthbook tooltip onto the toolkit (2026-12-08)

## Made
- `terrane_app::menu::tooltip::timed_reveal`: the timed unroll moved out of the Hearthbook into the toolkit, with the same behaviour (restarts when the hovered slot changes, `forced` shows it whole for captures).
- Hearthbook blurb (`orvale_game/src/menu/book.rs` `tooltip`) now uses the toolkit `timed_reveal` and draws its kind label as the toolkit bevelled `pill` (was red/gold text under the title).
- Not done: the rows and title rule are still the Hearthbook's own. Item 7 (hotbar tooltip engine seam) not started.

## Verified
- `cargo build --release -p orvale_game`, `cargo fmt --check`, `cargo test -p orvale_game -p terrane_app --release` (252 + 12 pass).
- `tools/check_drift.sh --strict`: no new problems.
- Headless capture under Xvfb with Mesa lavapipe (`WGPU_BACKEND=vulkan`, `preset:hud_book_track_mining+tip2`), before (origin/main) and after. Pictures in /mnt/project-files/hearthbook-tooltip/.

## Not verified
- Not seen on Nate's GPU. The lavapipe capture is software rendering.
- The pill does not fade with the unroll, because the toolkit pill takes no fade argument. It is clipped by the unroll, so the difference is small.

## Next
- Item 7: engine asks a game-side provider for hotbar tooltip contents.
- Convert the rows to toolkit spacing (font size 15 vs 14 now).
