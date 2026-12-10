# The launch splash

Status: as of `main` at c7b50cf (10 Dec 2026). Facts checked by reading the code. Not seen on a GPU or a Mac.

The splash is the card shown while the spawn loads, before the title. It has two halves: the drawing, and the timing that
decides when it goes.

## Where the code is

- **Drawing:** `crates/orvale_game/src/menu/splash.rs`. The sunset over the plaza, a stacked lockup (the app icon above the
  wordmark), rising embers, a glass plate that scrolls status lines in, and a bevelled loading bar with a moving glint.
  The horizon sits at a fraction of the screen height. The cairn mark and the wordmark are sized in points.
- **Status lines:** `STEPS` (six). Line k shows once launch step k has finished. The plate shows a few lines at once and
  slides each new line into place.
- **Timing:** `crates/terrane_app/src/app/splash.rs`. Captures and scripted runs never show it (see `menu_frame` in
  `crates/terrane_app/src/app/mod.rs`).
- **Embers:** sparks drift up from the horizon and fade, snapped to a 3-point grid. They differ in size, speed and glow.

## When it goes

- It holds until the first frame has drawn, until the chunks near the player have loaded their share, and until at least
  1.8 s have passed (`MIN_HOLD`).
- The "near" chunks are those within `NEAR_BLOCKS` (48 blocks) of the spawn. The target is `NEAR_TARGET` = 14 chunks, and the
  share that lets the splash go is `READY_SHARE` = 0.9 of that. The count reaches 14 from about 3 s on. It comes from the seed,
  so it does not depend on the GPU (measured on Xvfb, from the file comment).
- It never holds past 8 s. Then it fades out over 0.6 s.

## Switches for a PC check

Both are read once from the environment at start:

- `TERRANE_SPLASH_LOG=1` prints each state change and each change in the chunk count to stderr.
- `TERRANE_SPLASH_AT=0.3,1.5,fade` saves the real frame at those times (seconds from the start, or `fade` for 0.3 s into
  the fade) as PNGs in `TERRANE_SPLASH_OUT` (default `splash-shots` in the working directory).

## Checks

- The timing rules are in `app/splash.rs` and have their own tests (`cargo test --release -p terrane_app`).
- Look at the splash on the PC with the two switches above, and on the Mac. A headless capture does not show it.

## Not verified

- The look on a real GPU, including the embers' glow and the loading bar's glint.
- The splash on the Mac and the Windows launcher's first frame.

## Next improvements

- Measure the hold on a cold start on the PC. The 8 s cap is the safety net, so a slow disk shows the title late, not never.
- A capture preset for the splash that does not need the real run (the switch above needs a real start).
