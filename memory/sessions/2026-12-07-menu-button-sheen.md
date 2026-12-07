# Session: menu button sheen (7 Dec 2026)

## Made
- `terrane_app/src/menu/widgets.rs`: each stone and glass button gets one pale slanted light band that crosses its face
  once on each new hover (0.42 s, eased). Restarts on each fresh hover, never runs for a forced (captured) state.
- `docs/workflow/input-scripts/title_button_sheen.input`: hover UPDATES on the title, shot mid-sweep and settled.

## Verified (and how)
- `cargo check -p terrane_app`, `cargo test --release -p terrane_app` (223 pass), `cargo fmt --check`.
- Release build of orvale_game and orvale_launcher (CI command) passes on Linux.
- Input script `title_button_sheen` runs under xvfb (llvmpipe); band visible mid-sweep, gone when settled
  (`/mnt/project-files/menu-polish/title_button_sheen_mid_vs_settled.png`).

## Not verified
- Not seen on a GPU (PC or Mac). Software rendering only.
- Pause and update screen transitions were not changed in this PR.
- No timing measurements: headless frame logs never settle here.

## Next
- Review open, close and menu-to-menu transitions on title, pause and updates (coordinator follow-up).
- Press feel: button press sink is 60 ms linear; a snappier curve is still to do.
