# Launch splash replaces the white window before the title (7 Dec 2026)

## Made
- `orvale_game` `menu/splash.rs`: a branded splash shown from the first frame after Play. Flat Orvale bands (night, dusk,
  a warm horizon line), the cairn app icon, the wordmark in Marcellus, the tagline, and a small eased ring. It holds 1.4 s,
  then fades over 0.45 s. `TERRANE_SPLASH_AT=<seconds>` freezes it for a capture.
- `terrane_app`: the window is created hidden and shown after its first drawn frame, or on a frame that fails to draw, so
  the blank white window before the GPU starts never shows and a GPU that never draws is still visible.
- Captures: `/mnt/project-files/launcher/launch_splash_frame.png` (splash at 0.6 s) and `title_after_splash.png`.

## Verified (and how)
- `cargo build --release -p orvale_game -p orvale_launcher --locked` builds (Linux, with `libasound2-dev` installed).
- Tests: 677 across orvale_game, orvale_core, orvale_launcher and terrane_app, `--no-default-features`, all pass. New test:
  `splash_holds_then_fades_out`.
- Headless capture under Xvfb with software GPU (`TERRANE_CAPTURE=preset:title`, `TERRANE_SPLASH_AT=0.6`): the splash frame
  renders as described. Without the pin, the title frame renders over it.

## Not verified
- The white rectangle is gone on a real Windows or Mac window. Only the Linux software GPU was used. Needs a PC run after merge.
- The splash is timed, not tied to world readiness. It fades on the clock whether or not the title's chunks have arrived.
- The splash uses the app icon (a square plate) as the mark, not the stacked lockup PNG. The lockup needs an image decoder or a
  pre-baked RGBA file, which is not in the repo for that lockup.
- Timings of the first frame (window to splash) not measured.

## Next
- Tie the splash's end to the title's first real frame (the world's first mesh batch) instead of the clock.
- Use the stacked lockup artwork, by baking it to RGBA like `orvale-icon-256.rgba`.
- A PC run: launch from `Orvale.vbs`, check for the white flash and the splash timing.
