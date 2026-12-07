# Legacy button ledger file retired (7 Dec 2026)

## Made
- `save::codec::Decoded.ledger_saved`: true when the save has `button` lines. Saves from before #285 do not.
- `save::start`: a save with no ledger takes `buttons/<seed>.txt` once (`Start::Restored.imported`). A new world with no save takes it in the app.
- `Saver::retire_legacy_on_write(seed)`: after the first good write, the file is renamed to `<seed>.txt.imported`. Kept, not deleted.
- The app no longer reads the legacy file on every load (it read it whenever the ledger was zero).
- `buttons::save::load` replaced by `load_legacy` (Option) and `retire`.

## Decisions
- The save's own ledger is the marker. After one write the save always has `button` lines, so the file is never imported twice, even if the rename fails.
- Ledger XP is NOT moved to milli-XP in this PR. The ledger already stores whole numbers, so it has no float drift. Moving it means changing every XP threshold (`xp_for`, tier gates) — its own PR, decided separately.

## Verified
- `tools/quiet.sh core-tests cargo test --release -p orvale_core`: 454 passed, 0 failed, 0 warnings.
- `cargo fmt --all -- --check`: clean.
- `cargo check --release -p terrane_app --no-default-features`: passes.
- Test: a save without `button` lines reports `ledger_saved = false`; a fresh save reports true.

## Not verified
- The import and the rename on a real world folder (needs the config folder; not run).
- `orvale_game` build (ALSA headers missing here).
