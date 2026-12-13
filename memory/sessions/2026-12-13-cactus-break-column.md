# 2026-12-13 Cactus breaks as a column

## Made
- `orvale_core::cactus::stacked_above`: the cactus cells stacked straight above a cell.
- `worker::drop_unsupported` now removes and drops every cactus above a broken cell (same path as doors and lanterns).

## Verified
- `cargo test -p orvale_core --lib stacked`: passes.

## Not verified
- terrane_app does not build on the Linux box (no alsa), so the worker change and its new test were not compiled here; CI is the first compile. Not seen running.

## Next
- Sugar-cane-style plants can reuse `stacked_above`'s shape if they are added.
