# Menus move, step (c): menu/ into orvale_game (4 Dec 2026)

## Made
- The game's menu files moved from `terrane_app/src/menu/` to `crates/orvale_game/src/menu/` with `git mv`
  (`mod`, `gallery`, `hub`, `hub_storage`, `morph`, `options`, `pause`, `title`, `versions`). `Builtin` lives in the
  moved `menu/mod.rs`.
- `terrane_app/src/menu/mod.rs` keeps only `liquid`, `look`, `plate` and `widgets`, which the window's UI shares. They
  are `pub` now, and so is `hud::pack`.
- `crates/orvale_game` is a library with `menu`, plus the binary `terrane_app` (`src/main.rs`, `build.rs` for the Windows icon).
- Build lines that named `-p terrane_app` now name `-p orvale_game`: `scripts/update_and_run.bat`, `scripts/update_and_run.sh`,
  `scripts/run.bat`, `README.md`, `.github/workflows/ci.yml` and `crates/orvale_launcher/src/process.rs`.
- `boundaries.rs`: the moved files and `terrane_app/build.rs` are removed from `KNOWN_BREAKS`. No entries added.

## Verified
- `cargo fmt --check`; `cargo check -p orvale_game -p terrane_app`; `cargo build --release -p orvale_game`.
- `cargo test --release -p orvale_game -p terrane_app`: 120 tests, the same count as origin/main at f149181.
- `cargo test --release -p terrane_core --test boundaries`: pass.
- Captures (Xvfb, Mesa lavapipe, seed 7, `TERRANE_CAPTURE_HOLD=2`), `spawn`, `pause`, `options`, `seed`, `title`,
  `hub`, against a release build of origin/main at f149181:
  - `spawn` is byte-identical.
  - The menu captures differ by the same amount as two runs of the unchanged origin/main binary do: about 2.6 to 6.5
    mean and a max of 26 on 255 in `pause`, `options` and `hub`. `title` differs by 0.7 mean in both comparisons.

## Not verified
- Windows and macOS builds (CI does those), and the PC's real window. The coordinator will have the PC recapture after the merge.
- The launcher and the update scripts were changed by text, not run.

## Next
- Step S4: drop `orvale` from `terrane_app/Cargo.toml` once `hud`, `toast`, `chat` and the switcher stop using `look`, `plate` and `liquid`.
