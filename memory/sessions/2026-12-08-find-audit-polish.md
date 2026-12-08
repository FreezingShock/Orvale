# Session: find what to audit and polish (8 Dec 2026)

## Made
- `docs/audits/AUDIT_2026-12-08-polish-list.md`: a ranked list of 12 items plus one sub-item, each with what is weak, why it matters, the fix and a size. No code changed.

## Verified
- CI config (`.github/workflows/ci.yml`): tests run for `terrane_core`, `orvale_core` and `orvale_launcher` only. `terrane_app` and `orvale_game` tests are not in CI.
- Grep counts: 11 `#[ignore]` tests, 14 references to the removed `docs/game/STAT_GEAR_LOOP.md`, 7 tooltip painters outside `menu/tooltip.rs`, one "Farcairn" in a live doc comment.
- Open PRs on GitHub: #595 (ready) and #591 (draft, egui 0.37 and wgpu 30). CI on `702673e` is green for all seven checks.
- Crate pins: `terrane_app` and `orvale_game` on egui 0.31.1 and wgpu 24.0; `orvale_launcher` on eframe 0.37.0.

## Not verified
- No `cargo test` run. `terrane_app` needs the ALSA system library, which this container does not have. The pack hotbar test's pass or fail is unknown.
- The 7 Dec visuals on the GPU.

## Next
- Nate picks items from the audit. Suggested first PR: CI test coverage for `terrane_app` and `orvale_game`, plus the pack test reading `HOTBAR_RESERVE`.
