# Hold left click to keep mining

## Made
- `crates/orvale/src/mining.rs` (new): the hold-to-mine run. Survival: when a block breaks, the next target waits
  0.25 s (`SURVIVAL_REST`) before its timing starts. Creative: a steady repeat every 0.12 s (`CREATIVE_REST`) while held.
  Moving the aim resets progress; releasing the button or aiming at nothing stops the run.
- `frame.rs`: `update_mining` calls `Mining::update`; the break happens there, not on the press.
- `input.rs`: a click no longer breaks in Creative; it only holds the button.
- `mod.rs` / `character.rs`: the `mining` field is `orvale::mining::Mining`; the hand swings while `digging()`.
- Removed the "one break per press" reset (`mouse_left = false` after a break), which was what stopped holding.

## Verified
- `cargo test --release -p orvale`: 145 passed (7 new tests in `mining::tests`: timing, rest, aim change,
  release, Creative repeat, Adventure and marble never break, crack stages).
- `cargo test --release -p terrane_core --test boundaries`: passes.
- `cargo build --release -p terrane_app`: builds. `cargo fmt --all -- --check`: clean.

## Not verified
- Not seen running. No window or GPU here, so the feel of the repeat and the hand swing are unchecked. Nate to try.
- Not done: instant blocks (roses, wheat) keep breaking as the aim sweeps. That needs `BlockDef.instant` from the
  block registry (PR #212, not on main yet). Plant breaking and saved removals are a separate PR.
