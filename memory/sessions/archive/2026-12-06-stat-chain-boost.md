# Session 6 Dec 2026: stat chain boost

## Made
- Each stat point raises the gain of the button below it (table in `memory/decisions/2026/2026-12-06-stat-chain-boost.md`).
- `Ledger::gain_now` gives the boosted gain; `apply` uses it. Tooltip shows a Boost row with the boosted gain.
- Docs: `docs/kb/game/stats-and-buttons.md`, `docs/game/BUTTONS.md`.

## Verified (and how)
- `cargo test --release -p orvale_core`: 355 pass including 6 new boost tests (run on Linux, 6 Dec).
- `cargo test` for terrane_core and terrane_app: no failures.
- `cargo build --release -p orvale_game` builds on Linux.
- Headless capture on Linux (Xvfb, lavapipe), seed 7: `button_tooltip` and `button_line` PNGs looked right. Tooltip reads "+4 Knot", "+300% from 2 Hardness", "+150% each".

## Not verified
- Not checked on the PC or Mac (GPU-only draw paths). Windows and Mac CI not yet run.
- Digest unchanged expected (no world change), not run.
- Clippy: one pre-existing warning in `terrane_core/src/plan.rs`, not from this change.

## Next
- Nate reviews the boost feel in play. Tuning numbers live in `BOOST_STEP` and the per-skill percent.
