# Launch splash: hidden window, splash card, PR #731 (9 Dec 2026)

## Made
- The white rectangle: the game window was created visible and showed blank until its first frame. It now starts hidden and shows after the first gpu draw, with a 3 s fallback.
- Splash card (`orvale_game/src/menu/splash.rs`, `Game::splash`): the app's O icon from `orvale_core::icon`, the ORVALE wordmark, a bevelled loading bar, a status line, and a fade into the title. The title waits behind the splash.
- Timing (`terrane_app/src/app/splash.rs`): hold until the first frame, 14 finest chunks within 48 blocks loaded to 90%, and 1.8 s at least; 8 s at most; then a 0.6 s fade. The bar eases at 1 bar length a second.
- Checks: `TERRANE_SPLASH_LOG=1` logs states; `TERRANE_SPLASH_AT=0.3,1.5,fade` saves the real frame into `TERRANE_SPLASH_OUT`.
- Merged as f50f4ef (squash) after the PC run on 3c2e212.

## Verified (and how)
- Xvfb with lavapipe: splash shows, holds to the chunk target, fades into the title (pictures in /mnt/project-files/launch-splash/).
- terrane_core tests: 378 pass (on the first commit).
- CI on the final head: core-tests, app-windows, app-macos, lint green.
- PC run on 3c2e212 (coordinator's report): bar fills from the first frame, pictures differ, one wordmark in the fade, "Ready" at the end, no white rectangle; first frame about 1.0 s, hold ends about 1.8 s.

## Not verified
- Launch time before and after on the PC: not measured.
- macOS look of the splash: CI builds it, nobody has looked at it running.

## Next
- Measure launch time before and after on the PC, against the commit before f50f4ef.
- Check the splash look on Mac.
- The chunk target (14) was measured on Xvfb; confirm it does not change with the world's seed.
