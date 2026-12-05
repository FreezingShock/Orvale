# F3 debug readout, top right

## Made
- The FPS plate moved from the top left to the top right corner (Nate: "top right, ignore the top left for now").
- A coordinate plate (X, Y, Z to one decimal) sits above the FPS plate by default. Both are on whenever Options > Interface
  "FPS counter" is on; turning that off also hides the coordinates.
- F3 toggles a panel under the FPS plate: block, chunk, yaw, pitch, speed, state (on ground, in the air, in water,
  flying), mode, season, time, seed, and frame time. F3 starts closed. It works only in play (the readout is drawn by the
  chat pass, which the menus skip).
- `hud/readout.rs` is new: the pure functions (`block_of`, `chunk_of`, `speed`, `state`, `coords`, `rows`) and the draw.
  `hud/fps.rs` now draws only the plate (`plate_width`, `paint`).
- Capture preset `fps_debug` (the `fps_counter` view with the panel open).
- Chosen by me, to list: the expanded panel is a list of rows, not a graph; "ping" is not in the game (no network), so it
  is not shown. Yaw is shown in degrees, unwrapped to 0 to 360.

## Verified
- `cargo test --release -p terrane_app --no-default-features`: 140 pass, 0 fail, 3 ignored (includes the readout, fps and F3
  toggle tests). Run on Linux.
- `cargo build --release -p orvale_game -p orvale_launcher --locked` builds on Linux.
- Headless capture on Linux (`xvfb-run`, lavapipe software Vulkan): `fps_counter` and `fps_debug` PNGs read by eye. The
  layout stacks correctly and the panel's values are right-aligned. Seen on lavapipe, not on the PC's GPU.

## Not verified
- The F3 key itself was not pressed in a running window (captures set the panel state directly).
- The PC's GPU look (brightness of the plates over the sky and the lit ground) was not checked.
- Frame times in the captures are software-rendered (200 to 290 ms) and mean nothing about the PC.
- Windows and macOS not built here.

## Next
- Nate or the PC: press F3 in play, check the panel does not cover the toasts (the toasts were not seen overlapping here).
- If "ping" is wanted, it needs a network connection first; there is none in the game.
