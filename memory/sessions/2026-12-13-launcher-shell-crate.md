# 2026-12-13 Split orvale_shell out so merges stop restarting the launcher

## Made
- New crate `crates/orvale_shell`: the 16 modules the launcher uses (changelog, chat_palette, crash_report,
  graphics_preset, history, icon, memory, patch_notes, seasons, settings, start_error, taskbar, theme, update, updates,
  version), plus `data/`, `assets/` and `build.rs` moved from orvale_core. Depends on terrane_core only.
- `orvale_core` re-exports each module (`pub use orvale_shell::settings;` ...), so every existing path still works.
- Two edges into game code cut: `sound::Category` now lives in `orvale_shell::sound_category` (re-exported from
  `sound`); the Roman-numeral flag lives in `orvale_shell::numerals` (re-exported from `gameplay::enchant`).
- Launcher depends on `orvale_shell`, not `orvale_core`. `affects_launcher` watches `crates/orvale_shell/` instead of
  `crates/orvale_core/`. The milestone version now comes from `crates/orvale_shell/Cargo.toml` (tag-main.yml updated).

## Verified (and how)
- `cargo check --workspace --all-targets`; `cargo test --release -p terrane_core -p orvale_core -p orvale_shell
  -p orvale_launcher`: 1597 passed, 0 failed (cloud, Linux).
- Replay of the last 200 merges on main through the old and new `affects_launcher` rule: launcher rebuild + restart
  after an update on 110/200 (55%) before, 24/200 (12%) after. Each skipped one costs a launcher build (~4 s here)
  plus the restart.

## Not verified
- Launcher look and behaviour not seen running after the move (no code in it changed beyond paths). Windows/Mac via CI.

## Next
- `orvale_shell/build.rs` watches .git HEAD/index (the build label), so every pull rebuilds shell and everything above
  it. Pre-existing (orvale_core had it); moving the label to a run-time file would save that.
