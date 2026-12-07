# F3 readout: top left, eased opening, dividers (5 Dec 2026)

## Made
- The coordinate plate, the FPS plate and the F3 panel moved from the top right to the top left (Nathan's request, which
  reverses the top-right note). The season pill (top centre) and the toasts (top centre) are not moved. At 1280 px
  wide, the panel's right edge is about 316 points and the season pill starts near 510, so they do not overlap. At
  960 px wide the panel can meet a toast that is open at the same moment; that is not fixed here.
- The F3 panel opens with an eased motion, in `hud/fps.rs` (`FpsMeter::animate`, 0.5 s to open, 0.35 s to shut,
  steps capped at 0.1 s). `hud/readout.rs` draws the panel to that progress: the panel grows with ease-out cubic,
  each row slides up 6 points and fades in, one after another (`row_reveal`), and each divider draws outward from its
  middle. Rows are clipped to the panel's growing edge.
- The rows are grouped (Position, Target, World and setup, How the game runs), with thin dividers between groups.
  `rows()` returns `Row::Line` and `Row::Divider`. Biome moved into the Position group.
- Captures settle at once (`capture_on`), so the presets show the open or shut panel, not a frame of the motion.

## Verified (how)
- `cargo test --release -p terrane_app`: 158 pass, 3 ignored. New tests cover the open and shut timing, the frame cap,
  capture settling, the row order and endpoints, the dividers and the panel height.
- `cargo build --release -p orvale_game -p orvale_launcher --locked` builds on Linux.
- Headless capture `fps_debug` (Xvfb, lavapipe), looked at: the stack sits top left, the dividers show between the
  groups, the panel fits at 1280x720.

## Not verified
- The motion itself: no capture shows a frame mid-opening, and nothing was seen running in a window. The timing is
  checked by unit tests only.
- Small windows (960x640 and the launcher's minimum) and the Windows and macOS builds.
- The panel is about 540 points tall with the stack above it, so at a small window with the interface scale above 1 it
  may run past the bottom edge and be clipped by the screen.

## Next
- A mid-opening capture (a preset that holds the reveal at a fixed value), to look at the rows in motion.
- If the panel is clipped on a small window, shorten it or let it scroll.
