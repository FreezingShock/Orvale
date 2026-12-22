# Mac build fixed (22 Dec 2026)

## Made

- `render/setup.rs`: `terrane_ui::Ui` is built on the main thread again. #1891 built it on the screen-pass thread, and
  egui_winit's state is not `Send` on macOS, so `terrane_app` did not compile there.

## Verified

- `cargo check --target aarch64-apple-darwin --no-default-features` of `terrane_app` failed with 3 E0277 errors before
  and passed after, on Linux. `orvale_game` checked the same way after. `cargo test --release -p terrane_app` passed.

## Not verified

- Linking and running on a real Mac, and the default (sound) features for the Mac target. Startup time after the move.

## Next

- Watch `app-macos` on `main` after the merge.

## Lessons

- Added to `docs/pitfalls/build-and-run.md`: type-check the Mac target from Linux.
