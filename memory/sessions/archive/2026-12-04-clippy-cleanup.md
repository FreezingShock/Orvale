# Session: clippy cleanup, core and orvale (4 Dec 2026)

Thread: "Audit code after today's merges", Finding 7 of `docs/audits/AUDIT_2026-12-merges.md`. Coordinator asked for the clippy cleanup as its own PR.

## Made

- `cargo clippy --fix` (machine-applicable suggestions only) in `terrane_core` and `orvale`:
  - `crates/orvale/src/sprites.rs`: `% n == 0` rewritten as `.is_multiple_of(n)` (six sites); `repeat().take()` as `repeat_n()`. Same result for every `u32`.
  - `crates/terrane_core/src/anim.rs`: `-1.0 * dash` as `-dash`; `assert_eq!(x, true)` as `assert!(x)` in a test.
  - `crates/orvale/src/hub/mod.rs`: removed a needless `&` on a `format!`.
  - `crates/orvale/src/gameplay/tip.rs`: `breaks_word` moved above the test module, so no item follows it.
- `crates/orvale/src/theme.rs`: the control and motion checks are constant-only, so they are now `const _: () = assert!(...)` inside the same test functions. A bad value fails the build.
- `crates/orvale/src/placement.rs`: `#[allow(clippy::too_many_arguments)]` on `chunk_props` (eight arguments). The repo already allows this lint in other places. A refactor is not part of a lint PR.

## Verified

- `cargo clippy --release -p terrane_core -p orvale --all-targets`: no warnings (was 21 sites).
- `cargo test --release -p terrane_core -p orvale`: every test binary passes.
- `cargo fmt --all -- --check`: clean.
- `cargo check --release -p orvale_game -p orvale_launcher --locked`: compiles, no warnings.

## Not verified

- Game output is not compared before and after. The `is_multiple_of` rewrites are exact for unsigned integers, and `repeat_n` gives the same sequence, so no output should change. No capture was run.
- Windows and macOS builds: CI runs them.

## Next

- Findings 1 and 6 of `docs/audits/AUDIT_2026-12-merges.md`, after #76 and #290 land.
