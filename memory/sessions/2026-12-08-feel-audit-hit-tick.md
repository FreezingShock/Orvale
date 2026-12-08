# Session: feel audit and mining hit tick (8 Dec 2026)

## Made
- docs/audits/AUDIT_2026-12-08-feel.md: 15 ranked feel gaps with sizes (PR #619, merged).
- Mining hit tick: each crack stage starts with one soft tap of the block's material (the placing voice at 0.33 of world volume). `app/frame.rs` `hit_tick`, field `last_hit` in `app/mod.rs`.

## Verified (and how)
- `cargo fmt --all -- --check` clean.
- `cargo check --release -p terrane_app --no-default-features` compiles (warnings are in other files).
- `cargo test --release -p terrane_app --no-default-features`: 247 passed, 5 ignored.

## Not verified
- Not heard. The tap has no unit test; the logic is in App state. Needs a listen on the PC and the Mac.
- Not run in the game or in a capture.

## Next
- Item 2: block break debris (a puff of the block's material at the cell). Item 3: camera dip on hard landings.
- Items 4 and 5 (mouse smoothing, head bob) need Nate's call.
