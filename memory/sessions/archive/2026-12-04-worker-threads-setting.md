# Worker threads setting reaches the mesher

Thread: "Speed up launch, menus and play". Start: main 2ae9de2 (after #265).

## Made
- `orvale_launcher/src/main.rs`: the launch sets `TERRANE_MESH_THREADS` to the Worker threads setting when it is
  non-zero. Zero (automatic) leaves the variable unset, so the engine keeps its own default (logical cores minus
  two, from 1 to 16).
- The launcher's `ORVALE_THREADS` is still passed, unchanged. Nothing in the game reads it.
- `orvale/src/settings.rs`: the field's doc comment now says where the value goes.
- Why: the audit thread found (docs/audits/AUDIT_2026-12.md, finding 19) that the setting was never read, so the
  Worker threads choice did nothing.

## Verified
- `cargo build --release -p orvale_launcher`: builds. `cargo test --release -p orvale -p orvale_launcher`: 219 pass,
  1 ignored. `cargo fmt --all -- --check`: clean.
- Read of `mesher::threads()`: `TERRANE_MESH_THREADS` with a value of at least one replaces the default. That is the
  existing behaviour; this change only sets the variable.

## Not verified
- Not run. No launch of the launcher or the game with a non-zero setting, so the thread count the game actually uses
  is not checked. Check with the PC: set Worker threads to 4, launch, and compare `parbench` or the frame log.
- Not seen running.

## Next
- ORVALE_CHEATS is also passed and read nowhere. It is a decision for Nathan, not changed here.
