# Player save v4: stat XP in milli-XP (7 Dec 2026)

## Made
- Save format v4 (`VERSION = 4`). Stat XP lines are whole milli-XP (1 XP = 1000): `xp <stat> <milli>`.
- Migration step `to_milli_xp` (v3 to v4): every v3 `xp` decimal is rounded to the nearest milli-XP.
- Reader parses milli-XP and divides by 1000 into the in-memory `f64`. Writer multiplies and rounds.
- Tests: migration from v3 (`1.2346` gives `1235`, `0.1` gives `100`), write and read-back of `0.125` as `125`, and the
  existing migration chain test now expects `xp grain 1500`.
- Doc: `docs/kb/game/player-save-and-settings.md` names the new `xp` unit.
- Decision (coordinator, 7 Dec 06:12 UTC, technical call left to them): milli-XP as the fixed point, rounding in the migration.

## Verified
- `cargo fmt --all -- --check`: clean.
- `tools/quiet.sh core-all cargo test --release -p orvale_core`: all suites pass (0 warnings).
- `savebench` before and after on the same 4-core Linux box (two runs each after): encode file 44 to 40-48 us, decode 46 to 46-66 us. Run-to-run noise is about 15 percent, so no clear change from the migration.

## Not verified
- The game and launcher builds (`cargo build --release -p orvale_game -p orvale_launcher`) were not run here. The public codec API is unchanged, so the app should compile; not confirmed.
- Old v3 saves loaded in the game on a real world. Only the unit tests cover the migration.
- PC and Mac timings.

## Not done (next)
- In-memory XP is still `f64`. Moving it to `u64` milli touches about 44 call sites in `hub/`, `buttons/`, `character.rs` and `pipeline.rs`. That is its own PR.
- The button ledger (`button xp.<skill>=n`, `presses.*`, `stat.*`) still uses whole-number XP and is not migrated to milli-XP. Tie that to the in-memory change.
- Legacy `buttons/<seed>.txt` retirement: still to do, with a rule for renaming the file only after the save write succeeds.
- The two progression stores are not yet merged into one.
