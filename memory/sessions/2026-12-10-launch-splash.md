# 2026-12-10 Launch splash restyle

## Made
- `crates/orvale_game/src/menu/splash.rs`: Glow Steel app icon over ORVALE, "A BLOCK GAME" line, twinkling stars, three block-stepped parallax ridges, fog bands, 64 embers of varied size, speed and glow, a raised panel that scrolls status lines in, a bar with a moving glint.
- Status lines follow real launch marks (`startup::reached`, steps seed, world_thread, window, gpu, first_frame, near_done) via `SplashLook.steps`. Timing and window-visible fix were already on main.

## Verified (and how)
- `cargo check` and release build of orvale_game on Linux. Splash pictures from Xvfb + lavapipe with `TERRANE_SPLASH_AT` (/mnt/project-files/load-splash/).

## Not verified
- Real GPU look and the Windows start (PC run pending). Not tested on Mac.

## Next
- PC check of the splash.
