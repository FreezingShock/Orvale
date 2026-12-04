# Menus move, step (a): terrane_app becomes a library (4 Dec 2026)

## Made
- `crates/terrane_app/src/lib.rs` (new): declares every module as `pub mod`. Before, the modules were private to the
  binary. Now `orvale_game` (step b and c) can depend on `terrane_app` and reach its menu, hud and app code.
- `crates/terrane_app/src/main.rs`: now only calls `terrane_app::app::start_from_args()`.
- `crates/terrane_app/src/app/mod.rs`: `start_from_args()` holds the seed logic that was in `main.rs` (command-line
  seed, launcher's last world, seed 7 in capture mode). `run(seed)` is unchanged.
- `mesh::Vertex` and `player::Collision` changed from `pub(crate)` to `pub`. Otherwise the library reports
  `private_interfaces` warnings for public functions that take them.

## Verified
- `cargo fmt -p terrane_app -- --check`: clean.
- `cargo build --release -p terrane_app`: builds on Linux. No new warnings from terrane_app. Two warnings are in
  `orvale` and were already there.
- `cargo test --release -p terrane_app`: 117 passed, 2 ignored.
- `cargo test --release -p terrane_core --test boundaries`: passes.
- Headless capture (Xvfb on :99 with Mesa lavapipe), presets `spawn,pause,title,options`, seed 7:
  - `spawn` is byte-identical to a build of origin/main at 0f5dd66.
  - `pause`, `title` and `options` are not identical between two runs of the same binary. The menus animate, so
    pixel comparison cannot show equality for them. The pause picture was checked by eye and looks right.

## Not verified
- Windows and macOS builds: CI only.
- The menu presets on the PC, where the GPU and the real window run. The coordinator asked for a PC menu check.
- Behaviour is the same by reading, not by a run of the old and new menus side by side.

## Next
- Step (b): a `Game` trait in `terrane_app`, with the menu behind an adapter that still lives in `terrane_app`.
- Step (c): move `terrane_app/src/menu/` into `crates/orvale_game`. It needs (b) first, because `orvale_game` depends
  on `terrane_app` and the cycle must be broken.
