# Session: clippy back to zero on terrane_core and orvale_core

## Made
- `save/codec.rs`: `#[allow(clippy::ptr_arg)]` on `to_canonical_keys`, with the reason (the `Step` type takes a Vec). Test borrow removed (`frame(body)`).
- `gen.rs`: the `lock_tests` module moved to the end of the file (it was before other items).
- `bin/cullcount.rs`: blank `//!` line before "Usage", so the doc list ends.

## Verified (and how)
- `cargo clippy --release -p terrane_core -p orvale_core --all-targets`: zero warnings (was 6 on 6 Dec).
- `cargo test --release -p terrane_core -p orvale_core`: all pass, no failures.
- `cargo fmt --all -- --check` passes.
- No behaviour change: the migration step signature is the same type; the only code change is an attribute and a moved test module.

## Not verified
- Windows and macOS builds (CI). Clippy on the app crates (needs ALSA).

## Next
- Keep the count at zero: run `cargo clippy ... --all-targets` before any lint-sensitive PR.
