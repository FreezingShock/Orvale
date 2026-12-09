# Retro: terrain blocks, diorite, calcite, stairs (9 Dec 2026)

## Made
- Five lessons added to PITFALLS.md under "Added by retrospective": append-only block table, hardcoded counts in tests,
  const base lookups covering every table, capture presets that panic after the last shot, and a local branch that
  drifts from its remote.

## Verified (and how)
- `sh tools/lesson.sh repo ...` added all five lines (docs-only change; no build needed).
- `sh tools/check_drift.sh` reports one problem: painter crates/orvale_game/src/menu/book.rs:tooltip. That file is not in
  this PR and predates it; not fixed here.

## Not verified
- Nothing in the game was built or run by this PR.

## Next
- The drift problem in menu/book.rs belongs to whichever thread owns the Hearthbook menu.
