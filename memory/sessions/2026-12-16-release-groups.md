# 2026-12-16: one update-log card per batched release

## Made
- Cause of "v0.28 has 125 changes": the batching workflow (`tag-main.yml`, every 25 merges) was working (v0.28.0 to v0.28.4 = 5 x 25), but the update log groups by minor version, and nobody bumps the minor. All five releases sat in one 0.28 card.
- `orvale_shell::updates`: from v0.28.0 (`BATCHED_FROM`) every tag is its own group with its own name from the rotation (`theme_for_release`, patch steps the theme by 3). Older tags still group by minor. The launcher and game use the release string as the fold id. Tags, workflow and version label are untouched.

## Verified
- `cargo test --release -p orvale_shell updates`: 8 passed (new test for split groups).

## Not verified
- The launcher and game crates were not compiled (no ALSA here); CI builds them. Not seen on screen.

## Next
- Look at the Updates screen on the PC: 0.28.0 to 0.28.4 should be five cards, ~25 changes each.
