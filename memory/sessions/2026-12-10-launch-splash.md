# 2026-12-10 Launch splash restyle

## Made
- `crates/orvale_game/src/menu/splash.rs`: stacked lockup (cairn over ORVALE), "A TERRANE GAME" line, rising grid-snapped embers, a raised panel that scrolls status lines in as the bar passes thresholds, a bar with a moving glint.
- Status lines follow real launch marks (`startup::reached`, steps seed, world_thread, window, gpu, first_frame, near_done) via `SplashLook.steps`. Timing and window-visible fix were already on main.

## Verified (and how)
- `cargo check` and release build of orvale_game on Linux. Splash pictures from Xvfb + lavapipe with `TERRANE_SPLASH_AT` (/mnt/project-files/load-splash/).

## Not verified
- Real GPU look and the Windows start (PC run pending). Not tested on Mac.

## Next
- PC check of the splash.
