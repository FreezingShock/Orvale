# Session: dependency upkeep (9 Dec 2026)

## Made
- Bumped sysinfo 0.40.4 to 0.40.5 (patch, lockfile only). Nothing else in the lock moved (bytemuck already latest).
- Version audit against crates.io stable releases (9 Dec 2026):
  - wgpu: pinned 24.0.5 in terrane_app, terrane_props, terrane_ui. Latest stable 31.0.1; CLAUDE.md target is 30.
  - egui / eframe: 0.31.1 in the game chain (wgpu 24). Latest stable 0.38.0 (eframe in launcher is 0.37.0, glow).
  - winit: 0.30.13 is the latest stable 0.30 (0.31 exists only as beta).
  - glam: 0.29.3 in terrane_app. Latest stable 0.34.3.
  - pollster: 0.4.0 in terrane_app. Latest stable 1.0.3.
  - rodio 0.23.0, png 0.18.1, bytemuck 1.25.2: current.

## Verified (and how)
- `cargo build --release -p orvale_game -p orvale_launcher --locked` on Linux: ok (baseline and after the bump).
- `cargo test --release -p terrane_core`: 260 pass, 2 ignored (baseline on 5632619).
- `cargo test --release -p terrane_app -p orvale_core`: 666 pass, 1 ignored (baseline).
- `cargo fmt --all -- --check`: clean.

## Not verified
- Windows and macOS builds (CI only; not run here).
- Any PC or GPU run. The sysinfo bump only touches the RAM reading.
- wgpu, egui, glam and pollster upgrades: not started.

## Next
- glam 0.29 to 0.34 and pollster 0.4 to 1.0 as separate PRs (one upgrade per PR).
- wgpu 24 to 30 with the matching egui chain as its own PR, with a PC check before merge.
- Memory growth (about 250 MB over a 6-minute fly) is still open and waits for the PC GPU-check thread.
