# Session: build speed for threads and CI (7 Dec 2026)

## Made
- Dev profile in `Cargo.toml`: `[profile.dev] debug = "line-tables-only"` and `[profile.dev.package."*"] debug = false`. Release profile unchanged.
- `docs/WORKFLOW.md`: fast loop. Use `cargo check -p orvale_game -p orvale_launcher --locked` to confirm compile; release only to run or to match CI.
- `docs/workflow/read-cheaply.md`: cargo build time section now has the measured sccache result.
- Not adopted: sccache (see Verified), opt-level for dependencies (cold dev build 146 s against 52 s), mold/lld (Rust 1.97 links x86_64 Linux with its bundled lld already; Mac uses the system linker; Windows not measured).
- Found: CI already uses `Swatinem/rust-cache@v2` on core-tests, app-windows and app-macos. No change to the workflows.

## Verified (4 cores, Ubuntu 24.04, rustc 1.97.0, Linux sandbox; not the PC or Mac)
Before -> after, each measured once, same machine:
- cold release game + launcher: 159 s (before, not re-run after; release profile unchanged)
- cold dev build: 78 s -> 52 s and 58 s on two runs. Target folder 3.1 GB -> 1.7 GB
- warm dev rebuild after one edited file: 3 s -> 2 s
- cold check: 35 s -> 31 s (noise level)
- warm check after one edited file: 1 s -> 1 s
- warm release rebuild after one edited file: 17 s -> 16 s
- `cargo test --release -p terrane_core` passes (boundary guard included), cold 38 s -> 41 s (noise)
- sccache 0.7.7 (apt): release cold build populated 164 s; a second cold build into a different target folder with the same cache got 0 hits (228 misses). Likely because cache keys include target-folder paths. Not confirmed.
- Linux needs `libasound2-dev` for the game build (alsa-sys). CI core-tests does not build the game, so CI is not affected.

## Not verified
- Windows and macOS builds with the new profile. The profile only affects dev builds, and CI builds release only, so the risk is low, but it has not been run there.
- Runtime speed of dev builds with the lighter debug info. Panic backtraces should still show file and line for game crates. Not checked.
- Whether a shared sccache store (GitHub Actions cache or a PC folder) would help. Not tried.
- Warm and cold times on the PC (i7-13700) and the Mac.

## Next
- Windows: test `rust-lld` or `lld-link` on the PC, measured before and after.
- Split the app crate or trim features only if a measured edit loop is still slow.
