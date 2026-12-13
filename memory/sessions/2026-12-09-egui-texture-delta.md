# Session: Mac crash "Tried to update a texture that has not been allocated yet" (9 Dec 2026)

## Made
- Cause: `terrane_ui` took each frame's egui texture delta in `run`, but `paint` applied it only when the frame was drawn. `draw` returns before `paint` when the surface cannot be acquired (common on macOS on early frames). The next `run` overwrote the pending delta, so the first full font upload was lost. A later partial glyph update then failed in egui-wgpu 0.38 renderer.rs:760. `Under::clear()` also dropped the delta. Dropping an unapplied `TexturesDelta` panics in debug builds (epaint).
- Fix: each layer keeps an `owed` queue of texture changes (`carry`). `paint_pending` applies the queue on every paint, and frees it even when nothing is drawn.
- Pitfall added to `docs/pitfalls/look-and-rendering.md`.

## Verified (and how)
- `cargo test -p terrane_ui`: 19 pass, including `unpainted_frames_keep_the_first_texture_upload`.
- `cargo fmt --all -- --check`: pass (rustfmt installed on the Mac; it was missing).
- `cargo build --release -p orvale_game -p orvale_launcher --locked` on the Mac: ok.
- Unfixed main build (`target/release/terrane_app` in the main checkout, HEAD 975021c4): panics with the same message at egui-wgpu-0.38.0 renderer.rs:760 within 40 s. Log: /private/tmp/claude-501/s/game-main.log.
- Fixed build (worktree): ran 40 s with no texture panic. Log: /private/tmp/claude-501/s/game-fixed.log.

## Not verified
- The launcher run (orvale_launcher exited with no output in 40 s, so it was not used as the test). The game binary was run directly.
- Windows (CI) and the PC GPU run.
- The crash depends on the surface failing to acquire, which is timing-dependent on the Mac. The main build crashed in one 40 s run; it was not run repeatedly.
- The main checkout's save files `saves/seed_2336/d.0.0.-1.trn` and `d.1.0.-1.trn` were reported as damaged at start-up. Not touched.

## Next
- Merge with squash auto-merge once core-tests, app-windows and app-macos pass.
- Nathan to confirm the launcher on his Mac after the merge.
