# Title screen intro, sharp panorama, village view (2026-12-03)

## What changed
- **Panorama is sharp.** The title no longer runs a full-screen glass scrim. In glass it is a light gradient tint
  drawn as one mesh (no blur), so the spawn view reads sharp; only the button panel blurs what is behind it.
  Stone is unchanged (the sunset bands). The `SUNSET_TOP/BOTTOM` tints in `menu/liquid.rs` were only used by the
  old title scrim, so they are removed.
- **Camera in the middle of the village.** `village::spawn_view` moves the eye from (-27, -27) to (-4, -4), still
  14 blocks up and looking at the cairn. This is also the new-game spawn, because the game and the title share
  `spawn_view`. The core sight-line test now walks to 3 blocks short of the cairn, since the eye is now close to it.
- **Intro animation** (`menu/title.rs`). ORVALE types in one letter at a time (from 0.35 s, 0.12 s a letter) with a
  blinking caret while typing. The ember rule grows out from its middle (1.25 s, 0.7 s). The subtitle rises 12 px
  and fades in (1.9 s, 0.8 s). The intro clock is `Menu::intro`, set by `Menu::tick_intro` from real time in the
  game. In a capture it is fixed: `TERRANE_INTRO_AT` (seconds) picks a point, default 9 s (finished).
- **Version plate** in the bottom-left uses the launcher's colours: gold number, gray dot, lifted gray commit id.
  It sits on a glass sheet in glass and on a stone plate in stone.
- Float-literal fallback warnings in `title.rs` are fixed (`1.0_f32` and similar).

## Verified
- `cargo build -p terrane_app`, `cargo test -p terrane_core` (102 + spawn test), `cargo test -p terrane_app` (57).
- Headless captures (Xvfb, `TERRANE_CAPTURE=preset:title`) at intro times 0.9 s, 1.4 s, 2.2 s and finished. Copies are
  in `/mnt/project-files/ui/title-intro/`.

## Not verified
- Not run on Windows or macOS. Not watched running in a real window, so the typing speed and the easing feel are
  untested by eye.
- The version plate uses the game's caption font, not the launcher's Spectral lining figures.
- The camera position is checked only by the capture and the sight-line test, not by playing the game.
